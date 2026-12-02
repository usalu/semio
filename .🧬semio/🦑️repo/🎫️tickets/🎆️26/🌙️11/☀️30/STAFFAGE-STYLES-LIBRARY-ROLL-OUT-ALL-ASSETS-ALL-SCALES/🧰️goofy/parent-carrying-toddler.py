"""🧸 Goofy parent carrying a toddler, handcrafted at 1:50, 1:100, 1:200 and 1:500: a cream bobble head under a sky beanie with a cream pompom, a sunflower scarf ring with a knot, a cherry coat bell in two swells, ink hose limbs, cream mittens and cocoa ankle boots; on the arm a second little bobble head in a cherry pompom hat on a grass-green padded pear with ink hoses, cream mitten balls and sky rubber boots.

Every number is placed by hand in rest-pose metres (ahead, up, left; the pelvis of the rig is the origin, the floor lies at -0.906) or in the frame of the bone (the toddler lies along its own bones at rest); each part is one round body that is the solid and its drawing (`c_kit.py`), so carrying, walking and hoisting move both figures in drawing and model alike.

Usage: python3 parent-carrying-toddler.py [50 100 200 500]
"""
import sys

from c_kit import Kit, text

SLUG = "👤️humans/parent-carrying-toddler"
SKIN, HAT, WOOL, DENIM, BOOT, GLOVE, SUIT, RUBBER = "skin", "knit-hat", "wool", "denim", "leather", "leather-glove", "padded-suit", "rubber"
SIDES = (("l", 1), ("r", -1))
F = -0.906


