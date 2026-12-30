"""🌀 Goofy reclaimed wrought-iron balcony railing: every number placed by hand (rest-pose metres: ahead along the railing, up, left; the panel stands upright at rest and leans on the A-rest in the stored pose).

Usage: python3 reclaimed-balcony-railing.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/reclaimed-balcony-railing.md
"""
import pathlib
import sys
from math import cos, radians, sin

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/reclaimed-balcony-railing"
IRON, HAND, CUT, REST, BEARER = "wrought-iron-painted", "handrail-iron", "wrought-iron-cut", "softwood-rest", "softwood-bearer"
MOVING = ("panel", "frieze", "infill")
LONG = {"handrail": 1.12, "crown": 1.13, "frieze-rail": 1.09, "bottom-rail": 1.12, "back-rail-lower": 0.85, "back-rail-upper": 0.85}
Z = -0.245


def upright(k, id, bone, sw, mat, x, z, y0, y1, rx, rz, s=0.03):
    """🧼 A soap bar standing between two heights: centre ahead and left, half width and half depth."""
    k.egg(id, bone, sw, mat, "y", [(y0, x, rx * 0.95, rz * 0.95), (y0 + s, x, rx, rz), (y1 - s, x, rx, rz), (y1, x, rx * 0.95, rz * 0.95)], exponent=7, cz=z)


def level(k, id, bone, sw, mat, y, z, x0, x1, ry, rz, s=0.03):
    """🧼 A soap bar lying between two places ahead: centre up and left, half height and half depth."""
    k.egg(id, bone, sw, mat, "x", [(x0, y, ry * 0.95, rz * 0.95), (x0 + s, y, ry, rz), (x1 - s, y, ry, rz), (x1, y, ry * 0.95, rz * 0.95)], exponent=7, cz=z)


def ring(k, id, x, y, loop, r):
    """🍩 One ring of the frieze: a hose bent to a closed circle in the plane of the panel (centre ahead and up, radius of the centre line, radius of the hose)."""
    k.bend(id, "frieze", "ink", IRON, [(x + loop * cos(radians(a)), y + loop * sin(radians(a)), Z, r) for a in range(0, 361, 30)])


def curl(k, id, xc, s, ym, back, cx, cy, loop, r):
    """🌀 One C-scroll: a hose with its back at `back` beside the bay centre `xc` and a volute of radius `loop` curled around (cx, ±cy), opening to the side `s`."""
    half = [(back, 0.0, r), (back + 0.006, cy * 0.69, r), (cx - 1.33 * loop, cy - 0.1 * loop, r), (cx - 0.71 * loop, cy + 0.8 * loop, r)]
    half += [(cx + loop * cos(radians(a)), cy + loop * sin(radians(a)), r) for a in (90, 45, 0, -45, -90, -135)]
    half += [(cx - 0.75 * loop, cy - 0.27 * loop, r * 0.8)]
    path = [(dx, -dy, q) for dx, dy, q in reversed(half[1:])] + half
    k.bend(id, "infill", "ink", IRON, [(xc + s * dx, ym + dy, Z, q) for dx, dy, q in path])


