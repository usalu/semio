"""🎶 Goofy used flute and piccolo: every number placed by hand (stand and trays in rest-pose metres: ahead, up, left; desk: up the sheet, towards the player, left; joints: towards the crown, up to the keys, left; right-hand keys: across to the cups, up, towards the foot; lids: along the hinge, towards the top panel, from the free edge to the hinge at 0).

Usage: python3 used-flute-and-piccolo.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-flute-and-piccolo.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🪑️objects/used-flute-and-piccolo"
SILVER, WORN, SHELL, PLUSH, PAINT, BARE, NICKEL, RUBBER, PAPER = "silver-plate-tarnished", "plating-worn", "leatherette", "plush-lining", "steel-painted", "steel-bare", "steel-nickel", "rubber", "paper-label"
FRONT = ("wall-front", "handle", "latch-1", "latch-2", "latch", "scuff-1", "scuff-2", "scuff")


def turned(k, id, bone, sw, mat, rows, v=0.0, w=0.0):
    """🏺 A turned part along the tube of its bone: rows of (towards the crown, radius)."""
    k.own(id, bone, sw, mat, [(a, v, r, r) for a, r in rows], w=w)


def slab(k, id, bone, sw, mat, a0, a1, b, c, rb, rc):
    """🧼 A soap bar of a lid along its hinge between two places, by centre and half sizes across."""
    step = min(0.02, (a1 - a0) * 0.3)
    k.own(id, bone, sw, mat, [(a0, b, rb * 0.95, rc * 0.97), (a0 + step, b, rb, rc), (a1 - step, b, rb, rc), (a1, b, rb * 0.95, rc * 0.97)], w=c, exponent=7)


def character(k):
    k.pen = 0.055
    for tag, foot in (("ahead", (0.548, 0.013, 0.210)), ("left", (0.176, 0.013, 0.425)), ("right", (0.176, 0.013, -0.005))):
        k.bar("leg-" + tag, "stand", "ink", PAINT, (0.300, 0.300, 0.210), foot, 0.0095, 0.0080)
        k.bead("foot-" + tag, "stand", "ink", RUBBER, foot, (0.0150, 0.0130, 0.0150))
    for tag, end in (("ahead", (0.435, 0.139, 0.210)), ("left", (0.232, 0.139, 0.328)), ("right", (0.232, 0.139, 0.092))):
        k.bar("strut-" + tag, "stand", "ink", PAINT, (0.300, 0.140, 0.210), end, 0.0050)
    k.bar("lower-tube", "stand", "ink", PAINT, (0.300, 0.116, 0.210), (0.300, 0.712, 0.210), 0.0145)
    k.bar("upper-tube", "stand", "ink", PAINT, (0.300, 0.720, 0.210), (0.300, 1.140, 0.210), 0.0100)
    k.bead("collar", "stand", "grass", PAINT, (0.300, 0.140, 0.210), (0.0215, 0.0150, 0.0215))
    k.egg("hub", "stand", "grass", PAINT, "y", [(0.276, 0.300, 0.0170, 0.0170), (0.284, 0.300, 0.0245, 0.0245), (0.306, 0.300, 0.0260, 0.0260), (0.322, 0.300, 0.0180, 0.0180)], cz=0.210)
    k.egg("clamp", "stand", "grass", PAINT, "y", [(0.694, 0.300, 0.0180, 0.0180), (0.702, 0.300, 0.0235, 0.0235), (0.728, 0.300, 0.0215, 0.0215), (0.742, 0.300, 0.0140, 0.0140)], cz=0.210)
    k.bead("wing-screw", "stand", "cream", NICKEL, (0.336, 0.717, 0.210), (0.0170, 0.0150, 0.0090))
    for tag, low, high, r in (("1", 0.334, 0.378, 0.0160), ("2", 0.512, 0.590, 0.0165), ("3", 0.650, 0.676, 0.0160)):
        k.egg("chip-" + tag, "stand", "cream", BARE, "y", [(low, 0.300, r - 0.003, r - 0.003), (low + 0.008, 0.300, r, r), (high - 0.008, 0.300, r, r), (high, 0.300, r - 0.003, r - 0.003)], cz=0.210)
    k.own("tilt-block", "stand-desk", "ink", PAINT, [(-0.026, -0.0175, 0.012, 0.016), (-0.018, -0.0175, 0.017, 0.021), (0.020, -0.0175, 0.017, 0.021), (0.028, -0.0175, 0.012, 0.016)], exponent=5)
    k.own("desk", "stand-desk", "grass", PAINT, [(-0.119, -0.0030, 0.0080, 0.228), (-0.104, -0.0030, 0.0110, 0.240), (0.202, -0.0030, 0.0110, 0.240), (0.221, -0.0030, 0.0080, 0.228)], exponent=7)
    k.own_rope("desk-bead-1", "stand-desk", "grass", PAINT, (0.048, -0.0155, -0.205), (0.048, -0.0155, 0.205), 0.0065)
    k.own_rope("desk-bead-2", "stand-desk", "grass", PAINT, (0.128, -0.0155, -0.205), (0.128, -0.0155, 0.205), 0.0065)
    k.own_bead("desk-wear", "stand-desk", "cream", PAINT, (0.176, -0.0150, 0.172), (0.0280, 0.0035, 0.0440))
    k.own("ledge", "stand-desk", "grass", PAINT, [(-0.137, 0.0270, 0.0280, 0.232), (-0.132, 0.0270, 0.0310, 0.240), (-0.119, 0.0270, 0.0310, 0.240), (-0.114, 0.0270, 0.0280, 0.232)], exponent=7)
    k.own_rope("lip", "stand-desk", "ink", PAINT, (-0.109, 0.0550, -0.232), (-0.109, 0.0550, 0.232), 0.0080)

    k.box("bottom", "flute-case", "shade", SHELL, -0.350, 0.005, -0.210, 0.205, 0.005, 0.056)
    k.box("pad", "flute-case", "cherry", PLUSH, -0.350, 0.011, -0.210, 0.196, 0.0025, 0.048)
    k.box("wall-back", "flute-case", "shade", SHELL, -0.350, 0.016, -0.158, 0.208, 0.016, 0.007)
    k.box("wall-left-end", "flute-case", "shade", SHELL, -0.551, 0.016, -0.210, 0.007, 0.016, 0.050)
    k.box("wall-right-end", "flute-case", "shade", SHELL, -0.149, 0.016, -0.210, 0.007, 0.016, 0.050)
    k.box("wall-front", "flute-case", "shade", SHELL, -0.350, 0.016, -0.262, 0.208, 0.016, 0.007)
    k.bend("handle", "flute-case", "ink", SHELL, [(-0.396, 0.016, -0.266, 0.0070), (-0.391, 0.016, -0.281, 0.0080), (-0.376, 0.016, -0.291, 0.0100), (-0.324, 0.016, -0.291, 0.0100), (-0.309, 0.016, -0.281, 0.0080), (-0.304, 0.016, -0.266, 0.0070)])
    for tag, x in (("1", -0.4525), ("2", -0.2475)):
        k.box("latch-" + tag, "flute-case", "cream", NICKEL, x, 0.024, -0.2715, 0.0155, 0.0110, 0.0040)
        k.bar("hinge-" + tag, "flute-case", "cream", NICKEL, (x - 0.014, 0.032, -0.147), (x + 0.014, 0.032, -0.147), 0.0055)
    k.bead("scuff-1", "flute-case", "cream", SHELL, (-0.532, 0.0110, -0.2695), (0.0215, 0.0095, 0.0025))
    k.bead("scuff-2", "flute-case", "cream", SHELL, (-0.171, 0.0100, -0.2695), (0.0230, 0.0088, 0.0025))
    slab(k, "lid-top", "flute-lid", "shade", SHELL, -0.008, 0.408, 0.0240, -0.055, 0.0045, 0.059)
    slab(k, "lid-lining", "flute-lid", "cherry", PLUSH, 0.004, 0.396, 0.0180, -0.055, 0.0020, 0.049)
    slab(k, "lid-rim-back", "flute-lid", "shade", SHELL, -0.008, 0.408, 0.0125, -0.003, 0.0125, 0.007)
    slab(k, "lid-rim-left-end", "flute-lid", "shade", SHELL, -0.008, 0.006, 0.0125, -0.055, 0.0125, 0.050)
    slab(k, "lid-rim-right-end", "flute-lid", "shade", SHELL, 0.394, 0.408, 0.0125, -0.055, 0.0125, 0.050)
    slab(k, "lid-rim-front", "flute-lid", "shade", SHELL, -0.008, 0.408, 0.0125, -0.107, 0.0125, 0.007)
    slab(k, "lid-label", "flute-lid", "sunflower", PAPER, 0.255, 0.355, 0.0152, -0.056, 0.0016, 0.028)

    turned(k, "body-tube", "body", "cream", SILVER, [(-0.013, 0.0105), (-0.002, 0.0110), (0.002, 0.0125), (0.306, 0.0125), (0.312, 0.0115)])
    turned(k, "barrel", "body", "cream", SILVER, [(0.303, 0.0130), (0.307, 0.0148), (0.334, 0.0148), (0.338, 0.0130)])
    k.own_bead("barrel-bore", "body", "ink", SILVER, (0.3380, 0.0, 0.0), (0.0015, 0.0095, 0.0095))
    k.own_rope("body-rod", "body", "shade", SILVER, (0.116, 0.0080, -0.0150), (0.284, 0.0080, -0.0150), 0.0042)
    for tag, x, r in (("c", 0.2700, 0.0100), ("b", 0.2465, 0.0110), ("a", 0.2220, 0.0112), ("g1", 0.1975, 0.0112), ("g2", 0.1730, 0.0112), ("fs", 0.1185, 0.0112)):
        k.own_bead("cup-" + tag, "body", "sky", SILVER, (x, 0.0155, 0.0010), (r, 0.0060, r))
    k.own_bead("cup-trill", "body", "sky", SILVER, (0.1460, 0.0140, -0.0020), (0.0130, 0.0050, 0.0075))
    k.own_bead("g-sharp-lever", "body", "sky", SILVER, (0.1480, 0.0060, 0.0135), (0.0200, 0.0050, 0.0050))
    k.own_bead("body-tarnish-1", "body", "shade", SILVER, (0.2920, 0.0115, 0.0), (0.0105, 0.0022, 0.0080))
    k.own_bead("body-tarnish-2", "body", "shade", SILVER, (0.0150, 0.0115, 0.0), (0.0165, 0.0022, 0.0085))
    k.own_rope("rh-rod", "rh-keys", "shade", SILVER, (-0.0025, -0.0005, 0.002), (-0.0025, -0.0005, -0.072), 0.0044)
    for tag, w in (("f", -0.0640), ("e", -0.0390), ("d", -0.0140)):
        k.own_bead("rh-cup-" + tag, "rh-keys", "sky", SILVER, (0.0135, 0.0075, w), (0.0116, 0.0062, 0.0116))
    turned(k, "head-tube", "head", "cream", SILVER, [(-0.022, 0.0100), (-0.003, 0.0105), (0.001, 0.0125), (0.120, 0.0122), (0.182, 0.0118)])
    turned(k, "crown", "head", "sky", SILVER, [(0.177, 0.0115), (0.181, 0.0145), (0.192, 0.0148), (0.198, 0.0100)])
    k.own_bead("head-tarnish", "head", "shade", SILVER, (0.0600, 0.0112, 0.0010), (0.0400, 0.0024, 0.0080))
    k.own_bead("lip-plate", "head", "sunflower", WORN, (0.1430, 0.0100, 0.0), (0.0285, 0.0070, 0.0168))
    k.own_bead("embouchure", "head", "ink", WORN, (0.1430, 0.0165, 0.0), (0.0075, 0.0022, 0.0060))
    turned(k, "foot-tube", "foot", "cream", SILVER, [(0.0, 0.0135), (0.005, 0.0140), (0.008, 0.0125), (0.120, 0.0125)])
    turned(k, "foot-socket", "foot", "cream", SILVER, [(0.116, 0.0130), (0.120, 0.0148), (0.134, 0.0148), (0.138, 0.0130)])
    k.own_bead("foot-bore", "foot", "ink", SILVER, (0.0, 0.0, 0.0), (0.0015, 0.0095, 0.0095))
    k.own_rope("foot-rod", "foot", "shade", SILVER, (0.018, 0.0080, -0.0130), (0.106, 0.0080, -0.0130), 0.0036)
    for tag, x, r in (("c", 0.0345, 0.0120), ("c-sharp", 0.0615, 0.0120), ("e-flat", 0.0910, 0.0135)):
        k.own_bead("foot-cup-" + tag, "foot", "sky", SILVER, (x, 0.0155, 0.0010), (r, 0.0060, r - 0.0008))
    k.own_bead("foot-touches", "foot", "sky", SILVER, (0.1130, 0.0105, 0.0115), (0.0120, 0.0055, 0.0070))
    k.own_bead("foot-tarnish", "foot", "shade", SILVER, (0.0140, 0.0112, 0.0), (0.0080, 0.0022, 0.0080))

    k.box("p-bottom", "picc-case", "shade", SHELL, -0.400, 0.004, -0.410, 0.106, 0.004, 0.040)
    k.box("p-pad", "picc-case", "cherry", PLUSH, -0.400, 0.009, -0.410, 0.098, 0.002, 0.033)
    k.box("p-wall-back", "picc-case", "shade", SHELL, -0.400, 0.013, -0.374, 0.109, 0.013, 0.006)
    k.box("p-wall-left-end", "picc-case", "shade", SHELL, -0.503, 0.013, -0.410, 0.006, 0.013, 0.035)
    k.box("p-wall-right-end", "picc-case", "shade", SHELL, -0.297, 0.013, -0.410, 0.006, 0.013, 0.035)
    k.box("p-wall-front", "picc-case", "shade", SHELL, -0.400, 0.013, -0.446, 0.109, 0.013, 0.006)
    k.box("p-latch", "picc-case", "cream", NICKEL, -0.3995, 0.0195, -0.4545, 0.0150, 0.0100, 0.0035)
    k.bar("p-hinge", "picc-case", "cream", NICKEL, (-0.413, 0.026, -0.364), (-0.386, 0.026, -0.364), 0.0050)
    k.bead("p-scuff-1", "picc-case", "cream", SHELL, (-0.488, 0.0095, -0.4525), (0.0180, 0.0080, 0.0025))
    k.bead("p-scuff-2", "picc-case", "cream", SHELL, (-0.310, 0.0085, -0.4525), (0.0160, 0.0075, 0.0025))
    slab(k, "p-lid-top", "picc-lid", "shade", SHELL, -0.009, 0.209, 0.0190, -0.0375, 0.0040, 0.0425)
    slab(k, "p-lid-lining", "picc-lid", "cherry", PLUSH, 0.002, 0.198, 0.0140, -0.0375, 0.0016, 0.0330)
    slab(k, "p-lid-rim-back", "picc-lid", "shade", SHELL, -0.009, 0.209, 0.0105, -0.0015, 0.0105, 0.0060)
    slab(k, "p-lid-rim-left-end", "picc-lid", "shade", SHELL, -0.009, 0.003, 0.0105, -0.0375, 0.0105, 0.0350)
    slab(k, "p-lid-rim-right-end", "picc-lid", "shade", SHELL, 0.197, 0.209, 0.0105, -0.0375, 0.0105, 0.0350)
    slab(k, "p-lid-rim-front", "picc-lid", "shade", SHELL, -0.009, 0.209, 0.0105, -0.0735, 0.0105, 0.0060)
    turned(k, "p-body-tube", "picc-body", "cream", SILVER, [(0.0, 0.0080), (0.004, 0.0088), (0.163, 0.0095), (0.168, 0.0090)])
    turned(k, "p-barrel", "picc-body", "cream", SILVER, [(0.158, 0.0098), (0.162, 0.0114), (0.182, 0.0114), (0.186, 0.0098)])
    k.own_bead("p-barrel-bore", "picc-body", "ink", SILVER, (0.1858, 0.0, 0.0), (0.0012, 0.0070, 0.0070))
    k.own_rope("p-rod", "picc-body", "shade", SILVER, (0.034, 0.0060, -0.0105), (0.146, 0.0060, -0.0105), 0.0030)
    for tag, x in (("1", 0.0400), ("2", 0.0580), ("3", 0.0760), ("4", 0.1000), ("5", 0.1180), ("6", 0.1360)):
        k.own_bead("p-cup-" + tag, "picc-body", "sky", SILVER, (x, 0.0110, 0.0005), (0.0086, 0.0048, 0.0084))
    k.own_bead("p-touch", "picc-body", "sky", SILVER, (0.0180, 0.0080, 0.0050), (0.0105, 0.0045, 0.0060))
    turned(k, "p-head-tube", "picc-head", "cream", SILVER, [(-0.014, 0.0078), (-0.002, 0.0080), (0.001, 0.0092), (0.126, 0.0090)])
    turned(k, "p-crown", "picc-head", "sky", SILVER, [(0.119, 0.0092), (0.122, 0.0112), (0.133, 0.0112), (0.138, 0.0080)])
    k.own_bead("p-tarnish", "picc-head", "shade", SILVER, (0.0340, 0.0082, 0.0), (0.0270, 0.0020, 0.0062))
    k.own_bead("p-lip-plate", "picc-head", "sunflower", WORN, (0.0960, 0.0074, 0.0), (0.0185, 0.0055, 0.0118))
    k.own_bead("p-embouchure", "picc-head", "ink", WORN, (0.0960, 0.0124, 0.0), (0.0050, 0.0018, 0.0042))
    return (
        text("The character: a big grass-green tray on a spindly ink tripod, and at its feet two cocoa boxes with cherry plush, a parent and a child, both with the mouth wide open; in each lie fat cream pipes with a row of sky-blue buttons and one egg-yolk lip plate.", "Die Figur: ein großes grasgrünes Tablett auf einem dürren schwarzen Dreibein, zu seinen Füßen zwei kakaobraune Kisten mit kirschrotem Plüsch, eine große und eine kleine, beide mit weit offenem Maul; in jeder liegen dicke cremeweiße Rohre mit einer Reihe himmelblauer Knöpfe und einer eigelben Mundlochplatte."),
        text("Flute joints 25 mm thick with sockets of 30 mm instead of 19.8 and 21.6 mm, piccolo 18 to 23 mm instead of 10 to 14 mm, buttons 20 to 27 mm instead of 13 to 19 mm, lip plates 57 by 34 mm and 37 by 24 mm, crowns swollen to knobs; desk 22 mm thick instead of 1 mm, lower tube 29 mm instead of 19 mm, hub and clamp 50 mm, handle 20 mm, case walls 12 to 14 mm instead of 3 to 4 mm. Every joint keeps its true length, so the assembled flute stays 0.67 m long. Pen 0.055 (0.14 mm contour) set by hand because a joint is 0.5 mm thick on paper.", "Flötenteile 25 mm dick mit Hülsen von 30 mm statt 19,8 und 21,6 mm, Piccolo 18 bis 23 mm statt 10 bis 14 mm, Knöpfe 20 bis 27 mm statt 13 bis 19 mm, Mundlochplatten 57 auf 34 mm und 37 auf 24 mm, Kronen zu Knäufen geschwollen; Pult 22 mm dick statt 1 mm, unteres Rohr 29 mm statt 19 mm, Nabe und Klemme 50 mm, Griff 20 mm, Kofferwände 12 bis 14 mm statt 3 bis 4 mm. Jedes Teil behält seine wahre Länge, die zusammengesteckte Flöte bleibt 0,67 m lang. Stift 0,055 (0,14 mm Kontur) von Hand gesetzt, weil ein Teil auf dem Papier 0,5 mm dick ist."),
        text("Trays and lids are hollow, four walls round a plush floor. Arms, posts and chimneys are gone, each key is one button beside a cocoa rod; the two trill keys are one button, the right-hand keys hang on their own rod and press down. Traces of use: cocoa tarnish on every joint but the piccolo body, lip plates worn to yellow metal, cream scuffs on the lower corners of both cases, the yellowed label in the big lid, three bare cream rings on the lower stand tube, a cream worn patch on the back of the desk.", "Unterteile und Deckel sind hohl, vier Wände um einen Plüschboden. Arme, Böckchen und Kamine entfallen, jede Klappe ist ein Knopf neben einer kakaobraunen Achse; die zwei Trillerklappen sind ein Knopf, die Klappen der rechten Hand hängen an eigener Achse und lassen sich drücken. Gebrauchsspuren: kakaobrauner Anlauf auf jedem Teil außer dem Piccolokorpus, zum gelben Metall abgegriffene Mundlochplatten, cremeweiße Schürfstellen an den unteren Ecken beider Koffer, das vergilbte Etikett im großen Deckel, drei blanke cremeweiße Ringe am unteren Ständerrohr, eine cremeweiße abgewetzte Stelle hinten am Pult."),
        text("Thumb key, key arms, posts, chimneys, bores of the tenons.", "Daumenklappe, Klappenarme, Böckchen, Kamine, Bohrungen der Zapfen."),
    )


def toy(k):
    k.pen = 0.045
    for tag, foot in (("ahead", (0.544, 0.016, 0.210)), ("left", (0.178, 0.016, 0.421)), ("right", (0.178, 0.016, -0.001))):
        k.bar("leg-" + tag, "stand", "ink", PAINT, (0.300, 0.302, 0.210), foot, 0.0095, 0.0085)
        k.bead("foot-" + tag, "stand", "ink", RUBBER, foot, (0.0165, 0.0160, 0.0165))
    k.bar("lower-tube", "stand", "ink", PAINT, (0.300, 0.122, 0.210), (0.300, 0.712, 0.210), 0.0150)
    k.bar("upper-tube", "stand", "ink", PAINT, (0.300, 0.720, 0.210), (0.300, 1.140, 0.210), 0.0100)
    k.bead("hub", "stand", "grass", PAINT, (0.300, 0.300, 0.210), (0.0330, 0.0290, 0.0330))
    k.bead("clamp", "stand", "grass", PAINT, (0.300, 0.718, 0.210), (0.0290, 0.0270, 0.0290))
    k.egg("chip-1", "stand", "cream", BARE, "y", [(0.372, 0.300, 0.0160, 0.0160), (0.380, 0.300, 0.0200, 0.0200), (0.416, 0.300, 0.0200, 0.0200), (0.424, 0.300, 0.0160, 0.0160)], cz=0.210)
    k.egg("chip-2", "stand", "cream", BARE, "y", [(0.514, 0.300, 0.0160, 0.0160), (0.523, 0.300, 0.0205, 0.0205), (0.587, 0.300, 0.0205, 0.0205), (0.596, 0.300, 0.0160, 0.0160)], cz=0.210)
    k.own("desk", "stand-desk", "grass", PAINT, [(-0.119, -0.0065, 0.0110, 0.226), (-0.102, -0.0065, 0.0145, 0.240), (0.200, -0.0065, 0.0145, 0.240), (0.221, -0.0065, 0.0110, 0.226)], exponent=7)
    k.own_bead("tilt-block", "stand-desk", "ink", PAINT, (0.002, -0.0225, 0.0), (0.0300, 0.0160, 0.0270))
    k.own_rope("desk-bead", "stand-desk", "grass", PAINT, (0.086, -0.0215, -0.198), (0.086, -0.0215, 0.198), 0.0095)
    k.own_bead("desk-wear", "stand-desk", "cream", PAINT, (0.158, -0.0220, 0.166), (0.0360, 0.0040, 0.0540))
    k.own("ledge", "stand-desk", "grass", PAINT, [(-0.146, 0.0270, 0.0300, 0.230), (-0.140, 0.0270, 0.0350, 0.240), (-0.121, 0.0270, 0.0350, 0.240), (-0.115, 0.0270, 0.0300, 0.230)], exponent=7)
    k.own_rope("lip", "stand-desk", "ink", PAINT, (-0.110, 0.0580, -0.228), (-0.110, 0.0580, 0.228), 0.0110)

    k.box("bottom", "flute-case", "shade", SHELL, -0.350, 0.005, -0.210, 0.207, 0.005, 0.058)
    k.box("pad", "flute-case", "cherry", PLUSH, -0.350, 0.011, -0.210, 0.195, 0.0025, 0.047)
    k.box("wall-back", "flute-case", "shade", SHELL, -0.350, 0.017, -0.157, 0.212, 0.017, 0.009)
    k.box("wall-left-end", "flute-case", "shade", SHELL, -0.553, 0.017, -0.210, 0.009, 0.017, 0.050)
    k.box("wall-right-end", "flute-case", "shade", SHELL, -0.147, 0.017, -0.210, 0.009, 0.017, 0.050)
    k.box("wall-front", "flute-case", "shade", SHELL, -0.350, 0.017, -0.263, 0.212, 0.017, 0.009)
    k.bend("handle", "flute-case", "ink", SHELL, [(-0.402, 0.018, -0.268, 0.0100), (-0.394, 0.018, -0.287, 0.0110), (-0.374, 0.018, -0.296, 0.0130), (-0.326, 0.018, -0.296, 0.0130), (-0.306, 0.018, -0.287, 0.0110), (-0.298, 0.018, -0.268, 0.0100)])
    for tag, x in (("1", -0.4620), ("2", -0.2380)):
        k.box("latch-" + tag, "flute-case", "cream", NICKEL, x, 0.026, -0.2745, 0.0200, 0.0130, 0.0045)
    k.bead("scuff", "flute-case", "cream", SHELL, (-0.176, 0.0125, -0.2725), (0.0330, 0.0115, 0.0030))
    slab(k, "lid-top", "flute-lid", "shade", SHELL, -0.012, 0.412, 0.0300, -0.055, 0.0050, 0.063)
    slab(k, "lid-lining", "flute-lid", "cherry", PLUSH, 0.005, 0.395, 0.0230, -0.055, 0.0022, 0.047)
    slab(k, "lid-rim-back", "flute-lid", "shade", SHELL, -0.012, 0.412, 0.0155, -0.002, 0.0155, 0.009)
    slab(k, "lid-rim-left-end", "flute-lid", "shade", SHELL, -0.012, 0.006, 0.0155, -0.055, 0.0155, 0.050)
    slab(k, "lid-rim-right-end", "flute-lid", "shade", SHELL, 0.394, 0.412, 0.0155, -0.055, 0.0155, 0.050)
    slab(k, "lid-rim-front", "flute-lid", "shade", SHELL, -0.012, 0.412, 0.0155, -0.108, 0.0155, 0.009)
    slab(k, "lid-label", "flute-lid", "sunflower", PAPER, 0.246, 0.366, 0.0196, -0.056, 0.0018, 0.031)

    turned(k, "body-tube", "body", "cream", SILVER, [(-0.013, 0.0120), (-0.003, 0.0128), (0.002, 0.0148), (0.310, 0.0148)])
    turned(k, "barrel", "body", "cream", SILVER, [(0.296, 0.0152), (0.301, 0.0178), (0.333, 0.0178), (0.338, 0.0152)])
    for tag, x in (("b", 0.2620), ("g1", 0.2190), ("fs", 0.1580)):
        k.own_bead("cup-" + tag, "body", "sky", SILVER, (x, 0.0180, 0.0), (0.0178, 0.0072, 0.0152))
    k.own_bead("body-tarnish-2", "body", "shade", SILVER, (0.0110, 0.0138, 0.0), (0.0165, 0.0028, 0.0108))
    for tag, w in (("f", -0.0730), ("d", -0.0210)):
        k.own_bead("rh-cup-" + tag, "rh-keys", "sky", SILVER, (0.0125, 0.0100, w), (0.0152, 0.0072, 0.0178))
    turned(k, "head-tube", "head", "cream", SILVER, [(-0.021, 0.0120), (-0.004, 0.0125), (0.001, 0.0148), (0.178, 0.0142)])
    turned(k, "crown", "head", "sky", SILVER, [(0.172, 0.0142), (0.177, 0.0176), (0.191, 0.0178), (0.199, 0.0125)])
    k.own_bead("head-tarnish", "head", "shade", SILVER, (0.0520, 0.0136, 0.0), (0.0400, 0.0028, 0.0105))
    k.own_bead("lip-plate", "head", "sunflower", WORN, (0.1330, 0.0130, 0.0), (0.0340, 0.0078, 0.0190))
    k.own_bead("embouchure", "head", "ink", WORN, (0.1330, 0.0202, 0.0), (0.0100, 0.0026, 0.0075))
    turned(k, "foot-tube", "foot", "cream", SILVER, [(0.0, 0.0130), (0.004, 0.0148), (0.118, 0.0148)])
    turned(k, "foot-socket", "foot", "cream", SILVER, [(0.108, 0.0152), (0.113, 0.0178), (0.134, 0.0178), (0.138, 0.0152)])
    for tag, x in (("c", 0.0310), ("e-flat", 0.0780)):
        k.own_bead("foot-cup-" + tag, "foot", "sky", SILVER, (x, 0.0180, 0.0), (0.0195, 0.0072, 0.0152))

    k.box("p-bottom", "picc-case", "shade", SHELL, -0.400, 0.004, -0.410, 0.108, 0.004, 0.043)
    k.box("p-pad", "picc-case", "cherry", PLUSH, -0.400, 0.009, -0.410, 0.096, 0.002, 0.031)
    k.box("p-wall-back", "picc-case", "shade", SHELL, -0.400, 0.014, -0.371, 0.113, 0.014, 0.008)
    k.box("p-wall-left-end", "picc-case", "shade", SHELL, -0.505, 0.014, -0.410, 0.008, 0.014, 0.036)
    k.box("p-wall-right-end", "picc-case", "shade", SHELL, -0.295, 0.014, -0.410, 0.008, 0.014, 0.036)
    k.box("p-wall-front", "picc-case", "shade", SHELL, -0.400, 0.014, -0.449, 0.113, 0.014, 0.008)
    k.box("p-latch", "picc-case", "cream", NICKEL, -0.400, 0.0210, -0.4595, 0.0190, 0.0115, 0.0040)
    k.bead("p-scuff", "picc-case", "cream", SHELL, (-0.480, 0.0115, -0.4575), (0.0250, 0.0105, 0.0030))
    slab(k, "p-lid-top", "picc-lid", "shade", SHELL, -0.013, 0.213, 0.0235, -0.0375, 0.0045, 0.0480)
    slab(k, "p-lid-lining", "picc-lid", "cherry", PLUSH, 0.003, 0.197, 0.0175, -0.0375, 0.0018, 0.0310)
    slab(k, "p-lid-rim-back", "picc-lid", "shade", SHELL, -0.013, 0.213, 0.0125, 0.0015, 0.0125, 0.0080)
    slab(k, "p-lid-rim-left-end", "picc-lid", "shade", SHELL, -0.013, 0.003, 0.0125, -0.0375, 0.0125, 0.0360)
    slab(k, "p-lid-rim-right-end", "picc-lid", "shade", SHELL, 0.197, 0.213, 0.0125, -0.0375, 0.0125, 0.0360)
    slab(k, "p-lid-rim-front", "picc-lid", "shade", SHELL, -0.013, 0.213, 0.0125, -0.0765, 0.0125, 0.0080)
    turned(k, "p-body-tube", "picc-body", "cream", SILVER, [(0.0, 0.0100), (0.004, 0.0115), (0.168, 0.0120)])
    turned(k, "p-barrel", "picc-body", "cream", SILVER, [(0.150, 0.0122), (0.154, 0.0142), (0.182, 0.0142), (0.186, 0.0122)])
    for tag, x in (("1", 0.0260), ("3", 0.0680), ("5", 0.1170)):
        k.own_bead("p-cup-" + tag, "picc-body", "sky", SILVER, (x, 0.0142, 0.0), (0.0180, 0.0058, 0.0128))
    turned(k, "p-head-tube", "picc-head", "cream", SILVER, [(-0.013, 0.0095), (-0.002, 0.0100), (0.002, 0.0120), (0.122, 0.0116)])
    turned(k, "p-crown", "picc-head", "sky", SILVER, [(0.114, 0.0118), (0.118, 0.0142), (0.132, 0.0142), (0.138, 0.0100)])
    k.own_bead("p-lip-plate", "picc-head", "sunflower", WORN, (0.0750, 0.0105, 0.0), (0.0250, 0.0064, 0.0148))
    return (
        text("The toy: the green tray on its black tripod with two bare rings, and the two open cocoa boxes with cherry plush, fewer and fatter blue buttons on the cream pipes, a yellow lip plate in each box.", "Das Spielzeug: das grüne Tablett auf seinem schwarzen Dreibein mit zwei blanken Ringen und die zwei offenen kakaobraunen Kisten mit kirschrotem Plüsch, weniger und dickere blaue Knöpfe auf den cremeweißen Rohren, in jeder Kiste eine gelbe Mundlochplatte."),
        text("Flute joints 30 mm thick with sockets of 36 mm, piccolo 24 mm with a socket of 28 mm, buttons 36 by 30 mm, lip plates 68 by 38 mm and 50 by 30 mm; desk 29 mm thick, lower tube 30 mm, upper tube 20 mm, legs 17 to 19 mm, hub 66 mm, case walls 16 to 18 mm, handle 26 mm. Pen 0.045 (0.11 mm contour).", "Flötenteile 30 mm dick mit Hülsen von 36 mm, Piccolo 24 mm mit einer Hülse von 28 mm, Knöpfe 36 auf 30 mm, Mundlochplatten 68 auf 38 mm und 50 auf 30 mm; Pult 29 mm dick, unteres Rohr 30 mm, oberes Rohr 20 mm, Beine 17 bis 19 mm, Nabe 66 mm, Kofferwände 16 bis 18 mm, Griff 26 mm. Stift 0,045 (0,11 mm Kontur)."),
        text("Three buttons stand for the left-hand keys, two on their own bone for the three of the right hand, two on the foot, three on the piccolo; no rods. The cases keep their hollow trays and lids. Traces of use: tarnish on the head and the middle joint, yellow lip plates, one long scuff per case, the label, two bare rings on the stand, the worn patch on the desk.", "Drei Knöpfe stehen für die Klappen der linken Hand, zwei auf eigenem Knochen für die drei der rechten, zwei am Fuß, drei am Piccolo; keine Achsen. Die Koffer behalten hohle Unterteile und Deckel. Gebrauchsspuren: Anlauf auf Kopf und Mittelstück, gelbe Mundlochplatten, je Koffer eine lange Schürfstelle, das Etikett, zwei blanke Ringe am Ständer, die abgewetzte Stelle am Pult."),
        text("Key rods, trill button, G sharp lever, foot touches, struts, collar, wing screw, hinges, bores, second desk bead, tarnish and mouth hole of the piccolo.", "Klappenachsen, Trillerknopf, Gis-Hebel, Fußdrücker, Streben, Schiebering, Flügelschraube, Scharniere, Bohrungen, zweite Pultsicke, Anlauf und Mundloch des Piccolos."),
    )


def pictogram(k):
    k.pen = 0.04
    for tag, foot in (("ahead", (0.540, 0.015, 0.210)), ("left", (0.180, 0.015, 0.418)), ("right", (0.180, 0.015, 0.002))):
        k.bar("leg-" + tag, "stand", "ink", PAINT, (0.300, 0.305, 0.210), foot, 0.0115, 0.0150)
    k.bar("lower-tube", "stand", "ink", PAINT, (0.300, 0.300, 0.210), (0.300, 1.130, 0.210), 0.0160, 0.0120)
    k.bead("hub", "stand", "grass", PAINT, (0.300, 0.305, 0.210), (0.0470, 0.0410, 0.0470))
    k.egg("chip-2", "stand", "cream", BARE, "y", [(0.500, 0.300, 0.0220, 0.0220), (0.512, 0.300, 0.0290, 0.0290), (0.588, 0.300, 0.0290, 0.0290), (0.600, 0.300, 0.0220, 0.0220)], cz=0.210)
    k.own("desk", "stand-desk", "grass", PAINT, [(-0.120, -0.0140, 0.0170, 0.222), (-0.098, -0.0140, 0.0220, 0.240), (0.196, -0.0140, 0.0220, 0.240), (0.219, -0.0140, 0.0170, 0.222)], exponent=6)
    k.own_bead("desk-wear", "stand-desk", "cream", PAINT, (0.122, -0.0365, 0.142), (0.0520, 0.0050, 0.0700))
    k.own("ledge", "stand-desk", "grass", PAINT, [(-0.164, 0.0240, 0.0360, 0.222), (-0.154, 0.0240, 0.0460, 0.240), (-0.124, 0.0240, 0.0460, 0.240), (-0.114, 0.0240, 0.0360, 0.222)], exponent=6)

    k.box("bottom", "flute-case", "shade", SHELL, -0.350, 0.006, -0.210, 0.212, 0.006, 0.066)
    k.box("pad", "flute-case", "cherry", PLUSH, -0.350, 0.013, -0.210, 0.196, 0.0025, 0.050)
    k.box("wall-back", "flute-case", "shade", SHELL, -0.350, 0.020, -0.146, 0.226, 0.020, 0.015)
    k.box("wall-left-end", "flute-case", "shade", SHELL, -0.561, 0.020, -0.210, 0.015, 0.020, 0.056)
    k.box("wall-right-end", "flute-case", "shade", SHELL, -0.139, 0.020, -0.210, 0.015, 0.020, 0.056)
    k.box("wall-front", "flute-case", "shade", SHELL, -0.350, 0.020, -0.275, 0.226, 0.020, 0.015)
    k.bend("handle", "flute-case", "ink", SHELL, [(-0.402, 0.021, -0.284, 0.0110), (-0.384, 0.021, -0.302, 0.0130), (-0.316, 0.021, -0.302, 0.0130), (-0.298, 0.021, -0.284, 0.0110)])
    k.bead("scuff", "flute-case", "cream", SHELL, (-0.200, 0.0200, -0.2905), (0.0500, 0.0180, 0.0040))
    slab(k, "lid-top", "flute-lid", "shade", SHELL, -0.026, 0.426, 0.0425, -0.0550, 0.0060, 0.0740)
    slab(k, "lid-lining", "flute-lid", "cherry", PLUSH, 0.004, 0.396, 0.0340, -0.0550, 0.0030, 0.0500)
    slab(k, "lid-rim-back", "flute-lid", "shade", SHELL, -0.026, 0.426, 0.0220, 0.0040, 0.0220, 0.0130)
    slab(k, "lid-rim-left-end", "flute-lid", "shade", SHELL, -0.026, 0.004, 0.0220, -0.0550, 0.0220, 0.0560)
    slab(k, "lid-rim-right-end", "flute-lid", "shade", SHELL, 0.396, 0.426, 0.0220, -0.0550, 0.0220, 0.0560)
    slab(k, "lid-rim-front", "flute-lid", "shade", SHELL, -0.026, 0.426, 0.0220, -0.1150, 0.0220, 0.0140)
    k.own_bead("lid-label", "flute-lid", "sunflower", PAPER, (0.3050, 0.0300, -0.0560), (0.0620, 0.0025, 0.0380))
    turned(k, "body-tube", "body", "cream", SILVER, [(-0.012, 0.0180), (0.0, 0.0215), (0.330, 0.0215), (0.338, 0.0180)], v=0.010, w=0.002)
    k.own_bead("cup-g1", "body", "sky", SILVER, (0.2350, 0.0310, 0.002), (0.0420, 0.0080, 0.0205))
    k.own_bead("rh-cup-e", "rh-keys", "sky", SILVER, (0.0145, 0.0225, -0.0560), (0.0205, 0.0080, 0.0420))
    turned(k, "head-tube", "head", "cream", SILVER, [(-0.020, 0.0170), (-0.006, 0.0215), (0.186, 0.0215), (0.197, 0.0170)], v=0.010, w=-0.002)
    k.own_bead("lip-plate", "head", "sunflower", WORN, (0.1050, 0.0300, -0.002), (0.0440, 0.0090, 0.0240))
    turned(k, "foot-tube", "foot", "cream", SILVER, [(0.0, 0.0180), (0.008, 0.0215), (0.128, 0.0215), (0.138, 0.0180)], v=0.010, w=-0.002)
    k.own_bead("foot-cup-c-sharp", "foot", "sky", SILVER, (0.0680, 0.0310, -0.002), (0.0420, 0.0080, 0.0205))

    k.box("p-bottom", "picc-case", "shade", SHELL, -0.400, 0.005, -0.412, 0.116, 0.005, 0.054)
    k.box("p-pad", "picc-case", "cherry", PLUSH, -0.400, 0.011, -0.412, 0.100, 0.002, 0.040)
    k.box("p-wall-back", "picc-case", "shade", SHELL, -0.400, 0.017, -0.362, 0.123, 0.017, 0.010)
    k.box("p-wall-left-end", "picc-case", "shade", SHELL, -0.513, 0.017, -0.412, 0.010, 0.017, 0.046)
    k.box("p-wall-right-end", "picc-case", "shade", SHELL, -0.287, 0.017, -0.412, 0.010, 0.017, 0.046)
    k.box("p-wall-front", "picc-case", "shade", SHELL, -0.400, 0.017, -0.462, 0.123, 0.017, 0.010)
    k.bead("p-scuff", "picc-case", "cream", SHELL, (-0.462, 0.0170, -0.4725), (0.0420, 0.0150, 0.0040))
    slab(k, "p-lid-top", "picc-lid", "shade", SHELL, -0.023, 0.223, 0.0340, -0.0425, 0.0055, 0.0570)
    slab(k, "p-lid-lining", "picc-lid", "cherry", PLUSH, 0.0, 0.200, 0.0265, -0.0395, 0.0025, 0.0400)
    slab(k, "p-lid-rim-back", "picc-lid", "shade", SHELL, -0.023, 0.223, 0.0175, 0.0060, 0.0175, 0.0090)
    slab(k, "p-lid-rim-left-end", "picc-lid", "shade", SHELL, -0.023, -0.003, 0.0175, -0.0395, 0.0175, 0.0460)
    slab(k, "p-lid-rim-right-end", "picc-lid", "shade", SHELL, 0.203, 0.223, 0.0175, -0.0395, 0.0175, 0.0460)
    slab(k, "p-lid-rim-front", "picc-lid", "shade", SHELL, -0.023, 0.223, 0.0175, -0.0895, 0.0175, 0.0100)
    turned(k, "p-body-tube", "picc-body", "cream", SILVER, [(0.0, 0.0145), (0.006, 0.0180), (0.178, 0.0180), (0.186, 0.0145)], v=0.008, w=0.003)
    k.own_bead("p-cup-3", "picc-body", "sky", SILVER, (0.0900, 0.0255, 0.003), (0.0480, 0.0070, 0.0175))
    turned(k, "p-head-tube", "picc-head", "cream", SILVER, [(-0.013, 0.0145), (-0.004, 0.0180), (0.128, 0.0180), (0.137, 0.0145)], v=0.008, w=-0.003)
    k.own_bead("p-lip-plate", "picc-head", "sunflower", WORN, (0.0860, 0.0245, -0.003), (0.0340, 0.0080, 0.0200))
    return (
        text("The pictogram: a tilted green board on a black tripod with one bare ring, beside it a big and a small cocoa box with cherry inside, in each two cream bars with a blue and a yellow oval.", "Das Piktogramm: ein schräges grünes Brett auf einem schwarzen Dreibein mit einem blanken Ring, daneben eine große und eine kleine kakaobraune Kiste, innen kirschrot, in jeder zwei cremeweiße Balken mit einem blauen und einem gelben Oval."),
        text("Flute joints 43 mm thick (2.2 times) on an axis lifted by 10 mm, piccolo 36 mm lifted by 8 mm, all joints of one instrument by the same amount; the two rows are pushed 4 and 6 mm further apart, so an assembled instrument has a barely visible step. Blue ovals 84 to 96 mm long, lip plates 88 by 48 mm and 68 by 40 mm, desk 44 mm thick, mast 24 to 32 mm, legs 23 to 30 mm, hub 94 mm, case walls 20 to 30 mm. The small case is 246 by 120 mm instead of 200 by 75 mm. Pen 0.04 (0.1 mm contour).", "Flötenteile 43 mm dick (2,2-fach) auf einer um 10 mm gehobenen Achse, Piccolo 36 mm um 8 mm gehoben, alle Teile eines Instruments um dasselbe Maß; die zwei Reihen sind 4 und 6 mm weiter auseinandergerückt, ein zusammengestecktes Instrument hat darum einen kaum sichtbaren Absatz. Blaue Ovale 84 bis 96 mm lang, Mundlochplatten 88 auf 48 mm und 68 auf 40 mm, Pult 44 mm dick, Mast 24 bis 32 mm, Beine 23 bis 30 mm, Nabe 94 mm, Kofferwände 20 bis 30 mm. Der kleine Koffer misst 246 auf 120 mm statt 200 auf 75 mm. Stift 0,04 (0,1 mm Kontur)."),
        text("The keywork is one long blue oval per joint, the one of the right hand on its own bone. The stand has one tapered mast, its feet are the swollen ends of the legs. Both cases stay hollow with four walls and an open lid. Traces of use: yellow lip plates, one scuff per case, the label, one bare ring, the worn patch on the desk.", "Die Mechanik ist ein langes blaues Oval je Teil, das der rechten Hand auf eigenem Knochen. Der Ständer hat einen einzigen, sich verjüngenden Mast, seine Füße sind die geschwollenen Enden der Beine. Beide Koffer bleiben hohl mit vier Wänden und offenem Deckel. Gebrauchsspuren: gelbe Mundlochplatten, je Koffer eine Schürfstelle, das Etikett, ein blanker Ring, die abgewetzte Stelle am Pult."),
        text("Tarnish, mouth holes, crowns, sockets, latches, clamp, tilt block, desk bead, lip of the ledge, second bare ring and every smaller part.", "Anlauf, Mundlöcher, Kronen, Hülsen, Schlösser, Klemme, Neigeblock, Pultsicke, Lippe der Ablage, zweiter blanker Ring und alle kleineren Teile."),
    )


def confetti(k):
    k.pen = 0.04
    for tag, foot in (("ahead", (0.536, 0.018, 0.210)), ("left", (0.182, 0.018, 0.414)), ("right", (0.182, 0.018, 0.006))):
        k.bar("leg-" + tag, "stand", "ink", PAINT, (0.300, 0.310, 0.210), foot, 0.0120, 0.0180)
    k.bar("lower-tube", "stand", "ink", PAINT, (0.300, 0.310, 0.210), (0.300, 1.090, 0.210), 0.0160, 0.0140)
    k.bead("chip-2", "stand", "cream", BARE, (0.300, 0.620, 0.210), (0.0560, 0.0800, 0.0560))
    k.own("desk", "stand-desk", "grass", PAINT, [(-0.125, -0.0400, 0.0360, 0.210), (-0.090, -0.0400, 0.0480, 0.240), (0.170, -0.0400, 0.0480, 0.240), (0.212, -0.0400, 0.0360, 0.210)], exponent=5)
    k.own_bead("desk-wear", "stand-desk", "cream", PAINT, (0.080, -0.0890, 0.130), (0.0600, 0.0080, 0.0720))

    k.box("bottom", "flute-case", "shade", SHELL, -0.350, 0.015, -0.1682, 0.222, 0.015, 0.0682)
    slab(k, "lid-top", "flute-lid", "shade", SHELL, -0.026, 0.426, 0.0660, -0.0850, 0.0070, 0.0850)
    slab(k, "lid-lining", "flute-lid", "cherry", PLUSH, -0.020, 0.420, 0.0580, -0.0850, 0.0030, 0.0810)
    k.own("body-tube", "body", "cream", SILVER, [(-0.018, 0.014, 0.0200, 0.0480), (0.004, 0.014, 0.0280, 0.0650), (0.324, 0.014, 0.0280, 0.0650), (0.344, 0.014, 0.0200, 0.0480)], w=0.0158)
    k.own_bead("rh-cup-e", "rh-keys", "sky", SILVER, (0.0288, 0.0300, -0.1330), (0.0600, 0.0100, 0.0650))
    k.own("head-tube", "head", "cream", SILVER, [(-0.018, 0.014, 0.0190, 0.0450), (0.000, 0.014, 0.0260, 0.0610), (0.186, 0.014, 0.0260, 0.0610), (0.204, 0.014, 0.0190, 0.0450)], w=0.0678)
    k.own("foot-tube", "foot", "cream", SILVER, [(-0.008, 0.014, 0.0190, 0.0450), (0.010, 0.014, 0.0260, 0.0610), (0.126, 0.014, 0.0260, 0.0610), (0.142, 0.014, 0.0190, 0.0450)], w=0.0678)

    k.box("p-bottom", "picc-case", "shade", SHELL, -0.400, 0.015, -0.4245, 0.122, 0.015, 0.0605)
    slab(k, "p-lid-top", "picc-lid", "shade", SHELL, -0.032, 0.232, 0.0190, -0.0575, 0.0070, 0.0575)
    slab(k, "p-lid-lining", "picc-lid", "cherry", PLUSH, -0.026, 0.226, 0.0110, -0.0575, 0.0030, 0.0540)
    k.own("p-body-tube", "picc-body", "cream", SILVER, [(-0.014, 0.001, 0.0100, 0.0420), (0.004, 0.001, 0.0140, 0.0570), (0.180, 0.001, 0.0140, 0.0570), (0.198, 0.001, 0.0100, 0.0420)], w=-0.0305)
    k.own("p-head-tube", "picc-head", "cream", SILVER, [(-0.034, 0.001, 0.0095, 0.0400), (-0.018, 0.001, 0.0130, 0.0530), (0.140, 0.001, 0.0130, 0.0530), (0.156, 0.001, 0.0095, 0.0400)], w=0.0015)
    k.lead(("body", "picc-body"), "p", 0.020)
    k.lead(("rh-keys",), "p", 0.050)
    return (
        text("The confetti: a green board on black sticks with a cream ball halfway up, and beside it a big and a small cocoa box, each filled to the brim with one cream bar and with a cherry-lined lid standing behind it; the big bar wears one blue dot.", "Das Konfetti: ein grünes Brett auf schwarzen Stäben mit einer cremeweißen Kugel auf halber Höhe, daneben ein großer und ein kleiner kakaobrauner Kasten, jeder randvoll mit einem cremeweißen Riegel und dahinter ein kirschrot gefütterter stehender Deckel; der große Riegel trägt einen blauen Punkt."),
        text("At this scale the 0.1 mm contour is 50 mm wide, so each case shows one colour per view: from above the cream bar, from the latch side the cherry lining. The flute joints are flat bars 122 to 130 mm wide (6 times) and 52 to 56 mm high, the piccolo joints 106 to 114 by 26 to 28 mm; the two rows of each case are pulled onto one line, so the assembled flute shows a step of 52 mm and the piccolo one of 32 mm. The flute tray is 136 mm wide and moved 40 mm towards its lid, the piccolo tray 121 mm, which leaves 90 mm between the two figures. Lids 14 mm thick, 170 and 115 mm high, closing over the bars. Dot 130 by 120 mm. Desk 96 mm thick, mast 28 to 32 mm, legs 24 to 36 mm, bare patch swollen to a ball of 112 by 160 mm.", "In diesem Maßstab ist die 0,1-mm-Kontur 50 mm breit, darum zeigt jeder Koffer je Ansicht eine Farbe: von oben den cremeweißen Riegel, von der Verschlussseite das kirschrote Futter. Die Flötenteile sind flache Riegel 122 bis 130 mm breit (6-fach) und 52 bis 56 mm hoch, die Piccoloteile 106 bis 114 auf 26 bis 28 mm; die zwei Reihen jedes Koffers sind auf eine Linie gezogen, die zusammengesteckte Flöte zeigt darum einen Absatz von 52 mm, das Piccolo einen von 32 mm. Die Flötenschale ist 136 mm breit und um 40 mm zum Deckel gerückt, die Piccoloschale 121 mm, zwischen den beiden Figuren bleiben 90 mm. Deckel 14 mm dick, 170 und 115 mm hoch, sie schließen über den Riegeln. Punkt 130 auf 120 mm. Pult 96 mm dick, Mast 28 bis 32 mm, Beine 24 bis 36 mm, blanke Stelle zu einer Kugel von 112 auf 160 mm geschwollen."),
        text("Each case is a low block, a lid plate lined with cherry and one bar on top of the block: the middle joint lies over the head and foot joints, the piccolo body over its head, and each joint is still its own part on its own bone. One dot stands for the keys of the right hand on their own bone. Traces of use that survive: the bare ball on the mast and the worn patch on the desk.", "Jeder Koffer ist ein flacher Block, eine kirschrot gefütterte Deckelplatte und ein Riegel auf dem Block: das Mittelstück liegt über Kopf- und Fußstück, der Piccolokorpus über seinem Kopf, und jedes Teil bleibt ein eigenes Teil auf eigenem Knochen. Ein Punkt steht für die Klappen der rechten Hand auf eigenem Knochen. Gebrauchsspuren, die bleiben: die blanke Kugel am Mast und die abgewetzte Stelle am Pult."),
        text("Walls and hollow of the cases, plush floor, handle, label, scuffs, tarnish, lip plates, left-hand and foot keys, keys of the piccolo, ledge, hub and every smaller part.", "Wände und Höhlung der Koffer, Plüschboden, Griff, Etikett, Schürfstellen, Anlauf, Mundlochplatten, Klappen der linken Hand und des Fußes, Klappen des Piccolos, Ablage, Nabe und alle kleineren Teile."),
    )


def order(k):
    """🥞 Paint order that holds in the trays, under the closed lids, hanging from the hand and at the lips: the mast over the back of the desk, the front of a tray and the free edge of its lid over the contents, the bottom over what lies on it when the case hangs."""
    bone = {solid["id"]: solid["bone"] for solid in k.solids}

    def place(id, **views):
        if id in bone:
            k.near[id].update({view: at - {"e": -k.centre[id][2], "f": k.centre[id][0], "p": k.centre[id][1]}[view] for view, at in views.items()})

    for i, id in enumerate(("upper-tube", "lower-tube", "collar", "hub", "chip-1", "chip-2", "chip-3", "clamp", "wing-screw", "tilt-block")):
        place(id, f=0.420 + 0.001 * i)
    for id in ("collar", "hub"):
        place(id, e=-0.050)
    for i, id in enumerate(("desk", "desk-bead", "desk-bead-1", "desk-bead-2", "desk-wear")):
        place(id, f=0.400 + 0.001 * i)
    for prefix, near in (("", 0.300), ("p-", 0.480)):
        place(prefix + "bottom", e=near - 0.010, f=-0.160)
        place(prefix + "lid-rim-front", e=near + 0.010, p=0.200)
        for i, id in enumerate(FRONT):
            place(prefix + id, e=near + 0.001 * i, p=0.160 + 0.001 * i)
    k.lead(("picc-body", "picc-head"), "p", 1.300)
    k.lead(("picc-lid",), "p", 1.600)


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
