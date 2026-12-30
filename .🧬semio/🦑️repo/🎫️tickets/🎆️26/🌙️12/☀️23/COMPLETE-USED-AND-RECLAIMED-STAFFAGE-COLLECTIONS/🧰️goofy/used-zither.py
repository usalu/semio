"""🪕 Goofy used concert zither: every number placed by hand (rest-pose metres: ahead along the table from the tuners to the pins, up, left away from the player; the lid in the frame of its bone: along the hinge, up its standing panel, back through its depth from 0 to 0.04).

Usage: python3 used-zither.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-zither.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🪑️objects/used-zither"
TOP, MAPLE, BARE, ROSEWOOD, STRING, NICKEL, PLY, SCUFFED, VELVET, TABLE, BEECH, PAPER = "spruce-top-aged", "maple-lacquered", "spruce-bare-worn", "rosewood-fretted", "string-steel", "nickel-steel", "covered-plywood", "leathercloth-scuffed", "velvet-lining", "spruce-table", "beech-frame", "sticker-paper"


def slab(k, id, sw, mat, a0, a1, b, c, rb, rc):
    """🧼 A soap bar of the lid along its hinge between two places, by centre and half sizes up the panel and through its depth."""
    k.own(id, "lid", sw, mat, [(a0, b, rb * 0.95, rc * 0.95), (a0 + min(0.03, (a1 - a0) * 0.3), b, rb, rc), (a1 - min(0.03, (a1 - a0) * 0.3), b, rb, rc), (a1, b, rb * 0.95, rc * 0.95)], w=c, exponent=7)


def plate(k, id, sw, mat, rows, y, exponent=6):
    """🫓 The Salzburg outline as slices from the player's straight edge to the bulge on the far side: rows of (left, centre ahead, half length, half thickness) at one height."""
    k.egg(id, "zither", sw, mat, "z", rows, exponent=exponent, cz=y)


def legs(k, top, r0, r1, splay):
    """🦵 Four tapered legs that splay towards the floor and stand on it."""
    for i, (sx, sz) in enumerate(((-1, -1), (1, -1), (-1, 1), (1, 1))):
        k.bar("leg-%d" % (i + 1), "table", "shade", BEECH, (sx * 0.345, top, sz * 0.195), (sx * (0.345 + splay), r1, sz * (0.195 + splay)), r0, r1)