def character(k):
    k.pen = 0.10
    for tag, x in (("a", 0.40), ("b", 2.00)):
        k.bar("leg-near-" + tag, "rest", "cream", REST, (x, 0.135, -0.173), (x, 1.075, 0.034), 0.045, 0.032)
        k.bar("leg-far-" + tag, "rest", "cream", REST, (x, 0.135, 0.215), (x, 1.075, 0.040), 0.045, 0.032)
        k.bead("apex-" + tag, "rest", "cream", REST, (x, 1.085, 0.037), (0.050, 0.050, 0.055))
        k.bar("tie-" + tag, "rest", "cream", REST, (x, 0.560, -0.070), (x, 0.560, 0.125), 0.028)
        k.box("bearer-" + tag, "bearer-" + tag, "sunflower", BEARER, x, 0.05, 0.0, 0.05, 0.05, 0.45)
    k.bar("back-rail-lower", "rest", "cream", REST, (0.37, 0.180, 0.275), (2.03, 0.180, 0.275), 0.030)
    k.bar("back-rail-upper", "rest", "cream", REST, (0.37, 0.930, 0.125), (2.03, 0.930, 0.125), 0.026)
    level(k, "bottom-rail", "panel", "shade", IRON, 0.122, Z, 0.07, 2.33, 0.022, 0.024)
    k.bar("lug-top-left", "panel", "cream", CUT, (0.075, 1.066, -0.250), (0.018, 1.066, -0.250), 0.024, 0.020)
    k.bar("lug-top-right", "panel", "cream", CUT, (2.325, 1.066, -0.250), (2.382, 1.066, -0.250), 0.024, 0.020)
    k.bar("lug-bottom-left", "panel", "cream", CUT, (0.085, 0.122, Z), (0.018, 0.122, Z), 0.026, 0.020)
    k.bar("lug-bottom-right", "panel", "cream", CUT, (2.315, 0.122, Z), (2.382, 0.122, Z), 0.026, 0.020)
    k.bead("lead-left", "panel", "sky", CUT, (0.030, 0.108, -0.262), (0.026, 0.022, 0.016))
    k.bead("lead-right", "panel", "sky", CUT, (2.370, 0.110, -0.262), (0.024, 0.024, 0.016))
    level(k, "handrail", "frieze", "sunflower", HAND, 1.066, -0.250, 0.07, 2.33, 0.034, 0.036)
    level(k, "frieze-rail", "frieze", "shade", IRON, 0.905, Z, 0.10, 2.30, 0.016, 0.020)
    for i, x in enumerate((0.1917, 0.3750, 0.5583, 0.7417, 0.9250, 1.1083, 1.2917, 1.4750, 1.6583, 1.8417, 2.0250, 2.2083)):
        ring(k, "ring-%d" % (i + 1), x, 0.976, 0.041, 0.014)
    upright(k, "stile-left", "infill", "shade", IRON, 0.100, Z, 0.130, 1.040, 0.022, 0.022)
    upright(k, "stile-right", "infill", "shade", IRON, 2.300, Z, 0.130, 1.040, 0.022, 0.022)
    for i, (x, lean) in enumerate(((0.4667, 0.004), (0.8333, -0.005), (1.2000, 0.0), (1.5667, 0.005), (1.9333, -0.004))):
        k.egg("baluster-%d" % (i + 1), "infill", "shade", IRON, "y", [(0.135, x, 0.017, 0.017), (0.165, x, 0.018, 0.018), (0.515, x + lean, 0.018, 0.018), (0.865, x, 0.018, 0.018), (0.895, x, 0.017, 0.017)], exponent=7, cz=Z)
        k.bead("collar-upper-%d" % (i + 1), "infill", "cherry", IRON, (x, 0.787, Z), (0.040, 0.022, 0.030))
        k.bead("collar-lower-%d" % (i + 1), "infill", "cherry", IRON, (x, 0.243, Z), (0.040, 0.022, 0.030))
    for i, xc in enumerate((0.2833, 0.6500, 1.0167, 1.3833, 1.7500, 2.1167)):
        curl(k, "scroll-%d-left" % (i + 1), xc, -1, 0.515, 0.024, 0.102, 0.272, 0.044, 0.013)
        curl(k, "scroll-%d-right" % (i + 1), xc, 1, 0.515, 0.024, 0.102, 0.272, 0.044, 0.013)
        k.bead("collar-centre-%d" % (i + 1), "infill", "cherry", IRON, (xc, 0.515, Z), (0.042, 0.022, 0.030))
    k.bar("rust-run-1", "infill", "cherry", IRON, (0.8333, 0.760, -0.262), (0.8333, 0.640, -0.262), 0.016, 0.007)
    k.bar("rust-run-2", "infill", "cherry", IRON, (1.7500, 0.490, -0.264), (1.7500, 0.400, -0.264), 0.015, 0.007)
    k.bar("rust-run-3", "infill", "cherry", IRON, (1.5667, 0.215, -0.262), (1.5667, 0.165, -0.262), 0.015, 0.008)
    k.bead("flake-1", "infill", "cream", IRON, (0.100, 0.620, -0.268), (0.017, 0.050, 0.004))
    k.bead("flake-2", "infill", "cream", IRON, (2.300, 0.360, -0.268), (0.017, 0.040, 0.004))
    k.bead("crown", "frieze", "cream", HAND, (1.250, 1.101, -0.250), (0.420, 0.004, 0.022))
    return (
        text("The character: under a fat sunflower handrail a row of black doughnut rings, below it cocoa balusters between pairs of black C-scrolls curled back to back, every joint clasped by a cherry-red rusty collar; the panel leans on a cream A-rest over two yellow bearers, cream cut stubs sticking out of its four corners.", "Die Figur: unter einem dicken sonnengelben Handlauf eine Reihe schwarzer Krapfenringe, darunter kakaobraune Stäbe zwischen Paaren schwarzer, Rücken an Rücken gerollter C-Schnörkel, jede Verbindung von einem kirschroten rostigen Bund umfasst; das Feld lehnt an einem cremeweißen A-Bock über zwei gelben Lagerhölzern, aus seinen vier Ecken ragen cremeweiße Schnittstummel."),
        text("Six bays instead of ten: five balusters 36 mm thick instead of 14 mm, twelve rings 110 mm across of a 28 mm hose instead of twenty of 10 mm iron, twelve scrolls of a 26 mm hose instead of twenty of 16 by 8 mm flat iron with volutes of one turn 114 mm across; handrail 68 mm high and 72 mm deep instead of 20 by 50 mm, collars 80 by 44 by 60 mm, stiles 44 mm, rest legs as tapered hoses of 90 to 64 mm. The outer box is the realistic one. Pen 0.10 (0.25 mm contour) by hand so that the cocoa of the balusters survives.", "Sechs Felder statt zehn: fünf Stäbe 36 mm dick statt 14 mm, zwölf Ringe von 110 mm aus einem 28-mm-Schlauch statt zwanzig aus 10-mm-Eisen, zwölf Schnörkel aus einem 26-mm-Schlauch statt zwanzig aus Flacheisen 16 auf 8 mm mit Voluten von einer Windung und 114 mm Durchmesser; Handlauf 68 mm hoch und 72 mm tief statt 20 auf 50 mm, Bünde 80 auf 44 auf 60 mm, Endstäbe 44 mm, Bockbeine als verjüngte Schläuche von 90 bis 64 mm. Der Außenkasten ist der realistische. Stift 0,10 (0,25 mm Kontur) von Hand, damit das Kakaobraun der Stäbe bleibt."),
        text("The old black oil paint is ink: rings and scrolls are black hoses, the square bars soap bars in cocoa; the top rail is merged into the handrail, the rest is two A-frames of hoses with a knob at the apex. Traces of use: every collar rusted cherry-red with three rust runs dripping below, the handrail worn bright yellow with a cream polished strip on its crown, four cream flame-cut lug stubs with sky lead lumps on the lower two, two cream paint flakes on the end stiles, balusters bent a few millimetres.", "Die alte schwarze Ölfarbe ist Tusche: Ringe und Schnörkel sind schwarze Schläuche, die Vierkantstäbe Seifenstücke in Kakaobraun; der Obergurt ist mit dem Handlauf verschmolzen, der Bock besteht aus zwei A-Rahmen aus Schläuchen mit einem Knauf am First. Gebrauchsspuren: jeder Bund kirschrot verrostet mit drei Rostläufern darunter, der Handlauf blank gelb gegriffen mit einem cremeweißen polierten Streifen auf dem Scheitel, vier cremeweiße brenngeschnittene Ankerstummel mit himmelblauen Bleiklumpen an den unteren zwei, zwei cremeweiße Farbabplatzer an den Endstäben, Stäbe um wenige Millimeter verbogen."),
        text("Rivet heads, the moulding of the handrail, the top rail as a part of its own, four of ten bays, the oblique cut faces of the lugs, the second quarter turn of the volutes.", "Nietköpfe, das Profil des Handlaufs, der Obergurt als eigenes Teil, vier von zehn Feldern, die schrägen Schnittflächen der Anker, die zweite Viertelwindung der Voluten."),
    )


