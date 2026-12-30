"""🛁 Goofy reclaimed cast-iron bathtub: every number placed by hand (rest-pose metres: ahead, up, left; the bath rests upside down on its bearers, the feet lie in the crate and are typed in the frame of their bone: down the leg, normal, lateral).

Usage: python3 reclaimed-cast-iron-bathtub.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/reclaimed-cast-iron-bathtub.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/reclaimed-cast-iron-bathtub"
ENAMEL, PAINTED, RUSTED, BRASS, WOOD = "cast-iron-enamelled", "cast-iron-painted", "cast-iron-rusted", "brass-tarnished", "softwood"
FEET = ("foot-tap-l", "foot-tap-r", "foot-head-l", "foot-head-r")
INSIDE = ("lime", "strainer")


def level(k, id, bone, sw, mat, y, z, x0, x1, ry, rz, s=0.03):
    """🧼 A soap bar lying between two places ahead: centre up and left, half height and half depth."""
    k.egg(id, bone, sw, mat, "x", [(x0, y, ry * 0.95, rz * 0.95), (x0 + s, y, ry, rz), (x1 - s, y, ry, rz), (x1, y, ry * 0.95, rz * 0.95)], exponent=7, cz=z)


def across(k, id, bone, sw, mat, x, y, z0, z1, rx, ry, s=0.03):
    """🧼 A soap bar lying between two places left: centre ahead and up, half depth and half height."""
    k.egg(id, bone, sw, mat, "z", [(z0, x, rx * 0.95, ry * 0.95), (z0 + s, x, rx, ry), (z1 - s, x, rx, ry), (z1, x, rx * 0.95, ry * 0.95)], exponent=7, cz=y)


def character(k):
    k.pen = 0.15
    level(k, "bearer-l", "bearer-l", "shade", WOOD, 0.050, 0.31, -0.95, 1.40, 0.050, 0.050)
    level(k, "bearer-r", "bearer-r", "shade", WOOD, 0.050, -0.31, -0.95, 1.40, 0.050, 0.050)
    k.bead("grain-l", "bearer-l", "cream", WOOD, (1.398, 0.050, 0.31), (0.005, 0.032, 0.032))
    k.bead("grain-r", "bearer-r", "cream", WOOD, (1.398, 0.050, -0.31), (0.005, 0.032, 0.032))
    k.bead("well", "tub", "shade", ENAMEL, (0.000, 0.103, 0.0), (0.700, 0.004, 0.250))
    k.bead("lime", "tub", "grass", ENAMEL, (-0.520, 0.1025, -0.040), (0.140, 0.003, 0.032))
    k.bead("strainer", "tub", "sunflower", BRASS, (-0.350, 0.1035, 0.0), (0.036, 0.004, 0.036))
    k.egg("belly", "tub", "cream", ENAMEL, "y", [(0.150, 0.000, 0.815, 0.345), (0.230, -0.005, 0.805, 0.352), (0.310, -0.020, 0.775, 0.347), (0.390, -0.045, 0.725, 0.330), (0.460, -0.075, 0.665, 0.305), (0.520, -0.100, 0.600, 0.270), (0.555, -0.110, 0.545, 0.240), (0.570, -0.112, 0.490, 0.205)], exponent=3)
    k.egg("rim", "tub", "cream", ENAMEL, "y", [(0.104, 0.000, 0.790, 0.318), (0.112, 0.000, 0.830, 0.355), (0.135, 0.000, 0.850, 0.375), (0.165, 0.000, 0.848, 0.373), (0.190, 0.000, 0.825, 0.352), (0.205, 0.000, 0.790, 0.325)], exponent=3)
    for tag, x, z in (("tap-l", -0.505, 0.2), ("tap-r", -0.505, -0.2), ("head-l", 0.435, 0.2), ("head-r", 0.435, -0.2)):
        k.bead("lug-" + tag, "tub", "shade", ENAMEL, (x, 0.566, z * 0.75), (0.055, 0.022, 0.045))
    k.bead("waste-nut", "tub", "sunflower", BRASS, (-0.350, 0.572, 0.0), (0.052, 0.012, 0.052))
    k.egg("waste", "tub", "sunflower", BRASS, "y", [(0.560, -0.350, 0.030, 0.030), (0.596, -0.350, 0.030, 0.030), (0.608, -0.350, 0.026, 0.026), (0.614, -0.350, 0.018, 0.018)], cz=0.0)
    k.bead("overflow", "tub", "sunflower", BRASS, (-0.812, 0.215, 0.0), (0.012, 0.042, 0.042))
    k.bead("rim-chip", "tub", "cherry", RUSTED, (0.230, 0.146, -0.371), (0.062, 0.028, 0.006))
    k.bead("rim-chip-core", "tub", "ink", RUSTED, (0.238, 0.144, -0.374), (0.030, 0.012, 0.006))
    k.bead("rust-patch", "tub", "cherry", ENAMEL, (0.100, 0.255, -0.352), (0.140, 0.045, 0.007))
    k.bead("rust-patch-small", "tub", "cherry", ENAMEL, (-0.170, 0.235, -0.352), (0.060, 0.032, 0.007))
    k.bend("rust-run-long", "tub", "cherry", ENAMEL, [(0.160, 0.280, -0.350, 0.018), (0.163, 0.335, -0.343, 0.016), (0.160, 0.390, -0.330, 0.016), (0.162, 0.440, -0.312, 0.022)])
    k.bend("rust-run-short", "tub", "cherry", ENAMEL, [(-0.420, 0.220, -0.335, 0.016), (-0.426, 0.290, -0.332, 0.015), (-0.418, 0.350, -0.322, 0.020)])
    k.box("crate-bottom", "crate", "shade", WOOD, 1.140, 0.111, 0.0, 0.190, 0.011, 0.340)
    for i, (x, z) in enumerate(((0.980, -0.310), (0.980, 0.310), (1.300, -0.310), (1.300, 0.310)), 1):
        k.bar("crate-post-%d" % i, "crate", "shade", WOOD, (x, 0.130, z), (x, 0.325, z), 0.024)
    for tag, y in (("1", 0.172), ("2", 0.292)):
        level(k, "crate-slat-right-" + tag, "crate", "sunflower", WOOD, y, -0.322, 0.955, 1.325, 0.042, 0.018, 0.02)
        level(k, "crate-slat-left-" + tag, "crate", "sunflower", WOOD, y, 0.322, 0.955, 1.325, 0.042, 0.018, 0.02)
        across(k, "crate-slat-back-" + tag, "crate", "sunflower", WOOD, 0.968, y, -0.340, 0.340, 0.018, 0.042, 0.02)
        across(k, "crate-slat-front-" + tag, "crate", "sunflower", WOOD, 1.312, y, -0.340, 0.340, 0.018, 0.042, 0.02)
    for bone in FEET:
        k.own(bone + "-leg", bone, "cherry", PAINTED, [(-0.004, 0.0, 0.030, 0.034), (0.022, 0.0, 0.044, 0.046), (0.060, 0.0, 0.029, 0.031), (0.090, 0.0, 0.025, 0.027)])
        k.own_bead(bone + "-ball", bone, "cream", PAINTED, (0.101, 0.0, 0.0), (0.034, 0.036, 0.040))
        for tag, v, w in (("a", 0.033, 0.0), ("b", -0.017, 0.031), ("c", -0.017, -0.031)):
            k.own_rope(bone + "-claw-" + tag, bone, "ink", PAINTED, (0.086, v, w), (0.122, v * 0.9, w * 0.9), 0.009)
    return (
        text("The character: a pot-bellied cream bath with a fat rolled rim lies upside down on two cocoa bearers, its brass waste standing up from the bottom, and its four cherry claw feet with cream balls lie in a yellow crate beside it.", "Die Figur: eine dickbäuchige cremeweiße Wanne mit fettem Wulstrand liegt kopfüber auf zwei kakaobraunen Lagerhölzern, ihr Messingablauf steht vom Boden auf, und ihre vier kirschroten Klauenfüße mit cremeweißen Kugeln liegen in einer gelben Kiste daneben."),
        text("Roll 100 mm high instead of 50 mm, wall bulging 7 mm over the rim line, waste tail 60 mm thick instead of 48 mm with a nut of 104 mm, overflow 84 mm, feet with knees 90 mm wide and balls 80 mm across, crate slats 36 mm thick instead of 18 mm; the outer box is the realistic one. Pen 0.15 (0.38 mm contour) so that feet, slats and rust runs keep their colour.", "Wulst 100 mm statt 50 mm hoch, Wand 7 mm über die Randlinie gebaucht, Ablaufstutzen 60 mm statt 48 mm dick mit einer Mutter von 104 mm, Überlauf 84 mm, Füße mit 90 mm breiten Knien und Kugeln von 80 mm, Kistenlatten 36 mm statt 18 mm dick; der Außenkasten ist der realistische. Stift 0,15 (0,38 mm Kontur), damit Füße, Latten und Rostläufer ihre Farbe behalten."),
        text("The shell is a belly of eight sections under a roll of six, with the slipper slope at the head end and the steep tap end; the water side is a flat cocoa well on the crest of the roll, the belly ends below it. Each foot is a kneed leg, a ball and three ink claws on its own bone; the crate is a bottom, four posts and two slats per side. Traces of use: the cherry chip with its black core on the flank of the roll, two cherry rust patches where the paint flaked off with two rust runs that point upwards because the bath is upside down, the green lime streak from the tap end to the brass strainer inside, the unbolted feet in the crate, grey bearers with cream end grain.", "Die Schale ist ein Bauch aus acht Schnitten unter einem Wulst aus sechs, mit der Liegeschräge am Kopfende und dem steilen Armaturenende; die Wasserseite ist eine flache kakaobraune Mulde auf dem Wulstscheitel, der Bauch endet darunter. Jeder Fuß ist ein Bein mit Knie, eine Kugel und drei Tuscheklauen auf eigenem Knochen; die Kiste besteht aus Boden, vier Pfosten und zwei Latten je Seite. Gebrauchsspuren: der kirschrote Abplatzer mit schwarzem Kern an der Wulstflanke, zwei kirschrote Rostflecken, wo die Farbe abgeblättert ist, mit zwei Rostläufern, die nach oben zeigen, weil die Wanne kopfüber liegt, die grüne Kalkspur vom Armaturenende zum Messingsieb innen, die abgeschraubten Füße in der Kiste, graue Lagerhölzer mit cremeweißem Hirnholz."),
        text("The hollow of the shell, bolt holes and bolts of the feet, the acanthus on the knees, single bottom boards and the third slat of the crate.", "Die Höhlung der Schale, Schraublöcher und Schrauben der Füße, der Akanthus an den Knien, einzelne Bodenbretter und die dritte Latte der Kiste."),
    )


def toy(k):
    k.pen = 0.10
    level(k, "bearer-l", "bearer-l", "shade", WOOD, 0.050, 0.31, -0.95, 1.40, 0.050, 0.050)
    level(k, "bearer-r", "bearer-r", "shade", WOOD, 0.050, -0.31, -0.95, 1.40, 0.050, 0.050)
    k.bead("well", "tub", "shade", ENAMEL, (0.000, 0.103, 0.0), (0.695, 0.004, 0.245))
    k.bead("lime", "tub", "grass", ENAMEL, (-0.520, 0.1025, -0.040), (0.150, 0.003, 0.040))
    k.bead("strainer", "tub", "sunflower", BRASS, (-0.350, 0.1035, 0.0), (0.045, 0.004, 0.045))
    k.egg("belly", "tub", "cream", ENAMEL, "y", [(0.160, 0.000, 0.812, 0.345), (0.250, -0.008, 0.800, 0.352), (0.350, -0.032, 0.752, 0.340), (0.450, -0.070, 0.675, 0.308), (0.530, -0.104, 0.585, 0.262), (0.570, -0.112, 0.495, 0.208)], exponent=3)
    k.egg("rim", "tub", "cream", ENAMEL, "y", [(0.104, 0.000, 0.790, 0.318), (0.116, 0.000, 0.838, 0.362), (0.150, 0.000, 0.850, 0.375), (0.190, 0.000, 0.832, 0.358), (0.212, 0.000, 0.790, 0.325)], exponent=3)
    for tag, x, z in (("tap-l", -0.505, 0.15), ("tap-r", -0.505, -0.15), ("head-l", 0.435, 0.15), ("head-r", 0.435, -0.15)):
        k.bead("lug-" + tag, "tub", "shade", ENAMEL, (x, 0.564, z), (0.060, 0.024, 0.050))
    k.egg("waste", "tub", "sunflower", BRASS, "y", [(0.560, -0.350, 0.037, 0.037), (0.596, -0.350, 0.037, 0.037), (0.609, -0.350, 0.031, 0.031), (0.614, -0.350, 0.022, 0.022)], cz=0.0)
    k.bead("overflow", "tub", "sunflower", BRASS, (-0.810, 0.225, 0.0), (0.014, 0.050, 0.050))
    k.bead("rim-chip", "tub", "cherry", RUSTED, (0.230, 0.152, -0.374), (0.075, 0.036, 0.007))
    k.bead("rust-patch", "tub", "cherry", ENAMEL, (0.080, 0.270, -0.353), (0.155, 0.050, 0.008))
    k.bend("rust-run-long", "tub", "cherry", ENAMEL, [(0.160, 0.300, -0.350, 0.022), (0.166, 0.360, -0.338, 0.020), (0.160, 0.430, -0.316, 0.026)])
    k.box("crate-bottom", "crate", "shade", WOOD, 1.140, 0.111, 0.0, 0.190, 0.011, 0.340)
    for i, (x, z) in enumerate(((0.982, -0.308), (0.982, 0.308), (1.298, -0.308), (1.298, 0.308)), 1):
        k.bar("crate-post-%d" % i, "crate", "shade", WOOD, (x, 0.135, z), (x, 0.320, z), 0.028)
    level(k, "crate-slat-right-1", "crate", "sunflower", WOOD, 0.172, -0.320, 0.955, 1.325, 0.046, 0.020, 0.02)
    level(k, "crate-slat-right-2", "crate", "sunflower", WOOD, 0.296, -0.320, 0.955, 1.325, 0.046, 0.020, 0.02)
    level(k, "crate-slat-left-1", "crate", "sunflower", WOOD, 0.172, 0.320, 0.955, 1.325, 0.046, 0.020, 0.02)
    level(k, "crate-slat-left-2", "crate", "sunflower", WOOD, 0.296, 0.320, 0.955, 1.325, 0.046, 0.020, 0.02)
    across(k, "crate-slat-back", "crate", "sunflower", WOOD, 0.970, 0.235, -0.340, 0.340, 0.020, 0.075, 0.02)
    across(k, "crate-slat-front", "crate", "sunflower", WOOD, 1.310, 0.235, -0.340, 0.340, 0.020, 0.075, 0.02)
    for bone in FEET:
        k.own(bone + "-leg", bone, "cherry", PAINTED, [(-0.004, 0.0, 0.034, 0.038), (0.026, 0.0, 0.048, 0.050), (0.068, 0.0, 0.032, 0.034), (0.092, 0.0, 0.028, 0.030)])
        k.own_bead(bone + "-ball", bone, "cream", PAINTED, (0.097, 0.0, 0.0), (0.038, 0.040, 0.044))
    return (
        text("The toy: the upturned pot-bellied bath with its fat roll and brass waste on two bearers, four red feet with cream balls in the yellow crate, every main part of the 1:50 figure with calmer outlines.", "Das Spielzeug: die kopfüber liegende Bauchwanne mit fettem Wulst und Messingablauf auf zwei Lagerhölzern, vier rote Füße mit cremeweißen Kugeln in der gelben Kiste, jedes Hauptteil der 1:50-Figur mit ruhigeren Umrissen."),
        text("Proportions of 1:50; roll 108 mm high, waste tail 74 mm thick, overflow 100 mm, chip 150 by 72 mm, rust run a hose of 40 to 52 mm, feet with knees 100 mm and balls 88 mm across, crate slats 40 mm thick so that each survives the contour; pen 0.10 (0.25 mm contour).", "Proportionen wie 1:50; Wulst 108 mm hoch, Ablaufstutzen 74 mm dick, Überlauf 100 mm, Abplatzer 150 auf 72 mm, Rostläufer ein Schlauch von 40 bis 52 mm, Füße mit Knien von 100 mm und Kugeln von 88 mm, Kistenlatten 40 mm dick, damit jedes die Kontur übersteht; Stift 0,10 (0,25 mm Kontur)."),
        text("Belly of six and roll of five sections; the waste nut is merged into the tail, the chip is one cherry blot, the claws are merged into the ball; the end walls of the crate are one board each. Traces of use: chip on the roll, one rust patch with one run pointing upwards, lime streak and strainer on the flat well, the unbolted feet in the crate.", "Bauch aus sechs und Wulst aus fünf Schnitten; die Ablaufmutter ist mit dem Stutzen verschmolzen, der Abplatzer ist ein kirschroter Fleck, die Klauen sind mit der Kugel verschmolzen; die Stirnwände der Kiste sind je ein Brett. Gebrauchsspuren: Abplatzer am Wulst, ein Rostfleck mit einem nach oben zeigenden Läufer, Kalkspur und Sieb auf der flachen Mulde, die abgeschraubten Füße in der Kiste."),
        text("End grain of the bearers, second rust patch and run, the black core of the chip, claws and everything omitted at 1:50.", "Hirnholz der Lagerhölzer, zweiter Rostfleck und Läufer, der schwarze Kern des Abplatzers, Klauen und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.06
    level(k, "bearer-l", "bearer-l", "shade", WOOD, 0.050, 0.31, -0.95, 1.40, 0.050, 0.055, 0.04)
    level(k, "bearer-r", "bearer-r", "shade", WOOD, 0.050, -0.31, -0.95, 1.40, 0.050, 0.055, 0.04)
    k.bead("well", "tub", "shade", ENAMEL, (0.000, 0.103, 0.0), (0.690, 0.004, 0.240))
    k.egg("belly", "tub", "cream", ENAMEL, "y", [(0.170, 0.000, 0.810, 0.345), (0.300, -0.015, 0.785, 0.350), (0.430, -0.060, 0.700, 0.318), (0.530, -0.102, 0.585, 0.262), (0.570, -0.112, 0.470, 0.195)], exponent=3)
    k.egg("rim", "tub", "cream", ENAMEL, "y", [(0.104, 0.000, 0.795, 0.322), (0.122, 0.000, 0.845, 0.370), (0.180, 0.000, 0.850, 0.375), (0.225, 0.000, 0.795, 0.328)], exponent=3)
    k.egg("waste", "tub", "sunflower", BRASS, "y", [(0.555, -0.350, 0.048, 0.048), (0.592, -0.350, 0.048, 0.048), (0.607, -0.350, 0.041, 0.041), (0.614, -0.350, 0.030, 0.030)], cz=0.0)
    k.bead("overflow", "tub", "sunflower", BRASS, (-0.806, 0.250, 0.0), (0.018, 0.060, 0.060))
    k.bead("rim-chip", "tub", "cherry", RUSTED, (0.230, 0.160, -0.374), (0.100, 0.044, 0.008))
    k.bead("rust-patch", "tub", "cherry", ENAMEL, (-0.200, 0.330, -0.346), (0.170, 0.060, 0.010))
    k.box("crate-bottom", "crate", "shade", WOOD, 1.140, 0.112, 0.0, 0.190, 0.012, 0.340)
    level(k, "crate-wall-right", "crate", "sunflower", WOOD, 0.235, -0.306, 0.955, 1.325, 0.105, 0.034, 0.03)
    level(k, "crate-wall-left", "crate", "sunflower", WOOD, 0.235, 0.306, 0.955, 1.325, 0.105, 0.034, 0.03)
    across(k, "crate-wall-back", "crate", "sunflower", WOOD, 0.984, 0.235, -0.340, 0.340, 0.034, 0.105, 0.03)
    across(k, "crate-wall-front", "crate", "sunflower", WOOD, 1.296, 0.235, -0.340, 0.340, 0.034, 0.105, 0.03)
    for bone in FEET:
        k.own(bone + "-leg", bone, "cherry", PAINTED, [(0.000, 0.0, 0.046, 0.052), (0.030, 0.0, 0.056, 0.062), (0.075, 0.0, 0.040, 0.046)])
        k.own_bead(bone + "-ball", bone, "cream", PAINTED, (0.100, 0.0, 0.0), (0.035, 0.046, 0.050))
    return (
        text("The pictogram: a cream belly under a fat roll with a brass knob on top, upside down on two cocoa bars, and four red legs with cream balls in a yellow box.", "Das Piktogramm: ein cremeweißer Bauch unter einem fetten Wulst mit einem Messingknopf obenauf, kopfüber auf zwei kakaobraunen Balken, und vier rote Beine mit cremeweißen Kugeln in einem gelben Kasten."),
        text("Roll 120 mm high (2.4 times), waste tail 96 mm thick (twice), overflow 120 mm, chip 200 by 88 mm, rust patch 340 by 120 mm, feet with knees 124 mm and balls 100 mm across (1.3 times the 1:50 foot), crate walls 68 mm thick so that each survives the contour; pen 0.06 (0.15 mm contour).", "Wulst 120 mm hoch (2,4-fach), Ablaufstutzen 96 mm dick (doppelt), Überlauf 120 mm, Abplatzer 200 auf 88 mm, Rostfleck 340 auf 120 mm, Füße mit Knien von 124 mm und Kugeln von 100 mm (1,3-facher Fuß von 1:50), Kistenwände 68 mm dick, damit jedes die Kontur übersteht; Stift 0,06 (0,15 mm Kontur)."),
        text("Belly of five and roll of four sections; the crate is a bottom with one board per side, its posts merged into the boards; each foot is a leg and a ball. Traces of use: the chip on the roll, one rust patch on the wall, the unbolted feet in the crate; the flat well stays on the water side.", "Bauch aus fünf und Wulst aus vier Schnitten; die Kiste ist ein Boden mit einem Brett je Seite, die Pfosten sind mit den Brettern verschmolzen; jeder Fuß ist ein Bein und eine Kugel. Gebrauchsspuren: der Abplatzer am Wulst, ein Rostfleck an der Wand, die abgeschraubten Füße in der Kiste; die flache Mulde bleibt auf der Wasserseite."),
        text("Foot lugs, rust run, lime streak, strainer, crate posts and everything omitted at 1:100.", "Fußnocken, Rostläufer, Kalkspur, Sieb, Kistenpfosten und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    level(k, "bearer-l", "bearer-l", "shade", WOOD, 0.050, 0.305, -0.95, 1.40, 0.050, 0.065, 0.05)
    level(k, "bearer-r", "bearer-r", "shade", WOOD, 0.050, -0.305, -0.95, 1.40, 0.050, 0.065, 0.05)
    k.bead("well", "tub", "shade", ENAMEL, (0.000, 0.103, 0.0), (0.680, 0.004, 0.235))
    k.egg("belly", "tub", "cream", ENAMEL, "y", [(0.180, 0.000, 0.808, 0.345), (0.330, -0.020, 0.775, 0.345), (0.460, -0.070, 0.675, 0.300), (0.540, -0.105, 0.570, 0.250), (0.570, -0.112, 0.460, 0.190)], exponent=3)
    k.egg("rim", "tub", "cream", ENAMEL, "y", [(0.104, 0.000, 0.800, 0.325), (0.126, 0.000, 0.848, 0.372), (0.195, 0.000, 0.850, 0.375), (0.240, 0.000, 0.800, 0.332)], exponent=3)
    k.bead("waste", "tub", "sunflower", BRASS, (-0.350, 0.558, 0.0), (0.066, 0.056, 0.066))
    k.bead("rim-chip", "tub", "cherry", RUSTED, (0.230, 0.172, -0.374), (0.140, 0.052, 0.010))
    k.box("crate", "crate", "sunflower", WOOD, 1.140, 0.135, 0.0, 0.190, 0.035, 0.340)
    for bone in FEET:
        k.own_bead(bone + "-ball", bone, "cherry", PAINTED, (0.0675, 0.0, 0.0), (0.0675, 0.056, 0.062))
    return (
        text("The confetti: a cream bowl with a fat roll and a brass dot on top, upside down on two cocoa bars, and four cherry balls on a yellow slab.", "Das Konfetti: eine cremeweiße Schale mit fettem Wulst und einem Messingpunkt obenauf, kopfüber auf zwei kakaobraunen Balken, und vier kirschrote Kugeln auf einer gelben Platte."),
        text("Roll 136 mm high (2.7 times), waste a ball of 132 mm (2.8 times), chip 280 by 104 mm (4.5 times), each foot one ball of 135 by 124 mm, bearers 130 mm wide, crate one slab 70 mm thick; thin pen (0.1 mm contour) because the figure is 4.7 mm on paper.", "Wulst 136 mm hoch (2,7-fach), Ablauf eine Kugel von 132 mm (2,8-fach), Abplatzer 280 auf 104 mm (4,5-fach), jeder Fuß eine Kugel von 135 auf 124 mm, Lagerhölzer 130 mm breit, Kiste eine 70 mm dicke Platte; dünner Stift (0,1 mm Kontur), weil die Figur 4,7 mm auf dem Papier misst."),
        text("Belly of five and roll of four sections, the waste one ball, the crate one slab on which the four feet lie as balls, each on its own bone. The one trace of use that survives is the cherry chip on the flank of the roll; the flat well stays on the water side.", "Bauch aus fünf und Wulst aus vier Schnitten, der Ablauf eine Kugel, die Kiste eine Platte, auf der die vier Füße als Kugeln liegen, jeder auf eigenem Knochen. Als einzige Gebrauchsspur bleibt der kirschrote Abplatzer an der Wulstflanke; die flache Mulde bleibt auf der Wasserseite."),
        text("Overflow, rust patch, crate walls, legs of the feet and every smaller part.", "Überlauf, Rostfleck, Kistenwände, Beine der Füße und alle kleineren Teile."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    for id in INSIDE:
        if id in k.near:
            k.near[id].update(p=0.02)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
