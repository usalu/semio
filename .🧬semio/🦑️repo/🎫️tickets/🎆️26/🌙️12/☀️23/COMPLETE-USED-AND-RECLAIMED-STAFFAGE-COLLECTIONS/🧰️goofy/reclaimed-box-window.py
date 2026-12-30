"""🪟 Goofy reclaimed box window: every number placed by hand (rest-pose metres: ahead, up, left; the box stands upright at rest and leans in the stored pose, room side at −z).

Usage: python3 reclaimed-box-window.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/reclaimed-box-window.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/reclaimed-box-window"
GLASS, PINE, IRON, MORTAR, RACK, WOOD = "window-glass", "painted-pine", "wrought-iron", "lime-mortar", "rack-steel", "bearer-softwood"
MOVING = ("window", "outer-a", "outer-b", "inner-a", "inner-b", "handle-outer", "handle-inner")
THROUGH = {
    50: {"outer-a-bar": 0.184, "outer-b-bar": 0.184, "empty-bay": 0.182, "shard-low": 0.183, "shard-high": 0.183, "crack": 0.03, "crack-branch": 0.03},
    100: {"outer-a-bar": 0.184, "outer-b-bar": 0.184, "empty-bay": 0.182, "crack": 0.03},
    200: {"empty-bay": 0.195},
}


def upright(k, id, bone, sw, mat, x, z, y0, y1, rx, rz, s=0.03):
    """🧼 A soap bar standing between two heights: centre ahead and left, half width and half depth."""
    k.egg(id, bone, sw, mat, "y", [(y0, x, rx * 0.95, rz * 0.95), (y0 + s, x, rx, rz), (y1 - s, x, rx, rz), (y1, x, rx * 0.95, rz * 0.95)], exponent=7, cz=z)


def level(k, id, bone, sw, mat, y, z, x0, x1, ry, rz, s=0.03):
    """🧈 A soap bar lying between two places ahead: centre up and left, half height and half depth."""
    k.egg(id, bone, sw, mat, "x", [(x0, y, ry * 0.95, rz * 0.95), (x0 + s, y, ry, rz), (x1 - s, y, ry, rz), (x1, y, ry * 0.95, rz * 0.95)], exponent=7, cz=z)


def pane(k, id, bone, sw, mat, x, y, rx, ry, z, rz, exponent=5):
    """🫧 A bubble sheet in the plane of the window: centre ahead and up, half width and half height, centre left and half thickness."""
    k.egg(id, bone, sw, mat, "z", [(z - rz, x, rx * 0.97, ry * 0.97), (z - rz * 0.4, x, rx, ry), (z + rz * 0.4, x, rx, ry), (z + rz, x, rx * 0.97, ry * 0.97)], exponent=exponent, cz=y)


def character(k):
    k.pen = 0.12
    for tag, x, bx in (("a", 0.035, 0.05), ("b", 1.065, 1.05)):
        k.box("runner-" + tag, "rack", "grass", RACK, x, 0.03, 0.185, 0.04, 0.03, 0.435)
        k.bar("leg-front-" + tag, "rack", "grass", RACK, (x, 0.085, 0.140), (x, 1.870, 0.296), 0.030)
        k.bar("leg-rear-" + tag, "rack", "grass", RACK, (x, 0.085, 0.570), (x, 1.870, 0.346), 0.027)
        k.box("bearer-" + tag, "bearer-" + tag, "sunflower", WOOD, bx, 0.09, 0.0, 0.055, 0.03, 0.11)
    k.bar("ridge-rail", "rack", "grass", RACK, (0.06, 1.865, 0.321), (1.04, 1.865, 0.321), 0.026)
    k.bar("base-tie-front", "rack", "grass", RACK, (0.06, 0.028, -0.15), (1.04, 0.028, -0.15), 0.026)
    k.bar("base-tie-rear", "rack", "grass", RACK, (0.06, 0.028, 0.52), (1.04, 0.028, 0.52), 0.026)
    upright(k, "box-jamb-a", "window", "shade", PINE, 0.045, 0.0, 0.10, 1.90, 0.045, 0.115)
    upright(k, "box-jamb-b", "window", "shade", PINE, 1.055, 0.0, 0.10, 1.90, 0.045, 0.115)
    level(k, "box-sill", "window", "shade", PINE, 0.140, 0.0, 0.0, 1.10, 0.040, 0.115)
    level(k, "box-head", "window", "shade", PINE, 1.860, 0.0, 0.0, 1.10, 0.040, 0.115)
    level(k, "box-transom", "window", "shade", PINE, 1.345, 0.0, 0.05, 1.05, 0.035, 0.108)
    for side, z in (("inner", -0.116), ("outer", 0.071)):
        level(k, side + "-light-rail-bottom", "window", "cream", PINE, 1.413, z, 0.075, 1.025, 0.030, 0.020)
        level(k, side + "-light-rail-top", "window", "cream", PINE, 1.787, z, 0.075, 1.025, 0.030, 0.020)
        upright(k, side + "-light-stile-a", "window", "cream", PINE, 0.108, z, 1.39, 1.81, 0.030, 0.020)
        upright(k, side + "-light-stile-b", "window", "cream", PINE, 0.992, z, 1.39, 1.81, 0.030, 0.020)
        upright(k, side + "-light-mullion", "window", "cream", PINE, 0.550, z, 1.39, 1.81, 0.036, 0.020)
        pane(k, side + "-light-pane-a", "window", "sky", GLASS, 0.329, 1.600, 0.200, 0.165, z, 0.006)
        pane(k, side + "-light-pane-b", "window", "sky", GLASS, 0.771, 1.600, 0.200, 0.165, z, 0.006)
    for tag, hinge, meet, mid in (("a", 0.090, 0.515, 0.3025), ("b", 1.010, 0.585, 0.7975)):
        bone = "inner-" + tag
        upright(k, bone + "-stile-hinge", bone, "cream", PINE, hinge, -0.118, 0.175, 1.325, 0.035, 0.022)
        upright(k, bone + "-stile-meet", bone, "cream", PINE, meet, -0.118, 0.175, 1.325, 0.035, 0.022)
        level(k, bone + "-rail-bottom", bone, "cream", PINE, 0.215, -0.118, min(hinge, meet) - 0.02, max(hinge, meet) + 0.02, 0.040, 0.022)
        level(k, bone + "-rail-top", bone, "cream", PINE, 1.290, -0.118, min(hinge, meet) - 0.02, max(hinge, meet) + 0.02, 0.035, 0.022)
        pane(k, bone + "-pane", bone, "sky", GLASS, mid, 0.755, 0.190, 0.515, -0.110, 0.006)
    for tag, hinge, meet, mid in (("a", 0.125, 0.520, 0.3225), ("b", 0.975, 0.580, 0.7775)):
        bone = "outer-" + tag
        upright(k, bone + "-stile-hinge", bone, "cream", PINE, hinge, 0.071, 0.18, 1.31, 0.030, 0.020)
        upright(k, bone + "-stile-meet", bone, "cream", PINE, meet, 0.071, 0.18, 1.31, 0.030, 0.020)
        level(k, bone + "-rail-bottom", bone, "cream", PINE, 0.220, 0.071, min(hinge, meet) - 0.02, max(hinge, meet) + 0.02, 0.040, 0.020)
        level(k, bone + "-rail-top", bone, "cream", PINE, 1.275, 0.071, min(hinge, meet) - 0.02, max(hinge, meet) + 0.02, 0.035, 0.020)
        level(k, bone + "-bar", bone, "cream", PINE, 0.900, 0.071, min(hinge, meet) + 0.01, max(hinge, meet) - 0.01, 0.028, 0.018)
        pane(k, bone + "-pane-lower", bone, "sky", GLASS, mid, 0.566, 0.175, 0.315, 0.071, 0.006)
    pane(k, "outer-b-pane-upper", "outer-b", "sky", GLASS, 0.7775, 1.084, 0.175, 0.165, 0.071, 0.006)
    pane(k, "empty-bay", "outer-a", "ink", GLASS, 0.3225, 1.084, 0.175, 0.165, 0.071, 0.003)
    k.egg("shard-low", "outer-a", "sky", GLASS, "y", [(0.925, 0.225, 0.066, 0.006), (0.985, 0.238, 0.044, 0.006), (1.050, 0.252, 0.022, 0.006), (1.100, 0.262, 0.008, 0.006)], cz=0.071)
    k.egg("shard-high", "outer-a", "sky", GLASS, "y", [(1.090, 0.432, 0.008, 0.006), (1.140, 0.422, 0.024, 0.006), (1.195, 0.410, 0.042, 0.006), (1.245, 0.400, 0.058, 0.006)], cz=0.071)
    level(k, "drip", "outer-a", "shade", PINE, 0.236, 0.111, 0.100, 0.548, 0.028, 0.024)
    upright(k, "cover-strip", "inner-b", "shade", PINE, 0.550, -0.146, 0.185, 1.315, 0.030, 0.008)
    k.bar("bolt-rod", "inner-b", "ink", IRON, (0.550, 0.195, -0.162), (0.550, 1.305, -0.162), 0.013)
    k.bead("gear-case", "inner-b", "ink", IRON, (0.550, 0.790, -0.166), (0.030, 0.052, 0.016))
    k.bar("lever-inner", "handle-inner", "ink", IRON, (0.550, 0.790, -0.190), (0.550, 0.660, -0.190), 0.015, 0.013)
    k.bead("knob-inner", "handle-inner", "sunflower", IRON, (0.550, 0.640, -0.200), (0.030, 0.030, 0.028))
    k.bar("bolt-rod-outer", "outer-b", "ink", IRON, (0.550, 0.200, 0.040), (0.550, 1.290, 0.040), 0.013)
    k.bar("lever-outer", "handle-outer", "ink", IRON, (0.550, 0.790, 0.022), (0.550, 0.680, 0.022), 0.014, 0.012)
    k.bead("knob-outer", "handle-outer", "sunflower", IRON, (0.550, 0.665, 0.012), (0.026, 0.026, 0.022))
    for bone, x in (("inner-a", 0.048), ("inner-b", 1.052)):
        k.bead(bone + "-knuckle-low", bone, "cherry", IRON, (x, 0.360, -0.148), (0.025, 0.036, 0.025))
        k.bead(bone + "-knuckle-high", bone, "cherry", IRON, (x, 1.130, -0.148), (0.025, 0.036, 0.025))
    k.bead("outer-a-knuckle", "outer-a", "cherry", IRON, (0.094, 0.740, 0.040), (0.022, 0.034, 0.022))
    k.bead("outer-b-knuckle", "outer-b", "cherry", IRON, (1.006, 0.740, 0.040), (0.022, 0.034, 0.022))
    k.bead("lug-a-low", "window", "cherry", IRON, (-0.010, 0.515, 0.040), (0.030, 0.030, 0.022))
    k.bead("lug-cut", "window", "ink", IRON, (-0.038, 0.512, 0.040), (0.013, 0.024, 0.017))
    k.bead("lug-a-high", "window", "cherry", IRON, (-0.038, 1.515, 0.040), (0.050, 0.030, 0.022))
    k.bead("lug-b-low", "window", "cherry", IRON, (1.138, 0.515, 0.040), (0.050, 0.030, 0.022))
    k.bead("lug-b-high", "window", "cherry", IRON, (1.138, 1.515, 0.040), (0.050, 0.030, 0.022))
    k.bead("mortar-a-high", "window", "cream", MORTAR, (-0.062, 1.525, 0.020), (0.028, 0.032, 0.028))
    k.bead("mortar-b-low", "window", "cream", MORTAR, (1.162, 0.505, 0.020), (0.028, 0.032, 0.028))
    k.bead("mortar-b-high", "window", "cream", MORTAR, (1.160, 1.528, 0.020), (0.030, 0.028, 0.028))
    k.bead("flake-rail-a", "inner-a", "shade", PINE, (0.300, 0.212, -0.143), (0.075, 0.026, 0.004))
    k.bead("flake-rail-b", "inner-b", "shade", PINE, (0.820, 0.222, -0.143), (0.055, 0.025, 0.004))
    k.bead("flake-stile-a", "inner-a", "shade", PINE, (0.090, 0.520, -0.143), (0.025, 0.085, 0.004))
    k.bend("crack", "inner-b", "ink", GLASS, [(0.660, 1.200, -0.118, 0.010), (0.740, 1.050, -0.118, 0.012), (0.800, 0.930, -0.118, 0.012), (0.920, 0.820, -0.118, 0.010)])
    k.bar("crack-branch", "inner-b", "ink", GLASS, (0.745, 1.040, -0.118), (0.670, 0.900, -0.118), 0.011, 0.009)
    k.bead("smear-jamb", "window", "cream", MORTAR, (1.102, 0.990, -0.015), (0.004, 0.105, 0.042))
    k.bead("smear-jamb-low", "window", "cream", MORTAR, (1.103, 0.840, 0.030), (0.004, 0.070, 0.034))
    k.bead("smear-head", "window", "cream", MORTAR, (0.330, 1.902, 0.015), (0.105, 0.004, 0.042))
    k.bead("smear-head-far", "window", "cream", MORTAR, (0.480, 1.903, 0.050), (0.070, 0.004, 0.034))
    for i, y in enumerate((0.200, 0.610, 1.010, 1.400, 1.800), 1):
        k.bead("lining-nail-%d-outer" % i, "window", "ink", IRON, (1.099, y, 0.088), (0.002, 0.013, 0.013))
        k.bead("lining-nail-%d-inner" % i, "window", "ink", IRON, (1.099, y, -0.088), (0.002, 0.013, 0.013))
    return (
        text("The character: a deep cocoa box with two cream windows in it, one behind the other, each a tall casement pair under a transom with two little lights; the black bolt with its hanging lever and yellow knob runs down the middle, cherry lugs with mortar lumps stick out of the jambs, and the whole leans on a slender grass-green A over two yellow wedges.", "Die Figur: ein tiefer kakaobrauner Kasten mit zwei cremeweißen Fenstern hintereinander, jedes ein hohes Flügelpaar unter einem Kämpfer mit zwei kleinen Oberlichtern; der schwarze Riegel mit hängendem Hebel und gelbem Knauf läuft durch die Mitte, kirschrote Bankeisen mit Mörtelklumpen ragen aus den Pfosten, und das Ganze lehnt an einem schlanken grasgrünen A über zwei gelben Keilen."),
        text("Box members 80 to 90 mm wide instead of 45 to 75 mm, inner casement members 70 mm instead of 55 mm, outer ones 60 mm, the glazing bar 56 mm instead of 25 mm, lugs 60 mm high and 44 mm thick instead of 30 by 8 mm, hinge knuckles grown into cherry beans of 50 mm, knobs 60 and 52 mm instead of 20 mm, bolt rods as hoses of 26 mm, rack members as hoses of 52 to 60 mm; the outer box is the realistic one. Pen 0.12 (0.3 mm contour).", "Kastenstäbe 80 bis 90 mm breit statt 45 bis 75 mm, innere Flügelhölzer 70 mm statt 55 mm, äußere 60 mm, die Sprosse 56 mm statt 25 mm, Bankeisen 60 mm hoch und 44 mm dick statt 30 auf 8 mm, Bänder zu kirschroten Bohnen von 50 mm gewachsen, Knäufe 60 und 52 mm statt 20 mm, Riegelstangen als Schläuche von 26 mm, Gestellstäbe als Schläuche von 52 bis 60 mm; der Außenkasten ist der realistische. Stift 0,12 (0,3 mm Kontur)."),
        text("Every member is one soap bar and every pane one sky bubble; the box is a ring of four bars with a transom, hollow between the two windows. The outer glazing bars are painted through the inner glass in the elevation, and so is the lost pane. Traces of use: the empty upper bay of the outer casement a as an ink sheet with two sky shards; ten ink nail heads of 26 mm along both edges of the lining on jamb b; the ink crack with its branch on the pane of the inner casement b; the cocoa drip moulding only on the outer casement a; the lower lug on side a sawn off short with a black end; cream mortar lumps on the three other lugs; three cocoa paint flakes on the lower rails and a stile; cream mortar smears on the raw back of jamb and head.", "Jedes Holz ist ein Seifenstück und jede Scheibe eine himmelblaue Blase; der Kasten ist ein Ring aus vier Stäben mit Kämpfer, hohl zwischen den zwei Fenstern. Die äußeren Sprossen sind in der Ansicht durch das innere Glas gemalt, ebenso die verlorene Scheibe. Gebrauchsspuren: das leere obere Feld des Außenflügels a als Tuschefläche mit zwei himmelblauen Scherben; zehn Tusche-Nagelköpfe von 26 mm entlang beider Kanten des Futters am Pfosten b; der Tuscheriss mit Ast auf der Scheibe des Innenflügels b; der kakaobraune Wetterschenkel nur am Außenflügel a; das untere Bankeisen der Seite a kurz abgesägt mit schwarzem Ende; cremeweiße Mörtelklumpen an den drei anderen Bankeisen; drei kakaobraune Farbschuppen auf unteren Flügelhölzern und einem Schenkel; cremeweiße Mörtelschlieren auf dem rohen Rücken von Pfosten und Kopf."),
        text("Rebates, putty fillets, keeps of the bolts, turn buttons of the transom lights, screws and the separate boards of the lining.", "Fälze, Kittfasen, Schließbleche der Riegel, Vorreiber der Oberlichter, Schrauben und die einzelnen Bretter des Futters."),
    )


def toy(k):
    k.pen = 0.09
    for tag, x, bx in (("a", 0.04, 0.055), ("b", 1.06, 1.045)):
        k.box("runner-" + tag, "rack", "grass", RACK, x, 0.032, 0.185, 0.045, 0.032, 0.435)
        k.bar("leg-front-" + tag, "rack", "grass", RACK, (x, 0.095, 0.145), (x, 1.860, 0.298), 0.036)
        k.bar("leg-rear-" + tag, "rack", "grass", RACK, (x, 0.095, 0.560), (x, 1.860, 0.350), 0.033)
        k.box("bearer-" + tag, "bearer-" + tag, "sunflower", WOOD, bx, 0.092, 0.0, 0.06, 0.032, 0.11)
    k.bar("ridge-rail", "rack", "grass", RACK, (0.07, 1.855, 0.324), (1.03, 1.855, 0.324), 0.032)
    upright(k, "box-jamb-a", "window", "shade", PINE, 0.055, 0.0, 0.10, 1.90, 0.055, 0.115, 0.04)
    upright(k, "box-jamb-b", "window", "shade", PINE, 1.045, 0.0, 0.10, 1.90, 0.055, 0.115, 0.04)
    level(k, "box-sill", "window", "shade", PINE, 0.150, 0.0, 0.0, 1.10, 0.050, 0.115, 0.04)
    level(k, "box-head", "window", "shade", PINE, 1.850, 0.0, 0.0, 1.10, 0.050, 0.115, 0.04)
    level(k, "box-transom", "window", "shade", PINE, 1.345, 0.0, 0.06, 1.04, 0.040, 0.108, 0.04)
    for side, z in (("inner", -0.116), ("outer", 0.071)):
        pane(k, side + "-light", "window", "cream", PINE, 0.550, 1.592, 0.465, 0.203, z, 0.020, 7)
        pane(k, side + "-light-pane-a", "window", "sky", GLASS, 0.320, 1.592, 0.150, 0.122, z, 0.024)
        pane(k, side + "-light-pane-b", "window", "sky", GLASS, 0.780, 1.592, 0.150, 0.122, z, 0.024)
    for tag, hinge, meet, mid in (("a", 0.125, 0.510, 0.3175), ("b", 0.975, 0.590, 0.7825)):
        bone = "inner-" + tag
        upright(k, bone + "-stile-hinge", bone, "cream", PINE, hinge, -0.118, 0.20, 1.30, 0.040, 0.024, 0.04)
        upright(k, bone + "-stile-meet", bone, "cream", PINE, meet, -0.118, 0.20, 1.30, 0.040, 0.024, 0.04)
        level(k, bone + "-rail-bottom", bone, "cream", PINE, 0.245, -0.118, min(hinge, meet) - 0.02, max(hinge, meet) + 0.02, 0.045, 0.024, 0.04)
        level(k, bone + "-rail-top", bone, "cream", PINE, 1.260, -0.118, min(hinge, meet) - 0.02, max(hinge, meet) + 0.02, 0.040, 0.024, 0.04)
        pane(k, bone + "-pane", bone, "sky", GLASS, mid, 0.755, 0.165, 0.480, -0.110, 0.007)
    for tag, hinge, meet, mid in (("a", 0.150, 0.510, 0.330), ("b", 0.950, 0.590, 0.770)):
        bone = "outer-" + tag
        upright(k, bone + "-stile-hinge", bone, "cream", PINE, hinge, 0.071, 0.20, 1.295, 0.040, 0.022, 0.04)
        upright(k, bone + "-stile-meet", bone, "cream", PINE, meet, 0.071, 0.20, 1.295, 0.040, 0.022, 0.04)
        level(k, bone + "-rail-bottom", bone, "cream", PINE, 0.245, 0.071, min(hinge, meet) - 0.02, max(hinge, meet) + 0.02, 0.045, 0.022, 0.04)
        level(k, bone + "-rail-top", bone, "cream", PINE, 1.255, 0.071, min(hinge, meet) - 0.02, max(hinge, meet) + 0.02, 0.040, 0.022, 0.04)
        level(k, bone + "-bar", bone, "cream", PINE, 0.900, 0.071, min(hinge, meet) + 0.02, max(hinge, meet) - 0.02, 0.036, 0.020, 0.04)
        pane(k, bone + "-pane-lower", bone, "sky", GLASS, mid, 0.577, 0.150, 0.295, 0.071, 0.007)
    pane(k, "outer-b-pane-upper", "outer-b", "sky", GLASS, 0.770, 1.075, 0.150, 0.150, 0.071, 0.007)
    pane(k, "empty-bay", "outer-a", "ink", GLASS, 0.330, 1.075, 0.150, 0.150, 0.071, 0.003)
    level(k, "drip", "outer-a", "shade", PINE, 0.272, 0.117, 0.115, 0.545, 0.036, 0.026, 0.04)
    k.bar("bolt-rod", "inner-b", "ink", IRON, (0.550, 0.225, -0.160), (0.550, 1.280, -0.160), 0.020)
    k.bar("lever-inner", "handle-inner", "ink", IRON, (0.550, 0.800, -0.196), (0.550, 0.670, -0.196), 0.021, 0.019)
    k.bead("knob-inner", "handle-inner", "sunflower", IRON, (0.550, 0.640, -0.205), (0.040, 0.040, 0.034))
    k.bar("lever-outer", "handle-outer", "ink", IRON, (0.550, 0.800, 0.026), (0.550, 0.680, 0.026), 0.020, 0.018)
    k.bead("lug-a-low", "window", "cherry", IRON, (-0.006, 0.515, 0.040), (0.036, 0.044, 0.028))
    k.bead("lug-a-high", "window", "cherry", IRON, (-0.034, 1.515, 0.040), (0.056, 0.044, 0.028))
    k.bead("lug-b-low", "window", "cherry", IRON, (1.134, 0.515, 0.040), (0.056, 0.044, 0.028))
    k.bead("lug-b-high", "window", "cherry", IRON, (1.134, 1.515, 0.040), (0.056, 0.044, 0.028))
    k.bead("mortar-a-high", "window", "cream", IRON, (-0.056, 1.528, 0.014), (0.036, 0.040, 0.034))
    k.bead("mortar-b-low", "window", "cream", IRON, (1.156, 0.502, 0.014), (0.036, 0.040, 0.034))
    k.bead("flake-rail-a", "inner-a", "shade", PINE, (0.300, 0.243, -0.145), (0.085, 0.034, 0.004))
    k.bead("flake-rail-b", "inner-b", "shade", PINE, (0.830, 0.250, -0.145), (0.060, 0.032, 0.004))
    k.bend("crack", "inner-b", "ink", GLASS, [(0.680, 1.160, -0.119, 0.018), (0.750, 1.030, -0.119, 0.020), (0.810, 0.920, -0.119, 0.020), (0.900, 0.830, -0.119, 0.018)])
    return (
        text("The toy: the cocoa box with its two cream windows one behind the other, casement pairs under a transom with two lights, black bolt with hanging lever and yellow knob, cherry lugs, on the green A and two yellow wedges.", "Das Spielzeug: der kakaobraune Kasten mit seinen zwei cremeweißen Fenstern hintereinander, Flügelpaare unter einem Kämpfer mit zwei Oberlichtern, schwarzer Riegel mit hängendem Hebel und gelbem Knauf, kirschrote Bankeisen, auf dem grünen A und zwei gelben Keilen."),
        text("Box members 100 to 110 mm, casement members 80 to 90 mm, glazing bar 72 mm, bolt rod and levers as hoses of 40 mm, knob 80 mm, lugs 88 mm high, mortar lumps 80 mm, crack a hose of 40 mm, rack hoses 64 to 72 mm so that each survives the contour; pen 0.09 (0.23 mm contour).", "Kastenstäbe 100 bis 110 mm, Flügelhölzer 80 bis 90 mm, Sprosse 72 mm, Riegelstange und Hebel als Schläuche von 40 mm, Knauf 80 mm, Bankeisen 88 mm hoch, Mörtelklumpen 80 mm, Riss ein Schlauch von 40 mm, Gestellschläuche 64 bis 72 mm, damit jedes die Kontur übersteht; Stift 0,09 (0,23 mm Kontur)."),
        text("The transom lights are one cream slab each with two sky sheets standing proud on both faces; the casements keep their four bars and bubbles, the outer ones their glazing bar, painted through the inner glass in the elevation together with the lost pane. Traces of use: the empty upper bay of the outer casement a as an ink sheet, the crack on the inner casement b, the drip moulding only on the outer casement a, the short lug at the lower left, mortar lumps on two lugs, two paint flakes on the lower rails.", "Die Oberlichter sind je ein cremeweißes Seifenstück mit zwei beidseits vorstehenden himmelblauen Flächen; die Flügel behalten ihre vier Stäbe und Blasen, die äußeren ihre Sprosse, in der Ansicht samt der verlorenen Scheibe durch das innere Glas gemalt. Gebrauchsspuren: das leere obere Feld des Außenflügels a als Tuschefläche, der Riss auf dem Innenflügel b, der Wetterschenkel nur am Außenflügel a, das kurze Bankeisen unten links, Mörtelklumpen an zwei Bankeisen, zwei Farbschuppen auf den unteren Flügelhölzern."),
        text("Base ties of the rack, cover strip, gear case, outer bolt rod and knob, hinge knuckles, shards, nail heads, crack branch, the black end of the sawn lug, third mortar lump, flake on the stile, mortar smears and everything omitted at 1:50.", "Fußriegel des Gestells, Schlagleiste, Getriebekasten, äußere Riegelstange und Knauf, Bänder, Scherben, Nagelköpfe, Rissast, das schwarze Ende des abgesägten Bankeisens, dritter Mörtelklumpen, Schuppe am Schenkel, Mörtelschlieren und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.065
    for tag, x, bx in (("a", 0.05, 0.07), ("b", 1.05, 1.03)):
        k.box("runner-" + tag, "rack", "grass", RACK, x, 0.035, 0.185, 0.055, 0.035, 0.435)
        k.bar("leg-front-" + tag, "rack", "grass", RACK, (x, 0.105, 0.155), (x, 1.845, 0.302), 0.050)
        k.bar("leg-rear-" + tag, "rack", "grass", RACK, (x, 0.105, 0.550), (x, 1.845, 0.362), 0.046)
        k.box("bearer-" + tag, "bearer-" + tag, "sunflower", WOOD, bx, 0.095, -0.005, 0.075, 0.04, 0.11)
    k.bar("ridge-rail", "rack", "grass", RACK, (0.09, 1.840, 0.332), (1.01, 1.840, 0.332), 0.045)
    upright(k, "box-jamb-a", "window", "shade", PINE, 0.065, 0.0, 0.10, 1.90, 0.065, 0.115, 0.05)
    upright(k, "box-jamb-b", "window", "shade", PINE, 1.035, 0.0, 0.10, 1.90, 0.065, 0.115, 0.05)
    level(k, "box-sill", "window", "shade", PINE, 0.165, 0.0, 0.0, 1.10, 0.065, 0.115, 0.05)
    level(k, "box-head", "window", "shade", PINE, 1.835, 0.0, 0.0, 1.10, 0.065, 0.115, 0.05)
    level(k, "box-transom", "window", "shade", PINE, 1.340, 0.0, 0.08, 1.02, 0.050, 0.108, 0.05)
    pane(k, "inner-light", "window", "cream", PINE, 0.550, 1.580, 0.450, 0.185, -0.116, 0.022, 7)
    pane(k, "inner-light-pane-a", "window", "sky", GLASS, 0.335, 1.580, 0.150, 0.105, -0.116, 0.026)
    pane(k, "inner-light-pane-b", "window", "sky", GLASS, 0.765, 1.580, 0.150, 0.105, -0.116, 0.026)
    pane(k, "outer-light", "window", "cream", PINE, 0.550, 1.580, 0.450, 0.185, 0.071, 0.022, 7)
    pane(k, "outer-light-pane", "window", "sky", GLASS, 0.550, 1.580, 0.360, 0.105, 0.071, 0.026)
    pane(k, "inner-a-leaf", "inner-a", "cream", PINE, 0.325, 0.745, 0.225, 0.545, -0.118, 0.024, 7)
    pane(k, "inner-a-pane", "inner-a", "sky", GLASS, 0.325, 0.745, 0.135, 0.440, -0.118, 0.028)
    pane(k, "inner-b-leaf", "inner-b", "cream", PINE, 0.775, 0.745, 0.225, 0.545, -0.118, 0.024, 7)
    pane(k, "inner-b-pane", "inner-b", "sky", GLASS, 0.775, 0.745, 0.135, 0.440, -0.118, 0.028)
    k.bar("bolt-rod", "inner-b", "ink", IRON, (0.550, 0.270, -0.170), (0.550, 1.230, -0.170), 0.030)
    k.bead("knob-inner", "handle-inner", "sunflower", IRON, (0.550, 0.700, -0.215), (0.060, 0.060, 0.045))
    upright(k, "outer-a-stile-hinge", "outer-a", "cream", PINE, 0.175, 0.071, 0.20, 1.29, 0.045, 0.024, 0.05)
    upright(k, "outer-a-stile-meet", "outer-a", "cream", PINE, 0.505, 0.071, 0.20, 1.29, 0.045, 0.024, 0.05)
    level(k, "outer-a-rail-bottom", "outer-a", "cream", PINE, 0.260, 0.071, 0.13, 0.55, 0.060, 0.024, 0.05)
    level(k, "outer-a-rail-top", "outer-a", "cream", PINE, 1.240, 0.071, 0.13, 0.55, 0.050, 0.024, 0.05)
    level(k, "outer-a-bar", "outer-a", "cream", PINE, 0.740, 0.071, 0.15, 0.53, 0.040, 0.022, 0.05)
    pane(k, "outer-a-pane-lower", "outer-a", "sky", GLASS, 0.340, 0.510, 0.135, 0.205, 0.071, 0.018)
    pane(k, "empty-bay", "outer-a", "ink", GLASS, 0.340, 0.975, 0.115, 0.195, 0.071, 0.004)
    upright(k, "outer-b-stile-hinge", "outer-b", "cream", PINE, 0.925, 0.071, 0.20, 1.29, 0.045, 0.024, 0.05)
    upright(k, "outer-b-stile-meet", "outer-b", "cream", PINE, 0.595, 0.071, 0.20, 1.29, 0.045, 0.024, 0.05)
    level(k, "outer-b-rail-bottom", "outer-b", "cream", PINE, 0.260, 0.071, 0.55, 0.97, 0.060, 0.024, 0.05)
    level(k, "outer-b-rail-top", "outer-b", "cream", PINE, 1.235, 0.071, 0.55, 0.97, 0.055, 0.024, 0.05)
    pane(k, "outer-b-pane", "outer-b", "sky", GLASS, 0.760, 0.750, 0.135, 0.445, 0.071, 0.018)
    level(k, "drip", "outer-a", "shade", PINE, 0.300, 0.128, 0.14, 0.54, 0.050, 0.034, 0.05)
    k.bead("lug-a-low", "window", "cherry", IRON, (-0.002, 0.515, 0.040), (0.042, 0.060, 0.036))
    k.bead("lug-a-high", "window", "cherry", IRON, (-0.028, 1.515, 0.040), (0.062, 0.060, 0.036))
    k.bead("lug-b-low", "window", "cherry", IRON, (1.128, 0.515, 0.040), (0.062, 0.060, 0.036))
    k.bead("lug-b-high", "window", "cherry", IRON, (1.128, 1.515, 0.040), (0.062, 0.060, 0.036))
    k.bead("mortar-b-low", "window", "cream", IRON, (1.150, 0.498, 0.006), (0.046, 0.050, 0.042))
    k.bead("flake-rail-a", "inner-a", "shade", PINE, (0.325, 0.252, -0.145), (0.110, 0.038, 0.004))
    return (
        text("The pictogram: a cocoa box ring with a transom, two cream leaves with sky sheets below and a cream light above, a black bolt with one yellow knob between the leaves, four cherry ears, leaning on green props over two yellow blocks.", "Das Piktogramm: ein kakaobrauner Kastenring mit Kämpfer, zwei cremeweiße Flügel mit himmelblauen Flächen unten und ein cremeweißes Oberlicht oben, ein schwarzer Riegel mit einem gelben Knauf zwischen den Flügeln, vier kirschrote Ohren, an grüne Stützen gelehnt über zwei gelben Klötzen."),
        text("Box members 130 mm wide (1.7 to 2.9 times), transom 100 mm, cream margins of the leaves 90 mm, outer casement members 90 to 120 mm, bolt a hose of 60 mm, knob 120 mm (6 times), lugs 120 mm high, drip 100 mm high and 68 mm deep, rack hoses 90 to 100 mm (1.7 times the 1:50 radius); pen 0.065 (0.16 mm contour).", "Kastenstäbe 130 mm breit (1,7- bis 2,9-fach), Kämpfer 100 mm, cremeweiße Ränder der Flügel 90 mm, äußere Flügelhölzer 90 bis 120 mm, Riegel ein Schlauch von 60 mm, Knauf 120 mm (6-fach), Bankeisen 120 mm hoch, Wetterschenkel 100 mm hoch und 68 mm tief, Gestellschläuche 90 bis 100 mm (1,7-facher Radius von 1:50); Stift 0,065 (0,16 mm Kontur)."),
        text("Inner casements and both transom lights are cream slabs with sky sheets standing proud on both faces; the outer casements stay rings of four bars so that the box is hollow, only the outer casement a keeps its glazing bar, moved down so that its lost upper bay is 240 by 410 mm: an ink sheet, painted through the inner leaf in the elevation. Traces of use: the empty bay, the drip moulding only on the outer casement a, the short lug at the lower left, one mortar lump, one paint flake.", "Innenflügel und beide Oberlichter sind cremeweiße Seifenstücke mit beidseits vorstehenden himmelblauen Flächen; die Außenflügel bleiben Ringe aus vier Stäben, damit der Kasten hohl ist, nur der Außenflügel a behält seine Sprosse, nach unten gerückt, damit sein verlorenes oberes Feld 240 auf 410 mm misst: eine Tuschefläche, in der Ansicht durch den Innenflügel gemalt. Gebrauchsspuren: das leere Feld, der Wetterschenkel nur am Außenflügel a, das kurze Bankeisen unten links, ein Mörtelklumpen, eine Farbschuppe."),
        text("Levers, crack, glazing bar of the outer casement b, mullions of the outer transom light, second mortar lump and flake and everything omitted at 1:100.", "Hebel, Riss, Sprosse des Außenflügels b, Pfosten des äußeren Oberlichts, zweiter Mörtelklumpen und zweite Schuppe und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.pen = 0.04
    for tag, x, bx in (("a", 0.06, 0.09), ("b", 1.04, 1.01)):
        k.box("runner-" + tag, "rack", "grass", RACK, x, 0.04, 0.185, 0.065, 0.04, 0.435)
        k.bar("leg-front-" + tag, "rack", "grass", RACK, (x, 0.120, 0.170), (x, 1.825, 0.312), 0.065)
        k.bar("leg-rear-" + tag, "rack", "grass", RACK, (x, 0.120, 0.540), (x, 1.825, 0.385), 0.060)
        k.box("bearer-" + tag, "bearer-" + tag, "sunflower", WOOD, bx, 0.08, -0.03, 0.095, 0.08, 0.10)
    upright(k, "box-jamb-a", "window", "shade", PINE, 0.080, 0.0, 0.10, 1.90, 0.080, 0.115, 0.06)
    upright(k, "box-jamb-b", "window", "shade", PINE, 1.020, 0.0, 0.10, 1.90, 0.080, 0.115, 0.06)
    level(k, "box-sill", "window", "shade", PINE, 0.180, 0.0, 0.0, 1.10, 0.080, 0.115, 0.06)
    level(k, "box-head", "window", "shade", PINE, 1.820, 0.0, 0.0, 1.10, 0.080, 0.115, 0.06)
    level(k, "box-transom", "window", "shade", PINE, 1.330, 0.0, 0.10, 1.00, 0.065, 0.108, 0.06)
    pane(k, "light-pane", "window", "sky", GLASS, 0.550, 1.570, 0.400, 0.180, 0.0, 0.100)
    pane(k, "inner-a-leaf", "inner-a", "cream", PINE, 0.340, 0.760, 0.210, 0.510, -0.118, 0.026, 7)
    pane(k, "inner-a-pane", "inner-a", "sky", GLASS, 0.340, 0.760, 0.110, 0.400, -0.118, 0.030)
    pane(k, "inner-b-leaf", "inner-b", "cream", PINE, 0.760, 0.760, 0.210, 0.510, -0.118, 0.026, 7)
    pane(k, "inner-b-pane", "inner-b", "sky", GLASS, 0.760, 0.760, 0.110, 0.400, -0.118, 0.030)
    pane(k, "outer-a-leaf", "outer-a", "cream", PINE, 0.355, 0.760, 0.195, 0.510, 0.071, 0.026, 7)
    pane(k, "outer-a-pane", "outer-a", "sky", GLASS, 0.355, 0.580, 0.100, 0.220, 0.071, 0.030)
    pane(k, "outer-b-leaf", "outer-b", "cream", PINE, 0.745, 0.760, 0.195, 0.510, 0.071, 0.026, 7)
    pane(k, "outer-b-pane", "outer-b", "sky", GLASS, 0.745, 0.760, 0.100, 0.400, 0.071, 0.030)
    k.bead("lug-a-low", "window", "cherry", IRON, (-0.005, 0.515, 0.040), (0.060, 0.095, 0.055))
    k.bead("lug-a-high", "window", "cherry", IRON, (-0.030, 1.515, 0.040), (0.090, 0.095, 0.055))
    k.bead("lug-b-low", "window", "cherry", IRON, (1.130, 0.515, 0.040), (0.090, 0.095, 0.055))
    k.bead("lug-b-high", "window", "cherry", IRON, (1.130, 1.515, 0.040), (0.090, 0.095, 0.055))
    return (
        text("The confetti: a cocoa ring with a sky light above its transom and two cream leaves with sky eyes below, four cherry ears, in front of an open green A on two yellow blocks.", "Das Konfetti: ein kakaobrauner Ring mit himmelblauem Oberlicht über seinem Kämpfer und zwei cremeweißen Flügeln mit himmelblauen Augen darunter, vier kirschrote Ohren, vor einem offenen grünen A auf zwei gelben Klötzen."),
        text("Box members 160 mm wide (2 to 3.5 times), transom 130 mm, cream margins of the leaves 100 mm, lugs 190 mm high and 110 mm thick, rack hoses 120 to 130 mm (2.2 times the 1:50 radius), wedges grown into blocks 160 mm high; pen 0.04 (0.1 mm contour).", "Kastenstäbe 160 mm breit (2- bis 3,5-fach), Kämpfer 130 mm, cremeweiße Ränder der Flügel 100 mm, Bankeisen 190 mm hoch und 110 mm dick, Gestellschläuche 120 bis 130 mm (2,2-facher Radius von 1:50), Keile zu 160 mm hohen Klötzen gewachsen; Stift 0,04 (0,1 mm Kontur)."),
        text("Box ring of four bars with transom, the transom lights one sky sheet through the box, each of the four casements one cream slab with a sky sheet on its own bone, the rack two runners and four legs. The traces of use that survive are the lost pane, a sky sheet of half height on the outer casement a, and the short lug at the lower left.", "Kastenring aus vier Stäben mit Kämpfer, die Oberlichter eine himmelblaue Fläche durch den Kasten, jeder der vier Flügel ein cremeweißes Seifenstück mit himmelblauer Fläche auf eigenem Knochen, das Gestell zwei Kufen und vier Beine. Als Gebrauchsspuren bleiben die verlorene Scheibe, eine halbhohe himmelblaue Fläche am Außenflügel a, und das kurze Bankeisen unten links."),
        text("Ridge rail, bolt and knob, frames of the transom lights, drip moulding, mortar, paint flake and every smaller part.", "Firstriegel, Riegel und Knauf, Rahmen der Oberlichter, Wetterschenkel, Mörtel, Farbschuppe und alle kleineren Teile."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    rest = {solid["id"]: k.centre[solid["id"]][2] for solid in k.solids if solid["bone"] in MOVING}
    k.carried()
    for id, z in rest.items():
        k.near[id].update(e=k.centre[id][2] - z + THROUGH.get(scale, {}).get(id, 0.0))
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