def toy(k):
    k.pen = 0.075
    for tag, x in (("a", 0.40), ("b", 2.00)):
        k.bar("leg-near-" + tag, "rest", "cream", REST, (x, 0.140, -0.163), (x, 1.070, 0.045), 0.050, 0.038)
        k.bar("leg-far-" + tag, "rest", "cream", REST, (x, 0.140, 0.215), (x, 1.070, 0.050), 0.050, 0.038)
        k.bead("apex-" + tag, "rest", "cream", REST, (x, 1.080, 0.047), (0.055, 0.055, 0.060))
        k.box("bearer-" + tag, "bearer-" + tag, "sunflower", BEARER, x, 0.05, 0.0, 0.055, 0.05, 0.45)
    k.bar("back-rail-lower", "rest", "cream", REST, (0.37, 0.190, 0.285), (2.03, 0.190, 0.285), 0.036)
    level(k, "bottom-rail", "panel", "shade", IRON, 0.125, Z, 0.07, 2.33, 0.025, 0.030, 0.04)
    k.bar("lug-top-left", "panel", "cream", CUT, (0.080, 1.060, -0.250), (0.022, 1.060, -0.250), 0.030, 0.025)
    k.bar("lug-top-right", "panel", "cream", CUT, (2.320, 1.060, -0.250), (2.378, 1.060, -0.250), 0.030, 0.025)
    k.bar("lug-bottom-left", "panel", "cream", CUT, (0.090, 0.125, Z), (0.022, 0.125, Z), 0.032, 0.025)
    k.bar("lug-bottom-right", "panel", "cream", CUT, (2.310, 0.125, Z), (2.378, 0.125, Z), 0.032, 0.025)
    level(k, "handrail", "frieze", "sunflower", HAND, 1.060, -0.250, 0.07, 2.33, 0.040, 0.042, 0.04)
    level(k, "frieze-rail", "frieze", "shade", IRON, 0.855, Z, 0.11, 2.29, 0.022, 0.026, 0.04)
    for i, x in enumerate((0.2463, 0.5188, 0.7913, 1.0638, 1.3363, 1.6088, 1.8813, 2.1538)):
        ring(k, "ring-%d" % (i + 1), x, 0.9485, 0.051, 0.020)
    upright(k, "stile-left", "infill", "shade", IRON, 0.110, Z, 0.135, 1.030, 0.030, 0.030, 0.04)
    upright(k, "stile-right", "infill", "shade", IRON, 2.290, Z, 0.135, 1.030, 0.030, 0.030, 0.04)
    for i, x in enumerate((0.655, 1.200, 1.745)):
        upright(k, "baluster-%d" % (i + 1), "infill", "shade", IRON, x, Z, 0.140, 0.845, 0.026, 0.026, 0.04)
        k.bead("collar-upper-%d" % (i + 1), "infill", "cherry", IRON, (x, 0.725, Z), (0.055, 0.030, 0.040))
        k.bead("collar-lower-%d" % (i + 1), "infill", "cherry", IRON, (x, 0.255, Z), (0.055, 0.030, 0.040))
    for i, xc in enumerate((0.3825, 0.9275, 1.4725, 2.0175)):
        curl(k, "scroll-%d-left" % (i + 1), xc, -1, 0.490, 0.034, 0.168, 0.235, 0.058, 0.019)
        curl(k, "scroll-%d-right" % (i + 1), xc, 1, 0.490, 0.034, 0.168, 0.235, 0.058, 0.019)
        k.bead("collar-centre-%d" % (i + 1), "infill", "cherry", IRON, (xc, 0.490, Z), (0.058, 0.030, 0.040))
    k.bar("rust-run-1", "infill", "cherry", IRON, (0.655, 0.690, -0.272), (0.655, 0.550, -0.272), 0.022, 0.010)
    k.bead("flake-1", "infill", "cream", IRON, (0.110, 0.600, -0.276), (0.024, 0.070, 0.005))
    k.bead("crown", "frieze", "cream", HAND, (1.250, 1.101, -0.250), (0.450, 0.005, 0.028))
    return (
        text("The toy: the fat sunflower handrail over eight black doughnut rings, three cocoa balusters between four pairs of black C-scrolls with cherry collars, leaning on the cream A-rest over two yellow bearers.", "Das Spielzeug: der dicke sonnengelbe Handlauf über acht schwarzen Krapfenringen, drei kakaobraune Stäbe zwischen vier Paaren schwarzer C-Schnörkel mit kirschroten Bünden, an den cremeweißen A-Bock gelehnt über zwei gelben Lagerhölzern."),
        text("Four bays instead of ten: balusters 52 mm (1.4 times the 1:50 baluster), stiles 60 mm, eight rings 142 mm across of a 40 mm hose, eight scrolls of a 38 mm hose with volutes 154 mm across, collars 110 by 60 by 80 mm, handrail 80 by 84 mm, frieze rail lowered by 50 mm so that the rings keep their hole; pen 0.075 (0.19 mm contour) by hand.", "Vier Felder statt zehn: Stäbe 52 mm (1,4-mal der Stab von 1:50), Endstäbe 60 mm, acht Ringe von 142 mm aus einem 40-mm-Schlauch, acht Schnörkel aus einem 38-mm-Schlauch mit Voluten von 154 mm, Bünde 110 auf 60 auf 80 mm, Handlauf 80 auf 84 mm, Friesgurt um 50 mm gesenkt, damit die Ringe ihr Loch behalten; Stift 0,075 (0,19 mm Kontur) von Hand."),
        text("One bay stands for two and a half; the rest keeps its legs, apex knobs and the lower back rail. Traces of use: the cherry rusty collars with one rust run, the cream polished strip on the yellow handrail, four cream lug stubs, one cream paint flake on the left stile.", "Ein Feld steht für zweieinhalb; der Bock behält Beine, Firstknäufe und den unteren Rückenriegel. Gebrauchsspuren: die kirschroten rostigen Bünde mit einem Rostläufer, der cremeweiße polierte Streifen auf dem gelben Handlauf, vier cremeweiße Ankerstummel, ein cremeweißer Farbabplatzer am linken Endstab."),
        text("Two bays, tie boards and upper back rail of the rest, lead lumps, two rust runs, the second paint flake, the bend of the balusters and everything omitted at 1:50.", "Zwei Felder, Zangen und oberer Rückenriegel des Bocks, Bleiklumpen, zwei Rostläufer, der zweite Farbabplatzer, die Krümmung der Stäbe und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.05
    for tag, x in (("a", 0.40), ("b", 2.00)):
        k.bar("leg-near-" + tag, "rest", "cream", REST, (x, 0.150, -0.148), (x, 1.095, 0.058), 0.058, 0.046)
        k.bar("leg-far-" + tag, "rest", "cream", REST, (x, 0.150, 0.215), (x, 1.095, 0.062), 0.058, 0.046)
        k.box("bearer-" + tag, "bearer-" + tag, "sunflower", BEARER, x, 0.05, 0.0, 0.06, 0.05, 0.45)
    k.bar("back-rail-lower", "rest", "cream", REST, (0.37, 0.200, 0.300), (2.03, 0.200, 0.300), 0.045)
    level(k, "bottom-rail", "panel", "shade", IRON, 0.130, Z, 0.0, 2.40, 0.030, 0.036, 0.05)
    k.bar("lug-top-left", "panel", "cream", CUT, (0.090, 1.050, -0.250), (0.030, 1.050, -0.250), 0.040, 0.035)
    k.bar("lug-top-right", "panel", "cream", CUT, (2.310, 1.050, -0.250), (2.370, 1.050, -0.250), 0.040, 0.035)
    level(k, "handrail", "frieze", "sunflower", HAND, 1.050, -0.250, 0.07, 2.33, 0.050, 0.050, 0.05)
    level(k, "frieze-rail", "frieze", "shade", IRON, 0.800, Z, 0.12, 2.28, 0.030, 0.034, 0.05)
    for i, x in enumerate((0.30, 0.66, 1.02, 1.38, 1.74, 2.10)):
        ring(k, "ring-%d" % (i + 1), x, 0.915, 0.061, 0.024)
    upright(k, "stile-left", "infill", "shade", IRON, 0.120, Z, 0.145, 1.010, 0.040, 0.040, 0.05)
    upright(k, "stile-right", "infill", "shade", IRON, 2.280, Z, 0.145, 1.010, 0.040, 0.040, 0.05)
    upright(k, "baluster-1", "infill", "shade", IRON, 0.840, Z, 0.150, 0.780, 0.040, 0.038, 0.05)
    upright(k, "baluster-2", "infill", "shade", IRON, 1.560, Z, 0.150, 0.780, 0.040, 0.038, 0.05)
    for i, xc in enumerate((0.48, 1.20, 1.92)):
        for side, s in (("left", -1), ("right", 1)):
            k.bend("scroll-%d-%s" % (i + 1, side), "infill", "ink", IRON, [(xc + s * 0.262, 0.605, Z, 0.036), (xc + s * 0.222, 0.680, Z, 0.026), (xc + s * 0.145, 0.698, Z, 0.024), (xc + s * 0.080, 0.645, Z, 0.024), (xc + s * 0.048, 0.555, Z, 0.024), (xc + s * 0.042, 0.465, Z, 0.024), (xc + s * 0.048, 0.375, Z, 0.024), (xc + s * 0.080, 0.285, Z, 0.024), (xc + s * 0.145, 0.232, Z, 0.024), (xc + s * 0.222, 0.250, Z, 0.026), (xc + s * 0.262, 0.325, Z, 0.036)])
        k.bead("collar-centre-%d" % (i + 1), "infill", "cherry", IRON, (xc, 0.465, Z), (0.078, 0.048, 0.052))
    k.bar("rust-run-1", "infill", "cherry", IRON, (1.200, 0.400, -0.274), (1.200, 0.270, -0.274), 0.030, 0.014)
    k.bead("crown", "frieze", "cream", HAND, (1.250, 1.101, -0.250), (0.500, 0.006, 0.034))
    return (
        text("The pictogram: a sunflower bar over six black rings, two cocoa balusters between three pairs of plain black C-hooks tied by a cherry knot, leaning on four cream props over two yellow blocks.", "Das Piktogramm: ein sonnengelber Balken über sechs schwarzen Ringen, zwei kakaobraune Stäbe zwischen drei Paaren schlichter schwarzer C-Haken mit kirschrotem Knoten, an vier cremeweiße Stützen gelehnt über zwei gelben Klötzen."),
        text("Three bays instead of ten: balusters and stiles 80 mm (2.2 times the 1:50 baluster), six rings 170 mm across of a 48 mm hose, six hooks of a 48 mm hose with knobs of 72 mm for volutes, collars 156 by 96 mm, handrail 100 by 100 mm, frieze rail lowered by 105 mm, rest legs 116 to 92 mm; pen 0.05 (0.125 mm contour) by hand so that the contour is no heavier than at 1:100.", "Drei Felder statt zehn: Stäbe und Endstäbe 80 mm (2,2-mal der Stab von 1:50), sechs Ringe von 170 mm aus einem 48-mm-Schlauch, sechs Haken aus einem 48-mm-Schlauch mit Knäufen von 72 mm statt Voluten, Bünde 156 auf 96 mm, Handlauf 100 auf 100 mm, Friesgurt um 105 mm gesenkt, Bockbeine 116 bis 92 mm; Stift 0,05 (0,125 mm Kontur) von Hand, damit die Kontur nicht schwerer wird als bei 1:100."),
        text("The scrolls are plain C-hooks with a knob at each end; only the collar that ties the two backs remains; the apex knobs are merged into the legs and the bottom rail runs over the lower lugs. Traces of use: the cherry rusty collars with one fat rust run, the cream polished strip on the yellow handrail, the two cream upper lug stubs.", "Die Schnörkel sind schlichte C-Haken mit einem Knauf an jedem Ende; nur der Bund, der die zwei Rücken fasst, bleibt; die Firstknäufe sind mit den Beinen verschmolzen, und der Untergurt läuft über die unteren Anker. Gebrauchsspuren: die kirschroten rostigen Bünde mit einem dicken Rostläufer, der cremeweiße polierte Streifen auf dem gelben Handlauf, die zwei oberen cremeweißen Ankerstummel."),
        text("Volutes, baluster collars, lower lugs, paint flake, one bay and everything omitted at 1:100.", "Voluten, Stabbünde, untere Anker, Farbabplatzer, ein Feld und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.pen = 0.04
    for tag, x in (("a", 0.40), ("b", 2.00)):
        k.bar("leg-near-" + tag, "rest", "cream", REST, (x, 0.160, -0.130), (x, 1.085, 0.075), 0.065, 0.055)
        k.bar("leg-far-" + tag, "rest", "cream", REST, (x, 0.160, 0.215), (x, 1.085, 0.080), 0.065, 0.055)
        k.box("bearer-" + tag, "bearer-" + tag, "sunflower", BEARER, x, 0.05, 0.0, 0.07, 0.05, 0.45)
    k.bar("back-rail-lower", "rest", "cream", REST, (0.38, 0.220, 0.310), (2.02, 0.220, 0.310), 0.060)
    level(k, "bottom-rail", "panel", "shade", IRON, 0.145, Z, 0.08, 2.32, 0.045, 0.060, 0.06)
    k.bead("lug-bottom-left", "panel", "cream", CUT, (0.052, 0.150, Z), (0.052, 0.058, 0.064))
    k.bead("lug-bottom-right", "panel", "cream", CUT, (2.348, 0.150, Z), (0.052, 0.058, 0.064))
    level(k, "handrail", "frieze", "sunflower", HAND, 1.010, Z, 0.05, 2.35, 0.090, 0.070, 0.06)
    upright(k, "stile-left", "infill", "shade", IRON, 0.130, Z, 0.170, 0.940, 0.070, 0.060, 0.06)
    upright(k, "stile-right", "infill", "shade", IRON, 2.270, Z, 0.170, 0.940, 0.070, 0.060, 0.06)
    for i, x in enumerate((0.665, 1.200, 1.735)):
        upright(k, "baluster-%d" % (i + 1), "infill", "shade", IRON, x, Z, 0.170, 0.940, 0.065, 0.055, 0.06)
        k.bead("collar-centre-%d" % (i + 1), "infill", "cherry", IRON, (x, 0.555, Z), (0.115, 0.080, 0.082))
    k.bead("crown", "frieze", "cream", HAND, (1.250, 1.101, Z), (0.450, 0.008, 0.036))
    return (
        text("The confetti: a sunflower bar on three fat cocoa balusters with a cherry knot each, leaning on four cream props over two yellow blocks.", "Das Konfetti: ein sonnengelber Balken auf drei dicken kakaobraunen Stäben mit je einem kirschroten Knoten, an vier cremeweiße Stützen gelehnt über zwei gelben Klötzen."),
        text("Three balusters 130 mm thick (3.6 times the 1:50 baluster, one stands for three) and stiles 140 mm, the handrail swallows the frieze as a band 180 mm high and 140 mm deep, collars 230 by 160 mm, bottom rail 90 mm, rest legs 130 to 110 mm, bearers 140 mm wide; drawn with the thin pen 0.03 (0.075 mm contour) by hand, because the panel is 2 mm high on paper.", "Drei Stäbe 130 mm dick (3,6-mal der Stab von 1:50, einer steht für drei) und Endstäbe 140 mm, der Handlauf verschluckt den Fries als Band von 180 mm Höhe und 140 mm Tiefe, Bünde 230 auf 160 mm, Untergurt 90 mm, Bockbeine 130 bis 110 mm, Lagerhölzer 140 mm breit; mit dem dünnen Stift 0,03 (0,075 mm Kontur) von Hand gezeichnet, weil das Feld auf dem Papier 2 mm hoch ist."),
        text("Rings and scrolls are gone, their rhythm stays as one cherry collar per baluster; handrail, bottom rail and bars keep their own bones so that the panel still tilts and lifts. Traces of use: the cherry rusty collars, the cream polished strip on the yellow handrail, the two cream lower lug stubs as knobs.", "Ringe und Schnörkel entfallen, ihr Takt bleibt als ein kirschroter Bund je Stab; Handlauf, Untergurt und Stäbe behalten ihre Knochen, damit das Feld weiter kippt und hebt. Gebrauchsspuren: die kirschroten rostigen Bünde, der cremeweiße polierte Streifen auf dem gelben Handlauf, die zwei unteren cremeweißen Ankerstummel als Knäufe."),
        text("Rings, scrolls, frieze rail, upper lugs, rust run and everything omitted at 1:200.", "Ringe, Schnörkel, Friesgurt, obere Anker, Rostläufer und alles bei 1:200 Weggelassene."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    rest = {solid["id"]: k.centre[solid["id"]][2] for solid in k.solids if solid["bone"] in MOVING}
    k.carried()
    bar, stile = k.centre["baluster-1"][1], k.centre["stile-left"][1]
    for id, z in rest.items():
        head = id.split("-")[0]
        k.near[id].update(e=k.centre[id][2] - z + {"collar": 0.01, "rust": 0.02, "lug": -0.01}.get(head, 0.0))
        if head in ("collar", "rust"):
            k.near[id].update(p=bar - k.centre[id][1] + (0.02 if head == "collar" else 0.04))
        if head == "flake":
            k.near[id].update(p=stile - k.centre[id][1] + 0.02)
    for id, f in LONG.items():
        if id in k.near:
            k.near[id].update(f=f)
    if scale == 500:
        for tag in ("a", "b"):
            k.near["leg-near-" + tag].update(e=-0.15)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