def character(k):
    k.pen = 0.08
    k.box("table-top", "table", "sunflower", TABLE, 0.0, 0.665, 0.0, 0.400, 0.015, 0.250)
    legs(k, 0.625, 0.027, 0.016, 0.022)
    k.box("apron-front", "table", "shade", BEECH, 0.0, 0.612, -0.200, 0.318, 0.036, 0.012)
    k.box("apron-back", "table", "shade", BEECH, 0.0, 0.612, 0.200, 0.318, 0.036, 0.012)
    k.box("apron-left", "table", "shade", BEECH, -0.350, 0.612, 0.0, 0.012, 0.036, 0.170)
    k.box("apron-right", "table", "shade", BEECH, 0.350, 0.612, 0.0, 0.012, 0.036, 0.170)
    k.bar("table-wear-1", "table", "cream", BARE, (-0.290, 0.674, -0.238), (-0.040, 0.674, -0.238), 0.007, 0.012)
    k.bar("table-wear-2", "table", "cream", BARE, (0.030, 0.674, -0.238), (0.270, 0.674, -0.238), 0.012, 0.006)
    k.box("shell-bottom", "case", "shade", PLY, 0.0, 0.690, -0.038, 0.330, 0.010, 0.180)
    k.box("wall-front", "case", "shade", PLY, 0.0, 0.725, -0.209, 0.330, 0.025, 0.009)
    k.box("wall-back", "case", "shade", PLY, 0.0, 0.725, 0.133, 0.330, 0.025, 0.009)
    k.box("wall-left", "case", "shade", PLY, -0.321, 0.725, -0.038, 0.009, 0.025, 0.165)
    k.box("wall-right", "case", "shade", PLY, 0.321, 0.725, -0.038, 0.009, 0.025, 0.165)
    k.box("lining-bed", "case", "grass", VELVET, 0.0, 0.702, -0.038, 0.313, 0.006, 0.163)
    k.bar("divider", "case", "grass", VELVET, (0.271, 0.722, -0.190), (0.271, 0.722, 0.114), 0.008)
    k.bend("handle", "case", "ink", PLY, [(-0.070, 0.728, -0.229, 0.008), (-0.042, 0.705, -0.233, 0.009), (0.0, 0.697, -0.234, 0.009), (0.042, 0.705, -0.233, 0.009), (0.070, 0.728, -0.229, 0.008)])
    for tag, s in (("1", -1), ("2", 1)):
        k.bead("latch-" + tag, "case", "sky", NICKEL, (s * 0.190, 0.733, -0.2195), (0.017, 0.014, 0.005))
        k.bar("hinge-" + tag, "case", "sky", NICKEL, (s * 0.210 - 0.020, 0.744, 0.146), (s * 0.210 + 0.020, 0.744, 0.146), 0.008)
        k.bead("scuff-%d" % (1 if s < 0 else 2), "case", "cream", SCUFFED, (s * 0.322, 0.699, -0.210), (0.018, 0.018, 0.018))
        k.bead("scuff-%d" % (3 if s < 0 else 4), "case", "cream", SCUFFED, (s * 0.322, 0.699, 0.134), (0.018, 0.018, 0.018))
    slab(k, "lid-top", "shade", PLY, 0.0, 0.66, 0.180, 0.031, 0.180, 0.009)
    slab(k, "lid-lining", "grass", VELVET, 0.016, 0.644, 0.187, 0.019, 0.157, 0.005)
    slab(k, "lid-wall-hinge", "shade", PLY, 0.0, 0.66, 0.009, 0.016, 0.009, 0.016)
    slab(k, "lid-wall-free", "shade", PLY, 0.0, 0.66, 0.351, 0.016, 0.009, 0.016)
    slab(k, "lid-wall-left", "shade", PLY, 0.0, 0.018, 0.180, 0.016, 0.180, 0.016)
    slab(k, "lid-wall-right", "shade", PLY, 0.642, 0.66, 0.180, 0.016, 0.180, 0.016)
    k.own_bead("price-label", "lid", "sunflower", PAPER, (0.540, 0.262, 0.0125), (0.040, 0.026, 0.003))
    k.own_bead("catch-1", "lid", "sky", NICKEL, (0.140, 0.361, 0.012), (0.016, 0.008, 0.011))
    k.own_bead("catch-2", "lid", "sky", NICKEL, (0.520, 0.361, 0.012), (0.016, 0.008, 0.011))
    plate(k, "zither-body", "cherry", MAPLE, [(-0.200, -0.020, 0.266, 0.022), (-0.190, -0.020, 0.280, 0.025), (-0.128, -0.020, 0.280, 0.025), (0.040, -0.0475, 0.2525, 0.025), (0.052, -0.050, 0.238, 0.025), (0.058, -0.050, 0.130, 0.025), (0.078, -0.050, 0.102, 0.025), (0.094, -0.050, 0.062, 0.024), (0.100, -0.050, 0.030, 0.020)], 0.722)
    plate(k, "zither-top", "sunflower", TOP, [(-0.195, -0.020, 0.262, 0.005), (-0.186, -0.020, 0.274, 0.006), (-0.128, -0.020, 0.274, 0.006), (0.038, -0.0475, 0.2465, 0.006), (0.048, -0.050, 0.232, 0.006), (0.056, -0.050, 0.124, 0.006), (0.076, -0.050, 0.096, 0.006), (0.090, -0.050, 0.056, 0.006), (0.095, -0.050, 0.026, 0.005)], 0.748)
    k.bead("worn-edge", "zither", "cream", BARE, (0.120, 0.722, -0.2005), (0.110, 0.017, 0.004))
    k.box("fretboard", "zither", "shade", ROSEWOOD, -0.0625, 0.760, -0.168, 0.2075, 0.008, 0.030)
    for i, x in enumerate((-0.215, -0.120, -0.040, 0.025)):
        k.box("fret-%d" % (i + 1), "zither", "sky", NICKEL, x, 0.769, -0.168, 0.010, 0.003, 0.026)
    k.bead("fret-wear", "zither", "cream", ROSEWOOD, (-0.168, 0.7685, -0.172), (0.030, 0.003, 0.018))
    for i, z in enumerate((-0.195, -0.168, -0.141)):
        k.bead("tuner-button-%d" % (i + 1), "zither", "sky", NICKEL, (-0.286, 0.762, z), (0.012, 0.010, 0.012))
    k.bar("hitch-bridge", "zither", "shade", ROSEWOOD, (-0.262, 0.757, -0.122), (-0.262, 0.757, 0.038), 0.009)
    k.bar("pin-block", "zither", "sky", NICKEL, (0.236, 0.758, -0.122), (0.176, 0.758, 0.034), 0.014)
    k.box("melody-pins", "zither", "sky", NICKEL, 0.208, 0.760, -0.168, 0.034, 0.008, 0.030)
    for i, (z, x) in enumerate(((-0.108, 0.229), (-0.062, 0.211), (-0.014, 0.193), (0.032, 0.176))):
        k.bar("free-string-%d" % (i + 1), "zither", "cream", STRING, (-0.262, 0.760, z), (x, 0.760, z), 0.004)
    k.bead("sound-hole", "zither", "ink", TOP, (-0.030, 0.7545, -0.040), (0.032, 0.003, 0.032))
    k.bead("worn-top", "zither", "cream", BARE, (0.118, 0.7545, -0.098), (0.046, 0.003, 0.030))
    k.bead("ring-plectrum", "ring", "sky", NICKEL, (0.297, 0.718, -0.170), (0.014, 0.010, 0.014))
    k.bar("ring-spike", "ring", "sky", NICKEL, (0.297, 0.718, -0.158), (0.297, 0.718, -0.140), 0.007, 0.003)
    return (
        text("The character: a yellow zither with the bulge of the Salzburg form, a cocoa fretboard with four fat blue frets, three blue tuner knobs, four strings over a black sound hole and a slanted blue pin bar, lying on green velvet in an open cocoa case whose lid stands behind it, on a plain yellow table with splayed cocoa legs.", "Die Figur: eine gelbe Zither mit dem Bauch der Salzburger Form, kakaobraunes Griffbrett mit vier dicken blauen Bünden, drei blaue Stimmknöpfe, vier Saiten über einem schwarzen Schallloch und ein schräger blauer Stiftbalken, auf grünem Samt im offenen kakaobraunen Koffer, dessen Deckel dahinter steht, auf einem schlichten gelben Tisch mit gespreizten kakaobraunen Beinen."),
        text("Zither body 50 mm thick instead of 43 mm and its bulge 48 mm deep instead of 40 mm, fretboard 60 mm wide and 16 mm high instead of 50 and 8 mm, frets 20 mm wide, tuner knobs 24 mm standing on the board instead of 8 mm buttons at the end, strings 8 mm thick and 46 mm apart instead of 6.4 mm, pin bar 28 mm, sound hole 64 mm instead of 70 mm, case walls 18 mm instead of 5 mm, handle a hanging black smile of 18 mm, latches 34 mm, table top 30 mm instead of 22 mm, legs tapering from 54 to 32 mm and splayed by 22 mm. Pen 0.08 (0.2 mm contour) set by hand because the zither is 11 mm on paper.", "Zitherkorpus 50 mm dick statt 43 mm und sein Bauch 48 mm tief statt 40 mm, Griffbrett 60 mm breit und 16 mm hoch statt 50 und 8 mm, Bünde 20 mm breit, Stimmknöpfe 24 mm auf dem Brett stehend statt 8-mm-Knöpfe am Ende, Saiten 8 mm dick mit 46 mm Abstand statt 6,4 mm, Stiftbalken 28 mm, Schallloch 64 mm statt 70 mm, Kofferwände 18 mm statt 5 mm, der Griff ein hängendes schwarzes Lächeln von 18 mm, Schlösser 34 mm, Tischplatte 30 mm statt 22 mm, Beine von 54 auf 32 mm verjüngt und um 22 mm gespreizt. Stift 0,08 (0,2 mm Kontur) von Hand gesetzt, weil die Zither 11 mm auf dem Papier misst."),
        text("Four free strings stand for 29, the five fretboard strings are left to the frets, four frets stand for 29, three knobs for five machine heads; the feet are merged into the body, the pins into one bar and one block; the case is a bottom with four walls round the velvet bed. Traces of use: the cream bare patch on the soundboard under the right wrist, the cream worn front edge of the body, the cream worn hollow between the first frets, the cream worn front edge of the table top in two strokes, four cream scuffed case corners, the yellowed price label in the lid.", "Vier Freisaiten stehen für 29, die fünf Griffbrettsaiten sind den Bünden überlassen, vier Bünde stehen für 29, drei Knöpfe für fünf Mechaniken; die Füsse sind mit dem Korpus verschmolzen, die Stifte zu einem Balken und einem Block; der Koffer ist ein Boden mit vier Wänden um das Samtbett. Gebrauchsspuren: die cremeweisse blanke Stelle auf der Decke unter dem rechten Handgelenk, die cremeweiss abgegriffene Vorderkante des Korpus, die cremeweiss ausgespielte Mulde zwischen den ersten Bünden, die cremeweiss abgewetzte Vorderkante der Tischplatte in zwei Strichen, vier cremeweiss abgestossene Kofferecken, das vergilbte Preisschild im Deckel."),
        text("Melody strings, melody bridge, tuner plate, zither feet, lid stay, hollow of the body.", "Melodiesaiten, Melodiesteg, Mechanikplatte, Zitherfüsse, Deckelhalter, Höhlung des Korpus."),
    )


