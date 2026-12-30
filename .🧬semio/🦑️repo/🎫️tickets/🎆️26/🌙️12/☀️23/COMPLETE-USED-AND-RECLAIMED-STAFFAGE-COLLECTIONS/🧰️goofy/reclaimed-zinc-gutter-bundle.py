"""🌧️ Goofy reclaimed zinc gutter bundle: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 reclaimed-zinc-gutter-bundle.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/reclaimed-zinc-gutter-bundle.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/reclaimed-zinc-gutter-bundle"
ZINC, STEEL, WOOD = "titanium-zinc-patinated", "galvanised-steel", "yard-softwood"


def character(k):
    k.pen = 0.056
    k.box("bearer-a", "bearer-a", "shade", WOOD, 0.300, 0.040, -0.040, 0.040, 0.040, 0.300)
    k.box("bearer-b", "bearer-b", "shade", WOOD, 2.700, 0.040, -0.040, 0.040, 0.040, 0.300)
    k.egg("trough-4", "bundle", "sky", ZINC, "x", [(0.000, 0.106, 0.020, 0.076), (0.040, 0.106, 0.025, 0.090), (2.960, 0.106, 0.025, 0.090), (3.000, 0.106, 0.020, 0.076)], exponent=2.6, cz=0.020)
    k.egg("trough-3", "bundle", "cream", ZINC, "x", [(0.000, 0.128, 0.020, 0.076), (0.040, 0.128, 0.025, 0.090), (2.960, 0.128, 0.025, 0.090), (3.000, 0.128, 0.020, 0.076)], exponent=2.6, cz=0.020)
    k.egg("trough-2", "bundle", "sky", ZINC, "x", [(0.000, 0.150, 0.020, 0.076), (0.040, 0.150, 0.025, 0.090), (2.960, 0.150, 0.025, 0.090), (3.000, 0.150, 0.020, 0.076)], exponent=2.6, cz=0.020)
    k.egg("trough-1", "bundle", "cream", ZINC, "x", [(0.000, 0.172, 0.020, 0.076), (0.040, 0.172, 0.025, 0.090), (2.760, 0.172, 0.025, 0.090), (2.800, 0.172, 0.020, 0.076)], exponent=2.6, cz=0.020)
    k.box("stack-well", "bundle", "shade", ZINC, 1.400, 0.1995, 0.020, 1.320, 0.0025, 0.068)
    k.egg("pipe-top", "bundle", "sky", ZINC, "x", [(0.960, 0.196, 0.032, 0.032), (1.000, 0.196, 0.041, 0.041), (2.920, 0.196, 0.041, 0.041), (2.960, 0.196, 0.032, 0.032)], cz=0.020)
    k.bead("pipe-top-mouth", "bundle", "ink", ZINC, (2.962, 0.196, 0.020), (0.003, 0.024, 0.024))
    k.bead("pipe-top-back", "bundle", "ink", ZINC, (0.958, 0.196, 0.020), (0.003, 0.024, 0.024))
    k.egg("pipe-side", "bundle", "sky", ZINC, "x", [(0.960, 0.136, 0.043, 0.043), (1.000, 0.136, 0.054, 0.054), (2.920, 0.136, 0.054, 0.054), (2.960, 0.136, 0.043, 0.043)], cz=0.195)
    k.bead("pipe-side-mouth", "bundle", "ink", ZINC, (2.962, 0.136, 0.195), (0.003, 0.034, 0.034))
    k.bead("pipe-side-back", "bundle", "ink", ZINC, (0.958, 0.136, 0.195), (0.003, 0.034, 0.034))
    for tag, x in (("a", 1.150), ("b", 2.450)):
        k.bend("wire-" + tag, "bundle", "ink", STEEL, [(x, y, z, 0.005) for y, z in ((0.075, 0.020), (0.078, -0.055), (0.125, -0.077), (0.185, -0.072), (0.228, -0.030), (0.2425, 0.020), (0.228, 0.070), (0.200, 0.150), (0.196, 0.195), (0.176, 0.238), (0.136, 0.2545), (0.096, 0.238), (0.077, 0.195), (0.075, 0.020))], sagittal=False)
        k.layers["wire-" + tag] = dict(e=0.12, p=0.12)
    k.egg("lone", "gutter", "sky", ZINC, "x", [(0.000, 0.125, 0.028, 0.072), (0.040, 0.125, 0.035, 0.085), (2.960, 0.125, 0.035, 0.085), (3.000, 0.125, 0.028, 0.072)], exponent=2.6, cz=-0.195)
    k.bar("lone-bead", "gutter", "sky", ZINC, (0.060, 0.147, -0.116), (2.940, 0.147, -0.116), 0.013)
    k.box("lone-well", "gutter", "shade", ZINC, 1.520, 0.1645, -0.200, 1.400, 0.0025, 0.044)
    k.bead("outlet-hole", "gutter", "cherry", ZINC, (2.300, 0.168, -0.200), (0.060, 0.002, 0.040))
    k.bead("stop-end", "gutter", "cream", ZINC, (0.030, 0.125, -0.195), (0.022, 0.041, 0.091))
    k.bead("solder-band", "gutter", "shade", ZINC, (0.085, 0.125, -0.195), (0.016, 0.041, 0.091))
    for tag, x in (("1", 0.300), ("2", 0.325), ("3", 2.675), ("4", 2.700)):
        k.bend("bracket-" + tag, "hook-" + tag, "ink", STEEL, [(x, y, z, 0.009) for y, z in ((0.238, -0.292), (0.160, -0.292), (0.115, -0.287), (0.092, -0.258), (0.083, -0.195), (0.092, -0.132), (0.118, -0.103), (0.160, -0.097))], sagittal=False)
        k.layers["bracket-" + tag] = dict(e=0.2, p=-0.1)
    k.layers.update({"trough-3": dict(e=0.002, f=0.01), "trough-2": dict(e=0.004, f=0.02), "trough-1": dict(e=0.006, f=0.15), "stack-well": dict(e=0.008, f=0.16), "pipe-top": dict(e=0.010, p=0.05), "pipe-top-mouth": dict(e=0.010, p=0.05), "pipe-top-back": dict(e=0.010, p=0.05), "lone-bead": dict(f=0.01), "stop-end": dict(e=0.01), "solder-band": dict(e=0.01)})
    return (
        text("The character: four fat nested troughs stacked like bowls, cream, sky, cream, sky, with a sky hose lying in the cocoa well of the top one and a fatter hose leaning beside, both with an ink mouth, two thin ink wire loops round the lot; in front the lone sky gutter with its cocoa well, a cream stop end and four ink hooks, all on two cocoa timbers.", "Die Figur: vier dicke ineinandergelegte Rinnen wie gestapelte Schüsseln, cremeweiß, himmelblau, cremeweiß, himmelblau, ein himmelblauer Schlauch in der kakaobraunen Mulde der obersten und ein dickerer daneben, beide mit tintenschwarzem Mund, zwei dünne tintenschwarze Drahtschlaufen um alles; davor die einzelne himmelblaue Rinne mit kakaobrauner Mulde, cremeweißem Endboden und vier tintenschwarzen Haken, alles auf zwei kakaobraunen Kanthölzern."),
        text("The troughs are solid loaves 180 x 50 mm at a pitch of 22 mm instead of 0.7 mm sheet at 20.5 mm, so every lower one shows as a crescent; pipes 82 and 108 mm instead of 100 mm, wires 10 mm instead of 3 mm, hooks 18 mm round instead of 25 x 4 mm, rolled bead 26 mm. Thin pen of 0.056 (0.14 mm contour) set by hand for the long thin bundle.", "Die Rinnen sind massive Laibe von 180 x 50 mm im Abstand von 22 mm statt 0,7 mm Blech im Abstand von 20,5 mm, sodass jede untere als Sichel erscheint; Rohre 82 und 108 mm statt 100 mm, Drähte 10 mm statt 3 mm, Haken 18 mm rund statt 25 x 4 mm, Wulst 26 mm. Von Hand gesetzter dünner Stift von 0,056 (0,14 mm Kontur) für das lange dünne Bündel."),
        text("An open trough is a loaf with a flat cocoa well mark on its crown. Traces of use: the top trough sawn 200 mm short so that the sky one below sticks out, the cherry hole of the old outlet in the well of the lone gutter, and the cocoa solder band beside the stop end.", "Eine offene Rinne ist ein Laib mit flacher kakaobrauner Muldenmarke auf dem Scheitel. Gebrauchsspuren: die oberste Rinne 200 mm kürzer gesägt, sodass die himmelblaue darunter vorsteht, das kirschrote Loch des alten Ablaufs in der Mulde der einzelnen Rinne und das kakaobraune Lötband neben dem Endboden."),
        text("Water folds, higher back edge, pipe seams, nail holes, the cranks of the hooks and the solder bands of the far ends.", "Wasserfalze, höhere Hinterkante, Rohrnähte, Nagellöcher, die Kröpfungen der Haken und die Lötbänder der anderen Enden."),
    )


def toy(k):
    k.pen = 0.04
    k.box("bearer-a", "bearer-a", "shade", WOOD, 0.300, 0.040, -0.040, 0.045, 0.040, 0.300)
    k.box("bearer-b", "bearer-b", "shade", WOOD, 2.700, 0.040, -0.040, 0.045, 0.040, 0.300)
    k.egg("trough-3", "bundle", "cream", ZINC, "x", [(0.000, 0.108, 0.022, 0.076), (0.050, 0.108, 0.027, 0.090), (2.950, 0.108, 0.027, 0.090), (3.000, 0.108, 0.022, 0.076)], exponent=2.6, cz=0.020)
    k.egg("trough-2", "bundle", "sky", ZINC, "x", [(0.000, 0.140, 0.022, 0.076), (0.050, 0.140, 0.027, 0.090), (2.950, 0.140, 0.027, 0.090), (3.000, 0.140, 0.022, 0.076)], exponent=2.6, cz=0.020)
    k.egg("trough-1", "bundle", "cream", ZINC, "x", [(0.000, 0.171, 0.022, 0.076), (0.050, 0.171, 0.027, 0.090), (2.720, 0.171, 0.027, 0.090), (2.770, 0.171, 0.022, 0.076)], exponent=2.6, cz=0.020)
    k.box("stack-well", "bundle", "shade", ZINC, 1.385, 0.2005, 0.020, 1.300, 0.0025, 0.072)
    k.egg("pipe-top", "bundle", "sky", ZINC, "x", [(0.960, 0.197, 0.032, 0.032), (1.010, 0.197, 0.042, 0.042), (2.910, 0.197, 0.042, 0.042), (2.960, 0.197, 0.032, 0.032)], cz=0.020)
    k.bead("pipe-top-mouth", "bundle", "ink", ZINC, (2.963, 0.197, 0.020), (0.004, 0.026, 0.026))
    k.egg("pipe-side", "bundle", "sky", ZINC, "x", [(0.960, 0.136, 0.043, 0.043), (1.010, 0.136, 0.054, 0.054), (2.910, 0.136, 0.054, 0.054), (2.960, 0.136, 0.043, 0.043)], cz=0.195)
    k.bead("pipe-side-mouth", "bundle", "ink", ZINC, (2.963, 0.136, 0.195), (0.004, 0.036, 0.036))
    for tag, x in (("a", 1.150), ("b", 2.450)):
        k.bend("wire-" + tag, "bundle", "ink", STEEL, [(x, y, z, 0.007) for y, z in ((0.075, 0.020), (0.078, -0.055), (0.125, -0.078), (0.185, -0.073), (0.230, -0.030), (0.243, 0.020), (0.230, 0.070), (0.201, 0.150), (0.197, 0.195), (0.177, 0.238), (0.136, 0.254), (0.096, 0.238), (0.077, 0.195), (0.075, 0.020))], sagittal=False)
        k.layers["wire-" + tag] = dict(e=0.12, p=0.12)
    k.egg("lone", "gutter", "sky", ZINC, "x", [(0.000, 0.125, 0.028, 0.072), (0.050, 0.125, 0.036, 0.086), (2.950, 0.125, 0.036, 0.086), (3.000, 0.125, 0.028, 0.072)], exponent=2.6, cz=-0.195)
    k.box("lone-well", "gutter", "shade", ZINC, 1.530, 0.1635, -0.195, 1.380, 0.0025, 0.046)
    k.bead("outlet-hole", "gutter", "cherry", ZINC, (2.300, 0.167, -0.195), (0.075, 0.002, 0.045))
    k.bead("stop-end", "gutter", "cream", ZINC, (0.035, 0.125, -0.195), (0.030, 0.042, 0.092))
    for tag, x in (("1", 0.300), ("2", 0.325), ("3", 2.675), ("4", 2.700)):
        k.bend("bracket-" + tag, "hook-" + tag, "ink", STEEL, [(x, y, z, 0.011) for y, z in ((0.236, -0.292), (0.160, -0.292), (0.115, -0.288), (0.091, -0.258), (0.081, -0.195), (0.091, -0.132), (0.118, -0.102), (0.160, -0.098))], sagittal=False)
        k.layers["bracket-" + tag] = dict(e=0.2, p=-0.1)
    k.layers.update({"trough-2": dict(e=0.004, f=0.02), "trough-1": dict(e=0.006, f=0.15), "stack-well": dict(e=0.008, f=0.16), "pipe-top": dict(e=0.010, p=0.05), "pipe-top-mouth": dict(e=0.010, p=0.05), "stop-end": dict(e=0.01)})
    return (
        text("The toy: three fat nested troughs, cream, sky, cream, a sky hose in the cocoa well on top and a fatter one beside, ink mouths, two ink wire loops; in front the lone sky gutter with cocoa well, cream stop end and four ink hooks, on two cocoa timbers.", "Das Spielzeug: drei dicke ineinandergelegte Rinnen, cremeweiß, himmelblau, cremeweiß, ein himmelblauer Schlauch in der kakaobraunen Mulde obenauf und ein dickerer daneben, tintenschwarze Münder, zwei tintenschwarze Drahtschlaufen; davor die einzelne himmelblaue Rinne mit kakaobrauner Mulde, cremeweißem Endboden und vier tintenschwarzen Haken, auf zwei kakaobraunen Kanthölzern."),
        text("Three troughs of 180 x 54 mm at a pitch of 32 mm stand for four at 20.5 mm; pipes 84 and 108 mm, wires 14 mm, hooks 22 mm, the saw cut widened to 230 mm. Pen of 0.04 (0.1 mm contour) set by hand.", "Drei Rinnen von 180 x 54 mm im Abstand von 32 mm stehen für vier im Abstand von 20,5 mm; Rohre 84 und 108 mm, Drähte 14 mm, Haken 22 mm, der Sägeschnitt auf 230 mm verbreitert. Von Hand gesetzter Stift von 0,04 (0,1 mm Kontur)."),
        text("One trough is merged into its neighbours, the rolled bead into the lone gutter. Traces of use: the top trough sawn short and the cherry hole of the old outlet.", "Eine Rinne ist mit ihren Nachbarn verschmolzen, der Wulst mit der einzelnen Rinne. Gebrauchsspuren: die kürzer gesägte oberste Rinne und das kirschrote Loch des alten Ablaufs."),
        text("One trough, the rolled bead, the solder band, the far mouths of the pipes.", "Eine Rinne, der Wulst, das Lötband, die hinteren Rohrmünder."),
    )


def pictogram(k):
    k.pen = 0.04
    k.box("bearer-a", "bearer-a", "shade", WOOD, 0.300, 0.040, -0.040, 0.055, 0.040, 0.300)
    k.box("bearer-b", "bearer-b", "shade", WOOD, 2.700, 0.040, -0.040, 0.055, 0.040, 0.300)
    k.egg("trough-2", "bundle", "sky", ZINC, "x", [(0.000, 0.119, 0.030, 0.076), (0.060, 0.119, 0.038, 0.090), (2.940, 0.119, 0.038, 0.090), (3.000, 0.119, 0.030, 0.076)], exponent=2.6, cz=0.020)
    k.egg("trough-1", "bundle", "cream", ZINC, "x", [(0.000, 0.164, 0.026, 0.076), (0.060, 0.164, 0.032, 0.090), (2.660, 0.164, 0.032, 0.090), (2.720, 0.164, 0.026, 0.076)], exponent=2.6, cz=0.020)
    k.box("stack-well", "bundle", "shade", ZINC, 1.360, 0.199, 0.020, 1.260, 0.003, 0.076)
    k.egg("pipe-top", "bundle", "sky", ZINC, "x", [(0.960, 0.201, 0.036, 0.036), (1.020, 0.201, 0.046, 0.046), (2.900, 0.201, 0.046, 0.046), (2.960, 0.201, 0.036, 0.036)], cz=0.020)
    k.bead("pipe-top-mouth", "bundle", "ink", ZINC, (2.964, 0.201, 0.020), (0.005, 0.022, 0.022))
    k.egg("pipe-side", "bundle", "sky", ZINC, "x", [(0.960, 0.136, 0.043, 0.043), (1.020, 0.136, 0.055, 0.055), (2.900, 0.136, 0.055, 0.055), (2.960, 0.136, 0.043, 0.043)], cz=0.195)
    k.bead("pipe-side-mouth", "bundle", "ink", ZINC, (2.964, 0.136, 0.195), (0.005, 0.028, 0.028))
    k.bend("wire-a", "bundle", "ink", STEEL, [(1.800, y, z, 0.010) for y, z in ((0.078, 0.020), (0.082, -0.055), (0.125, -0.078), (0.185, -0.072), (0.230, -0.030), (0.2425, 0.020), (0.230, 0.070), (0.202, 0.150), (0.196, 0.195), (0.176, 0.236), (0.136, 0.250), (0.096, 0.236), (0.080, 0.195), (0.078, 0.020))], sagittal=False)
    k.egg("lone", "gutter", "sky", ZINC, "x", [(0.000, 0.126, 0.030, 0.074), (0.060, 0.126, 0.038, 0.088), (2.940, 0.126, 0.038, 0.088), (3.000, 0.126, 0.030, 0.074)], exponent=2.6, cz=-0.195)
    k.box("lone-well", "gutter", "shade", ZINC, 1.540, 0.167, -0.195, 1.360, 0.003, 0.048)
    k.bead("outlet-hole", "gutter", "cherry", ZINC, (2.300, 0.171, -0.195), (0.100, 0.002, 0.048))
    k.bead("stop-end", "gutter", "cream", ZINC, (0.045, 0.126, -0.195), (0.040, 0.044, 0.094))
    for tag, x in (("2", 0.325), ("3", 2.675)):
        k.bend("bracket-" + tag, "hook-" + tag, "ink", STEEL, [(x, y, z, 0.012) for y, z in ((0.232, -0.290), (0.160, -0.290), (0.115, -0.288), (0.090, -0.258), (0.080, -0.195), (0.090, -0.132), (0.118, -0.102), (0.160, -0.100))], sagittal=False)
        k.layers["bracket-" + tag] = dict(e=0.2, p=-0.1)
    k.layers.update({"trough-1": dict(e=0.006, f=0.20), "stack-well": dict(e=0.008, f=0.21), "pipe-top": dict(e=0.010, p=0.05), "pipe-top-mouth": dict(e=0.010, p=0.05), "wire-a": dict(e=0.12, p=0.12, f=1.0), "stop-end": dict(e=0.01)})
    return (
        text("The pictogram: a cream trough in a sky one, a sky hose in its cocoa well and a fatter hose beside, ink mouths and one ink wire loop; in front the lone sky gutter with cocoa well, cream stop end and two ink hooks, on two cocoa timbers.", "Das Piktogramm: eine cremeweiße Rinne in einer himmelblauen, ein himmelblauer Schlauch in ihrer kakaobraunen Mulde und ein dickerer daneben, tintenschwarze Münder und eine tintenschwarze Drahtschlaufe; davor die einzelne himmelblaue Rinne mit kakaobrauner Mulde, cremeweißem Endboden und zwei tintenschwarzen Haken, auf zwei kakaobraunen Kanthölzern."),
        text("Two troughs of 180 x 64 and 180 x 76 mm at a pitch of 45 mm stand for four; pipes 92 and 110 mm, one wire of 20 mm for two of 3 mm, two hooks of 24 mm for four, the saw cut widened to 280 mm, timbers 110 mm. Pen of 0.04 (0.1 mm contour) set by hand.", "Zwei Rinnen von 180 x 64 und 180 x 76 mm im Abstand von 45 mm stehen für vier; Rohre 92 und 110 mm, ein Draht von 20 mm für zwei von 3 mm, zwei Haken von 24 mm für vier, der Sägeschnitt auf 280 mm verbreitert, Kanthölzer 110 mm. Von Hand gesetzter Stift von 0,04 (0,1 mm Kontur)."),
        text("The two hooks that slide along the gutter stand for all four, one wire loop for two. Traces of use: the top trough sawn short and the swollen cherry hole of the old outlet.", "Die zwei Haken, die an der Rinne gleiten, stehen für alle vier, eine Drahtschlaufe für zwei. Gebrauchsspuren: die kürzer gesägte oberste Rinne und das geschwollene kirschrote Loch des alten Ablaufs."),
        text("Two troughs, two hooks, one wire and every smaller part.", "Zwei Rinnen, zwei Haken, ein Draht und alle kleineren Teile."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("bearer-a", "bearer-a", "shade", WOOD, 0.300, 0.045, -0.035, 0.085, 0.045, 0.300)
    k.box("bearer-b", "bearer-b", "shade", WOOD, 2.700, 0.045, -0.035, 0.085, 0.045, 0.300)
    k.egg("trough-1", "bundle", "cream", ZINC, "x", [(0.000, 0.172, 0.068, 0.080), (0.080, 0.172, 0.083, 0.092), (2.920, 0.172, 0.083, 0.092), (3.000, 0.172, 0.068, 0.080)], exponent=2.6, cz=0.012)
    k.egg("pipe-top", "bundle", "sky", ZINC, "x", [(0.960, 0.238, 0.044, 0.046), (1.040, 0.238, 0.057, 0.058), (2.880, 0.238, 0.057, 0.058), (2.960, 0.238, 0.044, 0.046)], cz=0.012)
    k.egg("pipe-side", "bundle", "sky", ZINC, "x", [(0.960, 0.152, 0.050, 0.050), (1.040, 0.152, 0.064, 0.064), (2.880, 0.152, 0.064, 0.064), (2.960, 0.152, 0.050, 0.050)], cz=0.190)
    k.egg("lone", "gutter", "sky", ZINC, "x", [(0.000, 0.142, 0.042, 0.080), (0.080, 0.142, 0.052, 0.094), (2.920, 0.142, 0.052, 0.094), (3.000, 0.142, 0.042, 0.080)], exponent=2.6, cz=-0.196)
    k.box("lone-well", "gutter", "shade", ZINC, 1.500, 0.197, -0.196, 1.300, 0.004, 0.066)
    k.bead("outlet-hole", "gutter", "cherry", ZINC, (2.150, 0.203, -0.196), (0.170, 0.004, 0.062))
    for tag, x in (("2", 0.325), ("3", 2.675)):
        k.bar("bracket-" + tag, "hook-" + tag, "ink", STEEL, (x, 0.110, -0.292), (x, 0.236, -0.292), 0.008)
        k.layers["bracket-" + tag] = dict(e=0.2, p=-0.1)
    k.layers.update({"trough-1": dict(e=0.006), "pipe-top": dict(e=0.010, f=0.30)})
    return (
        text("The confetti: one fat cream trough with a sky hose lying in it and a sky hose beside; in front the lone sky gutter with its cocoa well and the cherry rim of the old outlet, two ink hooks, on two cocoa timbers.", "Das Konfetti: eine dicke cremeweiße Rinne mit einem himmelblauen Schlauch darin und einem daneben; davor die einzelne himmelblaue Rinne mit kakaobrauner Mulde und dem kirschroten Rand des alten Ablaufs, zwei tintenschwarze Haken, auf zwei kakaobraunen Kanthölzern."),
        text("One trough of 184 x 166 mm stands for the nested four; pipes 114 and 128 mm, timbers 170 x 90 mm, the whole 295 mm high instead of 248 mm so that every colour survives the printable contour. Pen of 0.04 (0.1 mm contour).", "Eine Rinne von 184 x 166 mm steht für die vier ineinander liegenden; Rohre 114 und 128 mm, Kanthölzer 170 x 90 mm, das Ganze 295 mm statt 248 mm hoch, damit jede Farbe die druckbare Kontur übersteht. Stift von 0,04 (0,1 mm Kontur)."),
        text("The nest is one trough, its well merged into the hose lying in it, each hook one short post. The one trace of use that survives is the swollen outlet hole of the lone gutter.", "Das Nest ist eine Rinne, ihre Mulde mit dem darin liegenden Schlauch verschmolzen, jeder Haken ein kurzer Stab. Als einzige Gebrauchsspur bleibt das vergrößerte Ablaufloch der einzelnen Rinne."),
        text("Three troughs, two hooks, the wires, the stack well, the pipe mouths, the stop end.", "Drei Rinnen, zwei Haken, die Drähte, die Stapelmulde, die Rohrmünder, der Endboden."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    for part, views in k.layers.items():
        k.near[part].update(views)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
