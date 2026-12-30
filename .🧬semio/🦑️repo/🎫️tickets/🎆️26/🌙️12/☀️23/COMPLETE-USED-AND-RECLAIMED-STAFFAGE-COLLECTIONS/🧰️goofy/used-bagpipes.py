"""🎒 Goofy used Highland bagpipes: every number placed by hand (pipes in the frame of their bone: along towards the bell, normal, radius; bag in the frame of `bag`: ahead towards the neck, up towards the arm side, aside towards the fringe).

Usage: python3 used-bagpipes.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-bagpipes.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from board import LIMB
from c_kit import n
from objects_board import Board, text

SLUG = "🪑️objects/used-bagpipes"
COVER, BARE, HIDE, WOOD, NICKEL, IVORY, CORD, PLASTIC = "tartan-cover", "tartan-worn", "leather", "blackwood", "nickel-silver", "imitation-ivory", "cord-wool", "plastic-black"
STOCK, PIPE, RING, CAP, MOUTH = dict(e=-1.5, f=-0.5, p=-0.02), dict(e=-1.5, f=-0.5, p=0.05), dict(p=0.10), dict(f=0.2, p=0.12), dict(f=0.1, p=0.14)


def turned(k, id, bone, sw, mat, rows, v=0.0, near=None):
    """🏺 A turned part along its bone, its axis raised by `v`: rows of (along, radius)."""
    k.own(id, bone, sw, mat, [(a, v, r, r) for a, r in rows], near=dict(near or {}))


def ring(k, id, bone, sw, mat, a, b, r, v=0.0, near=RING):
    """💍 A fat ring with round shoulders between two places along its bone."""
    e = (b - a) * 0.22
    turned(k, id, bone, sw, mat, [(a, r * 0.84), (a + e, r), (b - e, r), (b, r * 0.84)], v, near)


def cup(k, id, bone, sw, mat, outer, inner, v, near):
    """🌺 A hollow turned part: outer and inner skin as rows of (along, radius); the drawing is the outer skin."""
    k.solid(id, "revolve", bone, sw, mat, "body", {"profile": [[a, r] for a, r in outer + inner[::-1] + outer[:1]], "axis": [1, 0, 0], "origin": [0, v, 0]})
    k._both(id, bone, sw, mat, "body", [{"at": [n(a), n(v), 0.0], "rx": n(r), "ry": n(r), "rotation": LIMB} for a, r in outer], k.world(bone, ((outer[0][0] + outer[-1][0]) / 2, v, 0.0)), dict(near), solid=False)


def mouth(k, id, bone, skin, end, r, v):
    """👄 The cocoa lining of a bell: its skin as rows of (along, radius) from the floor to the rim, drawn as the disc the eye sees in the opening."""
    k.solid(id, "revolve", bone, "shade", WOOD, "body", {"profile": [[a, s] for a, s in [(skin[0][0], 0.001)] + skin + [(a, s - 0.003) for a, s in skin[:0:-1]] + [(skin[0][0] + 0.004, 0.001), (skin[0][0], 0.001)]], "axis": [1, 0, 0], "origin": [0, v, 0]})
    k._both(id, bone, "shade", WOOD, "body", [{"at": [n(a), n(v), 0.0], "rx": n(r), "ry": n(r), "rotation": LIMB} for a in (end - 0.001, end)], k.world(bone, (end, v, 0.0)), dict(MOUTH), solid=False)


def sack(k, id, bone, sw, mat, rows, near, x=-0.030, turn=1):
    """🎈 One part of the bag: rows of (ahead, aside, [lift,] half depth, half width) in the frame of its bone; `turn` mirrors the lift for the body side. All parts are painted from one middle, the core last, so that the empty bag shows one contour."""
    sections = [{"at": [n(a), n(0.0005 + turn * sum(lift)), n(c)], "rx": n(d), "ry": n(w), "exponent": 2.4, "rotation": LIMB} for a, c, *lift, d, w in rows]
    k._both(id, bone, sw, mat, "body", sections, k.world("bag", (x, 0.0005, 0.0)), dict(near))


def lobes(k, rows):
    """🍋 The two halves the air carries out of the core, 55 mm each: fat in the middle, their ends tucked into the far side of the core, so that they still stand in it when the bag is blown and the bag keeps one round outline."""
    for side, turn in (("outer", 1), ("inner", -1)):
        sack(k, f"lobe-{side}", f"cheek-{side}", "cherry", COVER, rows, under(2), turn=turn)


def under(step, f=0.0):
    """🥞 The paint order of a part `step` places below the core of the bag."""
    return dict(e=-0.002 * step, f=f - 0.002 * step, p=-0.002 * step)


def band(k, tag, x, half, core, lobe, aside=0.0):
    """🧣 One tartan stripe round the bag at `x`: half depth and half width on the core and on both lobes."""
    sack(k, f"stripe-{tag}", "bag", "grass", COVER, [(x - half, aside, *core), (x + half, aside, *core)], dict(e=0.01, f=-1.0, p=0.01), x)
    for side in ("outer", "inner"):
        sack(k, f"stripe-{tag}-{side}", f"cheek-{side}", "grass", COVER, [(x - half, aside, *lobe), (x + half, aside, *lobe)], under(1, -1.0), x)


def character(k):
    k.pen = 0.055
    sack(k, "bag", "bag", "cherry", COVER, [(-0.310, 0.0, 0.020, 0.034), (-0.304, 0.0, 0.0295, 0.060), (-0.292, 0.0, 0.0330, 0.086), (-0.270, 0.0, 0.0360, 0.104), (-0.235, 0.0, 0.0385, 0.117), (-0.160, 0.0, 0.0395, 0.127), (-0.060, 0.0, 0.0395, 0.128), (0.030, 0.004, 0.0395, 0.117), (0.095, 0.018, 0.039, 0.097), (0.150, 0.036, 0.038, 0.074), (0.195, 0.058, 0.0355, 0.052), (0.215, 0.072, 0.030, 0.038)], {})
    lobes(k, [(-0.300, 0.0, -0.0240, 0.0025, 0.030), (-0.292, 0.0, -0.0180, 0.0130, 0.066), (-0.278, 0.0, -0.0115, 0.0215, 0.084), (-0.258, 0.0, -0.0057, 0.0293, 0.098), (-0.230, 0.0, -0.0012, 0.0352, 0.108), (-0.207, 0.0, 0.0, 0.0373, 0.114), (-0.160, 0.0, 0.0, 0.0375, 0.120), (-0.060, 0.0, 0.0, 0.0375, 0.121), (0.030, 0.004, 0.0, 0.0375, 0.109), (0.095, 0.018, -0.0080, 0.0290, 0.086), (0.150, 0.036, -0.0180, 0.0180, 0.060), (0.175, 0.048, -0.0235, 0.0105, 0.040), (0.185, 0.053, -0.0285, 0.0030, 0.028)])
    k.own_bend("neck", "bag", "cherry", COVER, [(0.120, 0.0, 0.026, 0.033), (0.180, 0.0, 0.054, 0.038), (0.222, 0.0, 0.092, 0.0385), (0.246, 0.0, 0.132, 0.036), (0.256, 0.0, 0.158, 0.033)])
    k.own_bend("neck-collar", "bag", "shade", HIDE, [(0.2525, 0.0, 0.146, 0.0365), (0.2575, 0.0, 0.158, 0.0375), (0.2640, 0.0, 0.174, 0.033)], near=dict(e=0.3, f=0.1, p=0.01))
    band(k, "tail", -0.195, 0.011, (0.0405, 0.1245), (0.0385, 0.1185))
    band(k, "middle", -0.090, 0.011, (0.0405, 0.1295), (0.0385, 0.1225))
    band(k, "neck", 0.015, 0.011, (0.0405, 0.1210), (0.0385, 0.1135), 0.003)
    k.bead("worn-patch", "cheek-outer", "cream", BARE, (-0.110, 0.0810, 0.212), (0.074, 0.0032, 0.042), near=dict(e=0.02, f=-1.0, p=0.02))
    for tag, x, z in (("1", -0.232, 0.150), ("2", -0.200, 0.157), ("3", -0.168, 0.154), ("4", -0.136, 0.158), ("5", -0.042, 0.157), ("6", -0.010, 0.153), ("7", 0.022, 0.157), ("8", 0.054, 0.150)):
        k.own_rope("fringe-" + tag, "bag", "sunflower", COVER, (x, -0.0285, 0.090), (x, -0.0285, z), 0.0115)

    turned(k, "chanter-stock", "chanter", "ink", WOOD, [(-0.040, 0.0180), (0.030, 0.0195)], near=STOCK)
    turned(k, "chanter-body", "chanter", "ink", WOOD, [(0.046, 0.0170), (0.058, 0.0215), (0.072, 0.0215), (0.092, 0.0145), (0.360, 0.0175), (0.392, 0.0230), (0.406, 0.0290)], near=STOCK)
    ring(k, "chanter-ferrule", "chanter", "sky", NICKEL, 0.022, 0.050, 0.0255, near=dict(p=0.01))
    cup(k, "chanter-sole", "chanter", "cream", IVORY, [(0.400, 0.0330), (0.404, 0.0370), (0.416, 0.0370), (0.420, 0.0340)], [(0.400, 0.0120), (0.420, 0.0120)], 0.007, dict(f=0.2))
    k.own_bead("chanter-mouth", "chanter", "ink", WOOD, (0.4195, 0.007, 0.0), (0.0012, 0.0120, 0.0120), near=dict(f=0.3))
    for i, a in enumerate((0.140, 0.170, 0.200, 0.230, 0.266, 0.296, 0.326)):
        k.own_bead(f"finger-hole-{i + 1}", "chanter", "cream", WOOD, (a, 0.0148 + 0.0003 * i, 0.0), (0.0070, 0.0040, 0.0085), near=dict(f=-1.0))
    for i, (a, r) in enumerate(((0.155, 0.0170), (0.185, 0.0173), (0.215, 0.0177), (0.248, 0.0180), (0.281, 0.0184), (0.311, 0.0187))):
        ring(k, f"worn-ring-{i + 1}", "chanter", "shade", WOOD, a - 0.0075, a + 0.0075, r, near=dict(p=0.01))
    k.own_bead("thumb-hole", "chanter", "cream", WOOD, (0.122, -0.0142, 0.0), (0.0070, 0.0040, 0.0085), near=dict(p=-0.05))

    turned(k, "blowpipe-stock", "blowpipe", "ink", WOOD, [(0.005, 0.0180), (0.092, 0.0195)], near=STOCK)
    turned(k, "blowpipe-tube", "blowpipe", "ink", WOOD, [(0.092, 0.0140), (0.200, 0.0140), (0.335, 0.0135)], 0.003, PIPE)
    ring(k, "blowpipe-ferrule", "blowpipe", "sky", NICKEL, 0.084, 0.112, 0.0250)
    ring(k, "blowpipe-mount", "blowpipe", "cream", IVORY, 0.110, 0.142, 0.0290)
    ring(k, "blowpipe-tape", "blowpipe", "grass", PLASTIC, 0.172, 0.224, 0.0190, 0.001)
    ring(k, "blowpipe-tip", "blowpipe", "sky", NICKEL, 0.312, 0.338, 0.0180, 0.007)
    turned(k, "mouthpiece", "blowpipe", "shade", PLASTIC, [(0.336, 0.0125), (0.352, 0.0145), (0.376, 0.0105), (0.386, 0.0125), (0.391, 0.0095)], 0.006, RING)

    for b in ("drones", "tenor-outer"):
        t = b + "-top"
        turned(k, f"{b}-stock", b, "ink", WOOD, [(0.008, 0.0180), (0.092, 0.0195)], near=STOCK)
        turned(k, f"{b}-bottom", b, "ink", WOOD, [(0.120, 0.0165), (0.150, 0.0145), (0.268, 0.0145)], near=PIPE)
        turned(k, f"{b}-pin", b, "shade", WOOD, [(0.266, 0.0115), (0.335, 0.0115)], near=PIPE)
        ring(k, f"{b}-ferrule", b, "sky", NICKEL, 0.084, 0.112, 0.0250)
        ring(k, f"{b}-mount", b, "cream", IVORY, 0.110, 0.142, 0.0290)
        ring(k, f"{b}-waist", b, "sky", NICKEL, 0.250, 0.276, 0.0195)
        turned(k, f"{b}-joint", t, "ink", WOOD, [(0.040, 0.0155), (0.110, 0.0145), (0.160, 0.0165)], near=PIPE)
        ring(k, f"{b}-top-ferrule", t, "sky", NICKEL, 0.000, 0.024, 0.0215)
        ring(k, f"{b}-top-mount", t, "cream", IVORY, 0.022, 0.052, 0.0290)
        ring(k, f"{b}-knot", t, "sunflower", CORD, 0.051, 0.070, 0.0235)
    cup(k, "drones-bell", "drones-top", "ink", WOOD, [(0.150, 0.0160), (0.180, 0.0215), (0.204, 0.0310), (0.216, 0.0340)], [(0.150, 0.0050), (0.180, 0.0130), (0.216, 0.0240)], 0.006, PIPE)
    cup(k, "drones-cap", "drones-top", "cream", IVORY, [(0.208, 0.0320), (0.213, 0.0360), (0.227, 0.0360), (0.232, 0.0330)], [(0.208, 0.0240), (0.232, 0.0240)], 0.006, CAP)
    mouth(k, "drones-mouth", "drones-top", [(0.186, 0.0120), (0.210, 0.0238), (0.231, 0.0238)], 0.2325, 0.0230, 0.006)
    cup(k, "tenor-outer-bell", "tenor-outer-top", "ink", WOOD, [(0.150, 0.0160), (0.180, 0.0215), (0.206, 0.0320), (0.217, 0.0345), (0.222, 0.0325)], [(0.150, 0.0050), (0.180, 0.0130), (0.222, 0.0240)], 0.005, PIPE)
    mouth(k, "tenor-outer-mouth", "tenor-outer-top", [(0.186, 0.0140), (0.204, 0.0190), (0.2205, 0.0235)], 0.2225, 0.0230, 0.005)

    turned(k, "bass-stock", "bass", "ink", WOOD, [(0.012, 0.0180), (0.102, 0.0195)], near=STOCK)
    turned(k, "bass-bottom", "bass", "ink", WOOD, [(0.130, 0.0170), (0.165, 0.0150), (0.298, 0.0150)], near=PIPE)
    turned(k, "bass-pin", "bass", "shade", WOOD, [(0.296, 0.0115), (0.368, 0.0115)], near=PIPE)
    ring(k, "bass-ferrule", "bass", "sky", NICKEL, 0.094, 0.122, 0.0250)
    ring(k, "bass-mount", "bass", "cream", IVORY, 0.120, 0.153, 0.0290)
    ring(k, "bass-waist", "bass", "sky", NICKEL, 0.280, 0.306, 0.0200)
    turned(k, "bass-mid-joint", "bass-mid", "ink", WOOD, [(0.040, 0.0160), (0.120, 0.0150), (0.243, 0.0150)], near=PIPE)
    turned(k, "bass-mid-pin", "bass-mid", "shade", WOOD, [(0.241, 0.0115), (0.312, 0.0115)], near=PIPE)
    ring(k, "bass-mid-ferrule", "bass-mid", "sky", NICKEL, 0.000, 0.024, 0.0215)
    ring(k, "bass-mid-mount", "bass-mid", "cream", IVORY, 0.022, 0.052, 0.0290)
    ring(k, "bass-knot", "bass-mid", "sunflower", CORD, 0.051, 0.070, 0.0235)
    ring(k, "bass-mid-waist", "bass-mid", "sky", NICKEL, 0.225, 0.251, 0.0200)
    turned(k, "bass-joint", "bass-top", "ink", WOOD, [(0.040, 0.0160), (0.120, 0.0150), (0.212, 0.0170)], near=PIPE)
    ring(k, "bass-top-ferrule", "bass-top", "sky", NICKEL, 0.000, 0.024, 0.0215)
    ring(k, "bass-top-mount", "bass-top", "cream", IVORY, 0.022, 0.052, 0.0290)
    cup(k, "bass-bell", "bass-top", "ink", WOOD, [(0.200, 0.0165), (0.232, 0.0225), (0.262, 0.0330), (0.282, 0.0360)], [(0.200, 0.0050), (0.235, 0.0140), (0.282, 0.0255)], 0.008, PIPE)
    cup(k, "bass-cap", "bass-top", "cream", IVORY, [(0.273, 0.0340), (0.279, 0.0380), (0.294, 0.0380), (0.300, 0.0350)], [(0.273, 0.0255), (0.300, 0.0255)], 0.008, CAP)
    mouth(k, "bass-mouth", "bass-top", [(0.245, 0.0140), (0.276, 0.0253), (0.299, 0.0253)], 0.3005, 0.0245, 0.008)

    k.own_bend("cord-short", "drones", "sunflower", CORD, [(0.3520, 0.0, 0.1100, 0.0075), (0.3360, 0.0, 0.0900, 0.0075), (0.3270, 0.0, 0.0580, 0.0075), (0.3360, 0.0, 0.0270, 0.0075), (0.3550, 0.0, 0.0060, 0.0075)], near=dict(p=0.02))
    k.own_bend("cord-long", "drones", "sunflower", CORD, [(0.3550, 0.0, -0.0060, 0.0075), (0.3380, 0.0, -0.0280, 0.0075), (0.3340, 0.0, -0.0620, 0.0075), (0.3520, 0.0, -0.0980, 0.0075), (0.3800, 0.0, -0.1200, 0.0075)], near=dict(p=0.02))
    for tag, a, b, c in (("a", 0.200, 0.218, 0.300), ("b", 0.176, 0.194, 0.270)):
        k.own_rope(f"tassel-{tag}-cord", f"tassel-{tag}", "sunflower", CORD, (0.004, 0.0, 0.0), (a, 0.0, 0.0), 0.0075)
        turned(k, f"tassel-{tag}-skirt", f"tassel-{tag}", "grass", CORD, [(b - 0.012, 0.0090), (b, 0.0135), (c - 0.030, 0.0200), (c - 0.006, 0.0215), (c, 0.0190)], 0.0092)
        k.own_bead(f"tassel-{tag}-knot", f"tassel-{tag}", "sunflower", CORD, (a, 0.0030, 0.0), (0.0145, 0.0150, 0.0150), near=dict(p=0.03, f=0.05))
    return (
        text("A cherry bean of a bag with grass-green tartan stripes and a sunflower fringe, a swan neck, and five ink hoses full of cream and sky-blue rings; the three drones wear one yellow garland.", "Eine kirschrote Bohne von Sack mit grasgrünen Tartanstreifen und sonnengelben Fransen, ein Schwanenhals und fünf Tuscheschläuche voller cremeweißer und himmelblauer Ringe; die drei Bordune tragen eine gelbe Girlande."),
        text("Mounts 58 mm instead of 43 mm across, ferrules 50 mm instead of 38 mm, bells and caps 69 to 76 mm instead of 53 to 60 mm, sole 74 mm instead of 60 mm, tassels 43 mm instead of 24 mm, finger holes as cream dots of 14 mm, the worn rings between them as cocoa bands of 15 mm; the axes of bells and sole are raised by 5 to 8 mm, so that they lie on the shelf. Outer box within 1 %, height 84 mm instead of 80 mm with the patch.", "Zierringe 58 statt 43 mm dick, Zwingen 50 statt 38 mm, Becher und Kappen 69 bis 76 statt 53 bis 60 mm, Sohle 74 statt 60 mm, Quasten 43 statt 24 mm, Grifflöcher als cremeweiße Punkte von 14 mm, die Abriebringe dazwischen als kakaobraune Bänder von 15 mm; die Achsen der Becher und der Sohle liegen 5 bis 8 mm höher, damit sie auf dem Regal aufliegen. Hüllmaße auf 1 % genau, Höhe mit dem Fleck 84 statt 80 mm."),
        text("The sett is three fat stripes; the fringe is eight tongues with a gap where it is torn. The bag is a core and one lobe a side that the air carries out: blown, it is one round bean, and the core shows as a seam band between the lobes. Traces: bald cream patch on the arm side, torn fringe, missing cap of the outer tenor, green tape on the blowpipe, six worn cocoa rings between the finger holes.", "Das Karo sind drei dicke Streifen; die Fransen sind acht Zungen mit einer Lücke, wo sie abgerissen sind. Der Sack ist ein Kern mit einer Backe je Seite, die die Luft hinausträgt: geblasen ist er eine runde Bohne, und der Kern zeigt sich als Nahtband zwischen den Backen. Spuren: kahler cremeweißer Fleck auf der Armseite, zerrissene Fransen, fehlende Kappe der äußeren Tenorbordune, grünes Klebeband am Anblasrohr, sechs kakaobraune Abriebringe zwischen den Grifflöchern."),
        text("Combing, thin sett lines.", "Kammrillen, dünne Karolinien."),
    )


def toy(k):
    k.pen = 0.045
    sack(k, "bag", "bag", "cherry", COVER, [(-0.310, 0.0, 0.022, 0.040), (-0.300, 0.0, 0.031, 0.072), (-0.270, 0.0, 0.0365, 0.104), (-0.220, 0.0, 0.039, 0.120), (-0.090, 0.0, 0.0395, 0.129), (0.040, 0.006, 0.0395, 0.115), (0.130, 0.030, 0.038, 0.082), (0.210, 0.070, 0.031, 0.042)], {})
    lobes(k, [(-0.297, 0.0, -0.0255, 0.0025, 0.046), (-0.285, 0.0, -0.0172, 0.0142, 0.070), (-0.262, 0.0, -0.0080, 0.0270, 0.092), (-0.225, 0.0, -0.0012, 0.0352, 0.108), (-0.190, 0.0, 0.0, 0.0375, 0.115), (-0.090, 0.0, 0.0, 0.0375, 0.122), (0.035, 0.006, 0.0, 0.0375, 0.107), (0.100, 0.022, -0.0087, 0.0277, 0.082), (0.150, 0.040, -0.0185, 0.0155, 0.056), (0.172, 0.051, -0.0270, 0.0030, 0.034)])
    k.own_bend("neck", "bag", "cherry", COVER, [(0.130, 0.0, 0.030, 0.034), (0.200, 0.0, 0.070, 0.0385), (0.242, 0.0, 0.124, 0.037), (0.256, 0.0, 0.158, 0.033)])
    k.own_bend("neck-collar", "bag", "shade", HIDE, [(0.2490, 0.0, 0.140, 0.0365), (0.2570, 0.0, 0.158, 0.0380), (0.2650, 0.0, 0.178, 0.034)], near=dict(e=0.3, f=0.1, p=0.01))
    band(k, "tail", -0.170, 0.016, (0.0405, 0.1255), (0.0385, 0.1185))
    band(k, "neck", 0.015, 0.016, (0.0405, 0.1195), (0.0385, 0.1120), 0.005)
    k.bead("worn-patch", "cheek-outer", "cream", BARE, (-0.088, 0.0810, 0.212), (0.070, 0.0035, 0.050), near=dict(e=0.02, f=-1.0, p=0.02))
    for tag, x, z in (("1", -0.215, 0.148), ("2", -0.165, 0.153), ("3", -0.045, 0.153), ("4", 0.005, 0.149), ("5", 0.055, 0.153)):
        k.own_rope("fringe-" + tag, "bag", "sunflower", COVER, (x, -0.0240, 0.085), (x, -0.0240, z), 0.0160)

    turned(k, "chanter-body", "chanter", "ink", WOOD, [(-0.040, 0.0190), (0.040, 0.0200), (0.062, 0.0240), (0.092, 0.0170), (0.350, 0.0190), (0.390, 0.0270), (0.404, 0.0300)], near=STOCK)
    ring(k, "chanter-ferrule", "chanter", "sky", NICKEL, 0.018, 0.052, 0.0285, near=dict(p=0.01))
    ring(k, "chanter-sole", "chanter", "cream", IVORY, 0.390, 0.420, 0.0385, 0.0085, dict(f=0.2))
    for i, a in enumerate((0.150, 0.200, 0.250, 0.300)):
        k.own_bead(f"finger-hole-{i + 1}", "chanter", "cream", WOOD, (a, 0.0175 + 0.0004 * i, 0.0), (0.0130, 0.0045, 0.0125), near=dict(f=-1.0))

    turned(k, "blowpipe-tube", "blowpipe", "ink", WOOD, [(0.005, 0.0185), (0.115, 0.0190), (0.140, 0.0165), (0.340, 0.0165)], 0.0055, STOCK)
    ring(k, "blowpipe-mount", "blowpipe", "cream", IVORY, 0.100, 0.140, 0.0305, 0.001)
    ring(k, "blowpipe-tape", "blowpipe", "grass", PLASTIC, 0.176, 0.232, 0.0225, 0.003)
    turned(k, "mouthpiece", "blowpipe", "shade", PLASTIC, [(0.332, 0.0150), (0.350, 0.0175), (0.380, 0.0150), (0.391, 0.0120)], 0.011, RING)

    for b in ("drones", "tenor-outer"):
        t = b + "-top"
        turned(k, f"{b}-pipe", b, "ink", WOOD, [(0.008, 0.0190), (0.115, 0.0195), (0.140, 0.0170), (0.335, 0.0170)], near=STOCK)
        ring(k, f"{b}-ferrule", b, "sky", NICKEL, 0.074, 0.106, 0.0275)
        ring(k, f"{b}-mount", b, "cream", IVORY, 0.105, 0.143, 0.0305, 0.001)
        turned(k, f"{b}-joint", t, "ink", WOOD, [(0.034, 0.0175), (0.110, 0.0170), (0.155, 0.0185)], near=PIPE)
        ring(k, f"{b}-top-mount", t, "cream", IVORY, 0.002, 0.040, 0.0305, 0.001)
    cup(k, "drones-bell", "drones-top", "ink", WOOD, [(0.145, 0.0180), (0.180, 0.0260), (0.212, 0.0360)], [(0.145, 0.0050), (0.180, 0.0140), (0.212, 0.0250)], 0.008, PIPE)
    cup(k, "drones-cap", "drones-top", "cream", IVORY, [(0.200, 0.0350), (0.206, 0.0385), (0.226, 0.0385), (0.232, 0.0355)], [(0.200, 0.0250), (0.232, 0.0250)], 0.0085, CAP)
    mouth(k, "drones-mouth", "drones-top", [(0.182, 0.0130), (0.206, 0.0248), (0.231, 0.0248)], 0.2325, 0.0240, 0.0085)
    cup(k, "tenor-outer-bell", "tenor-outer-top", "ink", WOOD, [(0.145, 0.0180), (0.180, 0.0260), (0.212, 0.0375), (0.222, 0.0355)], [(0.145, 0.0050), (0.180, 0.0140), (0.222, 0.0255)], 0.0075, PIPE)
    mouth(k, "tenor-outer-mouth", "tenor-outer-top", [(0.186, 0.0150), (0.204, 0.0200), (0.2205, 0.0250)], 0.2225, 0.0245, 0.0075)

    turned(k, "bass-pipe", "bass", "ink", WOOD, [(0.012, 0.0190), (0.125, 0.0195), (0.150, 0.0170), (0.365, 0.0170)], near=STOCK)
    ring(k, "bass-ferrule", "bass", "sky", NICKEL, 0.084, 0.116, 0.0275)
    ring(k, "bass-mount", "bass", "cream", IVORY, 0.115, 0.153, 0.0305, 0.001)
    turned(k, "bass-mid-joint", "bass-mid", "ink", WOOD, [(0.034, 0.0175), (0.110, 0.0170), (0.310, 0.0170)], near=PIPE)
    ring(k, "bass-mid-mount", "bass-mid", "cream", IVORY, 0.002, 0.040, 0.0305, 0.001)
    turned(k, "bass-joint", "bass-top", "ink", WOOD, [(0.034, 0.0175), (0.110, 0.0170), (0.206, 0.0190)], near=PIPE)
    ring(k, "bass-top-mount", "bass-top", "cream", IVORY, 0.002, 0.040, 0.0305, 0.001)
    cup(k, "bass-bell", "bass-top", "ink", WOOD, [(0.196, 0.0185), (0.236, 0.0275), (0.276, 0.0380)], [(0.196, 0.0050), (0.236, 0.0150), (0.276, 0.0265)], 0.0095, PIPE)
    cup(k, "bass-cap", "bass-top", "cream", IVORY, [(0.266, 0.0365), (0.272, 0.0400), (0.293, 0.0400), (0.300, 0.0370)], [(0.266, 0.0265), (0.300, 0.0265)], 0.010, CAP)
    mouth(k, "bass-mouth", "bass-top", [(0.242, 0.0150), (0.272, 0.0263), (0.299, 0.0263)], 0.3005, 0.0255, 0.010)

    k.own_bend("cord", "drones", "sunflower", CORD, [(0.3570, 0.003, 0.1130, 0.0120), (0.3400, 0.003, 0.0580, 0.0120), (0.3580, 0.003, 0.0000, 0.0120), (0.3480, 0.003, -0.0600, 0.0120), (0.3830, 0.003, -0.1230, 0.0120)], near=dict(e=0.02, p=0.10))
    for tag, a, b, c in (("a", 0.205, 0.205, 0.300), ("b", 0.180, 0.180, 0.270)):
        k.own_rope(f"tassel-{tag}-cord", f"tassel-{tag}", "sunflower", CORD, (0.004, 0.0, 0.0), (a, 0.0, 0.0), 0.0120)
        turned(k, f"tassel-{tag}-skirt", f"tassel-{tag}", "grass", CORD, [(b - 0.008, 0.0130), (b + 0.012, 0.0190), (c - 0.022, 0.0250), (c - 0.006, 0.0250), (c, 0.0210)], 0.0128, dict(p=0.03))
    return (
        text("The toy: cherry bean with two green stripes and a bald cream patch, swan neck, ink pipes with cream rings, a yellow garland and two green tassels.", "Das Spielzeug: kirschrote Bohne mit zwei grünen Streifen und einem kahlen cremeweißen Fleck, Schwanenhals, Tuschepfeifen mit cremeweißen Ringen, eine gelbe Girlande und zwei grüne Quasten."),
        text("Pipes 33 to 39 mm instead of 24 to 33 mm thick, mounts 61 mm, bells and caps 75 to 80 mm, sole 77 mm, cord 24 mm instead of 8 mm; axes of bells, sole and mouthpiece raised by 7 to 11 mm. Outer box within 1 %, height 85 mm instead of 80 mm with the patch.", "Pfeifen 33 bis 39 statt 24 bis 33 mm dick, Zierringe 61 mm, Becher und Kappen 75 bis 80 mm, Sohle 77 mm, Kordel 24 statt 8 mm; Achsen der Becher, der Sohle und des Mundstücks 7 bis 11 mm höher. Hüllmaße auf 1 % genau, Höhe mit dem Fleck 85 statt 80 mm."),
        text("Stock, joint and tuning pin of a pipe are one hose per bone, mount and top ferrule one cream ring; one lobe a side, two stripes, five tongues of fringe with the torn gap, four of seven finger holes. All four traces stay.", "Stock, Rohr und Stimmzapfen einer Pfeife sind ein Schlauch je Knochen, Zierring und obere Zwinge ein cremeweißer Ring; eine Backe je Seite, zwei Streifen, fünf Fransenzungen mit der abgerissenen Lücke, vier von sieben Grifflöchern. Alle vier Spuren bleiben."),
        text("Middle ferrules, tuning pins, cord knots, thumb hole, hole in the sole, worn rings between the finger holes.", "Mittlere Zwingen, Stimmzapfen, Kordelknoten, Daumenloch, Loch in der Sohle, Abriebringe zwischen den Grifflöchern."),
    )


def pictogram(k):
    k.pen = 0.04
    sack(k, "bag", "bag", "cherry", COVER, [(-0.310, 0.0, 0.024, 0.046), (-0.296, 0.0, 0.0325, 0.080), (-0.255, 0.0, 0.0375, 0.108), (-0.110, 0.0, 0.0395, 0.130), (0.070, 0.012, 0.0395, 0.106), (0.205, 0.066, 0.033, 0.046)], {})
    lobes(k, [(-0.294, 0.0, -0.0260, 0.0030, 0.050), (-0.272, 0.0, -0.0110, 0.0220, 0.084), (-0.235, 0.0, -0.0012, 0.0342, 0.103), (-0.190, 0.0, 0.0, 0.0370, 0.112), (-0.060, 0.003, 0.0, 0.0375, 0.118), (0.050, 0.010, 0.0, 0.0373, 0.101), (0.115, 0.030, -0.0100, 0.0250, 0.072), (0.165, 0.050, -0.0275, 0.0030, 0.034)])
    k.own_bend("neck", "bag", "cherry", COVER, [(0.120, 0.0, 0.028, 0.034), (0.205, 0.0, 0.078, 0.0390), (0.262, 0.0, 0.176, 0.036)])
    band(k, "neck", 0.020, 0.022, (0.0405, 0.1150), (0.0385, 0.1080), 0.008)
    k.bead("worn-patch", "cheek-outer", "cream", BARE, (-0.112, 0.0810, 0.212), (0.088, 0.0040, 0.062), near=dict(e=0.02, f=-1.0, p=0.02))
    for tag, x in (("1", -0.200), ("2", -0.030), ("3", 0.040)):
        k.own_rope("fringe-" + tag, "bag", "sunflower", COVER, (x, -0.0180, 0.080), (x, -0.0180, 0.146), 0.0220)

    turned(k, "chanter-body", "chanter", "ink", WOOD, [(-0.030, 0.0160), (0.045, 0.0220), (0.090, 0.0150), (0.350, 0.0165), (0.390, 0.0270)], near=STOCK)
    ring(k, "chanter-sole", "chanter", "cream", IVORY, 0.375, 0.420, 0.0430, 0.013, dict(f=0.2))
    for i, a in enumerate((0.165, 0.265)):
        k.own_bead(f"finger-hole-{i + 1}", "chanter", "cream", WOOD, (a, 0.0150, 0.0), (0.0260, 0.0060, 0.0230), near=dict(f=-1.0))
    turned(k, "blowpipe-tube", "blowpipe", "ink", WOOD, [(0.010, 0.0155), (0.120, 0.0160), (0.300, 0.0150), (0.391, 0.0150)], 0.0090, STOCK)
    ring(k, "blowpipe-mount", "blowpipe", "cream", IVORY, 0.092, 0.142, 0.0330, 0.003)
    ring(k, "blowpipe-tape", "blowpipe", "grass", PLASTIC, 0.200, 0.262, 0.0280, 0.0095)

    for b, m in (("drones", 0.100), ("tenor-outer", 0.092)):
        turned(k, f"{b}-pipe", b, "ink", WOOD, [(0.012, 0.0155), (0.140, 0.0150), (0.330, 0.0150)], near=STOCK)
        ring(k, f"{b}-mount", b, "cream", IVORY, m, m + 0.050, 0.0310, 0.001)
    cup(k, "drones-bell", "drones-top", "ink", WOOD, [(0.000, 0.0150), (0.130, 0.0155), (0.175, 0.0270), (0.205, 0.0390)], [(0.000, 0.0040), (0.130, 0.0040), (0.175, 0.0150), (0.205, 0.0280)], 0.009, PIPE)
    cup(k, "drones-cap", "drones-top", "cream", IVORY, [(0.190, 0.0390), (0.198, 0.0425), (0.224, 0.0425), (0.232, 0.0390)], [(0.190, 0.0280), (0.232, 0.0280)], 0.0125, CAP)
    mouth(k, "drones-mouth", "drones-top", [(0.176, 0.0140), (0.200, 0.0278), (0.231, 0.0278)], 0.2325, 0.0270, 0.0125)
    cup(k, "tenor-outer-bell", "tenor-outer-top", "ink", WOOD, [(0.000, 0.0150), (0.130, 0.0155), (0.175, 0.0270), (0.210, 0.0415), (0.222, 0.0395)], [(0.000, 0.0040), (0.130, 0.0040), (0.175, 0.0150), (0.222, 0.0285)], 0.0115, PIPE)
    mouth(k, "tenor-outer-mouth", "tenor-outer-top", [(0.182, 0.0160), (0.202, 0.0220), (0.2205, 0.0280)], 0.2225, 0.0275, 0.0115)

    turned(k, "bass-pipe", "bass", "ink", WOOD, [(0.018, 0.0155), (0.150, 0.0150), (0.360, 0.0150)], near=STOCK)
    ring(k, "bass-mount", "bass", "cream", IVORY, 0.115, 0.165, 0.0310, 0.001)
    turned(k, "bass-mid-pipe", "bass-mid", "ink", WOOD, [(0.010, 0.0150), (0.300, 0.0150)], near=PIPE)
    ring(k, "bass-mid-mount", "bass-mid", "cream", IVORY, 0.215, 0.268, 0.0330, 0.003)
    cup(k, "bass-bell", "bass-top", "ink", WOOD, [(0.000, 0.0150), (0.180, 0.0155), (0.230, 0.0280), (0.268, 0.0410)], [(0.000, 0.0040), (0.180, 0.0040), (0.230, 0.0150), (0.268, 0.0300)], 0.011, PIPE)
    cup(k, "bass-cap", "bass-top", "cream", IVORY, [(0.252, 0.0410), (0.260, 0.0445), (0.291, 0.0445), (0.300, 0.0410)], [(0.252, 0.0300), (0.300, 0.0300)], 0.0145, CAP)
    mouth(k, "bass-mouth", "bass-top", [(0.234, 0.0150), (0.264, 0.0298), (0.299, 0.0298)], 0.3005, 0.0290, 0.0145)

    k.own_bend("cord", "drones", "sunflower", CORD, [(0.3600, 0.005, 0.1140, 0.0200), (0.3420, 0.005, 0.0570, 0.0200), (0.3600, 0.005, 0.0000, 0.0200), (0.3480, 0.005, -0.0600, 0.0200), (0.3820, 0.005, -0.1220, 0.0200)], near=dict(e=0.02, p=0.10))
    for tag, a, c in (("a", 0.200, 0.300), ("b", 0.176, 0.270)):
        k.own_rope(f"tassel-{tag}-cord", f"tassel-{tag}", "ink", CORD, (0.004, 0.0, 0.0), (a, 0.0, 0.0), 0.0120)
        turned(k, f"tassel-{tag}-skirt", f"tassel-{tag}", "grass", CORD, [(a, 0.0170), (a + 0.022, 0.0290), (c - 0.016, 0.0330), (c, 0.0270)], 0.0208, dict(p=0.03))
    return (
        text("The pictogram: cherry bean with a big bald patch and one green stripe, ink fan of three drones under a yellow garland, cream dots at every end.", "Das Piktogramm: kirschrote Bohne mit großem kahlem Fleck und einem grünen Streifen, Tuschefächer aus drei Bordunen unter einer gelben Girlande, cremeweiße Punkte an jedem Ende."),
        text("Pipes 30 to 32 mm thick, which their contour makes a stroke of 50 mm, mounts 62 to 66 mm, bells and caps 83 to 89 mm, sole 86 mm, cord 40 mm, tassels 66 mm, finger holes 46 mm; axes of bells and sole raised by 9 to 15 mm. Outer box within 3 %, height 11 % over the realistic 80 mm at the bass cap.", "Pfeifen 30 bis 32 mm dick, mit ihrer Kontur ein Strich von 50 mm, Zierringe 62 bis 66 mm, Becher und Kappen 83 bis 89 mm, Sohle 86 mm, Kordel 40 mm, Quasten 66 mm, Grifflöcher 46 mm; Achsen der Becher und der Sohle 9 bis 15 mm höher. Hüllmaße auf 3 % genau, Höhe an der Basskappe 11 % über den realistischen 80 mm."),
        text("One lobe a side, one ring per stock and one on the middle bass joint, one stripe, three tongues of fringe with the gap, two finger holes; joint and bell are one hollow funnel. Traces kept: patch, torn fringe, missing cap, tape.", "Eine Backe je Seite, ein Ring je Stock und einer am mittleren Bassrohr, ein Streifen, drei Fransenzungen mit der Lücke, zwei Grifflöcher; Rohr und Becher sind ein hohler Trichter. Erhaltene Spuren: Fleck, zerrissene Fransen, fehlende Kappe, Klebeband."),
        text("All ferrules, leather collar, mouthpiece as a part of its own.", "Alle Zwingen, Lederkragen, Mundstück als eigenes Teil."),
    )


def confetti(k):
    k.pen = 0.04
    sack(k, "bag", "bag", "cherry", COVER, [(-0.310, 0.0, 0.030, 0.060), (-0.270, 0.0, 0.037, 0.096), (-0.200, 0.0, 0.0395, 0.120), (-0.070, 0.0, 0.040, 0.132), (0.090, 0.016, 0.0395, 0.102), (0.200, 0.062, 0.035, 0.052)], {})
    lobes(k, [(-0.300, 0.0, -0.0245, 0.0030, 0.032), (-0.262, 0.0, -0.0090, 0.0260, 0.088), (-0.200, 0.0, 0.0, 0.0375, 0.112), (-0.070, 0.0, 0.0, 0.0380, 0.124), (0.060, 0.013, 0.0, 0.0375, 0.100), (0.130, 0.033, -0.0122, 0.0233, 0.070), (0.172, 0.050, -0.0280, 0.0030, 0.036)])
    k.own_bend("neck", "bag", "cherry", COVER, [(0.110, 0.0, 0.026, 0.036), (0.205, 0.0, 0.080, 0.0400), (0.265, 0.0, 0.180, 0.038)])
    k.bead("worn-patch", "cheek-outer", "cream", BARE, (-0.080, 0.0810, 0.213), (0.092, 0.0045, 0.062), near=dict(e=0.02, f=-1.0, p=0.02))
    turned(k, "chanter-body", "chanter", "ink", WOOD, [(-0.020, 0.0140), (0.100, 0.0140), (0.360, 0.0140)], near=STOCK)
    k.own_bead("chanter-sole", "chanter", "cream", IVORY, (0.358, 0.0140, 0.0), (0.0620, 0.0440, 0.0640), near=dict(f=0.2))
    turned(k, "blowpipe-tube", "blowpipe", "ink", WOOD, [(0.010, 0.0140), (0.200, 0.0140), (0.391, 0.0140)], 0.0080, STOCK)
    turned(k, "drones-pipe", "drones", "ink", WOOD, [(0.018, 0.0130), (0.320, 0.0130)], near=STOCK)
    turned(k, "drones-joint", "drones-top", "ink", WOOD, [(-0.010, 0.0130), (0.180, 0.0130)], near=PIPE)
    k.own_bead("drones-cap", "drones-top", "cream", IVORY, (0.170, 0.0140, 0.0), (0.0620, 0.0440, 0.0620), near=CAP)
    turned(k, "tenor-outer-pipe", "tenor-outer", "ink", WOOD, [(0.018, 0.0130), (0.320, 0.0130)], near=STOCK)
    turned(k, "tenor-outer-bell", "tenor-outer-top", "ink", WOOD, [(-0.010, 0.0130), (0.110, 0.0140), (0.190, 0.0350), (0.222, 0.0320)], 0.0090, PIPE)
    turned(k, "bass-pipe", "bass", "ink", WOOD, [(0.022, 0.0140), (0.350, 0.0140)], near=STOCK)
    turned(k, "bass-mid-pipe", "bass-mid", "ink", WOOD, [(-0.010, 0.0140), (0.295, 0.0140)], near=PIPE)
    turned(k, "bass-joint", "bass-top", "ink", WOOD, [(-0.010, 0.0140), (0.250, 0.0140)], near=PIPE)
    k.own_bead("bass-cap", "bass-top", "cream", IVORY, (0.236, 0.0140, 0.0), (0.0640, 0.0440, 0.0640), near=CAP)
    k.own_bend("cord", "drones", "sunflower", CORD, [(0.3100, 0.012, 0.1080, 0.0410), (0.3000, 0.012, 0.0560, 0.0410), (0.3080, 0.012, 0.0000, 0.0410), (0.3020, 0.012, -0.0560, 0.0410), (0.3150, 0.012, -0.1140, 0.0410)], near=dict(e=0.02, p=0.10))
    for tag, a in (("a", 0.255), ("b", 0.225)):
        k.own_rope(f"tassel-{tag}-cord", f"tassel-{tag}", "ink", CORD, (0.006, 0.006, 0.0), (a - 0.030, 0.006, 0.0), 0.0120)
        k.own_bead(f"tassel-{tag}-skirt", f"tassel-{tag}", "grass", CORD, (a, 0.0285, 0.0), (0.0580, 0.0410, 0.0540), near=dict(p=0.03))
    return (
        text("The confetti: a cherry bean with a cream dab, five ink strokes, three cream dots, a yellow bow across the fan and a green blob of tassels.", "Das Konfetti: eine kirschrote Bohne mit cremeweißem Tupfer, fünf Tuschestriche, drei cremeweiße Punkte, eine gelbe Schleife quer über dem Fächer und ein grüner Klecks aus Quasten."),
        text("Every pipe 26 to 28 mm thick, with its contour an ink stroke of 77 mm, dots 124 to 128 mm across, cord 82 mm and 50 mm nearer to the bag to clear the cream dot, tassels 108 to 116 mm, patch 184 by 124 mm; height 88 mm instead of 81 mm. Pen 0.04, the thinnest contour that prints.", "Jede Pfeife 26 bis 28 mm dick, mit ihrer Kontur ein Tuschestrich von 77 mm, Punkte 124 bis 128 mm dick, Kordel 82 mm und 50 mm näher am Sack, damit sie den cremeweißen Punkt frei lässt, Quasten 108 bis 116 mm, Fleck 184 mal 124 mm; Höhe 88 statt 81 mm. Stift 0,04, die dünnste druckbare Kontur."),
        text("One stroke per bone; one lobe a side, so that the blown bag still swells. Traces kept: bald patch and the outer tenor without its cream cap.", "Ein Strich je Knochen; eine Backe je Seite, damit der geblasene Sack noch anschwillt. Erhaltene Spuren: kahler Fleck und die äußere Tenorbordune ohne cremeweiße Kappe."),
        text("Stripes, fringe, rings, finger holes, tape, hollow bells.", "Streifen, Fransen, Ringe, Grifflöcher, Klebeband, hohle Becher."),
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