def toy(k):
    k.pen = 0.06
    k.box("table-top", "table", "sunflower", TABLE, 0.0, 0.660, 0.0, 0.400, 0.020, 0.250)
    legs(k, 0.615, 0.030, 0.019, 0.020)
    k.box("apron-front", "table", "shade", BEECH, 0.0, 0.602, -0.198, 0.312, 0.040, 0.016)
    k.box("apron-back", "table", "shade", BEECH, 0.0, 0.602, 0.198, 0.312, 0.040, 0.016)
    k.bar("table-wear-1", "table", "cream", BARE, (-0.270, 0.670, -0.234), (0.240, 0.670, -0.234), 0.012, 0.016)
    k.box("shell-bottom", "case", "shade", PLY, 0.0, 0.692, -0.038, 0.330, 0.012, 0.180)
    k.box("wall-front", "case", "shade", PLY, 0.0, 0.727, -0.206, 0.330, 0.023, 0.012)
    k.box("wall-back", "case", "shade", PLY, 0.0, 0.727, 0.130, 0.330, 0.023, 0.012)
    k.box("wall-left", "case", "shade", PLY, -0.318, 0.727, -0.038, 0.012, 0.023, 0.160)
    k.box("wall-right", "case", "shade", PLY, 0.318, 0.727, -0.038, 0.012, 0.023, 0.160)
    k.box("lining-bed", "case", "grass", VELVET, 0.0, 0.704, -0.038, 0.308, 0.006, 0.158)
    k.bend("handle", "case", "ink", PLY, [(-0.080, 0.730, -0.228, 0.010), (-0.046, 0.704, -0.233, 0.011), (0.0, 0.695, -0.234, 0.011), (0.046, 0.704, -0.233, 0.011), (0.080, 0.730, -0.228, 0.010)])
    k.bead("latch-1", "case", "sky", NICKEL, (-0.200, 0.730, -0.2195), (0.024, 0.018, 0.006))
    k.bead("latch-2", "case", "sky", NICKEL, (0.200, 0.730, -0.2195), (0.024, 0.018, 0.006))
    k.bead("scuff-1", "case", "cream", SCUFFED, (-0.316, 0.705, -0.204), (0.025, 0.025, 0.025))
    k.bead("scuff-2", "case", "cream", SCUFFED, (0.316, 0.705, -0.204), (0.025, 0.025, 0.025))
    slab(k, "lid-top", "shade", PLY, 0.0, 0.66, 0.180, 0.031, 0.180, 0.009)
    slab(k, "lid-lining", "grass", VELVET, 0.022, 0.638, 0.190, 0.019, 0.148, 0.005)
    slab(k, "lid-wall-hinge", "shade", PLY, 0.0, 0.66, 0.012, 0.016, 0.012, 0.016)
    slab(k, "lid-wall-free", "shade", PLY, 0.0, 0.66, 0.348, 0.016, 0.012, 0.016)
    slab(k, "lid-wall-left", "shade", PLY, 0.0, 0.024, 0.180, 0.016, 0.180, 0.016)
    slab(k, "lid-wall-right", "shade", PLY, 0.636, 0.66, 0.180, 0.016, 0.180, 0.016)
    k.own_bead("price-label", "lid", "sunflower", PAPER, (0.530, 0.255, 0.0125), (0.052, 0.034, 0.003))
    plate(k, "zither-body", "cherry", MAPLE, [(-0.194, -0.020, 0.262, 0.024), (-0.180, -0.020, 0.280, 0.027), (-0.128, -0.020, 0.280, 0.027), (0.040, -0.0475, 0.2525, 0.027), (0.050, -0.050, 0.238, 0.027), (0.057, -0.050, 0.134, 0.027), (0.085, -0.050, 0.090, 0.026), (0.102, -0.050, 0.036, 0.022)], 0.724)
    plate(k, "zither-top", "sunflower", TOP, [(-0.188, -0.020, 0.258, 0.005), (-0.176, -0.020, 0.273, 0.006), (-0.128, -0.020, 0.273, 0.006), (0.038, -0.0475, 0.2455, 0.006), (0.046, -0.050, 0.231, 0.006), (0.055, -0.050, 0.127, 0.006), (0.082, -0.050, 0.084, 0.006), (0.096, -0.050, 0.032, 0.005)], 0.752)
    k.bead("worn-edge", "zither", "cream", BARE, (0.110, 0.724, -0.1945), (0.120, 0.020, 0.004))
    k.box("fretboard", "zither", "shade", ROSEWOOD, -0.050, 0.765, -0.158, 0.210, 0.009, 0.034)
    for i, x in ((1, -0.190), (2, -0.085), (4, 0.010)):
        k.box("fret-%d" % i, "zither", "sky", NICKEL, x, 0.775, -0.158, 0.015, 0.003, 0.030)
    k.bead("tuner-button-1", "zither", "sky", NICKEL, (-0.281, 0.768, -0.178), (0.016, 0.012, 0.016))
    k.bead("tuner-button-3", "zither", "sky", NICKEL, (-0.281, 0.768, -0.140), (0.016, 0.012, 0.016))
    k.bar("pin-block", "zither", "sky", NICKEL, (0.226, 0.764, -0.150), (0.172, 0.764, 0.030), 0.019)
    for i, (z, x) in ((1, (-0.096, 0.205)), (2, (-0.038, 0.190)), (4, (0.020, 0.172))):
        k.bar("free-string-%d" % i, "zither", "cream", STRING, (-0.250, 0.763, z), (x, 0.763, z), 0.004)
    k.bead("sound-hole", "zither", "ink", TOP, (-0.040, 0.7585, -0.038), (0.034, 0.003, 0.034))
    k.bead("worn-top", "zither", "cream", BARE, (0.108, 0.7585, -0.082), (0.052, 0.003, 0.034))
    k.bead("ring-plectrum", "ring", "sky", NICKEL, (0.290, 0.722, -0.170), (0.018, 0.012, 0.018))
    return (
        text("The toy: the yellow zither with its bulge, cocoa fretboard with three blue frets, two blue knobs, three strings over the black hole and the slanted pin bar on green velvet in the open cocoa case, its lid standing behind, on the yellow table with splayed legs.", "Das Spielzeug: die gelbe Zither mit ihrem Bauch, kakaobraunes Griffbrett mit drei blauen Bünden, zwei blaue Knöpfe, drei Saiten über dem schwarzen Loch und der schräge Stiftbalken auf grünem Samt im offenen kakaobraunen Koffer, der Deckel dahinter stehend, auf dem gelben Tisch mit gespreizten Beinen."),
        text("Zither body 54 mm thick, fretboard 68 mm wide, frets 30 mm, knobs 32 mm, strings 8 mm thick and 58 mm apart, pin bar 38 mm, sound hole 68 mm, case walls 24 mm, handle 22 mm, latches 48 mm, corner scuffs balls of 50 mm, table top 40 mm, legs 60 to 38 mm, price label 104 × 68 mm, so that each survives the 0.15 mm contour of the pen set by hand.", "Zitherkorpus 54 mm dick, Griffbrett 68 mm breit, Bünde 30 mm, Knöpfe 32 mm, Saiten 8 mm dick mit 58 mm Abstand, Stiftbalken 38 mm, Schallloch 68 mm, Kofferwände 24 mm, Griff 22 mm, Schlösser 48 mm, Eckenschrammen als Kugeln von 50 mm, Tischplatte 40 mm, Beine 60 bis 38 mm, Preisschild 104 × 68 mm, damit jedes die 0,15-mm-Kontur des von Hand gesetzten Stifts übersteht."),
        text("Three strings, three frets and two knobs stand for the rows; the melody pins are merged into the pin bar, the hitch bridge into the string ends, the divider into the bed, the side aprons into the legs, the ring loses its spike. Traces of use: the bare patch on the soundboard, the worn front edge of the body, the worn front edge of the table top as one stroke, two scuffed case corners on the player's side, the yellowed price label.", "Drei Saiten, drei Bünde und zwei Knöpfe stehen für die Reihen; die Melodiestifte sind mit dem Stiftbalken verschmolzen, der Anhängesteg mit den Saitenenden, die Trennwand mit dem Bett, die Seitenzargen mit den Beinen, der Ring verliert seinen Dorn. Gebrauchsspuren: die blanke Stelle auf der Decke, die abgegriffene Vorderkante des Korpus, die abgewetzte Vorderkante der Tischplatte als ein Strich, zwei abgestossene Kofferecken auf der Spielerseite, das vergilbte Preisschild."),
        text("Hinges, lid catches, worn hollow between the frets, rear corner scuffs and everything omitted at 1:50.", "Scharniere, Deckelschliessen, ausgespielte Mulde zwischen den Bünden, hintere Eckenschrammen und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.05
    k.box("table-top", "table", "sunflower", TABLE, 0.0, 0.650, 0.0, 0.400, 0.030, 0.250)
    legs(k, 0.590, 0.034, 0.024, 0.014)
    k.bar("table-wear-1", "table", "cream", BARE, (-0.240, 0.660, -0.226), (0.220, 0.660, -0.226), 0.022, 0.026)
    k.box("shell-bottom", "case", "shade", PLY, 0.0, 0.694, -0.038, 0.330, 0.014, 0.180)
    k.box("wall-front", "case", "shade", PLY, 0.0, 0.728, -0.205, 0.330, 0.022, 0.013)
    k.box("wall-back", "case", "shade", PLY, 0.0, 0.728, 0.129, 0.330, 0.022, 0.013)
    k.box("wall-left", "case", "shade", PLY, -0.317, 0.728, -0.038, 0.013, 0.022, 0.156)
    k.box("wall-right", "case", "shade", PLY, 0.317, 0.728, -0.038, 0.013, 0.022, 0.156)
    k.box("lining-bed", "case", "grass", VELVET, 0.0, 0.708, -0.038, 0.305, 0.006, 0.157)
    k.bend("handle", "case", "ink", PLY, [(-0.090, 0.732, -0.224, 0.014), (-0.050, 0.703, -0.231, 0.015), (0.0, 0.694, -0.232, 0.015), (0.050, 0.703, -0.231, 0.015), (0.090, 0.732, -0.224, 0.014)])
    k.bead("latch-1", "case", "sky", NICKEL, (-0.215, 0.726, -0.2195), (0.036, 0.026, 0.007))
    k.bead("latch-2", "case", "sky", NICKEL, (0.215, 0.726, -0.2195), (0.036, 0.026, 0.007))
    k.bead("scuff-2", "case", "cream", SCUFFED, (0.300, 0.716, -0.190), (0.036, 0.036, 0.036))
    slab(k, "lid-top", "shade", PLY, 0.0, 0.66, 0.180, 0.022, 0.180, 0.018)
    slab(k, "lid-lining", "grass", VELVET, 0.040, 0.620, 0.190, 0.004, 0.130, 0.005)
    k.own_bead("price-label", "lid", "sunflower", PAPER, (0.500, 0.240, -0.0025), (0.070, 0.048, 0.003))
    plate(k, "zither-body", "cherry", MAPLE, [(-0.182, -0.030, 0.252, 0.026), (-0.166, -0.030, 0.270, 0.030), (-0.128, -0.030, 0.270, 0.030), (0.036, -0.0575, 0.2425, 0.030), (0.046, -0.060, 0.230, 0.030), (0.054, -0.060, 0.140, 0.030), (0.100, -0.060, 0.060, 0.026)], 0.727)
    plate(k, "zither-top", "sunflower", TOP, [(-0.174, -0.030, 0.248, 0.005), (-0.160, -0.030, 0.262, 0.006), (-0.128, -0.030, 0.262, 0.006), (0.034, -0.0575, 0.2345, 0.006), (0.042, -0.060, 0.222, 0.006), (0.052, -0.060, 0.132, 0.006), (0.094, -0.060, 0.054, 0.005)], 0.758)
    k.box("fretboard", "zither", "shade", ROSEWOOD, -0.050, 0.771, -0.132, 0.205, 0.009, 0.042)
    k.bead("tuner-button-1", "zither", "sky", NICKEL, (-0.262, 0.786, -0.132), (0.026, 0.016, 0.034))
    k.bar("pin-block", "zither", "sky", NICKEL, (0.196, 0.772, -0.140), (0.148, 0.772, 0.020), 0.026)
    k.bar("free-string-4", "zither", "cream", STRING, (-0.240, 0.770, 0.030), (0.135, 0.770, 0.030), 0.005)
    k.bead("sound-hole", "zither", "ink", TOP, (-0.070, 0.7645, -0.040), (0.028, 0.003, 0.028))
    k.bead("worn-top", "zither", "cream", BARE, (0.085, 0.7645, -0.035), (0.055, 0.003, 0.032))
    k.bead("ring-plectrum", "ring", "sky", NICKEL, (0.268, 0.730, -0.160), (0.026, 0.016, 0.026))
    return (
        text("The pictogram: a yellow plate with a bulge, a cocoa strip with one blue knob, one string beside a black dot and a slanted blue bar on green in a cocoa box, the lid a cocoa slab with a green face behind, on a yellow table with four fat legs.", "Das Piktogramm: eine gelbe Platte mit Bauch, ein kakaobrauner Streifen mit einem blauen Knopf, eine Saite neben einem schwarzen Punkt und ein schräger blauer Balken auf Grün in einer kakaobraunen Kiste, der Deckel eine kakaobraune Platte mit grüner Fläche dahinter, auf einem gelben Tisch mit vier dicken Beinen."),
        text("Zither body 60 mm thick, fretboard 84 mm wide, the one knob 52 × 68 mm, the one string 10 mm thick, pin bar 52 mm, sound hole 56 mm, case walls 26 mm, handle 30 mm, latches 72 × 52 mm, the corner scuff a ball of 72 mm, table top 60 mm, legs 68 to 48 mm, wear stroke on the table 50 mm, price label 140 × 96 mm, so that each survives the 0.125 mm contour of the pen set by hand.", "Zitherkorpus 60 mm dick, Griffbrett 84 mm breit, der eine Knopf 52 × 68 mm, die eine Saite 10 mm dick, Stiftbalken 52 mm, Schallloch 56 mm, Kofferwände 26 mm, Griff 30 mm, Schlösser 72 × 52 mm, die Eckenschramme eine Kugel von 72 mm, Tischplatte 60 mm, Beine 68 bis 48 mm, Abriebstrich auf dem Tisch 50 mm, Preisschild 140 × 96 mm, damit jedes die 0,125-mm-Kontur des von Hand gesetzten Stifts übersteht."),
        text("One string and one knob stand for the rows, the frets are merged into the fretboard, the aprons into the table top, the lid walls into one slab with its lining on the open face. Traces of use: the bare patch on the soundboard, the worn front edge of the table top, one scuffed case corner, the yellowed price label.", "Eine Saite und ein Knopf stehen für die Reihen, die Bünde sind mit dem Griffbrett verschmolzen, die Zargen mit der Tischplatte, die Deckelwände zu einer Platte mit dem Futter auf der offenen Seite. Gebrauchsspuren: die blanke Stelle auf der Decke, die abgewetzte Vorderkante der Tischplatte, eine abgestossene Kofferecke, das vergilbte Preisschild."),
        text("Frets, aprons, lid walls, worn front edge of the body, second corner scuff and everything omitted at 1:100.", "Bünde, Zargen, Deckelwände, abgegriffene Vorderkante des Korpus, zweite Eckenschramme und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.box("table-top", "table", "sunflower", TABLE, 0.0, 0.635, 0.0, 0.400, 0.045, 0.250)
    legs(k, 0.550, 0.045, 0.036, 0.0)
    k.box("shell-bottom", "case", "shade", PLY, 0.0, 0.712, -0.038, 0.330, 0.032, 0.180)
    k.box("lining-bed", "case", "grass", VELVET, 0.0, 0.744, -0.038, 0.310, 0.008, 0.162)
    k.bend("handle", "case", "ink", PLY, [(-0.110, 0.748, -0.222, 0.022), (-0.060, 0.716, -0.226, 0.024), (0.0, 0.706, -0.226, 0.024), (0.060, 0.716, -0.226, 0.024), (0.110, 0.748, -0.222, 0.022)])
    k.bead("latch-1", "case", "sky", NICKEL, (-0.235, 0.725, -0.2195), (0.052, 0.045, 0.008))
    k.bead("latch-2", "case", "sky", NICKEL, (0.235, 0.725, -0.2195), (0.052, 0.045, 0.008))
    slab(k, "lid-top", "shade", PLY, 0.0, 0.66, 0.180, 0.028, 0.180, 0.036)
    slab(k, "lid-lining", "grass", VELVET, 0.060, 0.600, 0.180, -0.008, 0.120, 0.006)
    k.own_bead("price-label", "lid", "sunflower", PAPER, (0.470, 0.215, -0.0155), (0.085, 0.062, 0.004))
    plate(k, "zither-body", "cherry", MAPLE, [(-0.170, -0.040, 0.242, 0.030), (-0.145, -0.040, 0.260, 0.034), (0.030, -0.060, 0.240, 0.034), (0.048, -0.060, 0.150, 0.034), (0.096, -0.060, 0.075, 0.030)], 0.748)
    plate(k, "zither-top", "sunflower", TOP, [(-0.160, -0.040, 0.236, 0.006), (-0.138, -0.040, 0.250, 0.007), (0.026, -0.060, 0.230, 0.007), (0.044, -0.060, 0.140, 0.007), (0.088, -0.060, 0.066, 0.006)], 0.782)
    k.box("fretboard", "zither", "shade", ROSEWOOD, -0.050, 0.796, -0.105, 0.205, 0.010, 0.050)
    k.bead("sound-hole", "zither", "ink", TOP, (-0.090, 0.7895, 0.010), (0.028, 0.004, 0.028))
    k.bead("worn-top", "zither", "cream", BARE, (0.070, 0.7895, 0.000), (0.075, 0.004, 0.046))
    k.bead("ring-plectrum", "ring", "sky", NICKEL, (0.275, 0.762, -0.150), (0.050, 0.030, 0.050))
    return (
        text("The confetti: a yellow plate with a cocoa strip, a black dot and a cream patch on a green field in a cocoa box with two blue eyes and a black smile, the lid a cocoa slab with a green face and a yellow label, on a yellow table on four fat legs.", "Das Konfetti: eine gelbe Platte mit kakaobraunem Streifen, schwarzem Punkt und cremeweissem Fleck auf einem grünen Feld in einer kakaobraunen Kiste mit zwei blauen Augen und schwarzem Lächeln, der Deckel eine kakaobraune Platte mit grüner Fläche und gelbem Schild, auf einem gelben Tisch auf vier dicken Beinen."),
        text("Zither body 68 mm thick and lifted so that its top lies above the case, fretboard 100 mm wide, sound hole 56 mm, bare patch 150 × 92 mm, ring a ball of 100 mm, latches 104 × 90 mm, handle 48 mm, lid 72 mm deep, price label 170 × 124 mm, table top 90 mm, legs 90 to 72 mm: every colour is at least twice the 0.1 mm contour of the thin pen.", "Zitherkorpus 68 mm dick und angehoben, sodass seine Decke über dem Koffer liegt, Griffbrett 100 mm breit, Schallloch 56 mm, blanke Stelle 150 × 92 mm, der Ring eine Kugel von 100 mm, Schlösser 104 × 90 mm, Griff 48 mm, Deckel 72 mm tief, Preisschild 170 × 124 mm, Tischplatte 90 mm, Beine 90 bis 72 mm: jede Farbe misst mindestens das Doppelte der 0,1-mm-Kontur des dünnen Stifts."),
        text("The case is one block with the velvet as a field on top, the lid one slab with its lining, the zither a plate with fretboard strip, hole and patch; strings, knob and pin bar are gone. Traces of use: the bare patch on the soundboard and the yellowed price label in the lid.", "Der Koffer ist ein Block mit dem Samt als Feld obenauf, der Deckel eine Platte mit Futter, die Zither eine Platte mit Griffbrettstreifen, Loch und Fleck; Saiten, Knopf und Stiftbalken entfallen. Gebrauchsspuren: die blanke Stelle auf der Decke und das vergilbte Preisschild im Deckel."),
        text("Strings, knob, pin bar, case walls, corner scuff, wear on the table and every smaller part.", "Saiten, Knopf, Stiftbalken, Kofferwände, Eckenschramme, Abrieb am Tisch und alle kleineren Teile."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    for id, views in (("scuff-1", dict(e=0.03)), ("scuff-2", dict(e=0.03)), ("lid-lining", dict(e=0.40)), ("price-label", dict(e=0.42)), ("lid-wall-free", dict(e=0.45)), ("lid-wall-left", dict(e=0.45)), ("lid-wall-right", dict(e=0.45)), ("catch-1", dict(e=0.50)), ("catch-2", dict(e=0.50)), ("lid-top", dict(p=0.30))):
        if id in k.near:
            k.near[id].update(views)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
