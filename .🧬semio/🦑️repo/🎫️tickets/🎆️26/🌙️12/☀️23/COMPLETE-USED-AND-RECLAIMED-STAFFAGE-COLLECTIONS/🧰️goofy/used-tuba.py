"""🎺 Goofy used tuba: every number placed by hand (rest-pose metres: ahead, up, left; the tuba stands on its bell in the open bag, valves towards -left, the flap lies on the floor in front, the stand half a metre behind the stepped side).

Usage: python3 used-tuba.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-tuba.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from c_kit import n
from objects_board import Board, text

SLUG = "🪑️objects/used-tuba"
PAD, RUBBED, WEB, BUCKLE, BRASS, WORN, NICKEL, SILVER, STEEL = "nylon-padded", "nylon-worn", "webbing", "buckle-plastic", "brass-lacquer", "brass-worn", "nickel-silver", "silver-plate", "steel-coated"


def ring(k, id, bone, sw, mat, c, radius, across, tall, steps):
    """🍩 A closed ring lying flat about the upright axis through c: its section is `across` wide along the radius and `tall` high."""
    sections = []
    for i in range(steps + 1):
        a = 2 * math.pi * i / steps
        out = (math.cos(a), 0.0, math.sin(a))
        sections.append({"at": k.point(bone, (c[0] + radius * out[0], c[1], c[2] + radius * out[2])), "rx": n(across), "ry": n(tall), "rotation": k.rotation(bone, out, (0.0, 1.0, 0.0))})
    k._both(id, bone, sw, mat, "body", sections, c, None)


def panel(k, id, bone, sw, mat, rows, left, half):
    """🧵 An upright cloth panel of the bag: rows of (up, centre ahead, half width), at `left` with half thickness `half`."""
    k.egg(id, bone, sw, mat, "y", [(y, x, r, half) for y, x, r in rows], exponent=7, cz=left)


def lying(k, id, sw, mat, rows, up, half):
    """🛏️ A panel of the flap lying on the floor: rows of (left, centre ahead, half width), at height `up` with half thickness `half`."""
    k.egg(id, "flap", sw, mat, "z", [(z, x, r, half) for z, x, r in rows], exponent=7, cz=up)


def character(k):
    k.pen = 0.09
    panel(k, "back-panel", "bag", "sky", PAD, [(0.0, 0.0225, 0.255), (0.02, 0.0225, 0.2625), (0.22, 0.0225, 0.2625), (0.50, 0.09, 0.195), (0.90, 0.09, 0.195), (0.975, 0.09, 0.150), (0.995, 0.09, 0.130)], 0.226, 0.011)
    panel(k, "lining", "bag", "cherry", PAD, [(0.03, 0.0225, 0.235), (0.22, 0.0225, 0.235), (0.50, 0.09, 0.168), (0.955, 0.09, 0.168)], 0.210, 0.004)
    k.box("gusset-floor", "bag", "sky", PAD, 0.0225, 0.010, 0.010, 0.2625, 0.010, 0.205)
    k.egg("gusset-handle-side", "bag", "sky", PAD, "y", [(0.010, 0.2725, 0.0125, 0.205), (0.900, 0.2725, 0.0125, 0.205), (0.975, 0.2435, 0.0125, 0.205)], exponent=7, cz=0.010)
    k.box("gusset-top", "bag", "sky", PAD, 0.09, 0.980, 0.010, 0.165, 0.015, 0.205)
    k.egg("gusset-stack-side", "bag", "sky", PAD, "y", [(0.500, -0.0925, 0.0125, 0.205), (0.900, -0.0925, 0.0125, 0.205), (0.975, -0.0635, 0.0125, 0.205)], exponent=7, cz=0.010)
    k.egg("gusset-shoulder", "bag", "sky", PAD, "y", [(0.20, -0.2275, 0.0125, 0.205), (0.52, -0.0925, 0.0125, 0.205)], exponent=7, cz=0.010)
    k.box("gusset-bell-side", "bag", "sky", PAD, -0.2275, 0.110, 0.010, 0.0125, 0.110, 0.205)
    k.bend("handle", "bag", "ink", WEB, [(0.290, 0.415, 0.0, 0.012), (0.309, 0.450, 0.0, 0.014), (0.311, 0.500, 0.0, 0.014), (0.309, 0.550, 0.0, 0.014), (0.290, 0.585, 0.0, 0.012)])
    for tag, x in (("1", -0.020), ("2", 0.120)):
        k.bar("strap-" + tag, "bag", "ink", WEB, (x, 0.22, 0.240), (x, 0.86, 0.240), 0.011)
        k.bead("buckle-" + tag, "bag", "cream", BUCKLE, (x, 0.32, 0.246), (0.030, 0.022, 0.006))
    k.box("pocket-wall-near", "bag", "sky", PAD, -0.150, 0.610, -0.075, 0.045, 0.050, 0.010)
    k.box("pocket-wall-far", "bag", "sky", PAD, -0.150, 0.610, 0.075, 0.045, 0.050, 0.010)
    k.box("pocket-wall-end", "bag", "sky", PAD, -0.192, 0.610, 0.0, 0.010, 0.050, 0.075)
    k.box("pocket-bottom", "bag", "sky", PAD, -0.150, 0.568, 0.0, 0.045, 0.008, 0.075)
    k.bead("repair-patch", "bag", "grass", RUBBED, (0.288, 0.190, -0.040), (0.004, 0.075, 0.075))
    k.bead("base-scuff", "bag", "cream", RUBBED, (0.020, 0.036, 0.239), (0.200, 0.028, 0.003))
    lying(k, "flap", "sky", PAD, [(-0.215, 0.0225, 0.255), (-0.240, 0.0225, 0.2625), (-0.415, 0.0225, 0.2625), (-0.695, 0.09, 0.195), (-1.095, 0.09, 0.195), (-1.170, 0.09, 0.150), (-1.190, 0.09, 0.130)], 0.020, 0.020)
    lying(k, "flap-lining", "cherry", PAD, [(-0.250, 0.0225, 0.235), (-0.415, 0.0225, 0.235), (-0.695, 0.09, 0.168), (-1.150, 0.09, 0.168)], 0.042, 0.003)
    k.bead("plush-pressed", "flap", "shade", RUBBED, (0.060, 0.046, -0.780), (0.085, 0.003, 0.150))
    k.bar("mouthpiece", "mouthpiece", "cream", SILVER, (-0.148, 0.615, -0.050), (-0.148, 0.615, 0.032), 0.009, 0.024)
    k.egg("bell", "bell", "sunflower", BRASS, "y", [(0.075, 0.0, 0.140, 0.140), (0.100, 0.0, 0.122, 0.122), (0.140, 0.0, 0.104, 0.104), (0.200, 0.0, 0.088, 0.088), (0.290, 0.0, 0.076, 0.076), (0.400, 0.0, 0.068, 0.068), (0.520, 0.0, 0.063, 0.063), (0.630, 0.0, 0.060, 0.060)])
    ring(k, "bell-flare", "bell", "sunflower", BRASS, (0.0, 0.050, 0.0), 0.150, 0.060, 0.031, 24)
    k.bead("bell-throat", "bell", "shade", WORN, (0.0, 0.073, 0.0), (0.100, 0.002, 0.100))
    ring(k, "bell-rim-wear", "bell", "shade", WORN, (0.0, 0.034, 0.0), 0.196, 0.015, 0.015, 24)
    k.bar("bell-stack", "tuba", "sunflower", BRASS, (0.0, 0.630, 0.0), (0.0, 0.760, 0.0), 0.060)
    k.bend("bottom-bow", "tuba", "sunflower", BRASS, [(0.0, 0.740, 0.0, 0.060), (0.0, 0.800, 0.0, 0.060), (0.014, 0.853, 0.0, 0.059), (0.052, 0.891, 0.0, 0.058), (0.105, 0.905, 0.0, 0.057), (0.158, 0.891, 0.0, 0.055), (0.193, 0.850, 0.0, 0.044), (0.210, 0.800, 0.0, 0.052), (0.210, 0.740, 0.0, 0.050)])
    k.bend("bow-guard", "tuba", "cream", NICKEL, [(0.125, 0.915, 0.0, 0.050), (0.1635, 0.901, 0.0, 0.052), (0.195, 0.875, 0.0, 0.046), (0.215, 0.840, 0.0, 0.050)])
    k.bead("bow-dent-crease", "tuba", "shade", WORN, (0.178, 0.872, -0.052), (0.024, 0.018, 0.005))
    k.bar("outer-branch", "tuba", "sunflower", BRASS, (0.210, 0.740, 0.0), (0.210, 0.300, 0.0), 0.050, 0.040)
    k.bar("outer-branch-wear", "tuba", "shade", WORN, (0.210, 0.520, 0.0), (0.210, 0.400, 0.0), 0.050, 0.047)
    k.bend("top-bow", "tuba", "sunflower", BRASS, [(0.210, 0.300, 0.0, 0.040), (0.196, 0.266, 0.0, 0.039), (0.1625, 0.2525, 0.0, 0.038), (0.129, 0.266, 0.0, 0.037), (0.115, 0.300, 0.0, 0.036)])
    k.bar("inner-branch", "tuba", "sunflower", BRASS, (0.115, 0.300, 0.0), (0.115, 0.600, 0.0), 0.036, 0.030)
    k.bend("cross-bow", "tuba", "sunflower", BRASS, [(0.115, 0.600, 0.0, 0.030), (0.115, 0.640, -0.020, 0.029), (0.115, 0.655, -0.0475, 0.028), (0.115, 0.640, -0.075, 0.026), (0.115, 0.600, -0.095, 0.022)], sagittal=False)
    k.bar("front-branch", "tuba", "sunflower", BRASS, (0.115, 0.600, -0.095), (0.115, 0.470, -0.095), 0.020, 0.018)
    k.bend("main-crook", "main-slide", "sunflower", BRASS, [(0.115, 0.470, -0.095, 0.018), (0.122, 0.435, -0.095, 0.018), (0.150, 0.418, -0.095, 0.018), (0.178, 0.435, -0.095, 0.018), (0.185, 0.470, -0.095, 0.018)])
    k.bar("return-tube", "tuba", "sunflower", BRASS, (0.185, 0.470, -0.095), (0.185, 0.700, -0.095), 0.018)
    k.bend("small-bow", "tuba", "sunflower", BRASS, [(0.185, 0.700, -0.095, 0.018), (0.165, 0.750, -0.095, 0.018), (0.115, 0.770, -0.095, 0.019), (0.065, 0.750, -0.095, 0.019), (0.045, 0.700, -0.095, 0.020)])
    k.bar("valve-line", "tuba", "cream", NICKEL, (0.045, 0.700, -0.095), (0.045, 0.450, -0.095), 0.016)
    k.bend("leadpipe", "tuba", "sunflower", BRASS, [(0.162, 0.369, 0.115, 0.011), (0.162, 0.369, 0.0, 0.012), (0.150, 0.369, -0.060, 0.013), (0.110, 0.369, -0.095, 0.014), (0.075, 0.385, -0.097, 0.015), (0.045, 0.440, -0.095, 0.016)], sagittal=False)
    k.bar("receiver", "tuba", "cream", NICKEL, (0.162, 0.369, 0.118), (0.162, 0.369, 0.132), 0.016)
    k.bar("leadpipe-wear", "tuba", "shade", WORN, (0.162, 0.369, 0.050), (0.162, 0.369, 0.090), 0.0155)
    k.bead("ferrule-bow-bell", "tuba", "cream", NICKEL, (0.0, 0.795, 0.0), (0.064, 0.014, 0.064))
    k.bead("ferrule-bow-outer", "tuba", "cream", NICKEL, (0.210, 0.770, 0.0), (0.055, 0.014, 0.055))
    k.bead("ferrule-top-outer", "tuba", "cream", NICKEL, (0.210, 0.305, 0.0), (0.045, 0.012, 0.045))
    for tag, y, root, tip, reach in (("1", 0.499, 0.500, (0.158, 0.512), -0.045), ("2", 0.554, 0.538, (0.156, 0.572), -0.022), ("3", 0.609, 0.576, (0.146, 0.628), -0.055), ("4", 0.664, 0.614, (0.128, 0.680), -0.055)):
        k.wheel("casing-" + tag, "valve-" + tag, "cream", NICKEL, (0.045, y, -0.098), 0.027, 0.027, 0.032)
        k.bead("hub-" + tag, "rotor-" + tag, "ink", NICKEL, (0.045, y, -0.133), (0.004, 0.004, 0.005))
        k.bar("lever-" + tag, "lever-" + tag, "cream", NICKEL, (0.086, root, -0.143), (*tip, -0.143), 0.010, 0.015)
        k.bar("crook-" + tag, "slide-" + tag, "sunflower", BRASS, (0.012, y, -0.095), (reach, y, -0.095), 0.015)
    k.egg("stand-base", "stand", "shade", STEEL, "y", [(0.0, -0.66, 0.135, 0.135), (0.012, -0.66, 0.140, 0.140), (0.030, -0.66, 0.135, 0.135), (0.045, -0.66, 0.060, 0.060)], cz=0.077)
    k.bar("stand-column", "stand", "ink", STEEL, (-0.66, 0.040, 0.077), (-0.66, 0.340, 0.077), 0.018)
    k.bar("stand-rod", "stand", "ink", STEEL, (-0.66, 0.340, 0.077), (-0.66, 0.570, 0.077), 0.013)
    k.bead("stand-clamp", "stand", "ink", STEEL, (-0.66, 0.340, 0.077), (0.027, 0.020, 0.027))
    k.bar("stand-screw", "stand", "ink", STEEL, (-0.685, 0.340, 0.077), (-0.712, 0.340, 0.077), 0.009)
    k.bend("stand-cradle", "stand", "ink", STEEL, [(-0.733, 0.655, 0.077, 0.012), (-0.733, 0.600, 0.077, 0.013), (-0.705, 0.577, 0.077, 0.013), (-0.615, 0.577, 0.077, 0.013), (-0.587, 0.600, 0.077, 0.013), (-0.587, 0.655, 0.077, 0.012)])
    k.front = {"gusset-handle-side": dict(p=0.45), "bow-guard": dict(e=-0.05, p=-0.05), "bow-dent-crease": dict(e=0.05), "bell-rim-wear": dict(e=0.01, f=0.01, p=0.01), "bell-throat": dict(p=-0.05), "outer-branch-wear": dict(e=0.01, f=0.01, p=0.01), "ferrule-bow-bell": dict(e=0.02, f=0.02), "ferrule-bow-outer": dict(e=0.02, f=0.02), "ferrule-top-outer": dict(e=0.02, f=0.02), "mouthpiece": dict(p=0.06), "leadpipe-wear": dict(e=0.01, f=0.01, p=0.01), "stand-clamp": dict(e=0.01, f=0.01)}
    return (
        text("The character: a fat gold tuba stands on its bell in an open blue gig bag with cherry plush, its bottom bow up under the top of the bag with a cream guard and a cocoa dent, four cream valve drums with ink dots, a fan of four cream paddles and four gold slide stumps in front; the flap lies on the floor like the shadow of the bag, and a thin black stand with a U waits beside it on a cocoa plate.", "Die Figur: eine dicke goldene Tuba steht auf dem Schallstück in einem offenen blauen Gigbag mit kirschrotem Plüsch, der Unterbogen oben unter dem Taschendach mit cremeweißer Kappe und kakaobrauner Delle, davor vier cremeweiße Ventiltrommeln mit Tuschepunkten, ein Fächer aus vier cremeweißen Drückern und vier goldene Zugstummel; die Klappe liegt wie der Schatten der Tasche am Boden, daneben wartet ein dünner schwarzer Ständer mit einem U auf einem kakaobraunen Teller."),
        text("Bell stack 120 mm instead of 112 mm, bottom bow up to 120 mm, small tubing 36 to 40 mm instead of 27 mm, slide stumps 30 mm instead of 22 mm, valve drums 54 mm, paddles opened into a fan and swelling to 30 mm, mouthpiece cup 48 mm, gusset 25 mm, flap 40 mm thick instead of 20 mm, straps 22 mm round, stand column 36 mm instead of 28 mm; bell rim 420 mm and the outer box are the true ones. Pen 0.09 (0.23 mm contour) so that the small tubing keeps its gold and the drums their cream.", "Schallstückrohr 120 mm statt 112 mm, Unterbogen bis 120 mm, Kleinrohr 36 bis 40 mm statt 27 mm, Zugstummel 30 mm statt 22 mm, Ventiltrommeln 54 mm, Drücker zum Fächer geöffnet und bis 30 mm anschwellend, Mundstückkessel 48 mm, Steg 25 mm, Klappe 40 mm dick statt 20 mm, Gurte 22 mm rund, Ständersäule 36 mm statt 28 mm; Schallstückrand 420 mm und die Hüllmaße sind die wahren. Stift 0,09 (0,23 mm Kontur), damit das Kleinrohr sein Gold und die Trommeln ihr Creme behalten."),
        text("The bag is hollow: back panel, plush lining and six gusset walls around the tuba; the pocket is three walls and a bottom on the stepped side with the mouthpiece in it. The bell is hollow: a cone, a flared ring as rim and a cocoa throat 55 mm inside. Each valve is one drum with a rotor dot, each lever one tapered hose, each valve slide one stump. Traces of use: the bottom bow drawn in under the guard with a cocoa crease, bare cocoa ring round the bell rim, bare bands on the outer branch and on the leadpipe, the green re-sewn patch on the handle side, the pale scuff at the base of the back, the plush pressed flat on the flap.", "Die Tasche ist hohl: Rückwand, Plüschfutter und sechs Stegwände um die Tuba; das Fach besteht aus drei Wänden und einem Boden an der abgestuften Seite, darin liegt das Mundstück. Das Schallstück ist hohl: ein Kegel, ein ausgestellter Ring als Rand und ein kakaobrauner Schlund 55 mm tief. Jedes Ventil ist eine Trommel mit Wechselpunkt, jeder Hebel ein verjüngter Schlauch, jeder Ventilzug ein Stummel. Gebrauchsspuren: der unter der Kappe eingezogene Unterbogen mit kakaobrauner Falte, blanker kakaobrauner Ring um den Schallstückrand, blanke Bänder am Außenrohr und am Mundrohr, der grüne nachgenähte Flicken an der Griffseite, die helle Scheuerstelle unten an der Rückwand, der plattgedrückte Plüsch auf der Klappe."),
        text("Bell braces, leadpipe brace, two ferrules, slide stubs, lever rod and posts, bearing plates, caps and stop arms of the valves, the fourth pocket wall (the gusset stands for it), zip.", "Schallstückstützen, Mundrohrstütze, zwei Zwingen, Zugstutzen, Hebelachse und Böckchen, Lagerplatten, Deckel und Anschlagarme der Ventile, die vierte Fachwand (der Steg steht dafür), Reißverschluss."),
    )


def toy(k):
    k.pen = 0.08
    panel(k, "back-panel", "bag", "sky", PAD, [(0.0, 0.0225, 0.252), (0.03, 0.0225, 0.2625), (0.22, 0.0225, 0.2625), (0.50, 0.09, 0.195), (0.89, 0.09, 0.195), (0.995, 0.09, 0.135)], 0.225, 0.012)
    panel(k, "lining", "bag", "cherry", PAD, [(0.04, 0.0225, 0.230), (0.22, 0.0225, 0.230), (0.50, 0.09, 0.162), (0.950, 0.09, 0.162)], 0.208, 0.005)
    k.box("gusset-floor", "bag", "sky", PAD, 0.0225, 0.0125, 0.010, 0.2625, 0.0125, 0.205)
    k.egg("gusset-handle-side", "bag", "sky", PAD, "y", [(0.020, 0.2675, 0.0175, 0.205), (0.900, 0.2675, 0.0175, 0.205), (0.970, 0.2425, 0.0175, 0.205)], exponent=7, cz=0.010)
    k.box("gusset-top", "bag", "sky", PAD, 0.09, 0.9775, 0.010, 0.170, 0.0175, 0.205)
    k.egg("gusset-stack-side", "bag", "sky", PAD, "y", [(0.495, -0.0875, 0.0175, 0.205), (0.900, -0.0875, 0.0175, 0.205), (0.970, -0.0625, 0.0175, 0.205)], exponent=7, cz=0.010)
    k.egg("gusset-shoulder", "bag", "sky", PAD, "y", [(0.19, -0.2225, 0.0175, 0.205), (0.52, -0.0875, 0.0175, 0.205)], exponent=7, cz=0.010)
    k.box("gusset-bell-side", "bag", "sky", PAD, -0.2225, 0.110, 0.010, 0.0175, 0.110, 0.205)
    k.bend("handle", "bag", "ink", WEB, [(0.292, 0.400, 0.0, 0.015), (0.307, 0.445, 0.0, 0.017), (0.308, 0.500, 0.0, 0.017), (0.307, 0.555, 0.0, 0.017), (0.292, 0.600, 0.0, 0.015)])
    k.bar("strap-1", "bag", "ink", WEB, (-0.020, 0.24, 0.237), (-0.020, 0.84, 0.237), 0.013)
    k.bar("strap-2", "bag", "ink", WEB, (0.125, 0.24, 0.237), (0.125, 0.84, 0.237), 0.013)
    k.box("pocket-wall-near", "bag", "sky", PAD, -0.150, 0.612, -0.078, 0.048, 0.054, 0.013)
    k.box("pocket-wall-far", "bag", "sky", PAD, -0.150, 0.612, 0.078, 0.048, 0.054, 0.013)
    k.box("pocket-wall-end", "bag", "sky", PAD, -0.196, 0.612, 0.0, 0.013, 0.054, 0.078)
    k.box("pocket-bottom", "bag", "sky", PAD, -0.150, 0.568, 0.0, 0.048, 0.010, 0.078)
    k.bead("repair-patch", "bag", "grass", RUBBED, (0.288, 0.190, -0.040), (0.005, 0.090, 0.090))
    lying(k, "flap", "sky", PAD, [(-0.215, 0.0225, 0.252), (-0.245, 0.0225, 0.2625), (-0.415, 0.0225, 0.2625), (-0.695, 0.09, 0.195), (-1.085, 0.09, 0.195), (-1.190, 0.09, 0.135)], 0.025, 0.025)
    lying(k, "flap-lining", "cherry", PAD, [(-0.255, 0.0225, 0.230), (-0.415, 0.0225, 0.230), (-0.695, 0.09, 0.162), (-1.145, 0.09, 0.162)], 0.053, 0.004)
    k.bead("plush-pressed", "flap", "shade", RUBBED, (0.065, 0.058, -0.780), (0.100, 0.004, 0.170))
    k.bar("mouthpiece", "mouthpiece", "cream", SILVER, (-0.150, 0.622, -0.050), (-0.150, 0.622, 0.030), 0.012, 0.028)
    k.egg("bell", "bell", "sunflower", BRASS, "y", [(0.080, 0.0, 0.140, 0.140), (0.115, 0.0, 0.114, 0.114), (0.180, 0.0, 0.092, 0.092), (0.300, 0.0, 0.076, 0.076), (0.460, 0.0, 0.066, 0.066), (0.630, 0.0, 0.060, 0.060)])
    ring(k, "bell-flare", "bell", "sunflower", BRASS, (0.0, 0.053, 0.0), 0.150, 0.060, 0.033, 24)
    k.bead("bell-throat", "bell", "shade", WORN, (0.0, 0.078, 0.0), (0.096, 0.002, 0.096))
    ring(k, "bell-rim-wear", "bell", "shade", WORN, (0.0, 0.040, 0.0), 0.192, 0.019, 0.019, 24)
    k.bar("bell-stack", "tuba", "sunflower", BRASS, (0.0, 0.630, 0.0), (0.0, 0.750, 0.0), 0.060)
    k.bend("bottom-bow", "tuba", "sunflower", BRASS, [(0.0, 0.730, 0.0, 0.060), (0.0, 0.800, 0.0, 0.060), (0.029, 0.871, 0.0, 0.059), (0.100, 0.900, 0.0, 0.057), (0.171, 0.871, 0.0, 0.046), (0.200, 0.800, 0.0, 0.052), (0.200, 0.730, 0.0, 0.048)])
    k.bend("bow-guard", "tuba", "cream", NICKEL, [(0.118, 0.911, 0.0, 0.050), (0.158, 0.896, 0.0, 0.050), (0.190, 0.868, 0.0, 0.046), (0.209, 0.832, 0.0, 0.050)])
    k.bead("bow-dent-crease", "tuba", "shade", WORN, (0.168, 0.872, -0.050), (0.030, 0.024, 0.006))
    k.bar("outer-branch", "tuba", "sunflower", BRASS, (0.200, 0.730, 0.0), (0.200, 0.310, 0.0), 0.048, 0.040)
    k.bar("outer-branch-wear", "tuba", "shade", WORN, (0.200, 0.530, 0.0), (0.200, 0.400, 0.0), 0.049, 0.046)
    k.bend("top-bow", "tuba", "sunflower", BRASS, [(0.200, 0.310, 0.0, 0.040), (0.187, 0.272, 0.0, 0.039), (0.155, 0.258, 0.0, 0.038), (0.123, 0.272, 0.0, 0.037), (0.110, 0.310, 0.0, 0.036)])
    k.bar("inner-branch", "tuba", "sunflower", BRASS, (0.110, 0.310, 0.0), (0.110, 0.610, 0.0), 0.036, 0.030)
    k.bar("cross-bow", "tuba", "sunflower", BRASS, (0.110, 0.615, -0.010), (0.110, 0.615, -0.090), 0.028, 0.023)
    k.bend("main-crook", "main-slide", "sunflower", BRASS, [(0.110, 0.590, -0.097, 0.021), (0.110, 0.455, -0.097, 0.021), (0.122, 0.425, -0.097, 0.021), (0.148, 0.412, -0.097, 0.021), (0.174, 0.425, -0.097, 0.021), (0.186, 0.455, -0.097, 0.021), (0.186, 0.560, -0.097, 0.021)])
    k.bend("small-bow", "tuba", "sunflower", BRASS, [(0.186, 0.560, -0.097, 0.021), (0.186, 0.700, -0.097, 0.021), (0.165, 0.752, -0.097, 0.021), (0.115, 0.772, -0.097, 0.021), (0.066, 0.752, -0.097, 0.021), (0.045, 0.705, -0.097, 0.022)])
    k.bend("leadpipe", "tuba", "sunflower", BRASS, [(0.158, 0.372, 0.110, 0.015), (0.158, 0.372, 0.0, 0.016), (0.130, 0.372, -0.085, 0.018), (0.080, 0.388, -0.098, 0.019), (0.045, 0.440, -0.097, 0.020)], sagittal=False)
    for tag, y, root, tip, reach in (("1", 0.499, 0.492, (0.156, 0.500), -0.040), ("2", 0.554, 0.534, (0.156, 0.566), -0.020), ("3", 0.609, 0.576, (0.148, 0.630), -0.052), ("4", 0.664, 0.618, (0.128, 0.688), -0.052)):
        k.wheel("casing-" + tag, "valve-" + tag, "cream", NICKEL, (0.045, y, -0.100), 0.0275, 0.0275, 0.034)
        k.bar("lever-" + tag, "lever-" + tag, "cream", NICKEL, (0.090, root, -0.150), (*tip, -0.150), 0.013, 0.019)
        k.bar("crook-" + tag, "slide-" + tag, "sunflower", BRASS, (0.010, y, -0.097), (reach, y, -0.097), 0.018)
    k.egg("stand-base", "stand", "shade", STEEL, "y", [(0.0, -0.66, 0.132, 0.132), (0.015, -0.66, 0.140, 0.140), (0.035, -0.66, 0.132, 0.132), (0.055, -0.66, 0.060, 0.060)], cz=0.077)
    k.bar("stand-column", "stand", "ink", STEEL, (-0.66, 0.050, 0.077), (-0.66, 0.565, 0.077), 0.022, 0.017)
    k.bend("stand-cradle", "stand", "ink", STEEL, [(-0.735, 0.650, 0.077, 0.015), (-0.735, 0.602, 0.077, 0.017), (-0.705, 0.573, 0.077, 0.017), (-0.615, 0.573, 0.077, 0.017), (-0.585, 0.602, 0.077, 0.017), (-0.585, 0.650, 0.077, 0.015)])
    k.front = {"gusset-handle-side": dict(p=0.45), "bow-guard": dict(e=-0.05, p=-0.05), "bow-dent-crease": dict(e=0.05), "bell-rim-wear": dict(e=0.01, f=0.01, p=0.01), "bell-throat": dict(p=-0.05), "outer-branch-wear": dict(e=0.01, f=0.01, p=0.01), "mouthpiece": dict(p=0.06)}
    return (
        text("The toy: the gold tuba on its bell in the open blue bag with cherry plush, cream guard and cocoa dent on the bow, four cream drums, four cream paddles and four gold stumps in front, the flap flat on the floor, the black stand with its U on a cocoa plate beside.", "Das Spielzeug: die goldene Tuba auf dem Schallstück in der offenen blauen Tasche mit kirschrotem Plüsch, cremeweiße Kappe und kakaobraune Delle am Bogen, davor vier cremeweiße Trommeln, vier cremeweiße Drücker und vier goldene Stummel, die Klappe flach am Boden, daneben der schwarze Ständer mit seinem U auf kakaobraunem Teller."),
        text("Small tubing 42 mm, slide stumps 36 mm, drums 55 mm, paddles opened into a fan and swelling to 38 mm, leadpipe 30 to 40 mm, mouthpiece cup 56 mm, gusset 35 mm, flap 50 mm thick, handle 34 mm, straps 26 mm, patch 180 mm, stand column 44 to 34 mm, cradle 34 mm; the big loop is drawn in by 10 mm to make room for the thicker gusset. Pen 0.08 (0.2 mm contour).", "Kleinrohr 42 mm, Zugstummel 36 mm, Trommeln 55 mm, Drücker zum Fächer geöffnet und bis 38 mm anschwellend, Mundrohr 30 bis 40 mm, Mundstückkessel 56 mm, Steg 35 mm, Klappe 50 mm dick, Griff 34 mm, Gurte 26 mm, Flicken 180 mm, Ständersäule 44 bis 34 mm, Gabel 34 mm; die große Schleife ist um 10 mm eingezogen, um dem dickeren Steg Platz zu machen. Stift 0,08 (0,2 mm Kontur)."),
        text("Front branch and main slide are one hairpin on the slide, return tube and small bow one hose, the cross bow one stub, stand column and rod one tapered post; rotor dots are merged into the drums. Bag, pocket and bell stay hollow, bell of six sections, rings of twenty-four. Traces of use: drawn-in bow with cocoa crease under the guard, bare ring round the bell rim, bare band on the outer branch, green patch, pressed plush.", "Vorderrohr und Hauptstimmzug sind eine Haarnadel auf dem Zug, Rücklaufrohr und kleiner Bogen ein Schlauch, der Querbogen ein Stummel, Ständersäule und Stange ein verjüngter Pfosten; die Wechselpunkte sind in die Trommeln aufgegangen. Tasche, Fach und Schallstück bleiben hohl, Schallstück aus sechs Schnitten, Ringe aus vierundzwanzig. Gebrauchsspuren: eingezogener Bogen mit kakaobrauner Falte unter der Kappe, blanker Ring um den Schallstückrand, blankes Band am Außenrohr, grüner Flicken, plattgedrückter Plüsch."),
        text("Buckles, base scuff, ferrules, valve line, receiver, bare band on the leadpipe, clamp and screw of the stand and everything omitted at 1:50.", "Schnallen, Scheuerstelle am Boden, Zwingen, Ventilstock, Mundstückhülse, blankes Band am Mundrohr, Klemme und Schraube des Ständers und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.06
    panel(k, "back-panel", "bag", "sky", PAD, [(0.0, 0.0225, 0.250), (0.04, 0.0225, 0.2625), (0.22, 0.0225, 0.2625), (0.50, 0.09, 0.195), (0.88, 0.09, 0.195), (0.995, 0.09, 0.140)], 0.222, 0.013)
    panel(k, "lining", "bag", "cherry", PAD, [(0.05, 0.0225, 0.225), (0.22, 0.0225, 0.225), (0.50, 0.09, 0.155), (0.945, 0.09, 0.155)], 0.203, 0.006)
    k.box("gusset-floor", "bag", "sky", PAD, 0.0225, 0.015, 0.010, 0.2625, 0.015, 0.205)
    k.egg("gusset-handle-side", "bag", "sky", PAD, "y", [(0.030, 0.2625, 0.0225, 0.205), (0.900, 0.2625, 0.0225, 0.205), (0.960, 0.2425, 0.0225, 0.205)], exponent=7, cz=0.010)
    k.box("gusset-top", "bag", "sky", PAD, 0.09, 0.9725, 0.010, 0.175, 0.0225, 0.205)
    k.egg("gusset-stack-side", "bag", "sky", PAD, "y", [(0.490, -0.0825, 0.0225, 0.205), (0.900, -0.0825, 0.0225, 0.205), (0.960, -0.0625, 0.0225, 0.205)], exponent=7, cz=0.010)
    k.egg("gusset-shoulder", "bag", "sky", PAD, "y", [(0.18, -0.2175, 0.0225, 0.205), (0.52, -0.0825, 0.0225, 0.205)], exponent=7, cz=0.010)
    k.box("gusset-bell-side", "bag", "sky", PAD, -0.2175, 0.110, 0.010, 0.0225, 0.110, 0.205)
    k.bend("handle", "bag", "ink", WEB, [(0.290, 0.385, 0.0, 0.020), (0.302, 0.440, 0.0, 0.022), (0.303, 0.500, 0.0, 0.022), (0.302, 0.560, 0.0, 0.022), (0.290, 0.615, 0.0, 0.020)])
    k.box("pocket-wall-near", "bag", "sky", PAD, -0.152, 0.615, -0.085, 0.050, 0.060, 0.016)
    k.box("pocket-wall-far", "bag", "sky", PAD, -0.152, 0.615, 0.085, 0.050, 0.060, 0.016)
    k.box("pocket-wall-end", "bag", "sky", PAD, -0.200, 0.615, 0.0, 0.016, 0.060, 0.085)
    k.box("pocket-bottom", "bag", "sky", PAD, -0.152, 0.567, 0.0, 0.050, 0.012, 0.085)
    k.bead("repair-patch", "bag", "grass", RUBBED, (0.288, 0.190, -0.040), (0.006, 0.110, 0.110))
    lying(k, "flap", "sky", PAD, [(-0.215, 0.0225, 0.250), (-0.255, 0.0225, 0.2625), (-0.415, 0.0225, 0.2625), (-0.695, 0.09, 0.195), (-1.075, 0.09, 0.195), (-1.190, 0.09, 0.140)], 0.030, 0.030)
    lying(k, "flap-lining", "cherry", PAD, [(-0.265, 0.0225, 0.222), (-0.415, 0.0225, 0.222), (-0.695, 0.09, 0.153), (-1.135, 0.09, 0.153)], 0.063, 0.005)
    k.bar("mouthpiece", "mouthpiece", "cream", SILVER, (-0.152, 0.633, -0.045), (-0.152, 0.633, 0.025), 0.018, 0.032)
    k.egg("bell", "bell", "sunflower", BRASS, "y", [(0.090, 0.0, 0.138, 0.138), (0.130, 0.0, 0.106, 0.106), (0.220, 0.0, 0.084, 0.084), (0.400, 0.0, 0.068, 0.068), (0.620, 0.0, 0.060, 0.060)])
    ring(k, "bell-flare", "bell", "sunflower", BRASS, (0.0, 0.058, 0.0), 0.148, 0.062, 0.038, 20)
    k.bead("bell-throat", "bell", "shade", WORN, (0.0, 0.088, 0.0), (0.090, 0.002, 0.090))
    k.bend("bottom-bow", "tuba", "sunflower", BRASS, [(0.0, 0.600, 0.0, 0.060), (0.0, 0.790, 0.0, 0.060), (0.028, 0.857, 0.0, 0.060), (0.095, 0.885, 0.0, 0.058), (0.162, 0.857, 0.0, 0.046), (0.190, 0.790, 0.0, 0.052), (0.190, 0.720, 0.0, 0.048)])
    k.bend("bow-guard", "tuba", "cream", NICKEL, [(0.112, 0.898, 0.0, 0.052), (0.150, 0.884, 0.0, 0.052), (0.182, 0.857, 0.0, 0.048), (0.200, 0.822, 0.0, 0.052)])
    k.bead("bow-dent-crease", "tuba", "shade", WORN, (0.160, 0.860, -0.050), (0.040, 0.032, 0.008))
    k.bar("outer-branch", "tuba", "sunflower", BRASS, (0.190, 0.720, 0.0), (0.190, 0.320, 0.0), 0.048, 0.042)
    k.bead("top-bow", "tuba", "sunflower", BRASS, (0.1475, 0.290, 0.0), (0.084, 0.048, 0.040))
    k.bar("inner-branch", "tuba", "sunflower", BRASS, (0.105, 0.310, 0.0), (0.105, 0.600, 0.0), 0.038, 0.032)
    k.bend("main-crook", "main-slide", "sunflower", BRASS, [(0.112, 0.640, -0.100, 0.030), (0.112, 0.460, -0.100, 0.030), (0.150, 0.425, -0.100, 0.030), (0.188, 0.460, -0.100, 0.030), (0.188, 0.740, -0.100, 0.030)])
    k.bar("leadpipe", "tuba", "sunflower", BRASS, (0.160, 0.372, 0.095), (0.060, 0.410, -0.100), 0.022, 0.030)
    for tag, y in (("1", 0.490), ("2", 0.550), ("3", 0.610), ("4", 0.670)):
        k.wheel("casing-" + tag, "valve-" + tag, "cream", NICKEL, (0.045, y, -0.102), 0.030, 0.030, 0.036)
    k.bead("lever-2", "lever-2", "cream", NICKEL, (0.120, 0.600, -0.152), (0.032, 0.085, 0.014))
    k.bead("crook-3", "slide-3", "sunflower", BRASS, (-0.028, 0.585, -0.100), (0.036, 0.110, 0.016))
    k.egg("stand-base", "stand", "shade", STEEL, "y", [(0.0, -0.66, 0.130, 0.130), (0.020, -0.66, 0.140, 0.140), (0.045, -0.66, 0.130, 0.130), (0.070, -0.66, 0.060, 0.060)], cz=0.077)
    k.bar("stand-column", "stand", "ink", STEEL, (-0.66, 0.060, 0.077), (-0.66, 0.560, 0.077), 0.028, 0.022)
    k.bend("stand-cradle", "stand", "ink", STEEL, [(-0.740, 0.645, 0.077, 0.020), (-0.740, 0.600, 0.077, 0.022), (-0.705, 0.567, 0.077, 0.022), (-0.615, 0.567, 0.077, 0.022), (-0.580, 0.600, 0.077, 0.022), (-0.580, 0.645, 0.077, 0.020)])
    k.front = {"gusset-handle-side": dict(p=0.45), "bow-guard": dict(e=-0.05, p=-0.05), "bow-dent-crease": dict(e=0.05), "bell-throat": dict(p=-0.05), "mouthpiece": dict(p=0.06), "lever-2": dict(e=0.02), "crook-3": dict(e=-0.01)}
    return (
        text("The pictogram: a gold loop on a gold funnel in a blue frame with a cherry field, four cream dots in a column with a cream tongue and a gold pad beside them, a blue shadow with a cherry face on the floor and a black U on a post with a cocoa plate.", "Das Piktogramm: eine goldene Schleife auf einem goldenen Trichter in einem blauen Rahmen mit kirschrotem Feld, vier cremeweiße Punkte in einer Säule mit einer cremeweißen Zunge und einem goldenen Polster daneben, ein blauer Schatten mit kirschroter Fläche am Boden und ein schwarzes U auf einem Pfosten mit kakaobraunem Teller."),
        text("Small tubing 60 mm (2.2 times), leadpipe 44 to 60 mm, drums 60 mm at 60 mm centres instead of 48 at 55, mouthpiece cup 64 mm, gusset 45 mm, flap 60 mm thick, handle 44 mm, patch 220 mm, dent crease 80 by 64 mm, stand column 56 to 44 mm and cradle 44 mm so that each survives the 0.15 mm contour (pen 0.06); the big loop is drawn in by 20 mm.", "Kleinrohr 60 mm (2,2-fach), Mundrohr 44 bis 60 mm, Trommeln 60 mm im Abstand von 60 mm statt 48 bei 55, Mundstückkessel 64 mm, Steg 45 mm, Klappe 60 mm dick, Griff 44 mm, Flicken 220 mm, Dellenfalte 80 mal 64 mm, Ständersäule 56 bis 44 mm und Gabel 44 mm, damit alles die Kontur von 0,15 mm übersteht (Stift 0,06); die große Schleife ist um 20 mm eingezogen."),
        text("Bell stack and bottom bow are one hose, the top bow is a bean that joins outer and inner branch, the small tubing one hairpin on the main slide, the leadpipe one straight hose; the four levers are one cream tongue and the four valve slides one gold pad (their travel is below a tenth of a millimetre of paper). Bag, pocket and bell stay hollow: walls, floor, flared ring and cocoa throat. Traces of use: the drawn-in bow with its cocoa crease under the guard and the green patch on the handle side.", "Schallstückrohr und Unterbogen sind ein Schlauch, der Oberbogen ist eine Bohne, die Außen- und Innenrohr verbindet, das Kleinrohr eine Haarnadel auf dem Hauptstimmzug, das Mundrohr ein gerader Schlauch; die vier Hebel sind eine cremeweiße Zunge, die vier Ventilzüge ein goldenes Polster (ihr Weg liegt unter einem Zehntelmillimeter Papier). Tasche, Fach und Schallstück bleiben hohl: Wände, Boden, ausgestellter Ring und kakaobrauner Schlund. Gebrauchsspuren: der eingezogene Bogen mit kakaobrauner Falte unter der Kappe und der grüne Flicken an der Griffseite."),
        text("Straps, pressed plush, bare ring on the bell rim, bare band on the outer branch and everything omitted at 1:100.", "Gurte, plattgedrückter Plüsch, blanker Ring am Schallstückrand, blankes Band am Außenrohr und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.pen = 0.04
    panel(k, "back-panel", "bag", "sky", PAD, [(0.0, 0.0225, 0.245), (0.06, 0.0225, 0.2625), (0.22, 0.0225, 0.2625), (0.50, 0.09, 0.195), (0.86, 0.09, 0.195), (0.995, 0.09, 0.145)], 0.205, 0.030)
    panel(k, "lining", "bag", "cherry", PAD, [(0.09, 0.0225, 0.200), (0.22, 0.0225, 0.200), (0.50, 0.105, 0.120), (0.910, 0.105, 0.120)], 0.168, 0.008)
    k.box("gusset-floor", "bag", "sky", PAD, 0.0225, 0.040, 0.0, 0.2625, 0.040, 0.190)
    k.box("gusset-handle-side", "bag", "sky", PAD, 0.240, 0.500, 0.0, 0.045, 0.440, 0.190)
    k.box("gusset-top", "bag", "sky", PAD, 0.09, 0.955, 0.0, 0.180, 0.040, 0.190)
    k.egg("gusset-stack-side", "bag", "sky", PAD, "y", [(0.06, -0.2025, 0.0375, 0.190), (0.22, -0.2025, 0.0375, 0.190), (0.50, -0.0675, 0.0375, 0.190), (0.94, -0.0675, 0.0375, 0.190)], exponent=7)
    k.bead("handle", "bag", "ink", WEB, (0.303, 0.500, 0.0), (0.022, 0.100, 0.035))
    k.box("pocket", "bag", "sky", PAD, -0.158, 0.590, 0.0, 0.052, 0.050, 0.075)
    lying(k, "flap", "sky", PAD, [(-0.215, 0.0225, 0.245), (-0.260, 0.0225, 0.2625), (-0.415, 0.0225, 0.2625), (-0.695, 0.09, 0.195), (-1.060, 0.09, 0.195), (-1.190, 0.09, 0.145)], 0.040, 0.040)
    lying(k, "flap-lining", "cherry", PAD, [(-0.300, 0.0225, 0.200), (-0.415, 0.0225, 0.200), (-0.695, 0.09, 0.132), (-1.110, 0.09, 0.132)], 0.084, 0.006)
    k.bead("mouthpiece", "mouthpiece", "cream", SILVER, (-0.158, 0.668, 0.0), (0.050, 0.040, 0.050))
    k.egg("bell", "bell", "sunflower", BRASS, "y", [(0.082, 0.0, 0.150, 0.150), (0.100, 0.0, 0.205, 0.205), (0.125, 0.0, 0.180, 0.180), (0.200, 0.0, 0.110, 0.110), (0.560, 0.0, 0.060, 0.060)])
    k.bend("body-loop", "tuba", "sunflower", BRASS, [(0.0, 0.540, 0.0, 0.060), (0.0, 0.770, 0.0, 0.058), (0.022, 0.840, 0.0, 0.056), (0.070, 0.862, 0.0, 0.055), (0.118, 0.840, 0.0, 0.050), (0.138, 0.770, 0.0, 0.054), (0.138, 0.360, 0.0, 0.050)])
    k.bead("bow-dent-crease", "tuba", "shade", WORN, (0.108, 0.850, -0.048), (0.052, 0.042, 0.008))
    k.bead("valve-mass", "valve-2", "cream", NICKEL, (0.068, 0.560, -0.105), (0.062, 0.115, 0.052))
    k.bead("lever-2", "lever-2", "cream", NICKEL, (0.140, 0.640, -0.150), (0.050, 0.072, 0.020))
    k.egg("stand-base", "stand", "shade", STEEL, "y", [(0.0, -0.66, 0.125, 0.125), (0.045, -0.66, 0.140, 0.140), (0.095, -0.66, 0.125, 0.125), (0.115, -0.66, 0.060, 0.060)], cz=0.077)
    k.egg("stand", "stand", "ink", STEEL, "y", [(0.095, -0.66, 0.032, 0.032), (0.530, -0.66, 0.032, 0.032), (0.590, -0.66, 0.080, 0.030), (0.648, -0.66, 0.080, 0.030)], cz=0.077)
    k.front = {"bow-dent-crease": dict(e=0.05), "mouthpiece": dict(p=0.06), "lever-2": dict(e=0.02), "back-panel": dict(e=-0.3), "lining": dict(e=-0.25)}
    return (
        text("The confetti: a gold hairpin on a gold bell with a cream middle in a blue frame with a cherry ground, a blue tongue with a cherry face on the floor in front and a black post with a head on a cocoa plate beside.", "Das Konfetti: eine goldene Haarnadel auf einem goldenen Schallstück mit cremeweißer Mitte in einem blauen Rahmen mit kirschrotem Grund, davor am Boden eine blaue Zunge mit kirschroter Fläche und daneben ein schwarzer Pfosten mit Kopf auf einem kakaobraunen Teller."),
        text("The big tubing is one loop of 110 mm drawn in to 0.14 m between its legs, the four valves one ball of 124 by 230 mm, the levers one tongue of 100 by 144 mm, the mouthpiece a dome of 100 mm on its pocket block, gusset 75 to 90 mm, back panel 60 mm, flap 80 mm thick, handle 200 mm long, dent crease 104 by 84 mm, stand plate 115 mm thick, its post 64 mm with a head of 160 by 60 mm so that every colour survives the 0.1 mm contour (pen 0.04).", "Das große Rohr ist eine Schleife von 110 mm, zwischen den Schenkeln auf 0,14 m eingezogen, die vier Ventile ein Ball von 124 mal 230 mm, die Hebel eine Zunge von 100 mal 144 mm, das Mundstück eine Kuppe von 100 mm auf seinem Fachklotz, Steg 75 bis 90 mm, Rückwand 60 mm, Klappe 80 mm dick, Griff 200 mm lang, Dellenfalte 104 mal 84 mm, Ständerteller 115 mm dick, sein Pfosten 64 mm mit einem Kopf von 160 mal 60 mm, damit jede Farbe die Kontur von 0,1 mm übersteht (Stift 0,04)."),
        text("The bag is a back, a floor, a top and two sides, the stepped side one bent wall; the bell is one flared body, the stand a cocoa plate and one turned black post with its head, the pocket a block with the mouthpiece as a dome on it. The one trace of use that survives is the dent in the bottom bow as a cocoa spot.", "Die Tasche ist eine Rückwand, ein Boden, ein Dach und zwei Seiten, die abgestufte Seite eine geknickte Wand; das Schallstück ist ein ausgestellter Körper, der Ständer ein kakaobrauner Teller und ein gedrehter schwarzer Pfosten mit Kopf, das Fach ein Klotz mit dem Mundstück als Kuppe darauf. Die eine Gebrauchsspur, die bleibt, ist die Delle im Unterbogen als kakaobrauner Fleck."),
        text("Leadpipe, main slide and slide pad, bow guard, patch, the hollow of bell and pocket and every smaller part.", "Mundrohr, Hauptstimmzug und Zugpolster, Bogenkappe, Flicken, die Höhlung von Schallstück und Fach und alle kleineren Teile."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    for id, views in k.front.items():
        k.near[id].update(views)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
