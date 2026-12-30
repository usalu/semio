"""🚪 Goofy reclaimed steel fire door: every number placed by hand (rest-pose metres: ahead, up, left; lever and closer arms in the frame of their bone: along, normal, lateral).

Usage: python3 reclaimed-fire-door.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/reclaimed-fire-door.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/reclaimed-fire-door"
STEEL, CLOSER, ZINC, BLACK, MORTAR, PALLET, SAWN = "coated-sheet-steel", "closer-aluminium", "zinc-plated-steel", "black-polyamide", "old-mortar", "pallet-softwood", "sawn-softwood"


def upright(k, id, bone, sw, mat, x, z, y0, y1, rx, rz, s=0.03):
    """🧼 A soap bar standing between two heights: centre ahead and left, half width and half depth."""
    k.egg(id, bone, sw, mat, "y", [(y0, x, rx * 0.95, rz * 0.95), (y0 + s, x, rx, rz), (y1 - s, x, rx, rz), (y1, x, rx * 0.95, rz * 0.95)], exponent=7, cz=z)


def level(k, id, bone, sw, mat, y, z, x0, x1, ry, rz, s=0.03):
    """🧼 A soap bar lying between two places ahead: centre up and left, half height and half depth."""
    k.egg(id, bone, sw, mat, "x", [(x0, y, ry * 0.95, rz * 0.95), (x0 + s, y, ry, rz), (x1 - s, y, ry, rz), (x1, y, ry * 0.95, rz * 0.95)], exponent=7, cz=z)


def character(k):
    k.pen = 0.15
    for tag, z, rz in (("right", -0.35, 0.05), ("mid", 0.0, 0.07), ("left", 0.35, 0.05)):
        for i, x in (("1", 0.075), ("2", 0.600), ("3", 1.125)):
            k.box("block-" + tag + "-" + i, "pallet", "shade", PALLET, x, 0.05, z, 0.075, 0.05, rz)
    level(k, "deck-right", "pallet", "sunflower", PALLET, 0.122, -0.270, 0.0, 1.2, 0.022, 0.130)
    level(k, "deck-mid", "pallet", "sunflower", PALLET, 0.122, 0.000, 0.0, 1.2, 0.022, 0.130)
    level(k, "deck-left", "pallet", "sunflower", PALLET, 0.122, 0.270, 0.0, 1.2, 0.022, 0.130)
    upright(k, "post-1", "rack", "shade", SAWN, 0.033, 0.045, 0.144, 2.25, 0.033, 0.040)
    upright(k, "post-2", "rack", "shade", SAWN, 1.167, 0.045, 0.144, 2.25, 0.033, 0.040)
    level(k, "rail-top", "rack", "shade", SAWN, 2.213, 0.025, 0.05, 1.15, 0.037, 0.022)
    level(k, "rail-mid", "rack", "shade", SAWN, 1.040, 0.025, 0.05, 1.15, 0.037, 0.022)
    k.bar("brace-1", "rack", "shade", SAWN, (0.100, 1.480, 0.062), (0.100, 0.192, 0.335), 0.035)
    k.bar("brace-2", "rack", "shade", SAWN, (1.100, 1.480, 0.062), (1.100, 0.192, 0.335), 0.035)
    k.box("cleat-1", "rack", "shade", SAWN, 0.045, 0.168, -0.097, 0.045, 0.024, 0.030)
    k.box("cleat-2", "rack", "shade", SAWN, 1.155, 0.168, -0.097, 0.045, 0.024, 0.030)
    upright(k, "jamb-hinge", "jamb-hinge", "sky", STEEL, 0.105, -0.030, 0.144, 2.186, 0.045, 0.035)
    upright(k, "jamb-lock", "jamb-lock", "sky", STEEL, 1.095, -0.030, 0.144, 2.186, 0.045, 0.035)
    level(k, "head", "head", "sky", STEEL, 2.141, -0.030, 0.06, 1.14, 0.045, 0.035)
    k.bead("mortar-lock-1", "jamb-lock", "cream", MORTAR, (1.143, 0.410, -0.030), (0.018, 0.050, 0.028))
    k.bead("mortar-lock-2", "jamb-lock", "cream", MORTAR, (1.143, 1.330, -0.030), (0.018, 0.070, 0.028))
    k.bead("mortar-lock-3", "jamb-lock", "cream", MORTAR, (1.143, 1.820, -0.030), (0.018, 0.045, 0.028))
    k.bead("mortar-head-1", "head", "cream", MORTAR, (0.315, 2.189, -0.030), (0.060, 0.014, 0.028))
    k.bead("mortar-head-2", "head", "cream", MORTAR, (0.780, 2.189, -0.030), (0.045, 0.014, 0.028))
    k.box("leaf", "leaf", "cream", STEEL, 0.600, 1.1305, -0.068, 0.465, 0.9795, 0.042)
    for i, y in (("1", 0.450), ("2", 1.886)):
        k.bar("hinge-leaf-" + i, "leaf", "sky", ZINC, (0.110, y - 0.045, -0.100), (0.110, y - 0.012, -0.100), 0.022)
        k.bar("hinge-frame-" + i, "jamb-hinge", "sky", ZINC, (0.110, y + 0.012, -0.100), (0.110, y + 0.045, -0.100), 0.022)
    k.box("closer-body", "leaf", "shade", CLOSER, 0.290, 2.050, -0.135, 0.125, 0.035, 0.025)
    k.bar("closer-spindle", "leaf", "sky", ZINC, (0.290, 2.085, -0.1045), (0.290, 2.125, -0.1045), 0.020)
    k.bead("closer-shoe", "head", "sky", ZINC, (0.507, 2.144, -0.078), (0.030, 0.025, 0.020))
    k.own_rope("closer-arm", "closer-arm", "sky", ZINC, (0.0, 0.0, 0.0), (0.290, 0.0, 0.0), 0.020)
    k.own_bead("closer-elbow", "closer-arm", "sky", ZINC, (0.290, 0.0, 0.0), (0.028, 0.028, 0.028))
    k.own_rope("closer-link", "closer-link", "sky", ZINC, (0.0, 0.0, 0.0), (0.210, 0.0, 0.0), 0.018)
    upright(k, "plate-pull", "leaf", "ink", BLACK, 1.020, -0.112, 1.060, 1.255, 0.030, 0.006, 0.02)
    upright(k, "plate-push", "leaf", "ink", BLACK, 1.020, -0.024, 1.060, 1.255, 0.030, 0.006, 0.02)
    k.bead("key-cylinder", "leaf", "sunflower", ZINC, (1.020, 1.100, -0.120), (0.020, 0.020, 0.008))
    k.own_rope("lever-neck-pull", "lever", "ink", BLACK, (0.0, 0.0, -0.030), (0.0, 0.0, -0.075), 0.018)
    k.own_rope("lever-grip-pull", "lever", "ink", BLACK, (0.0, 0.0, -0.075), (0.130, 0.0, -0.075), 0.018)
    k.own_rope("lever-neck-push", "lever", "ink", BLACK, (0.0, 0.0, 0.066), (0.0, 0.0, 0.118), 0.018)
    k.own_rope("lever-grip-push", "lever", "ink", BLACK, (0.0, 0.0, 0.118), (0.130, 0.0, 0.118), 0.018)
    k.egg("rust-band", "leaf", "cherry", STEEL, "x", [(0.190, 0.186, 0.018, 0.005), (0.300, 0.200, 0.040, 0.005), (0.450, 0.194, 0.032, 0.005), (0.620, 0.210, 0.050, 0.005), (0.800, 0.195, 0.034, 0.005), (0.930, 0.206, 0.045, 0.005), (1.010, 0.190, 0.020, 0.005)], cz=-0.111)
    k.bar("scratch-1", "leaf", "shade", STEEL, (0.260, 0.560, -0.110), (0.470, 0.440, -0.110), 0.016, 0.008)
    k.bar("scratch-2", "leaf", "shade", STEEL, (0.520, 0.700, -0.110), (0.640, 0.380, -0.110), 0.016, 0.008)
    k.bar("scratch-3", "leaf", "shade", STEEL, (0.700, 0.520, -0.110), (0.900, 0.590, -0.110), 0.015, 0.008)
    k.bar("scratch-4", "leaf", "shade", STEEL, (0.330, 0.330, -0.110), (0.480, 0.310, -0.110), 0.014, 0.008)
    k.bar("scratch-5", "leaf", "shade", STEEL, (0.800, 0.800, -0.110), (0.880, 0.690, -0.110), 0.014, 0.008)
    k.egg("sign-remnant", "leaf", "grass", STEEL, "x", [(0.470, 1.730, 0.052, 0.004), (0.490, 1.730, 0.060, 0.004), (0.620, 1.730, 0.060, 0.004), (0.660, 1.744, 0.046, 0.004), (0.695, 1.764, 0.026, 0.004), (0.712, 1.776, 0.012, 0.004)], exponent=7, cz=-0.111)
    for i, (x, y) in enumerate(((0.925, 1.940), (1.005, 1.940), (0.925, 1.850), (1.005, 1.850)), 1):
        k.bead("hole-%d" % i, "leaf", "ink", STEEL, (x, y, -0.111), (0.013, 0.013, 0.004))
    return (
        text("The character: a tall cream slab in a sky-blue portal stands on a sunny pallet, cocoa posts peeping out beside the jambs and a cocoa rail above the head, a dark closer box with a blue scissor arm sticking out at the top hinge corner and a fat black lever.", "Die Figur: eine hohe cremeweiße Platte in einem himmelblauen Portal steht auf einer sonnengelben Palette, kakaobraune Pfosten schauen neben den Zargen hervor und ein kakaobrauner Riegel über dem Kopf, ein dunkler Schließerkasten mit blauem Scherenarm ragt an der oberen Bandecke heraus und ein dicker schwarzer Drücker."),
        text("Frame 90 mm wide instead of 76 mm with 75 mm showing beside the leaf (the leaf is 0.93 m wide instead of 0.985 m and 84 mm thick instead of 54 mm), lever a hose of 36 mm instead of 19 mm, hinges 44 mm instead of 18 mm, closer arms 40 and 36 mm instead of 25 by 8 mm, key cylinder 40 mm, braces as hoses of 70 mm, the pallet on nine blocks 100 mm high; the outer box is the realistic one. Pen 0.15 (0.38 mm contour) so that jambs, posts and marks keep their colour.", "Zarge 90 mm statt 76 mm breit mit 75 mm sichtbar neben dem Blatt (das Blatt ist 0,93 m statt 0,985 m breit und 84 mm statt 54 mm dick), Drücker ein Schlauch von 36 mm statt 19 mm, Bänder 44 mm statt 18 mm, Schließerarme 40 und 36 mm statt 25 auf 8 mm, Schließzylinder 40 mm, Streben als Schläuche von 70 mm, die Palette auf neun 100 mm hohen Klötzen; der Außenkasten ist der realistische. Stift 0,15 (0,38 mm Kontur), damit Zargen, Pfosten und Spuren ihre Farbe behalten."),
        text("The leaf is one soap bar, the frame three, each hinge two stubs (one on the leaf, one on the jamb), the closer a box with spindle, arm, elbow knob and link on their own bones, each lever a neck and a grip; the pallet is three deck boards on nine blocks. Traces of use: the ragged cherry rust band along the bottom edge of the pull face, five cocoa scratches above it, the grass-green notice plate with its corner torn off, four black fixing holes near the top lock corner, three cream mortar lumps on the back of the lock jamb and two on the head.", "Das Blatt ist ein Seifenstück, die Zarge drei, jedes Band zwei Stummel (einer am Blatt, einer an der Zarge), der Schließer ein Kasten mit Achse, Arm, Gelenkknopf und Lenker auf eigenen Knochen, jeder Drücker ein Hals und ein Griff; die Palette besteht aus drei Deckbrettern auf neun Klötzen. Gebrauchsspuren: das ausgefranste kirschrote Rostband entlang der Unterkante der Zugseite, fünf kakaobraune Kratzer darüber, das grasgrüne Hinweisschild mit abgerissener Ecke, vier schwarze Befestigungslöcher nahe der oberen Schlossecke, drei cremeweiße Mörtelklumpen am Rücken der Schlosszarge und zwei auf dem Kopf."),
        text("The rebate of the leaf, the profile of the frame, approval plate, mortar on the hinge jamb, cross boards and runners of the pallet, screws.", "Der Falz des Blatts, das Zargenprofil, Zulassungsschild, Mörtel an der Bandzarge, Querbretter und Kufen der Palette, Schrauben."),
    )


def toy(k):
    k.pen = 0.10
    for tag, z in (("right", -0.345), ("left", 0.345)):
        for i, x in (("1", 0.080), ("2", 0.600), ("3", 1.120)):
            k.box("block-" + tag + "-" + i, "pallet", "shade", PALLET, x, 0.05, z, 0.080, 0.05, 0.055)
    k.box("deck", "pallet", "sunflower", PALLET, 0.600, 0.122, 0.0, 0.600, 0.022, 0.400)
    upright(k, "post-1", "rack", "shade", SAWN, 0.033, 0.045, 0.144, 2.25, 0.033, 0.040)
    upright(k, "post-2", "rack", "shade", SAWN, 1.167, 0.045, 0.144, 2.25, 0.033, 0.040)
    level(k, "rail-top", "rack", "shade", SAWN, 2.213, 0.025, 0.05, 1.15, 0.037, 0.024)
    k.bar("brace-1", "rack", "shade", SAWN, (0.100, 1.480, 0.064), (0.100, 0.195, 0.335), 0.037)
    k.bar("brace-2", "rack", "shade", SAWN, (1.100, 1.480, 0.064), (1.100, 0.195, 0.335), 0.037)
    upright(k, "jamb-hinge", "jamb-hinge", "sky", STEEL, 0.105, -0.030, 0.144, 2.186, 0.045, 0.037)
    upright(k, "jamb-lock", "jamb-lock", "sky", STEEL, 1.095, -0.030, 0.144, 2.186, 0.045, 0.037)
    level(k, "head", "head", "sky", STEEL, 2.141, -0.030, 0.06, 1.14, 0.045, 0.037)
    k.bead("mortar-lock-1", "jamb-lock", "cream", MORTAR, (1.143, 0.450, -0.030), (0.020, 0.060, 0.030))
    k.bead("mortar-lock-2", "jamb-lock", "cream", MORTAR, (1.143, 1.600, -0.030), (0.020, 0.075, 0.030))
    k.bead("mortar-head-1", "head", "cream", MORTAR, (0.400, 2.189, -0.030), (0.075, 0.015, 0.030))
    k.box("leaf", "leaf", "cream", STEEL, 0.600, 1.1305, -0.068, 0.465, 0.9795, 0.042)
    k.bar("hinge-1", "leaf", "sky", ZINC, (0.110, 0.410, -0.100), (0.110, 0.490, -0.100), 0.026)
    k.bar("hinge-2", "leaf", "sky", ZINC, (0.110, 1.846, -0.100), (0.110, 1.926, -0.100), 0.026)
    k.box("closer-body", "leaf", "shade", CLOSER, 0.290, 2.060, -0.137, 0.135, 0.040, 0.027)
    k.bead("closer-shoe", "head", "sky", ZINC, (0.507, 2.144, -0.078), (0.034, 0.030, 0.022))
    k.own_rope("closer-arm", "closer-arm", "sky", ZINC, (0.0, 0.0, 0.0), (0.290, 0.0, 0.0), 0.024)
    k.own_rope("closer-link", "closer-link", "sky", ZINC, (0.0, 0.0, 0.0), (0.210, 0.0, 0.0), 0.022)
    upright(k, "plate-pull", "leaf", "ink", BLACK, 1.020, -0.112, 1.050, 1.260, 0.034, 0.006, 0.02)
    k.own_rope("lever-grip-pull", "lever", "ink", BLACK, (0.0, 0.0, -0.050), (0.130, 0.0, -0.050), 0.022)
    k.own_rope("lever-grip-push", "lever", "ink", BLACK, (0.0, 0.0, 0.084), (0.130, 0.0, 0.084), 0.022)
    k.egg("rust-band", "leaf", "cherry", STEEL, "x", [(0.190, 0.190, 0.022, 0.005), (0.320, 0.205, 0.046, 0.005), (0.480, 0.198, 0.036, 0.005), (0.640, 0.214, 0.055, 0.005), (0.840, 0.200, 0.038, 0.005), (1.010, 0.194, 0.024, 0.005)], cz=-0.111)
    k.bar("scratch-1", "leaf", "shade", STEEL, (0.260, 0.580, -0.110), (0.480, 0.450, -0.110), 0.021, 0.012)
    k.bar("scratch-2", "leaf", "shade", STEEL, (0.530, 0.740, -0.110), (0.650, 0.420, -0.110), 0.021, 0.012)
    k.bar("scratch-3", "leaf", "shade", STEEL, (0.720, 0.540, -0.110), (0.910, 0.610, -0.110), 0.020, 0.012)
    k.egg("sign-remnant", "leaf", "grass", STEEL, "x", [(0.460, 1.730, 0.060, 0.004), (0.485, 1.730, 0.070, 0.004), (0.620, 1.730, 0.070, 0.004), (0.665, 1.746, 0.054, 0.004), (0.705, 1.770, 0.030, 0.004), (0.722, 1.784, 0.014, 0.004)], exponent=7, cz=-0.111)
    k.bead("hole-1", "leaf", "ink", STEEL, (0.920, 1.930, -0.111), (0.018, 0.018, 0.004))
    k.bead("hole-2", "leaf", "ink", STEEL, (1.000, 1.850, -0.111), (0.018, 0.018, 0.004))
    return (
        text("The toy: the cream slab in its blue portal on the yellow pallet with cocoa posts, rail and braces, closer box with scissor arm and black lever, every main part of the 1:50 figure with calmer outlines.", "Das Spielzeug: die cremeweiße Platte in ihrem blauen Portal auf der gelben Palette mit kakaobraunen Pfosten, Riegel und Streben, Schließerkasten mit Scherenarm und schwarzem Drücker, jedes Hauptteil der 1:50-Figur mit ruhigeren Umrissen."),
        text("Proportions of 1:50; hinges 52 mm thick and 130 mm long, closer arms 48 and 44 mm, lever grips 44 mm lying against the leaf, scratches hoses of 42 mm, holes 36 mm, mortar lumps 40 mm thick, braces 74 mm so that each survives the contour; pen 0.10 (0.25 mm contour).", "Proportionen wie 1:50; Bänder 52 mm dick und 130 mm lang, Schließerarme 48 und 44 mm, Drückergriffe 44 mm am Blatt anliegend, Kratzer Schläuche von 42 mm, Löcher 36 mm, Mörtelklumpen 40 mm dick, Streben 74 mm, damit jedes die Kontur übersteht; Stift 0,10 (0,25 mm Kontur)."),
        text("The pallet is one deck on six blocks; each hinge is one stub, each lever one grip, spindle and elbow of the closer are merged into the arm. Traces of use: rust band along the bottom edge, three scratches, the torn green notice plate, two fixing holes, two mortar lumps on the lock jamb and one on the head.", "Die Palette ist ein Deck auf sechs Klötzen; jedes Band ist ein Stummel, jeder Drücker ein Griff, Achse und Gelenk des Schließers sind mit dem Arm verschmolzen. Gebrauchsspuren: Rostband an der Unterkante, drei Kratzer, das abgerissene grüne Hinweisschild, zwei Befestigungslöcher, zwei Mörtelklumpen an der Schlosszarge und einer auf dem Kopf."),
        text("Mid rail and toe cleats of the rack, middle blocks, push-side plate, key cylinder, two scratches, two holes and everything omitted at 1:50.", "Mittelriegel und Fußklötze des Gestells, mittlere Klötze, Schild der Druckseite, Schließzylinder, zwei Kratzer, zwei Löcher und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.06
    for tag, z, rz in (("right", -0.345, 0.055), ("mid", 0.0, 0.070), ("left", 0.345, 0.055)):
        level(k, "runner-" + tag, "pallet", "shade", PALLET, 0.040, z, 0.0, 1.2, 0.040, rz, 0.04)
    k.box("deck", "pallet", "sunflower", PALLET, 0.600, 0.112, 0.0, 0.600, 0.032, 0.400)
    upright(k, "post-1", "rack", "shade", SAWN, 0.037, 0.047, 0.144, 2.25, 0.037, 0.042, 0.04)
    upright(k, "post-2", "rack", "shade", SAWN, 1.163, 0.047, 0.144, 2.25, 0.037, 0.042, 0.04)
    level(k, "rail-top", "rack", "shade", SAWN, 2.210, 0.027, 0.05, 1.15, 0.040, 0.026, 0.04)
    k.bar("brace-1", "rack", "shade", SAWN, (0.105, 1.470, 0.068), (0.105, 0.200, 0.330), 0.042)
    k.bar("brace-2", "rack", "shade", SAWN, (1.095, 1.470, 0.068), (1.095, 0.200, 0.330), 0.042)
    upright(k, "jamb-hinge", "jamb-hinge", "sky", STEEL, 0.120, -0.030, 0.144, 2.18, 0.050, 0.040, 0.04)
    upright(k, "jamb-lock", "jamb-lock", "sky", STEEL, 1.080, -0.030, 0.144, 2.18, 0.050, 0.040, 0.04)
    level(k, "head", "head", "sky", STEEL, 2.130, -0.030, 0.07, 1.13, 0.050, 0.040, 0.04)
    k.bead("mortar-lock", "jamb-lock", "cream", MORTAR, (1.132, 1.500, -0.030), (0.028, 0.085, 0.034))
    k.box("leaf", "leaf", "cream", STEEL, 0.600, 1.1205, -0.070, 0.440, 0.9695, 0.045)
    k.bar("hinge-1", "leaf", "sky", ZINC, (0.135, 0.410, -0.105), (0.135, 0.490, -0.105), 0.032)
    k.bar("hinge-2", "leaf", "sky", ZINC, (0.135, 1.800, -0.105), (0.135, 1.880, -0.105), 0.032)
    k.box("closer-body", "leaf", "shade", CLOSER, 0.320, 2.030, -0.155, 0.150, 0.050, 0.040)
    k.own_rope("closer-arm", "closer-arm", "sky", ZINC, (0.0, 0.0, 0.0), (0.290, 0.0, 0.0), 0.030)
    k.own_rope("closer-link", "closer-link", "sky", ZINC, (0.0, 0.0, 0.0), (0.210, 0.0, 0.0), 0.028)
    k.own_rope("lever-grip-pull", "lever", "ink", BLACK, (0.0, 0.0, -0.058), (0.140, 0.0, -0.058), 0.028)
    k.own_rope("lever-grip-push", "lever", "ink", BLACK, (0.0, 0.0, 0.095), (0.140, 0.0, 0.095), 0.028)
    k.egg("rust-band", "leaf", "cherry", STEEL, "x", [(0.215, 0.200, 0.030, 0.006), (0.360, 0.218, 0.058, 0.006), (0.540, 0.208, 0.046, 0.006), (0.740, 0.224, 0.064, 0.006), (0.985, 0.204, 0.032, 0.006)], cz=-0.116)
    k.bar("scratch-1", "leaf", "shade", STEEL, (0.330, 0.660, -0.115), (0.640, 0.460, -0.115), 0.030, 0.018)
    k.egg("sign-remnant", "leaf", "grass", STEEL, "x", [(0.440, 1.700, 0.075, 0.005), (0.470, 1.700, 0.088, 0.005), (0.640, 1.700, 0.088, 0.005), (0.700, 1.722, 0.066, 0.005), (0.750, 1.756, 0.030, 0.005)], exponent=7, cz=-0.116)
    return (
        text("The pictogram: a cream slab in a blue portal with cocoa ears and a cocoa cap, a dark box with a blue elbow at the top corner and a black bar at the lock side, on a yellow slab.", "Das Piktogramm: eine cremeweiße Platte in einem blauen Portal mit kakaobraunen Ohren und kakaobrauner Kappe, ein dunkler Kasten mit blauem Ellbogen an der oberen Ecke und ein schwarzer Balken an der Schlossseite, auf einer gelben Platte."),
        text("Frame 100 mm wide with 90 mm showing (the leaf is 0.88 m wide), posts 74 mm showing, hinges 64 mm, closer box 300 by 100 mm, arms 60 and 56 mm (1.5 times the 1:50 radius), lever grips 56 mm, scratch a hose of 60 mm, notice plate 310 by 176 mm, rust band up to 128 mm high, braces 84 mm; pen 0.06 (0.15 mm contour).", "Zarge 100 mm breit mit 90 mm sichtbar (das Blatt ist 0,88 m breit), Pfosten 74 mm sichtbar, Bänder 64 mm, Schließerkasten 300 auf 100 mm, Arme 60 und 56 mm (1,5-facher Radius von 1:50), Drückergriffe 56 mm, Kratzer ein Schlauch von 60 mm, Hinweisschild 310 auf 176 mm, Rostband bis 128 mm hoch, Streben 84 mm; Stift 0,06 (0,15 mm Kontur)."),
        text("The pallet is one deck on three runners; lever plates, closer shoe and the mortar on the head are gone. Traces of use: rust band along the bottom edge, one fat scratch, the torn green notice plate, one mortar lump on the lock jamb.", "Die Palette ist ein Deck auf drei Kufen; Drückerschilder, Schließerschuh und der Mörtel auf dem Kopf entfallen. Gebrauchsspuren: Rostband an der Unterkante, ein dicker Kratzer, das abgerissene grüne Hinweisschild, ein Mörtelklumpen an der Schlosszarge."),
        text("Pallet blocks as such, fixing holes, further scratches and mortar lumps and everything omitted at 1:100.", "Palettenklötze als solche, Befestigungslöcher, weitere Kratzer und Mörtelklumpen und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.box("pallet", "pallet", "sunflower", PALLET, 0.600, 0.072, 0.0, 0.600, 0.072, 0.400)
    level(k, "rail-top", "rack", "shade", SAWN, 2.185, 0.035, 0.02, 1.18, 0.065, 0.035, 0.05)
    k.bar("brace-1", "rack", "shade", SAWN, (0.110, 1.450, 0.085), (0.110, 0.225, 0.325), 0.055)
    k.bar("brace-2", "rack", "shade", SAWN, (1.090, 1.450, 0.085), (1.090, 0.225, 0.325), 0.055)
    upright(k, "jamb-hinge", "jamb-hinge", "sky", STEEL, 0.085, -0.025, 0.144, 2.14, 0.065, 0.050, 0.05)
    upright(k, "jamb-lock", "jamb-lock", "sky", STEEL, 1.115, -0.025, 0.144, 2.14, 0.065, 0.050, 0.05)
    level(k, "head", "head", "sky", STEEL, 2.070, -0.025, 0.02, 1.18, 0.070, 0.050, 0.05)
    k.box("leaf", "leaf", "cream", STEEL, 0.600, 1.0855, -0.0875, 0.450, 0.9345, 0.0625)
    k.box("closer-body", "leaf", "shade", CLOSER, 0.330, 1.945, -0.195, 0.170, 0.065, 0.045)
    k.own_rope("closer-arm", "closer-arm", "sky", ZINC, (0.0, 0.0, 0.050), (0.290, 0.0, 0.050), 0.040)
    k.own_rope("closer-link", "closer-link", "sky", ZINC, (0.0, 0.0, 0.050), (0.210, 0.0, 0.050), 0.040)
    k.own_rope("lever-grip-pull", "lever", "ink", BLACK, (-0.010, 0.0, -0.097), (0.150, 0.0, -0.097), 0.035)
    k.egg("rust-band", "leaf", "cherry", STEEL, "x", [(0.230, 0.215, 0.040, 0.007), (0.400, 0.238, 0.072, 0.007), (0.620, 0.226, 0.058, 0.007), (0.820, 0.240, 0.075, 0.007), (0.975, 0.218, 0.040, 0.007)], cz=-0.151)
    k.egg("sign-remnant", "leaf", "grass", STEEL, "x", [(0.420, 1.560, 0.090, 0.006), (0.460, 1.560, 0.105, 0.006), (0.660, 1.560, 0.105, 0.006), (0.730, 1.585, 0.078, 0.006), (0.790, 1.625, 0.036, 0.006)], exponent=7, cz=-0.151)
    return (
        text("The confetti: a cream slab in a blue portal under a cocoa cap, a dark box with a blue elbow, a black bar, a green patch and a cherry hem, on a yellow slab.", "Das Konfetti: eine cremeweiße Platte in einem blauen Portal unter einer kakaobraunen Kappe, ein dunkler Kasten mit blauem Ellbogen, ein schwarzer Balken, ein grüner Fleck und ein kirschroter Saum, auf einer gelben Platte."),
        text("Frame 130 mm wide (1.7 times) and 100 mm deep, leaf 125 mm thick, rail above the head 130 mm high, closer box 340 by 130 mm (1.5 times), its arms hoses of 80 mm (twice the 1:50 radius) lowered 50 mm onto the box, lever one grip of 70 mm (twice), notice plate 370 by 210 mm, rust band up to 150 mm high, braces 110 mm; thin pen (0.1 mm contour) because the figure is 4.5 mm on paper.", "Zarge 130 mm breit (1,7-fach) und 100 mm tief, Blatt 125 mm dick, Riegel über dem Kopf 130 mm hoch, Schließerkasten 340 auf 130 mm (1,5-fach), seine Arme Schläuche von 80 mm (doppelter Radius von 1:50), um 50 mm auf den Kasten abgesenkt, Drücker ein Griff von 70 mm (doppelt), Hinweisschild 370 auf 210 mm, Rostband bis 150 mm hoch, Streben 110 mm; dünner Stift (0,1 mm Kontur), weil die Figur 4,5 mm auf dem Papier misst."),
        text("Pallet one slab, the rack its rail above the head and two braces (the posts are merged into the fat jambs), frame three bars, leaf one soap bar, closer a box with arm and link on their bones, the lever one grip on the pull side. The trace of use that survives is the cherry rust band along the bottom edge; the torn green notice plate stays as a patch.", "Palette eine Platte, das Gestell sein Riegel über dem Kopf und zwei Streben (die Pfosten sind mit den dicken Zargen verschmolzen), Zarge drei Stäbe, Blatt ein Seifenstück, Schließer ein Kasten mit Arm und Lenker auf ihren Knochen, der Drücker ein Griff auf der Zugseite. Als Gebrauchsspur bleibt das kirschrote Rostband an der Unterkante; das abgerissene grüne Hinweisschild bleibt als Fleck."),
        text("Posts, hinges, push-side lever, scratch, mortar, runners and every smaller part.", "Pfosten, Bänder, Drücker der Druckseite, Kratzer, Mörtel, Kufen und alle kleineren Teile."),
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