def build(scale):
    k = Kit(SLUG, scale, pen=0.04 if scale == 500 else None)
    s = {50: 0, 100: 1, 200: 2, 500: 3}[scale]
    pick = lambda *values: values[s]
    arm, leg = pick(0.028, 0.03, 0.034, 0.042), pick(0.031, 0.033, 0.037, 0.046)
    under = {"e": -0.3}
    for side, m in SIDES:
        k.noodle("thigh-" + side, "thigh-" + side, "ink", DENIM, 0.02, 0.4, leg, near=under)
        k.noodle("shank-" + side, "shank-" + side, "ink", DENIM, 0.0, 0.418, leg, near=under)
        z = m * 0.094
        if s == 0:
            k.egg("boot-" + side, "foot-" + side, "shade", BOOT, "x", [(-0.086, F + 0.054, 0.038, 0.046), (-0.062, F + 0.068, 0.068, 0.072), (0.0, F + 0.076, 0.076, 0.082), (0.085, F + 0.07, 0.07, 0.086), (0.165, F + 0.06, 0.06, 0.082), (0.222, F + 0.048, 0.048, 0.064), (0.248, F + 0.036, 0.03, 0.04)], cz=z)
            k.bead("boot-cuff-" + side, "shank-" + side, "shade", BOOT, (0.0, F + 0.15, z - m * 0.003), (0.058, 0.04, 0.06))
        elif s == 1:
            k.egg("boot-" + side, "foot-" + side, "shade", BOOT, "x", [(-0.084, F + 0.056, 0.044, 0.052), (-0.038, F + 0.076, 0.076, 0.082), (0.08, F + 0.072, 0.072, 0.088), (0.198, F + 0.056, 0.056, 0.074), (0.248, F + 0.04, 0.034, 0.044)], cz=z)
        elif s == 2:
            k.bead("boot-" + side, "foot-" + side, "shade", BOOT, (0.08, F + 0.084, m * 0.1), (0.168, 0.084, 0.092), along="x")
        else:
            k.bead("boot-" + side, "foot-" + side, "shade", BOOT, (0.07, F + 0.1, m * 0.11), (0.17, 0.1, 0.1), along="x")
    if s == 0:
        k.egg("coat-skirt", "pelvis", "cherry", WOOL, "y", [(-0.36, -0.01, 0.07, 0.086), (-0.345, -0.01, 0.13, 0.156), (-0.31, -0.01, 0.166, 0.198), (-0.24, -0.012, 0.176, 0.208), (-0.13, -0.014, 0.168, 0.198), (-0.02, -0.018, 0.154, 0.182), (0.06, -0.022, 0.136, 0.16), (0.105, -0.026, 0.106, 0.126), (0.13, -0.028, 0.058, 0.068)], exponent=2.3)
        k.egg("coat", "thorax", "cherry", WOOL, "y", [(0.02, -0.03, 0.06, 0.07), (0.035, -0.03, 0.104, 0.124), (0.06, -0.03, 0.132, 0.156), (0.12, -0.032, 0.146, 0.174), (0.2, -0.034, 0.144, 0.17), (0.28, -0.034, 0.132, 0.154), (0.35, -0.032, 0.112, 0.128), (0.4, -0.03, 0.084, 0.094), (0.43, -0.03, 0.046, 0.052)])
        k.bead("button-top", "thorax", "sunflower", WOOL, (0.114, 0.15, 0.03), (0.016, 0.032, 0.032), role="detail")
        k.bead("button-low", "pelvis", "sunflower", WOOL, (0.146, -0.12, 0.03), (0.016, 0.032, 0.032), role="detail")
    elif s == 1:
        k.egg("coat-skirt", "pelvis", "cherry", WOOL, "y", [(-0.36, -0.01, 0.08, 0.096), (-0.33, -0.01, 0.158, 0.19), (-0.24, -0.012, 0.176, 0.208), (-0.06, -0.016, 0.16, 0.188), (0.06, -0.022, 0.136, 0.16), (0.11, -0.026, 0.098, 0.116), (0.13, -0.028, 0.058, 0.068)], exponent=2.3)
        k.egg("coat", "thorax", "cherry", WOOL, "y", [(0.02, -0.03, 0.06, 0.07), (0.05, -0.03, 0.126, 0.15), (0.13, -0.032, 0.146, 0.174), (0.26, -0.034, 0.136, 0.158), (0.36, -0.032, 0.106, 0.12), (0.43, -0.03, 0.046, 0.052)])
    elif s == 2:
        k.egg("coat-skirt", "pelvis", "cherry", WOOL, "y", [(-0.37, -0.01, 0.08, 0.096), (-0.33, -0.01, 0.152, 0.182), (-0.25, -0.012, 0.176, 0.208), (-0.11, -0.014, 0.17, 0.2), (0.02, -0.02, 0.15, 0.176), (0.09, -0.024, 0.116, 0.136), (0.13, -0.028, 0.058, 0.068)])
        k.bead("coat", "thorax", "cherry", WOOL, (-0.032, 0.22, 0.0), (0.15, 0.215, 0.176))
    else:
        k.bead("coat-skirt", "pelvis", "cherry", WOOL, (-0.012, -0.13, 0.0), (0.19, 0.27, 0.222))
        k.bead("coat", "thorax", "cherry", WOOL, (-0.032, 0.23, 0.0), (0.166, 0.2, 0.2))
    over = {"e": 0.05, "f": 0.05}
    k.bead("scarf", "thorax", "sunflower", WOOL, (-0.022, pick(0.37, 0.37, 0.372, 0.378), 0.0), pick((0.134, 0.05, 0.156), (0.138, 0.054, 0.16), (0.146, 0.062, 0.168), (0.156, 0.07, 0.178)), near=over)
    if s <= 1:
        k.bead("scarf-knot", "thorax", "sunflower", WOOL, (pick(0.1, 0.098), 0.335, 0.075), pick((0.044, 0.052, 0.05), (0.05, 0.058, 0.056)), near=over)
    for side, m in SIDES:
        k.noodle("arm-" + side, "upper-arm-" + side, "ink", WOOL, 0.0, 0.316, arm, w0=0.0, w1=m * 0.01, near=under)
        k.noodle("forearm-" + side, "forearm-" + side, "ink", WOOL, 0.0, 0.248, arm)
    if s == 0:
        k.egg("head", "head", "cream", SKIN, "y", [(0.335, -0.02, 0.056, 0.068), (0.349, -0.02, 0.104, 0.124), (0.378, -0.018, 0.144, 0.172), (0.424, -0.016, 0.172, 0.206), (0.49, -0.014, 0.188, 0.232), (0.565, -0.014, 0.192, 0.24), (0.64, -0.014, 0.187, 0.234), (0.706, -0.016, 0.17, 0.212), (0.76, -0.018, 0.143, 0.176), (0.8, -0.02, 0.108, 0.132), (0.826, -0.02, 0.07, 0.085), (0.838, -0.02, 0.036, 0.044)])
    elif s == 1:
        k.egg("head", "head", "cream", SKIN, "y", [(0.335, -0.02, 0.066, 0.08), (0.364, -0.02, 0.13, 0.156), (0.434, -0.016, 0.176, 0.212), (0.556, -0.014, 0.192, 0.24), (0.668, -0.014, 0.18, 0.224), (0.758, -0.018, 0.144, 0.178), (0.815, -0.02, 0.09, 0.108), (0.838, -0.02, 0.042, 0.05)])
    else:
        k.bead("head", "head", "cream", SKIN, (-0.014, 0.587, 0.0), (0.192, 0.253, 0.24))
    top = {"f": 0.1}
    k.bead("beanie", "head", "sky", HAT, (-0.024, pick(0.752, 0.752, 0.75, 0.74), 0.0), pick((0.176, 0.1, 0.218), (0.176, 0.1, 0.218), (0.18, 0.104, 0.222), (0.184, 0.114, 0.226)), near=top)
    if s <= 1:
        k.bead("beanie-rim", "head", "sky", HAT, (-0.018, 0.688, 0.0), pick((0.192, 0.036, 0.24), (0.194, 0.044, 0.242)), near=top)
    k.bead("pompom", "head", "cream", HAT, (-0.03, pick(0.872, 0.872, 0.874, 0.872), 0.0), pick((0.05, 0.05, 0.05), (0.052, 0.052, 0.052), (0.06, 0.06, 0.06), (0.066, 0.066, 0.066)), near=top)
    if s <= 2:
        eye = pick((0.014, 0.048, 0.026), (0.016, 0.05, 0.03), (0.02, 0.046, 0.042))
        for side, m in SIDES:
            k.bead("eye-" + side, "head", "ink", SKIN, (pick(0.166, 0.166, 0.16), 0.6, m * pick(0.082, 0.086, 0.094)), eye, role="detail")
    k.bead("nose", "head", "cherry", SKIN, (pick(0.18, 0.178, 0.176, 0.17), 0.524, 0.0), pick((0.037, 0.035, 0.041), (0.045, 0.044, 0.047), (0.06, 0.058, 0.062), (0.072, 0.07, 0.076)))
    if s == 0:
        k.bend("smile", "head", "ink", SKIN, [(0.14, 0.476, -0.106, 0.008), (0.154, 0.449, -0.07, 0.016), (0.168, 0.432, 0.0, 0.02), (0.154, 0.449, 0.07, 0.016), (0.14, 0.476, 0.106, 0.008)], role="detail", sagittal=False)
    for side, m in SIDES:
        hand = "hand-" + side
        if s == 0:
            k.noodle("cuff-" + side, hand, "cream", GLOVE, -0.014, 0.01, 0.045)
            k.own("palm-" + side, hand, "cream", GLOVE, [(0.0, 0.0, 0.033, 0.03), (0.03, 0.0, 0.057, 0.047), (0.074, 0.0, 0.065, 0.053), (0.114, 0.0, 0.055, 0.045), (0.134, 0.0, 0.033, 0.03)])
            k.own_rope("thumb-" + side, hand, "cream", GLOVE, (0.04, 0.05, 0.0), (0.076, 0.106, 0.0), 0.025)
            for name, v in (("index", 0.045), ("middle", 0.0), ("little", -0.045)):
                k.noodle(name + "-" + side, hand, "cream", GLOVE, 0.114, 0.166, 0.026, v=v)
        elif s == 1:
            k.own("palm-" + side, hand, "cream", GLOVE, [(-0.01, 0.0, 0.036, 0.034), (0.03, 0.0, 0.062, 0.052), (0.09, 0.0, 0.072, 0.058), (0.148, 0.0, 0.062, 0.05), (0.184, 0.0, 0.034, 0.03)])
            k.own_rope("thumb-" + side, hand, "cream", GLOVE, (0.04, 0.05, 0.0), (0.074, 0.1, 0.0), 0.034)
        else:
            k.own_bead("palm-" + side, hand, "cream", GLOVE, (pick(0, 0, 0.08, 0.075), 0.0, 0.0), pick(0, 0, (0.1, 0.08, 0.07), (0.115, 0.1, 0.09)))
    hose = pick(0.02, 0.023, 0.028, 0.034)
    for side, m in SIDES:
        k.noodle("toddler-thigh-" + side, "toddler-thigh-" + side, "ink", SUIT, 0.02, 0.18, hose, near={"f": 0.5})
        k.noodle("toddler-shank-" + side, "toddler-shank-" + side, "ink", SUIT, 0.0, 0.17, hose, near={"f": 0.8})
        foot = "toddler-foot-" + side
        if s <= 1:
            k.own("toddler-boot-" + side, foot, "sky", RUBBER, pick([(-0.036, 0.0, 0.026, 0.026), (-0.02, 0.0, 0.042, 0.04), (0.02, 0.0, 0.048, 0.044), (0.07, 0.0, 0.046, 0.042), (0.105, 0.0, 0.036, 0.034), (0.122, 0.0, 0.02, 0.02)], [(-0.036, 0.0, 0.03, 0.03), (-0.01, 0.0, 0.05, 0.046), (0.07, 0.0, 0.05, 0.046), (0.11, 0.0, 0.036, 0.034), (0.124, 0.0, 0.022, 0.022)]), near={"f": 0.9})
        else:
            k.own_bead("toddler-boot-" + side, foot, "sky", RUBBER, (0.045, 0.0, 0.0), pick(0, 0, (0.085, 0.06, 0.06), (0.088, 0.066, 0.064)), near={"f": 0.9})
    if s == 0:
        k.own("toddler-suit", "toddler-torso", "grass", SUIT, [(-0.06, 0.0, 0.04, 0.05), (-0.04, 0.0, 0.085, 0.1), (0.0, 0.0, 0.105, 0.122), (0.07, 0.0, 0.11, 0.128), (0.15, 0.0, 0.1, 0.116), (0.22, 0.0, 0.082, 0.094), (0.27, 0.0, 0.055, 0.062), (0.29, 0.0, 0.03, 0.034)])
        k.own("toddler-head", "toddler-head", "cream", SKIN, [(-0.036, 0.0, 0.04, 0.05), (-0.016, 0.0, 0.075, 0.09), (0.02, 0.0, 0.098, 0.118), (0.07, 0.0, 0.108, 0.13), (0.12, 0.0, 0.104, 0.125), (0.165, 0.0, 0.085, 0.102), (0.195, 0.0, 0.055, 0.066), (0.21, 0.0, 0.028, 0.034)])
    elif s == 1:
        k.own("toddler-suit", "toddler-torso", "grass", SUIT, [(-0.06, 0.0, 0.046, 0.056), (-0.03, 0.0, 0.094, 0.11), (0.06, 0.0, 0.11, 0.128), (0.17, 0.0, 0.096, 0.11), (0.25, 0.0, 0.066, 0.076), (0.29, 0.0, 0.032, 0.036)])
        k.own("toddler-head", "toddler-head", "cream", SKIN, [(-0.036, 0.0, 0.046, 0.056), (-0.006, 0.0, 0.086, 0.104), (0.07, 0.0, 0.108, 0.13), (0.14, 0.0, 0.098, 0.118), (0.19, 0.0, 0.062, 0.074), (0.21, 0.0, 0.03, 0.036)])
    else:
        k.own_bead("toddler-suit", "toddler-torso", "grass", SUIT, (0.112, 0.0, 0.0), pick(0, 0, (0.176, 0.112, 0.13), (0.18, 0.12, 0.138)))
        k.own_bead("toddler-head", "toddler-head", "cream", SKIN, (0.087, 0.0, 0.0), pick(0, 0, (0.124, 0.108, 0.13), (0.126, 0.112, 0.134)))
    k.own_bead("toddler-hat", "toddler-head", "cherry", HAT, (pick(0.152, 0.152, 0.15, 0.146), 0.012, 0.0), pick((0.066, 0.096, 0.116), (0.068, 0.098, 0.118), (0.074, 0.102, 0.122), (0.082, 0.108, 0.128)))
    if s <= 2:
        k.own_bead("toddler-pompom", "toddler-head", "cream", HAT, (pick(0.236, 0.238, 0.24), 0.016, 0.0), pick((0.034, 0.034, 0.034), (0.042, 0.042, 0.042), (0.06, 0.06, 0.06)))
    if s <= 1:
        k.own_bead("toddler-nose", "toddler-head", "cherry", SKIN, (0.062, pick(-0.11, -0.108), 0.0), pick((0.025, 0.025, 0.027), (0.04, 0.04, 0.042)), near={"f": 0.3})
        for side, m in SIDES:
            k.own_bead("toddler-eye-" + side, "toddler-head", "ink", SKIN, (0.108, pick(-0.098, -0.096), m * pick(0.046, 0.05)), pick((0.028, 0.01, 0.015), (0.03, 0.012, 0.02)), role="detail", near={"f": 0.3})
    for side, m in SIDES:
        k.noodle("toddler-arm-" + side, "toddler-arm-" + side, "ink", SUIT, 0.0, 0.135, hose)
        k.noodle("toddler-forearm-" + side, "toddler-forearm-" + side, "ink", SUIT, 0.0, 0.11, hose)
        k.own_bead("toddler-mitten-" + side, "toddler-hand-" + side, "cream", SKIN, (pick(0.03, 0.032, 0.036, 0.034), 0.0, 0.0), pick((0.042, 0.036, 0.036), (0.046, 0.04, 0.04), (0.062, 0.06, 0.06), (0.062, 0.056, 0.056)), near={"f": 0.4})
    k.finish()
    essence = pick(
        text("Two bobble heads for the price of one: a beaming parent under a sky pompom beanie in a cherry coat bell, and on the arm a tiny grass-green padded pear with its own big head, cherry pompom hat, mitten balls and dangling sky boots.", "Zwei Wackelköpfe zum Preis von einem: ein strahlender Elternteil unter himmelblauer Bommelmütze in kirschroter Mantelglocke, und auf dem Arm eine winzige grasgrüne Polsterbirne mit eigenem großem Kopf, kirschroter Bommelmütze, Fäustlingskugeln und baumelnden blauen Stiefeln."),
        text("The toy pair: parent with beanie, scarf ring and knot, coat in two swells, hoses, mittens and boots; toddler with head, hat, pompom, eyes and nose, suit pear, hoses, mitten balls and boots.", "Das Spielzeugpaar: Elternteil mit Mütze, Schalring und Knoten, Mantel in zwei Schwellungen, Schläuchen, Fäustlingen und Stiefeln; Kleinkind mit Kopf, Mütze, Bommel, Augen und Nase, Anzugbirne, Schläuchen, Fäustlingskugeln und Stiefeln."),
        text("The pictogram pair: a big head with a sky cap on a sunflower ring and cherry balls, and a small cream ball with a cherry cap on a grass ball with thin hoses and sky boot dots.", "Das Piktogramm-Paar: ein großer Kopf mit blauer Kappe auf gelbem Ring und Kirschkugeln, und eine kleine cremefarbene Kugel mit Kirschkappe auf grüner Kugel mit dünnen Schläuchen und blauen Stiefelpunkten."),
        text("Confetti: a cream head ball with a sky top, a sunflower ring, two cherry balls on fat ink hoses, and beside them a small cream, cherry and grass cluster with sky dots.", "Konfetti: eine cremefarbene Kopfkugel mit blauer Haube, ein gelber Ring, zwei Kirschkugeln auf dicken Tuscheschläuchen und daneben ein kleines cremefarben-kirschrot-grünes Knäuel mit blauen Punkten."))
    proportions = pick(
        text("Parent head 0.50 m of 1.74 m, 0.48 m wide and 0.38 m deep, the beanie with pompom 0.09 m higher; coat 0.35 m at the chest, 0.42 m at the mid-thigh hem. Toddler head 0.25 m of 0.87 m and 0.26 m wide, suit 0.26 m wide, boots 0.16 m, mitten balls 0.08 m, hoses 0.04 m; every pivot of both figures is that of the rig.", "Elternkopf 0,50 m von 1,74 m, 0,48 m breit und 0,38 m tief, die Mütze mit Bommel 0,09 m höher; Mantel 0,35 m an der Brust, 0,42 m am Saum auf halber Oberschenkelhöhe. Kleinkindkopf 0,25 m von 0,87 m und 0,26 m breit, Anzug 0,26 m breit, Stiefel 0,16 m, Fäustlingskugeln 0,08 m, Schläuche 0,04 m; jeder Drehpunkt beider Figuren ist der des Rigs."),
        text("Heads as at 1:50; parent eyes 0.06 m, nose 0.09 m; toddler nose swollen to 0.08 m, eyes to 0.04 m, pompom 0.08 m, hoses 0.046 m.", "Köpfe wie bei 1:50; Elternaugen 0,06 m, Nase 0,09 m; Kleinkindnase auf 0,08 m, Augen auf 0,04 m geschwollen, Bommel 0,08 m, Schläuche 0,046 m."),
        text("Heads as at 1:50; parent nose swollen to 0.12 m, eye dots 0.08 m, pompoms 0.12 m, hoses 1.2 times (toddler 1.4 times), hands 0.16 m and toddler mittens and boots 0.12 m balls.", "Köpfe wie bei 1:50; Elternnase auf 0,12 m geschwollen, Augenpunkte 0,08 m, Bommel 0,12 m, Schläuche 1,2-fach (Kleinkind 1,4-fach), Hände 0,16-m- und Kleinkindfäustlinge und -stiefel 0,12-m-Kugeln."),
        text("Heads as at 1:50; parent nose swollen to 0.15 m (twice), pompom 0.13 m, hoses 1.5 times (toddler 1.7 times), hands and boots 0.2 m balls, toddler mittens and boots 0.11 to 0.13 m; drawn with the 0.04 mm pen of small figures.", "Köpfe wie bei 1:50; Elternnase auf 0,15 m geschwollen (doppelt), Bommel 0,13 m, Schläuche 1,5-fach (Kleinkind 1,7-fach), Hände und Stiefel 0,2-m-Kugeln, Kleinkindfäustlinge und -stiefel 0,11 bis 0,13 m; mit dem 0,04-mm-Stift kleiner Figuren gezeichnet."))
    simplified = pick(
        text("The coat is a pear on the thorax and a bell skirt on the pelvis with two sunflower buttons; the scarf is a ring with a knot; jeans and sleeves are ink hoses; the gloved hand is cuff, palm, thumb and three finger bumps; the ankle boot is a bump shoe with a rolled cuff; the beanie is a dome with a rolled rim and a pompom. The toddler is its own rubber-hose figure on its own bones: head, hat dome, pompom, pie eyes and nose, a padded pear, one hose per limb bone, a mitten ball per hand and a boot per foot.", "Der Mantel ist eine Birne am Brustkorb und ein Glockenrock am Becken mit zwei gelben Knöpfen; der Schal ist ein Ring mit Knoten; Jeans und Ärmel sind Tuscheschläuche; die behandschuhte Hand ist Manschette, Handfläche, Daumen und drei Fingerhöcker; die Stiefelette ist ein Knubbelschuh mit Rollrand; die Mütze ist eine Kuppel mit Rollrand und Bommel. Das Kleinkind ist eine eigene Gummischlauch-Figur an eigenen Knochen: Kopf, Mützenkuppel, Bommel, Augen und Nase, eine Polsterbirne, ein Schlauch je Gliedknochen, eine Fäustlingskugel je Hand und ein Stiefel je Fuß."),
        text("Fingers and cuff merged into a mitten with a thumb, the boot cuffs into the boots; fewer sections on heads, coat, skirt, suit and boots.", "Finger und Manschette sind zum Fäustling mit Daumen, die Stiefelränder mit den Stiefeln verschmolzen; weniger Schnitte an Köpfen, Mantel, Rock, Anzug und Stiefeln."),
        text("Mitten and thumb merged into one ball per hand; heads, coat, toddler suit and toddler boots are balls; the scarf knot merged into the ring, the beanie rim into the beanie.", "Fäustling und Daumen sind zu einer Kugel je Hand verschmolzen; Köpfe, Mantel, Kleinkindanzug und Kleinkindstiefel sind Kugeln; der Schalknoten ist im Ring, der Mützenrand in der Mütze aufgegangen."),
        text("The toddler's pompom merged into its hat; the coat skirt is a ball.", "Der Bommel des Kleinkinds ist in seiner Mütze aufgegangen; der Mantelrock ist eine Kugel."))
    omitted = pick(
        text("Necks, ears, the toddler's zip, collar, cheeks and smile, pockets, laces, finger joints and every hatch.", "Hälse, Ohren, Reißverschluss, Kragen, Wangen und Lächeln des Kleinkinds, Taschen, Schnürsenkel, Fingergelenke und jede Schraffur."),
        text("As at 1:50, and the parent's smile, the buttons, the cuffs and the fingers.", "Wie bei 1:50, dazu das Lächeln des Elternteils, die Knöpfe, Manschetten und Finger."),
        text("As at 1:100, and the thumbs and the toddler's nose and eyes (below the smallest printable blob).", "Wie bei 1:100, dazu die Daumen sowie Nase und Augen des Kleinkinds (unter dem kleinsten druckbaren Klecks)."),
        text("As at 1:200, and the parent's eyes.", "Wie bei 1:200, dazu die Augen des Elternteils."))
    notes = text("Drawn by hand as two rubber-hose characters on the rig of parent and toddler, one figure for drawing and body at each of the four scales: every part is one round body in space whose projections are the three views, so standing, walking and hoisting move parent and child in drawing and model alike.", "Von Hand als zwei Gummischlauch-Figuren auf dem Rig von Elternteil und Kleinkind gezeichnet, je Maßstab eine Figur für Zeichnung und Körper: jedes Teil ist ein runder Körper im Raum, dessen Projektionen die drei Ansichten sind, sodass Stehen, Gehen und Hochnehmen Elternteil und Kind in Zeichnung und Modell gleich bewegen.")
    decisions = {"essence": essence, "proportions": proportions, "simplified": simplified, "omitted": omitted}
    k.write(decisions, decisions, notes)


for value in sys.argv[1:] or ("50", "100", "200", "500"):
    build(int(value))
