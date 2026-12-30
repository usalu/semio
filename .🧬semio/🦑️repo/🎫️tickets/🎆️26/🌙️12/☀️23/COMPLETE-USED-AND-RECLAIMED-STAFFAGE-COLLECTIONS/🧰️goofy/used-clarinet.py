"""🎼 Goofy used clarinet: every number placed by hand (rest-pose metres: ahead along the case towards the bell, up, left towards the hinge; the lid in the frame of its bone: along the hinge, towards its top panel, from the free edge at -0.29 to the hinge at 0).

Usage: python3 used-clarinet.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-clarinet.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from c_kit import n
from objects_board import Board, text

SLUG = "🪑️objects/used-clarinet"
SHELL, SCUFF, PLUSH, NICKEL, LEATHER, TAPE, WOOD, THUMBED, SILVER, BARE, CORK, EBONITE, REED, TUBE, SWAB, PAPER = "case-ply-leatherette", "leatherette-scuffed", "plush-lining", "nickel-hardware", "handle-leather", "cloth-tape", "grenadilla", "grenadilla-polished", "silver-plate-worn", "nickel-silver-bare", "cork-greased", "ebonite", "cane-reed", "pp-tube", "cotton-swab", "paper-label"
UPPER, LOWER, BELL = -0.026, -0.104, -0.091
PARTS = ("mouthpiece", "barrel", "upper-joint", "register-key", "a-key", "lower-joint", "bell")
FRONT = ("wall-front", "handle", "handle-tape", "latch-1", "latch-2", "latch", "scuffed-edge", "scuffed-corner-1", "scuffed-corner-2", "sticker-ghost", "sticker-scrap")


def turned(k, id, bone, sw, mat, y, z, rows):
    """🏺 A turned part lying along the case: rows of (ahead, radius)."""
    k.egg(id, bone, sw, mat, "x", [(x, y, r, r) for x, r in rows], cz=z)


def funnel(k, id, sw, outer, inner, y=0.052):
    """🌺 A hollow turned part of the bell about its axis at a height: outer and inner skin from the socket to the mouth as rows of (ahead, radius); the drawing is the outer skin."""
    k.lathe(id, "bell", sw, WOOD, (0.0, y, BELL), (1.0, 0.0, 0.0), outer + inner[::-1] + outer[:1])
    q = k.rotation("bell", (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))
    sections = [{"at": k.point("bell", (x, y, BELL)), "rx": n(r), "ry": n(r), "rotation": q} for x, r in outer]
    k._both(id, "bell", sw, WOOD, "body", sections, (0.150, y, BELL), None, solid=False)


def imprint(k, id, z, rows, y=0.0185):
    """🕳️ A recess pressed into the plush of the bed under a part: rows of (ahead, half width)."""
    k.egg(id, "case", "shade", PLUSH, "x", [(x, y, 0.0015, r) for x, r in rows], cz=z)


def band(k, id, bone, sw, mat, y, z, a0, a1, r):
    """💍 A fat band round a joint between two places, 6 mm proud of its radius."""
    turned(k, id, bone, sw, mat, y, z, [(a0, r), (a0 + 0.005, r + 0.006), (a1 - 0.005, r + 0.006), (a1, r)])


def beak(k, rows):
    """🐦 The mouthpiece faded to olive, its beak cut away on the key side: rows of (ahead, up, radius up, radius left)."""
    k.egg("mouthpiece-body", "mouthpiece", "grass", EBONITE, "x", rows, cz=UPPER)


def slab(k, id, sw, mat, a0, a1, b, c, rb, rc):
    """🧼 A soap bar of the lid along its hinge between two places, by centre and half sizes across."""
    step = min(0.02, (a1 - a0) * 0.3)
    k.own(id, "lid", sw, mat, [(a0, b, rb * 0.95, rc * 0.97), (a0 + step, b, rb, rc), (a1 - step, b, rb, rc), (a1, b, rb * 0.95, rc * 0.97)], w=c, exponent=7)


def character(k):
    k.pen = 0.055
    k.egg("bottom", "case", "shade", SHELL, "y", [(0.0, 0.0, 0.2060, 0.1385), (0.003, 0.0, 0.2085, 0.1410), (0.014, 0.0, 0.2085, 0.1410)], exponent=16)
    k.box("pad", "case", "sky", PLUSH, 0.0, 0.015, 0.0, 0.201, 0.003, 0.133)
    k.box("wall-back", "case", "shade", SHELL, 0.0, 0.031, 0.138, 0.2125, 0.031, 0.007)
    k.box("wall-left-end", "case", "shade", SHELL, -0.2055, 0.031, 0.0, 0.007, 0.031, 0.134)
    k.box("wall-right-end", "case", "shade", SHELL, 0.2055, 0.031, 0.0, 0.007, 0.031, 0.134)
    k.box("wall-front", "case", "shade", SHELL, 0.0, 0.031, -0.138, 0.2125, 0.031, 0.007)
    k.bar("ridge-joints", "case", "sky", PLUSH, (-0.188, 0.021, -0.065), (0.066, 0.021, -0.065), 0.008)
    k.bar("ridge-middle", "case", "sky", PLUSH, (-0.188, 0.021, 0.003), (0.190, 0.021, 0.003), 0.008)
    k.bar("ridge-empty", "case", "sky", PLUSH, (-0.070, 0.021, 0.066), (0.190, 0.021, 0.066), 0.008)
    k.bar("ridge-swab-front", "case", "sky", PLUSH, (-0.188, 0.021, 0.052), (-0.090, 0.021, 0.052), 0.008)
    k.bar("ridge-swab-end", "case", "sky", PLUSH, (-0.080, 0.021, 0.060), (-0.080, 0.021, 0.124), 0.008)
    k.bar("ridge-grease-end", "case", "sky", PLUSH, (-0.121, 0.021, 0.010), (-0.121, 0.021, 0.046), 0.007)
    k.egg("pressed-lower", "case", "shade", PLUSH, "x", [(-0.056, 0.0185, 0.0015, 0.010), (-0.050, 0.0185, 0.0015, 0.018), (-0.036, 0.0185, 0.0015, 0.015), (0.150, 0.0185, 0.0015, 0.015), (0.160, 0.0185, 0.0015, 0.011), (0.180, 0.0185, 0.0015, 0.010)], cz=0.100)
    k.egg("pressed-upper", "case", "shade", PLUSH, "x", [(-0.030, 0.0185, 0.0015, 0.008), (-0.012, 0.0185, 0.0015, 0.009), (-0.006, 0.0185, 0.0015, 0.015), (0.155, 0.0185, 0.0015, 0.015), (0.162, 0.0185, 0.0015, 0.009), (0.180, 0.0185, 0.0015, 0.008)], cz=0.034)
    k.bead("pressed-barrel", "case", "shade", PLUSH, (-0.074, 0.0185, 0.028), (0.027, 0.0015, 0.014))
    imprint(k, "pressed-bb-mouthpiece", UPPER, [(0.035, 0.007), (0.044, 0.010), (0.058, 0.0125), (0.076, 0.0145), (0.104, 0.016), (0.114, 0.011)])
    imprint(k, "pressed-bb-barrel", UPPER, [(0.134, 0.011), (0.140, 0.016), (0.1665, 0.019), (0.193, 0.016), (0.199, 0.011)])
    imprint(k, "pressed-bb-upper", UPPER, [(-0.178, 0.011), (-0.172, 0.0165), (-0.006, 0.0155), (0.002, 0.0165), (0.007, 0.011)])
    imprint(k, "pressed-bb-lower", LOWER, [(-0.190, 0.012), (-0.184, 0.0165), (0.030, 0.0155), (0.041, 0.0170), (0.047, 0.012)])
    imprint(k, "pressed-bb-bell", BELL, [(0.094, 0.012), (0.100, 0.0165), (0.130, 0.0175), (0.150, 0.021), (0.168, 0.027), (0.183, 0.035), (0.193, 0.040), (0.1965, 0.035)])
    k.bend("handle", "case", "ink", LEATHER, [(-0.060, 0.034, -0.143, 0.008), (-0.058, 0.034, -0.156, 0.009), (-0.044, 0.034, -0.166, 0.011), (0.0, 0.034, -0.1665, 0.012), (0.044, 0.034, -0.166, 0.011), (0.058, 0.034, -0.156, 0.009), (0.060, 0.034, -0.143, 0.008)])
    k.egg("handle-tape", "case", "sunflower", TAPE, "x", [(-0.024, 0.034, 0.011, 0.010), (-0.019, 0.034, 0.0145, 0.0125), (-0.004, 0.034, 0.013, 0.012), (0.012, 0.034, 0.015, 0.0125), (0.018, 0.034, 0.011, 0.010)], cz=-0.1665)
    for tag, x in (("1", -0.125), ("2", 0.120)):
        k.box("latch-" + tag, "case", "cream", NICKEL, x, 0.047, -0.147, 0.017, 0.015, 0.0045)
        k.bar("hinge-" + tag, "case", "cream", NICKEL, (x - 0.018, 0.062, 0.147), (x + 0.018, 0.062, 0.147), 0.006)
        k.own_bead("hasp-" + tag, "lid", "cream", NICKEL, (x + 0.2125, 0.012, -0.291), (0.015, 0.010, 0.004))
    k.egg("scuffed-edge", "case", "cream", SCUFF, "x", [(-0.166, 0.009, 0.003, 0.002), (-0.158, 0.010, 0.006, 0.002), (-0.140, 0.010, 0.008, 0.002), (-0.110, 0.009, 0.007, 0.002), (-0.075, 0.009, 0.007, 0.002), (-0.040, 0.010, 0.008, 0.002), (-0.005, 0.0095, 0.0075, 0.002), (0.030, 0.010, 0.008, 0.002), (0.060, 0.011, 0.009, 0.002), (0.080, 0.011, 0.007, 0.002), (0.090, 0.010, 0.003, 0.002)], cz=-0.1455)
    k.bead("scuffed-corner-1", "case", "cream", SCUFF, (-0.199, 0.013, -0.1445), (0.013, 0.012, 0.003))
    k.bead("scuffed-corner-2", "case", "cream", SCUFF, (0.199, 0.011, -0.1445), (0.013, 0.010, 0.003))
    k.egg("scuffed-end", "case", "cream", SCUFF, "z", [(-0.118, 0.2125, 0.0015, 0.003), (-0.110, 0.2125, 0.0015, 0.007), (-0.085, 0.2125, 0.0015, 0.009), (-0.045, 0.2125, 0.0015, 0.0075), (-0.005, 0.2125, 0.0015, 0.007), (0.035, 0.2125, 0.0015, 0.009), (0.070, 0.2125, 0.0015, 0.010), (0.090, 0.2125, 0.0015, 0.007), (0.097, 0.2125, 0.0015, 0.003)], cz=0.012)
    k.egg("sticker-ghost", "case", "cream", SCUFF, "x", [(0.151, 0.0375, 0.012, 0.002), (0.155, 0.038, 0.014, 0.002), (0.185, 0.0415, 0.014, 0.002), (0.189, 0.042, 0.012, 0.002)], exponent=5, cz=-0.1455)
    k.bead("sticker-scrap", "case", "cherry", PAPER, (0.159, 0.045, -0.148), (0.010, 0.0075, 0.002))
    slab(k, "lid-top", "shade", SHELL, 0.0, 0.425, 0.0410, -0.145, 0.0045, 0.145)
    slab(k, "lid-lining", "sky", PLUSH, 0.010, 0.415, 0.0345, -0.145, 0.0030, 0.134)
    slab(k, "lid-rim-back", "shade", SHELL, 0.0, 0.425, 0.019, -0.007, 0.019, 0.007)
    slab(k, "lid-rim-left-end", "shade", SHELL, 0.0, 0.014, 0.019, -0.145, 0.019, 0.134)
    slab(k, "lid-rim-right-end", "shade", SHELL, 0.411, 0.425, 0.019, -0.145, 0.019, 0.134)
    slab(k, "lid-rim-front", "shade", SHELL, 0.0, 0.425, 0.019, -0.283, 0.019, 0.007)
    slab(k, "inventory-label", "cream", PAPER, 0.292, 0.384, 0.0305, -0.185, 0.0018, 0.029)
    k.bar("cork-grease-tube", "cork-grease", "cream", TUBE, (-0.188, 0.024, 0.026), (-0.160, 0.024, 0.026), 0.011)
    k.bar("cork-grease-cap", "cork-grease", "cherry", TUBE, (-0.160, 0.024, 0.026), (-0.146, 0.024, 0.026), 0.0125, 0.0115)
    k.egg("swab", "case", "cherry", SWAB, "y", [(0.012, -0.146, 0.034, 0.024), (0.018, -0.145, 0.043, 0.030), (0.026, -0.143, 0.040, 0.027), (0.032, -0.147, 0.026, 0.015)], cz=0.094)
    k.bar("mouthpiece-cork", "mouthpiece", "shade", CORK, (0.104, 0.0268, UPPER), (0.114, 0.0268, UPPER), 0.0115)
    k.bar("upper-cork-top", "upper-joint", "shade", CORK, (-0.185, 0.02625, UPPER), (-0.170, 0.02625, UPPER), 0.0115)
    k.bar("upper-cork-bottom", "upper-joint", "shade", CORK, (0.000, 0.02625, UPPER), (0.015, 0.02625, UPPER), 0.0115)
    k.bar("lower-cork", "lower-joint", "shade", CORK, (0.040, 0.0292, LOWER), (0.055, 0.0292, LOWER), 0.0115)
    k.box("reed", "mouthpiece", "sunflower", REED, 0.066, 0.0110, UPPER, 0.030, 0.0030, 0.0085)
    beak(k, [(0.035, 0.0175, 0.003, 0.0085), (0.044, 0.0195, 0.006, 0.0110), (0.058, 0.0235, 0.0105, 0.0135), (0.076, 0.0262, 0.0145, 0.0155), (0.096, 0.0268, 0.0165, 0.0165), (0.104, 0.0268, 0.0175, 0.0175), (0.107, 0.0268, 0.0160, 0.0160)])
    k.bead("bite-marks", "mouthpiece", "ink", EBONITE, (0.046, 0.0262, UPPER), (0.0045, 0.0025, 0.0065))
    k.egg("ligature", "mouthpiece", "cream", SILVER, "x", [(0.062, 0.0245, 0.0140, 0.0155), (0.065, 0.0248, 0.0155, 0.0168), (0.080, 0.0262, 0.0168, 0.0176), (0.083, 0.0264, 0.0155, 0.0165)], cz=UPPER)
    turned(k, "barrel-body", "barrel", "ink", WOOD, 0.0298, UPPER, [(0.134, 0.0170), (0.140, 0.0180), (0.150, 0.0175), (0.1665, 0.0210), (0.183, 0.0175), (0.193, 0.0180), (0.199, 0.0170)])
    turned(k, "barrel-ring-1", "barrel", "cream", SILVER, 0.0298, UPPER, [(0.1345, 0.0180), (0.1365, 0.0200), (0.1435, 0.0200), (0.1455, 0.0180)])
    turned(k, "barrel-ring-2", "barrel", "cream", SILVER, 0.0298, UPPER, [(0.1875, 0.0180), (0.1895, 0.0200), (0.1965, 0.0200), (0.1985, 0.0180)])
    turned(k, "upper-body", "upper-joint", "ink", WOOD, 0.02625, UPPER, [(-0.178, 0.0165), (-0.172, 0.0185), (-0.164, 0.0165), (-0.120, 0.0158), (-0.050, 0.0158), (-0.006, 0.0165), (0.002, 0.0185), (0.007, 0.0170)])
    k.bar("trill-lever", "upper-joint", "cream", SILVER, (-0.128, 0.0320, -0.0425), (-0.004, 0.0300, -0.0425), 0.0055, 0.0040)
    k.bead("trill-cup", "upper-joint", "cream", SILVER, (-0.132, 0.0340, -0.0415), (0.0105, 0.0080, 0.0070))
    k.bead("gsharp-cup", "upper-joint", "cream", SILVER, (-0.146, 0.0400, -0.0180), (0.0085, 0.0070, 0.0080))
    for tag, x in (("1", -0.080), ("2", -0.056)):
        k.bead("ring-" + tag, "upper-joint", "cream", SILVER, (x, 0.0425, UPPER), (0.0118, 0.0050, 0.0118))
        k.bead("hole-" + tag, "upper-joint", "ink", WOOD, (x, 0.0465, UPPER), (0.0016, 0.0022, 0.0016))
    k.bead("csharp-cup", "upper-joint", "cream", SILVER, (-0.012, 0.0420, -0.0230), (0.0095, 0.0060, 0.0095))
    k.bar("worn-csharp-touch", "upper-joint", "sunflower", BARE, (-0.038, 0.0390, -0.0120), (-0.027, 0.0400, -0.0130), 0.0070, 0.0050)
    k.bead("thumb-ring", "upper-joint", "cream", SILVER, (-0.055, 0.0085, UPPER), (0.0095, 0.0045, 0.0095))
    k.bar("register-lever", "register-key", "cream", SILVER, (-0.152, 0.0085, UPPER), (-0.095, 0.0080, UPPER), 0.0065, 0.0040)
    k.bead("worn-register-touch", "register-key", "sunflower", BARE, (-0.080, 0.0075, UPPER), (0.0135, 0.0050, 0.0100))
    k.bar("throat-a-lever", "a-key", "cream", SILVER, (-0.124, 0.0450, UPPER), (-0.104, 0.0455, UPPER), 0.0045, 0.0070)
    k.bead("throat-a-cup", "a-key", "cream", SILVER, (-0.128, 0.0440, -0.0275), (0.0085, 0.0060, 0.0085))
    turned(k, "lower-body", "lower-joint", "ink", WOOD, 0.0292, LOWER, [(-0.190, 0.0175), (-0.178, 0.0175), (-0.168, 0.0162), (-0.070, 0.0160), (0.032, 0.0165), (0.041, 0.0187), (0.047, 0.0172)])
    turned(k, "lower-ring", "lower-joint", "cream", SILVER, 0.0292, LOWER, [(-0.1895, 0.0180), (-0.1875, 0.0202), (-0.1805, 0.0202), (-0.1785, 0.0180)])
    k.bar("lh-lever", "lower-joint", "cream", SILVER, (-0.160, 0.0350, -0.0865), (0.000, 0.0350, -0.0865), 0.0040, 0.0050)
    k.bead("worn-lh-touch", "lower-joint", "sunflower", BARE, (-0.168, 0.0400, -0.0855), (0.0140, 0.0070, 0.0070))
    k.bead("ring-pad-cup", "lower-joint", "cream", SILVER, (-0.161, 0.0445, -0.1090), (0.0075, 0.0055, 0.0075))
    for tag, x in (("3", -0.138), ("4", -0.113), ("5", -0.088)):
        k.bead("ring-" + tag, "lower-joint", "cream", SILVER, (x, 0.0460, LOWER), (0.0122, 0.0050, 0.0122))
        k.bead("hole-" + tag, "lower-joint", "ink", WOOD, (x, 0.0500, LOWER), (0.0016, 0.0022, 0.0016))
    k.bar("worn-rh-touch", "lower-joint", "sunflower", BARE, (-0.070, 0.0420, -0.1150), (-0.060, 0.0420, -0.1150), 0.0080)
    k.bead("cup-ab", "lower-joint", "cream", SILVER, (-0.044, 0.0440, -0.1080), (0.0085, 0.0060, 0.0085))
    for tag, x in (("fsharp", -0.021), ("e", 0.004), ("f", 0.029)):
        k.bead("cup-" + tag, "lower-joint", "cream", SILVER, (x, 0.0470, -0.1025), (0.0120, 0.0065, 0.0120))
    k.bead("polished-thumb-wood", "lower-joint", "shade", THUMBED, (-0.142, 0.0140, LOWER), (0.0120, 0.0045, 0.0090))
    k.bend("thumb-rest", "lower-joint", "cream", SILVER, [(-0.126, 0.0125, LOWER, 0.0050), (-0.112, 0.0110, LOWER, 0.0060), (-0.106, 0.0085, LOWER, 0.0060), (-0.104, 0.0060, LOWER, 0.0050)])
    funnel(k, "bell-lining", "shade", [(0.1475, 0.0140), (0.166, 0.0202), (0.184, 0.0302), (0.1945, 0.0385)], [(0.1475, 0.0100), (0.166, 0.0190), (0.184, 0.0288), (0.1945, 0.0371)])
    k.bead("bell-throat", "bell", "ink", WOOD, (0.150, 0.052, BELL), (0.0015, 0.0130, 0.0130))
    funnel(k, "bell-body", "ink", [(0.094, 0.0175), (0.108, 0.0175), (0.130, 0.0185), (0.150, 0.0220), (0.168, 0.0285), (0.183, 0.0365), (0.191, 0.0420), (0.195, 0.0435), (0.1965, 0.0420)], [(0.094, 0.0), (0.147, 0.0), (0.147, 0.0145), (0.166, 0.0210), (0.184, 0.0310), (0.1960, 0.0398)])
    turned(k, "bell-ring", "bell", "cream", SILVER, 0.052, BELL, [(0.0945, 0.0185), (0.0965, 0.0208), (0.1040, 0.0208), (0.1060, 0.0185)])
    return (
        text("The character: a cocoa box with its lid thrown back and sky-blue plush inside; four fat ink-black pipes with a row of cream buttons and a grass-green beak lie in it, a black trumpet flower pushes its mouth over the rim, and beside them the cocoa imprints of a second clarinet that is gone.", "Die Figur: eine kakaobraune Kiste mit zurückgeworfenem Deckel und himmelblauem Plüsch; darin vier dicke tuscheschwarze Rohre mit einer Reihe cremeweißer Knöpfe und einem grasgrünen Schnabel, eine schwarze Trichterblüte schiebt ihre Öffnung über den Rand, daneben die kakaobraunen Abdrücke einer zweiten Klarinette, die fehlt."),
        text("Joints 32 mm thick with bulging ends of 37 mm instead of 28.5 and 30 mm, barrel belly 42 mm instead of 36 mm, bell 87 mm instead of 80 mm, key buttons 17 to 25 mm instead of 9 to 17 mm, worn touches up to 28 mm, handle 24 mm instead of 16 mm with a tape bulge of 30 mm, case walls 14 mm instead of 7 mm. Length of every part and of the assembled instrument (0.66 m) as in reality. Pen 0.055 (0.14 mm contour) set by hand because a joint is 0.65 mm thick on paper.", "Teilstücke 32 mm dick mit Wülsten von 37 mm statt 28,5 und 30 mm, Birne 42 mm statt 36 mm, Becher 87 mm statt 80 mm, Klappenknöpfe 17 bis 25 mm statt 9 bis 17 mm, abgegriffene Drücker bis 28 mm, Griff 24 mm statt 16 mm mit einer Bandwulst von 30 mm, Etuiwände 14 mm statt 7 mm. Länge jedes Teils und des zusammengesteckten Instruments (0,66 m) wie in Wirklichkeit. Stift 0,055 (0,14 mm Kontur) von Hand gesetzt, weil ein Teilstück auf dem Papier 0,65 mm dick ist."),
        text("The case is hollow, four walls round a plush floor with fat ridges between the recesses; the bell is a funnel with a cocoa inside and an ink throat. Finger rings are cream buttons with an ink dot, trill and little-finger keys one lever each. Traces of use: yellow bare metal on the four touches, the beak faded to green with ink tooth marks, cocoa polish above the thumb rest, cocoa greased corks, yellow tape round the handle, cream scuffs on edge, corners and end, the ghost of a sticker with a red scrap, the dealer's label in the lid, the imprints in the plush.", "Das Etui ist hohl, vier Wände um einen Plüschboden mit dicken Stegen zwischen den Mulden; der Becher ist ein Trichter mit kakaobraunem Inneren und schwarzem Schlund. Brillen sind cremeweiße Knöpfe mit Tuschepunkt, Triller- und Kleinfingerklappen je ein Hebel. Gebrauchsspuren: gelbes blankes Metall an den vier Drückern, der grün verblichene Schnabel mit schwarzen Zahnspuren, die kakaobraune Politur über dem Daumenhalter, kakaobraune gefettete Korken, gelbes Band um den Griff, cremeweiße Schürfstellen an Kante, Ecken und Ende, der Schatten eines Aufklebers mit rotem Fetzen, das Händleretikett im Deckel, die Abdrücke im Plüsch."),
        text("Rods, key posts and springs, second trill and little-finger lever, bores of the joints, ligature screws, handle posts.", "Achsen, Böckchen und Federn, zweiter Triller- und Kleinfingerhebel, Bohrungen der Teilstücke, Blattschrauben, Griffböcke."),
    )


def toy(k):
    k.pen = 0.045
    k.egg("bottom", "case", "shade", SHELL, "y", [(0.0, 0.0, 0.2060, 0.1385), (0.003, 0.0, 0.2085, 0.1410), (0.014, 0.0, 0.2085, 0.1410)], exponent=16)
    k.box("pad", "case", "sky", PLUSH, 0.0, 0.015, 0.0, 0.199, 0.003, 0.131)
    k.box("wall-back", "case", "shade", SHELL, 0.0, 0.031, 0.136, 0.2125, 0.031, 0.009)
    k.box("wall-left-end", "case", "shade", SHELL, -0.2035, 0.031, 0.0, 0.009, 0.031, 0.132)
    k.box("wall-right-end", "case", "shade", SHELL, 0.2035, 0.031, 0.0, 0.009, 0.031, 0.132)
    k.box("wall-front", "case", "shade", SHELL, 0.0, 0.031, -0.136, 0.2125, 0.031, 0.009)
    k.bar("ridge-joints", "case", "sky", PLUSH, (-0.182, 0.021, -0.065), (0.060, 0.021, -0.065), 0.010)
    k.bar("ridge-middle", "case", "sky", PLUSH, (-0.182, 0.021, 0.008), (0.184, 0.021, 0.008), 0.010)
    k.bar("ridge-empty", "case", "sky", PLUSH, (-0.066, 0.021, 0.070), (0.184, 0.021, 0.070), 0.010)
    k.bar("ridge-swab-end", "case", "sky", PLUSH, (-0.078, 0.021, 0.024), (-0.078, 0.021, 0.116), 0.010)
    k.egg("pressed-lower", "case", "shade", PLUSH, "x", [(-0.052, 0.0185, 0.0015, 0.012), (-0.046, 0.0185, 0.0015, 0.018), (0.150, 0.0185, 0.0015, 0.016), (0.158, 0.0185, 0.0015, 0.011), (0.182, 0.0185, 0.0015, 0.010)], cz=0.104)
    k.egg("pressed-upper", "case", "shade", PLUSH, "x", [(-0.040, 0.0185, 0.0015, 0.010), (-0.020, 0.0185, 0.0015, 0.011), (-0.014, 0.0185, 0.0015, 0.016), (0.160, 0.0185, 0.0015, 0.016), (0.180, 0.0185, 0.0015, 0.010)], cz=0.039)
    imprint(k, "pressed-bb-mouthpiece", UPPER, [(0.035, 0.008), (0.050, 0.014), (0.072, 0.017), (0.110, 0.018), (0.134, 0.018), (0.1665, 0.021), (0.192, 0.019), (0.199, 0.013)])
    imprint(k, "pressed-bb-upper", UPPER, [(-0.178, 0.012), (-0.170, 0.018), (0.000, 0.018), (0.007, 0.012)])
    imprint(k, "pressed-bb-lower", LOWER, [(-0.190, 0.013), (-0.182, 0.018), (0.036, 0.018), (0.047, 0.013)])
    imprint(k, "pressed-bb-bell", BELL, [(0.094, 0.013), (0.102, 0.018), (0.125, 0.019), (0.152, 0.023), (0.176, 0.032), (0.192, 0.040), (0.1965, 0.035)])
    k.bend("handle", "case", "ink", LEATHER, [(-0.062, 0.034, -0.142, 0.010), (-0.058, 0.034, -0.156, 0.011), (-0.042, 0.034, -0.164, 0.013), (0.042, 0.034, -0.164, 0.013), (0.058, 0.034, -0.156, 0.011), (0.062, 0.034, -0.142, 0.010)])
    k.egg("handle-tape", "case", "sunflower", TAPE, "x", [(-0.032, 0.034, 0.013, 0.012), (-0.025, 0.034, 0.018, 0.015), (0.016, 0.034, 0.018, 0.015), (0.024, 0.034, 0.013, 0.012)], cz=-0.164)
    for tag, x in (("1", -0.122), ("2", 0.116)):
        k.box("latch-" + tag, "case", "cream", NICKEL, x, 0.045, -0.146, 0.021, 0.016, 0.005)
    k.egg("scuffed-edge", "case", "cream", SCUFF, "x", [(-0.206, 0.013, 0.006, 0.002), (-0.198, 0.013, 0.010, 0.002), (-0.175, 0.013, 0.011, 0.002), (-0.140, 0.012, 0.010, 0.002), (-0.105, 0.012, 0.010, 0.002), (-0.080, 0.012, 0.009, 0.002), (-0.070, 0.012, 0.005, 0.002)], cz=-0.1455)
    k.egg("sticker-ghost", "case", "cream", SCUFF, "x", [(0.148, 0.027, 0.013, 0.002), (0.153, 0.0275, 0.016, 0.002), (0.189, 0.0315, 0.016, 0.002), (0.194, 0.032, 0.013, 0.002)], exponent=5, cz=-0.1455)
    slab(k, "lid-top", "shade", SHELL, 0.0, 0.425, 0.0410, -0.145, 0.0045, 0.145)
    slab(k, "lid-lining", "sky", PLUSH, 0.012, 0.413, 0.0345, -0.145, 0.0030, 0.132)
    slab(k, "lid-rim-back", "shade", SHELL, 0.0, 0.425, 0.019, -0.009, 0.019, 0.009)
    slab(k, "lid-rim-left-end", "shade", SHELL, 0.0, 0.018, 0.019, -0.145, 0.019, 0.132)
    slab(k, "lid-rim-right-end", "shade", SHELL, 0.407, 0.425, 0.019, -0.145, 0.019, 0.132)
    slab(k, "lid-rim-front", "shade", SHELL, 0.0, 0.425, 0.019, -0.281, 0.019, 0.009)
    slab(k, "inventory-label", "cream", PAPER, 0.280, 0.382, 0.0305, -0.180, 0.0018, 0.034)
    k.bar("cork-grease-tube", "cork-grease", "cream", TUBE, (-0.176, 0.028, 0.040), (-0.118, 0.028, 0.040), 0.015)
    k.egg("swab", "case", "cherry", SWAB, "y", [(0.012, -0.142, 0.038, 0.024), (0.020, -0.141, 0.046, 0.029), (0.030, -0.143, 0.036, 0.020)], cz=0.094)
    k.bar("upper-cork-top", "upper-joint", "shade", CORK, (-0.182, 0.02625, UPPER), (-0.170, 0.02625, UPPER), 0.0135)
    k.bar("lower-cork", "lower-joint", "shade", CORK, (0.040, 0.0292, LOWER), (0.053, 0.0292, LOWER), 0.0135)
    k.box("reed", "mouthpiece", "sunflower", REED, 0.066, 0.0100, UPPER, 0.030, 0.0045, 0.0110)
    beak(k, [(0.035, 0.0185, 0.0050, 0.0110), (0.050, 0.0215, 0.0100, 0.0145), (0.072, 0.0262, 0.0165, 0.0175), (0.104, 0.0268, 0.0185, 0.0185), (0.113, 0.0268, 0.0160, 0.0160), (0.122, 0.0268, 0.0125, 0.0125)])
    k.egg("ligature", "mouthpiece", "cream", SILVER, "x", [(0.063, 0.0250, 0.0165, 0.0180), (0.067, 0.0255, 0.0185, 0.0195), (0.086, 0.0265, 0.0195, 0.0205), (0.090, 0.0266, 0.0175, 0.0185)], cz=UPPER)
    turned(k, "barrel-body", "barrel", "ink", WOOD, 0.0298, UPPER, [(0.134, 0.0185), (0.142, 0.0200), (0.152, 0.0195), (0.1665, 0.0220), (0.186, 0.0195), (0.199, 0.0185)])
    turned(k, "barrel-ring", "barrel", "cream", SILVER, 0.0298, UPPER, [(0.1350, 0.0195), (0.1380, 0.0215), (0.1490, 0.0215), (0.1520, 0.0195)])
    turned(k, "upper-body", "upper-joint", "ink", WOOD, 0.02625, UPPER, [(-0.178, 0.0185), (-0.170, 0.0205), (-0.158, 0.0185), (-0.010, 0.0185), (0.001, 0.0205), (0.007, 0.0185)])
    k.bead("ring-1", "upper-joint", "cream", SILVER, (-0.068, 0.0455, UPPER), (0.0145, 0.0060, 0.0135))
    k.bar("worn-csharp-touch", "upper-joint", "sunflower", BARE, (-0.034, 0.0420, -0.0190), (-0.018, 0.0430, -0.0210), 0.0105, 0.0090)
    k.bar("register-lever", "register-key", "cream", SILVER, (-0.150, 0.0080, UPPER), (-0.100, 0.0080, UPPER), 0.0080, 0.0060)
    k.bead("worn-register-touch", "register-key", "sunflower", BARE, (-0.078, 0.0080, UPPER), (0.0190, 0.0065, 0.0130))
    k.bar("throat-a-lever", "a-key", "cream", SILVER, (-0.138, 0.0460, UPPER), (-0.110, 0.0460, UPPER), 0.0140, 0.0125)
    turned(k, "lower-body", "lower-joint", "ink", WOOD, 0.0292, LOWER, [(-0.190, 0.0195), (-0.172, 0.0195), (-0.160, 0.0185), (0.028, 0.0185), (0.039, 0.0208), (0.047, 0.0190)])
    turned(k, "lower-ring", "lower-joint", "cream", SILVER, 0.0292, LOWER, [(-0.1890, 0.0200), (-0.1865, 0.0220), (-0.1755, 0.0220), (-0.1730, 0.0200)])
    k.bead("worn-lh-touch", "lower-joint", "sunflower", BARE, (-0.156, 0.0420, -0.0870), (0.0190, 0.0100, 0.0110))
    for tag, x in (("3", -0.124), ("5", -0.090)):
        k.bead("ring-" + tag, "lower-joint", "cream", SILVER, (x, 0.0485, -0.1060), (0.0145, 0.0060, 0.0140))
    k.bar("worn-rh-touch", "lower-joint", "sunflower", BARE, (-0.060, 0.0430, -0.1160), (-0.050, 0.0430, -0.1160), 0.0110)
    for tag, x in (("fsharp", -0.018), ("f", 0.016)):
        k.bead("cup-" + tag, "lower-joint", "cream", SILVER, (x, 0.0495, -0.1030), (0.0155, 0.0075, 0.0150))
    k.bend("thumb-rest", "lower-joint", "cream", SILVER, [(-0.132, 0.0120, LOWER, 0.0070), (-0.114, 0.0105, LOWER, 0.0080), (-0.104, 0.0075, LOWER, 0.0070)])
    funnel(k, "bell-lining", "shade", [(0.1575, 0.0180), (0.180, 0.0286), (0.1945, 0.0385)], [(0.1575, 0.0130), (0.180, 0.0270), (0.1945, 0.0368)])
    k.bead("bell-throat", "bell", "ink", WOOD, (0.160, 0.052, BELL), (0.0020, 0.0165, 0.0165))
    funnel(k, "bell-body", "ink", [(0.094, 0.0195), (0.125, 0.0195), (0.152, 0.0235), (0.176, 0.0335), (0.189, 0.0420), (0.195, 0.0440), (0.1965, 0.0420)], [(0.094, 0.0), (0.157, 0.0), (0.157, 0.0185), (0.180, 0.0293), (0.1960, 0.0398)])
    turned(k, "bell-ring", "bell", "cream", SILVER, 0.052, BELL, [(0.0950, 0.0205), (0.0980, 0.0230), (0.1090, 0.0230), (0.1120, 0.0205)])
    return (
        text("The toy: the open cocoa box with blue plush, in it the four black pipes with fewer and fatter cream buttons, the green beak, the black flower over the rim, and the two long imprints of the missing clarinet.", "Das Spielzeug: die offene kakaobraune Kiste mit blauem Plüsch, darin die vier schwarzen Rohre mit weniger und dickeren cremeweißen Knöpfen, der grüne Schnabel, die schwarze Blüte über dem Rand und die zwei langen Abdrücke der fehlenden Klarinette."),
        text("Joints 37 mm thick with ends of 41 mm, barrel 44 mm, bell 88 mm, buttons 29 to 31 mm, rings 11 mm wide, handle 26 mm with a tape bulge of 36 mm, latches 42 mm, case walls 18 mm. Pen 0.045 (0.11 mm contour).", "Teilstücke 37 mm dick mit Enden von 41 mm, Birne 44 mm, Becher 88 mm, Knöpfe 29 bis 31 mm, Ringe 11 mm breit, Griff 26 mm mit einer Bandwulst von 36 mm, Schlösser 42 mm, Etuiwände 18 mm. Stift 0,045 (0,11 mm Kontur)."),
        text("One finger ring stands for two on the upper joint and two for three on the lower joint, two large cups for three; the case keeps its four walls and three ridges, the bell its funnel. Traces of use: the yellow bare touches, the green beak, dark corks, handle tape, one long scuff, the sticker ghost, the label, two imprints.", "Eine Brille steht am Oberstück für zwei, am Unterstück zwei für drei, zwei große Deckel für drei; das Etui behält vier Wände und drei Stege, der Becher seinen Trichter. Gebrauchsspuren: die gelben blanken Drücker, der grüne Schnabel, dunkle Korken, Griffband, eine lange Schürfstelle, der Aufkleberschatten, das Etikett, zwei Abdrücke."),
        text("Hinges and hasps, second barrel ring, small cups, trill and little-finger lever, holes in the rings, tooth marks, thumb polish, corner and end scuffs, sticker scrap, cap of the grease tube.", "Scharniere und Haspen, zweiter Birnenring, kleine Deckel, Triller- und Kleinfingerhebel, Löcher in den Brillen, Zahnspuren, Daumenpolitur, Schürfstellen an Ecken und Ende, Aufkleberfetzen, Kappe der Fetthülse."),
    )


def pictogram(k):
    k.pen = 0.04
    k.egg("bottom", "case", "shade", SHELL, "y", [(0.0, 0.0, 0.2060, 0.1385), (0.003, 0.0, 0.2085, 0.1410), (0.014, 0.0, 0.2085, 0.1410)], exponent=16)
    k.box("pad", "case", "sky", PLUSH, 0.0, 0.022, 0.0, 0.196, 0.006, 0.128)
    k.box("wall-back", "case", "shade", SHELL, 0.0, 0.031, 0.133, 0.2125, 0.031, 0.012)
    k.box("wall-left-end", "case", "shade", SHELL, -0.2005, 0.022, 0.0, 0.012, 0.022, 0.130)
    k.box("wall-right-end", "case", "shade", SHELL, 0.2005, 0.022, 0.0, 0.012, 0.022, 0.130)
    k.box("wall-front", "case", "shade", SHELL, 0.0, 0.022, -0.133, 0.2125, 0.022, 0.012)
    k.egg("pressed-lower", "case", "shade", PLUSH, "x", [(-0.050, 0.0285, 0.0015, 0.016), (-0.040, 0.0285, 0.0015, 0.023), (0.140, 0.0285, 0.0015, 0.021), (0.150, 0.0285, 0.0015, 0.014), (0.176, 0.0285, 0.0015, 0.013)], cz=0.070)
    imprint(k, "pressed-bb-mouthpiece", UPPER, [(0.035, 0.012), (0.060, 0.021), (0.134, 0.022), (0.1665, 0.0245), (0.199, 0.020)], 0.0285)
    imprint(k, "pressed-bb-upper", UPPER, [(-0.190, 0.014), (-0.176, 0.023), (-0.004, 0.023), (0.007, 0.016)], 0.0285)
    imprint(k, "pressed-bb-lower", LOWER, [(-0.190, 0.016), (-0.178, 0.023), (0.040, 0.023), (0.060, 0.014)], 0.0285)
    imprint(k, "pressed-bb-bell", BELL, [(0.094, 0.016), (0.110, 0.022), (0.135, 0.023), (0.172, 0.031), (0.1965, 0.036)], 0.0285)
    k.bend("handle", "case", "ink", LEATHER, [(-0.064, 0.024, -0.140, 0.012), (-0.050, 0.024, -0.158, 0.014), (0.050, 0.024, -0.158, 0.014), (0.064, 0.024, -0.140, 0.012)])
    k.bead("handle-tape", "case", "sunflower", TAPE, (-0.004, 0.024, -0.159), (0.036, 0.020, 0.018))
    k.bead("latch-1", "case", "cream", NICKEL, (-0.128, 0.024, -0.145), (0.030, 0.016, 0.005))
    slab(k, "lid-top", "shade", SHELL, 0.0, 0.425, 0.0405, -0.145, 0.0050, 0.145)
    slab(k, "lid-lining", "sky", PLUSH, 0.016, 0.409, 0.0335, -0.145, 0.0030, 0.128)
    slab(k, "lid-rim-back", "shade", SHELL, 0.0, 0.425, 0.019, -0.012, 0.019, 0.012)
    slab(k, "lid-rim-left-end", "shade", SHELL, 0.0, 0.030, 0.010, -0.145, 0.028, 0.130)
    slab(k, "lid-rim-right-end", "shade", SHELL, 0.395, 0.425, 0.010, -0.145, 0.028, 0.130)
    slab(k, "lid-rim-front", "shade", SHELL, 0.0, 0.425, 0.010, -0.275, 0.028, 0.015)
    slab(k, "inventory-label", "cream", PAPER, 0.245, 0.365, 0.0290, -0.175, 0.0020, 0.044)
    k.bead("cork-grease-tube", "cork-grease", "cream", TUBE, (-0.150, 0.040, 0.034), (0.034, 0.016, 0.020))
    k.bead("swab", "case", "cherry", SWAB, (-0.136, 0.036, 0.090), (0.046, 0.015, 0.029))
    beak(k, [(0.035, 0.0335, 0.0085, 0.0145), (0.060, 0.0375, 0.0185, 0.0205), (0.105, 0.0388, 0.0225, 0.0225), (0.114, 0.0388, 0.0190, 0.0190), (0.122, 0.0388, 0.0125, 0.0125)])
    turned(k, "barrel-body", "barrel", "ink", WOOD, 0.0418, UPPER, [(0.134, 0.0215), (0.145, 0.0235), (0.1665, 0.0245), (0.188, 0.0235), (0.199, 0.0215)])
    turned(k, "barrel-ring", "barrel", "cream", SILVER, 0.0418, UPPER, [(0.1500, 0.0240), (0.1540, 0.0265), (0.1800, 0.0265), (0.1840, 0.0240)])
    turned(k, "upper-body", "upper-joint", "ink", WOOD, 0.03825, UPPER, [(-0.190, 0.0125), (-0.178, 0.0215), (-0.166, 0.0230), (-0.008, 0.0230), (0.007, 0.0210)])
    band(k, "ring-1", "upper-joint", "cream", SILVER, 0.03825, UPPER, -0.112, -0.052, 0.0230)
    band(k, "worn-csharp-touch", "upper-joint", "sunflower", BARE, 0.03825, UPPER, -0.046, 0.004, 0.0230)
    k.bead("worn-register-touch", "register-key", "sunflower", BARE, (-0.092, 0.0160, UPPER), (0.0400, 0.0070, 0.0170))
    k.bead("throat-a-lever", "a-key", "cream", SILVER, (-0.140, 0.0630, UPPER), (0.0270, 0.0110, 0.0200))
    turned(k, "lower-body", "lower-joint", "ink", WOOD, 0.0412, LOWER, [(-0.190, 0.0225), (-0.170, 0.0235), (0.030, 0.0235), (0.047, 0.0215), (0.060, 0.0125)])
    band(k, "ring-3", "lower-joint", "cream", SILVER, 0.0412, LOWER, -0.172, -0.102, 0.0235)
    band(k, "worn-rh-touch", "lower-joint", "sunflower", BARE, 0.0412, LOWER, -0.084, -0.034, 0.0235)
    band(k, "cup-f", "lower-joint", "cream", SILVER, 0.0412, LOWER, -0.016, 0.044, 0.0235)
    k.bead("thumb-rest", "lower-joint", "cream", SILVER, (-0.115, 0.0190, LOWER), (0.0240, 0.0070, 0.0160))
    funnel(k, "bell-lining", "shade", [(0.1695, 0.0210), (0.1945, 0.0325)], [(0.1695, 0.0100), (0.1945, 0.0305)], 0.064)
    funnel(k, "bell-body", "ink", [(0.094, 0.0215), (0.135, 0.0225), (0.172, 0.0310), (0.193, 0.0380), (0.1965, 0.0360)], [(0.094, 0.0), (0.169, 0.0), (0.169, 0.0215), (0.1960, 0.0335)], 0.064)
    turned(k, "bell-ring", "bell", "cream", SILVER, 0.064, BELL, [(0.0960, 0.0225), (0.1000, 0.0265), (0.1260, 0.0265), (0.1300, 0.0225)])
    return (
        text("The pictogram: a shallow cocoa dish under a deep lid with a blue ground; two black sausages with cream and yellow bands, a green stub and a black funnel lie proud of the low front rim, and behind them is the long imprint of the clarinet that is gone.", "Das Piktogramm: eine flache kakaobraune Schale unter einem tiefen Deckel mit blauem Grund; zwei schwarze Würste mit cremeweißen und gelben Binden, ein grüner Stummel und ein schwarzer Trichter ragen über den niedrigen vorderen Rand, dahinter der lange Abdruck der Klarinette, die fehlt."),
        text("Joints 46 mm thick (1.5 times), barrel 49 mm, bell 76 mm so that it stays under the closed lid, cream and yellow bands 50 to 70 mm wide and 59 mm thick round the joints, one cream button of 54 by 40 mm for the A key, cream rings 34 mm wide, handle 28 mm with a tape ball of 72 by 40 mm. The front and end walls are 44 mm high instead of 62 mm and the lid is 56 mm deep instead of 38 mm, the plush lies 10 mm higher and every part 12 mm higher, all by the same amount so that the assembled rod stays straight: the parts stand 20 mm proud of the rim, because a 20 mm contour hides whatever lies below it. Pen 0.04 (0.1 mm contour).", "Teilstücke 46 mm dick (1,5-fach), Birne 49 mm, Becher 76 mm, damit er unter dem geschlossenen Deckel bleibt, cremeweiße und gelbe Binden, 50 bis 70 mm breit und 59 mm dick, um die Teilstücke, ein cremeweißer Knopf von 54 auf 40 mm für die A-Klappe, cremeweiße Ringe 34 mm breit, Griff 28 mm mit einer Bandkugel von 72 auf 40 mm. Vorder- und Stirnwände sind 44 mm hoch statt 62 mm und der Deckel ist 56 mm tief statt 38 mm, der Plüsch liegt 10 mm höher und jedes Teil 12 mm höher, alle um dasselbe Maß, damit der zusammengesteckte Stab gerade bleibt: Die Teile stehen 20 mm über den Rand, weil eine Kontur von 20 mm verdeckt, was darunter liegt. Stift 0,04 (0,1 mm Kontur)."),
        text("The keywork is a few bands round each joint, cream for silver and yellow where the fingers wore it bare, so that it shows from every side; the tenons are the tapered ends of the bodies. The case keeps four walls and stays hollow, the bell keeps its funnel. One latch, no ridges. Traces of use: yellow bands, handle tape, label, the imprint of the missing clarinet and the four recesses of the one that is left.", "Die Mechanik ist eine Folge von Binden um jedes Teilstück, cremeweiß für Silber und gelb, wo die Finger sie blank gerieben haben, damit sie von jeder Seite zu sehen ist; die Zapfen sind die verjüngten Enden der Körper. Das Etui behält vier Wände und bleibt hohl, der Becher behält seinen Trichter. Ein Schloss, keine Stege. Gebrauchsspuren: gelbe Binden, Griffband, Etikett, der Abdruck der fehlenden Klarinette und die vier Mulden der verbliebenen."),
        text("Reed, ligature, corks, trill lever, ink holes, second latch, second large cup, scuffed edge, sticker ghost, plush ridges, second imprint and every smaller part.", "Blatt, Blattschraube, Korken, Trillerhebel, schwarze Löcher, zweites Schloss, zweiter großer Deckel, abgestoßene Kante, Aufkleberschatten, Plüschstege, zweiter Abdruck und alle kleineren Teile."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("bottom", "case", "shade", SHELL, 0.0, 0.046, 0.0, 0.2125, 0.046, 0.145)
    k.box("pad", "case", "sky", PLUSH, 0.0, 0.095, 0.0, 0.198, 0.003, 0.131)
    k.bar("handle", "case", "ink", LEATHER, (-0.036, 0.046, -0.153), (0.036, 0.046, -0.153), 0.024)
    k.bead("handle-tape", "case", "sunflower", TAPE, (0.0, 0.046, -0.155), (0.055, 0.044, 0.026))
    slab(k, "lid-top", "shade", SHELL, 0.0, 0.425, 0.0125, -0.145, 0.0325, 0.147)
    slab(k, "lid-lining", "sky", PLUSH, 0.030, 0.395, -0.0220, -0.145, 0.0040, 0.125)
    slab(k, "inventory-label", "cream", PAPER, 0.270, 0.395, -0.0280, -0.215, 0.0030, 0.055)
    k.bead("cork-grease-tube", "cork-grease", "cream", TUBE, (-0.132, 0.097, 0.056), (0.050, 0.008, 0.036))
    beak(k, [(0.032, 0.0620, 0.0220, 0.0280), (0.056, 0.0658, 0.0340, 0.0400), (0.106, 0.0658, 0.0360, 0.0420), (0.122, 0.0658, 0.0280, 0.0300)])
    turned(k, "barrel-body", "barrel", "ink", WOOD, 0.0688, UPPER, [(0.130, 0.0260), (0.142, 0.0340), (0.190, 0.0340), (0.203, 0.0260)])
    turned(k, "upper-body", "upper-joint", "ink", WOOD, 0.06525, UPPER, [(-0.182, 0.0220), (-0.166, 0.0270), (-0.008, 0.0270), (0.007, 0.0220)])
    k.bead("worn-csharp-touch", "upper-joint", "sunflower", BARE, (-0.036, 0.0970, -0.0125), (0.0480, 0.0100, 0.0475))
    k.bead("throat-a-lever", "a-key", "cream", SILVER, (-0.135, 0.0970, -0.0125), (0.0500, 0.0100, 0.0475))
    k.bead("worn-register-touch", "register-key", "sunflower", BARE, (-0.092, 0.0400, UPPER), (0.0480, 0.0100, 0.0270))
    turned(k, "lower-body", "lower-joint", "ink", WOOD, 0.0682, LOWER, [(-0.190, 0.0220), (-0.172, 0.0270), (0.032, 0.0270), (0.049, 0.0220)])
    k.bead("ring-3", "lower-joint", "cream", SILVER, (-0.125, 0.0970, -0.1000), (0.0580, 0.0100, 0.0450))
    k.bead("cup-f", "lower-joint", "cream", SILVER, (-0.008, 0.0970, -0.1000), (0.0580, 0.0100, 0.0450))
    k.egg("bell-body", "bell", "ink", WOOD, "x", [(0.092, 0.0800, 0.0240, 0.0270), (0.140, 0.0800, 0.0260, 0.0340), (0.180, 0.0800, 0.0270, 0.0460), (0.196, 0.0800, 0.0270, 0.0480)], cz=BELL)
    return (
        text("The confetti: a cocoa block with its lid up, a blue field in the lid with a cream label in its corner, on the block a blue field with fat cream and yellow buttons, a green stub, two black lumps and a yellow ball on the handle.", "Das Konfetti: ein kakaobrauner Block mit aufgestelltem Deckel, im Deckel ein blaues Feld mit einem cremeweißen Etikett in der Ecke, auf dem Block ein blaues Feld mit dicken cremeweißen und gelben Knöpfen, ein grüner Stummel, zwei schwarze Klumpen und eine gelbe Kugel am Griff."),
        text("Every pipe 54 mm thick (1.8 times) on an axis lifted by 39 mm, all by the same amount so that the assembled rod stays straight; the bell alone sits 11 mm below that axis and is 96 by 54 mm, so that it stays under the closed lid. Buttons 96 to 116 mm long and 90 to 95 mm wide, beak 84 mm, barrel 68 mm, handle 48 mm with a tape ball of 110 by 88 mm, label 125 by 110 mm, block 92 mm high instead of 62 mm, lid 65 mm thick with a frame of 30 mm, so that the 0.1 mm contour (50 mm in reality) leaves blue, cocoa and every button standing.", "Jedes Rohr 54 mm dick (1,8-fach) auf einer um 39 mm gehobenen Achse, alle um dasselbe Maß, damit der zusammengesteckte Stab gerade bleibt; nur der Becher sitzt 11 mm unter dieser Achse und misst 96 auf 54 mm, damit er unter dem geschlossenen Deckel bleibt. Knöpfe 96 bis 116 mm lang und 90 bis 95 mm breit, Schnabel 84 mm, Birne 68 mm, Griff 48 mm mit einer Bandkugel von 110 auf 88 mm, Etikett 125 auf 110 mm, Block 92 mm hoch statt 62 mm, Deckel 65 mm dick mit einem Rahmen von 30 mm, damit die 0,1-mm-Kontur (50 mm in Wirklichkeit) Blau, Kakaobraun und jeden Knopf stehen lässt."),
        text("The case is one block with the plush as a field on top, the lid one slab with its lining. The two joints lie sunk in the block under the plush and show only their buttons, two per joint, one of them on a key bone that moves; beak, barrel and bell stand out of the field. The label sits in the corner of the lining, so that its contour joins the frame. Traces of use that survive: the yellow handle tape, the yellow bare touches, the dealer's label.", "Das Etui ist ein Block mit dem Plüsch als Feld obenauf, der Deckel eine Platte mit Futter. Die zwei Teilstücke liegen unter dem Plüsch im Block versenkt und zeigen nur ihre Knöpfe, zwei pro Teilstück, einer davon auf einem Klappenknochen, der sich bewegt; Schnabel, Birne und Becher ragen aus dem Feld. Das Etikett sitzt in der Ecke des Futters, damit seine Kontur mit dem Rahmen verschmilzt. Gebrauchsspuren, die bleiben: das gelbe Griffband, die gelben blanken Drücker, das Händleretikett."),
        text("Walls and hollow of the case, latches, sticker ghost, imprints, swab, the hollow of the bell, ligature, rings, thumb rest and every smaller part.", "Wände und Höhlung des Etuis, Schlösser, Aufkleberschatten, Abdrücke, Wischer, Höhlung des Bechers, Blattschraube, Ringe, Daumenhalter und alle kleineren Teile."),
    )


def order(k):
    """🥞 Paint order that holds in the case, at the lips and under the closed lid: the tenons before the sockets that swallow them, the front of the case and the free edge of the lid over everything, the bottom over what lies on it when the case hangs from the hand, the instrument from mouthpiece to bell in the front view."""
    bone = {solid["id"]: solid["bone"] for solid in k.solids}
    place = lambda id, **views: k.near[id].update({view: at - {"e": -k.centre[id][2], "f": k.centre[id][0], "p": k.centre[id][1]}[view] for view, at in views.items()})
    played = [id for part in PARTS for id in bone if bone[id] == part]
    under = {"reed", "thumb-ring", "polished-thumb-wood", "thumb-rest"} | {id for id in bone if bone[id] == "register-key"}
    played = [id for id in played if "cork" in id] + [id for id in played if id in under] + [id for id in played if "cork" not in id and id not in under]
    for i, id in enumerate(played):
        place(id, f=-0.19 + 0.001 * i)
    for id in bone:
        if "cork" in id and bone[id] != "cork-grease":
            place(id, e=0.02, p=0.0195)
        elif bone[id] == "bell":
            place(id, e=0.112 + 0.001 * (id == "bell-body") + 0.002 * (id == "bell-ring"))
    for i, id in enumerate(id for id in FRONT if id in bone):
        place(id, p=0.075 + 0.001 * i, e=0.150 + 0.001 * i)
    for i, id in enumerate(id for id in ("lid-rim-front", "hasp-1", "hasp-2") if id in bone):
        place(id, e=0.170 + 0.001 * i)
    for id in ("bell-lining", "bell-throat"):
        if id in bone:
            place(id, f=-0.100 + 0.001 * (id == "bell-throat"))
    place("bottom", e=0.149, f=0.195)
    k.near["inventory-label"] = {"e": 0.06, "p": 0.06}
    if k.scale == "500":
        for i, id in enumerate(("mouthpiece-body", "barrel-body", "bell-body", "throat-a-lever", "worn-csharp-touch", "cork-grease-tube", "ring-3", "cup-f")):
            place(id, p=0.100 + 0.001 * i)


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    order(k)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
