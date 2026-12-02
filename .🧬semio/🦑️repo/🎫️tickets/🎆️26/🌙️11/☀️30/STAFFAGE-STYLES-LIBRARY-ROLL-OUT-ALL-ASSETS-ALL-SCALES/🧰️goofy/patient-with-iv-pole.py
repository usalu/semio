"""💧 Goofy patient with an IV pole, handcrafted at 1:50, 1:100, 1:200 and 1:500: a cream bobble head with three cocoa bed-hair tufts, a sky gown bell with a flared skirt and a bow at the back, bare ink hose limbs, cream mittens, grass slippers with sunflower pompoms, and an ink pole on a five-legged star with sunflower castors, a hooked top bar, a cream drip bag with its tube and a sunflower pump.

Every number is placed by hand in rest-pose metres (ahead, up, left; the floor lies at 0) or in the frame of the bone (the pole stands along its own bone: along is up, normal is backwards, lateral is left); each part is one round body that is the solid and its drawing (`e_kit.py`).

Usage: python3 patient-with-iv-pole.py [50 100 200 500]
"""
import sys

from e_kit import Carry, text

SLUG = "👤️humans/patient-with-iv-pole"
SKIN, HAIR, GOWN, LEG, SLIPPER, STEEL, CASTOR, SALINE, PUMP = "skin", "hair", "gown-cotton", "leg-skin", "felt-slipper", "chromed-steel", "castor-polymer", "saline", "pump-housing"
SIDES = (("l", 1), ("r", -1))
STAR = (("a", 0.0, 0.24), ("b", -0.228, 0.074), ("c", -0.141, -0.194), ("d", 0.141, -0.194), ("e", 0.228, 0.074))


def build(scale):
    k = Carry(SLUG, scale, pen=0.04 if scale == 500 else None)
    s = {50: 0, 100: 1, 200: 2, 500: 3}[scale]
    pick = lambda *values: values[s]
    arm, leg, rod = pick(0.026, 0.028, 0.032, 0.04), pick(0.03, 0.032, 0.036, 0.045), pick(0.016, 0.02, 0.03, 0.03)
    under = {"e": -0.3}
    for side, m in SIDES:
        k.noodle("thigh-" + side, "thigh-" + side, "ink", LEG, 0.02, 0.435, leg, near=under)
        k.noodle("shank-" + side, "shank-" + side, "ink", LEG, 0.0, 0.425, leg, near=under)
        z, foot, toe = m * 0.096, "foot-" + side, "toe-" + side
        fluff = {"e": 0.02, "f": 0.05, "p": 0.1}
        if s == 0:
            k.egg("slipper-" + side, foot, "grass", SLIPPER, "x", [(-0.07, 0.046, 0.034, 0.044), (-0.046, 0.058, 0.058, 0.07), (0.01, 0.066, 0.066, 0.082), (0.09, 0.07, 0.07, 0.09), (0.15, 0.062, 0.062, 0.086), (0.19, 0.044, 0.042, 0.06)], cz=z)
            k.egg("slipper-toe-" + side, toe, "grass", SLIPPER, "x", [(0.13, 0.046, 0.042, 0.06), (0.16, 0.062, 0.062, 0.084), (0.2, 0.066, 0.066, 0.09), (0.236, 0.054, 0.054, 0.074), (0.258, 0.036, 0.032, 0.044)], cz=z)
            k.bead("pompom-" + side, toe, "sunflower", SLIPPER, (0.196, 0.142, z), (0.044, 0.042, 0.046), near=fluff)
        elif s == 1:
            k.egg("slipper-" + side, foot, "grass", SLIPPER, "x", [(-0.07, 0.048, 0.04, 0.052), (-0.02, 0.066, 0.066, 0.082), (0.1, 0.07, 0.07, 0.09), (0.19, 0.044, 0.042, 0.06)], cz=z)
            k.egg("slipper-toe-" + side, toe, "grass", SLIPPER, "x", [(0.13, 0.046, 0.042, 0.06), (0.19, 0.066, 0.066, 0.09), (0.258, 0.038, 0.034, 0.046)], cz=z)
            k.bead("pompom-" + side, toe, "sunflower", SLIPPER, (0.196, 0.146, z), (0.05, 0.048, 0.052), near=fluff)
        elif s == 2:
            k.bead("slipper-" + side, foot, "grass", SLIPPER, (0.04, 0.078, m * 0.1), (0.12, 0.078, 0.09), along="x")
            k.bead("slipper-toe-" + side, toe, "grass", SLIPPER, (0.2, 0.066, m * 0.1), (0.07, 0.066, 0.09), along="x")
            k.bead("pompom-" + side, toe, "sunflower", SLIPPER, (0.2, 0.156, m * 0.1), (0.062, 0.06, 0.064), near=fluff)
        else:
            k.bead("slipper-" + side, foot, "grass", SLIPPER, (0.03, 0.1, m * 0.11), (0.11, 0.1, 0.1), along="x")
            k.bead("slipper-toe-" + side, toe, "grass", SLIPPER, (0.19, 0.08, m * 0.11), (0.08, 0.08, 0.1), along="x")
    if s == 0:
        k.egg("skirt", "pelvis", "sky", GOWN, "y", [(0.6, 0.0, 0.072, 0.09), (0.61, 0.0, 0.136, 0.162), (0.636, 0.0, 0.17, 0.2), (0.7, 0.0, 0.176, 0.208), (0.8, 0.0, 0.168, 0.198), (0.9, 0.0, 0.158, 0.186), (1.0, 0.0, 0.144, 0.17), (1.07, 0.0, 0.114, 0.134), (1.094, 0.0, 0.06, 0.07)], exponent=2.3)
        k.egg("gown", "torso", "sky", GOWN, "y", [(0.985, 0.0, 0.066, 0.08), (1.0, 0.0, 0.12, 0.144), (1.036, 0.0, 0.15, 0.178), (1.1, 0.0, 0.156, 0.184), (1.19, 0.0, 0.142, 0.168), (1.27, 0.0, 0.12, 0.14), (1.33, 0.0, 0.094, 0.108), (1.362, 0.0, 0.056, 0.064)])
        for side, m in SIDES:
            k.bead("bow-" + side, "torso", "sky", GOWN, (-0.146, 1.268, m * 0.05), (0.03, 0.04, 0.052), near={"e": -0.01, "f": -0.2})
        k.bead("collar", "torso", "cream", GOWN, (0.012, 1.338, 0.0), (0.118, 0.034, 0.132), near={"e": 0.05, "f": 0.05})
    elif s == 1:
        k.egg("skirt", "pelvis", "sky", GOWN, "y", [(0.6, 0.0, 0.08, 0.1), (0.63, 0.0, 0.166, 0.196), (0.71, 0.0, 0.176, 0.208), (0.9, 0.0, 0.158, 0.186), (1.05, 0.0, 0.124, 0.146), (1.094, 0.0, 0.06, 0.07)], exponent=2.3)
        k.egg("gown", "torso", "sky", GOWN, "y", [(0.985, 0.0, 0.07, 0.086), (1.016, 0.0, 0.138, 0.164), (1.1, 0.0, 0.156, 0.184), (1.24, 0.0, 0.13, 0.152), (1.33, 0.0, 0.094, 0.108), (1.362, 0.0, 0.056, 0.064)])
        k.bead("collar", "torso", "cream", GOWN, (0.012, 1.338, 0.0), (0.12, 0.04, 0.134), near={"e": 0.05, "f": 0.05})
    elif s == 2:
        k.bead("skirt", "pelvis", "sky", GOWN, (0.0, 0.84, 0.0), (0.176, 0.24, 0.208))
        k.bead("gown", "torso", "sky", GOWN, (0.0, 1.17, 0.0), (0.154, 0.2, 0.182))
    else:
        k.bead("skirt", "pelvis", "sky", GOWN, (0.0, 0.84, 0.0), (0.18, 0.24, 0.214))
        k.bead("gown", "torso", "sky", GOWN, (0.0, 1.17, 0.0), (0.164, 0.2, 0.2))
    for side, m in SIDES:
        k.noodle("arm-" + side, "arm-" + side, "ink", SKIN, 0.0, 0.33, arm, w0=0.0, w1=m * 0.02, near=under)
        k.noodle("forearm-" + side, "forearm-" + side, "ink", SKIN, 0.0, 0.26, arm, w0=m * 0.02, w1=m * 0.031)
    if s == 0:
        k.egg("head", "head", "cream", SKIN, "y", [(1.272, 0.0, 0.056, 0.068), (1.286, 0.0, 0.108, 0.128), (1.318, 0.002, 0.15, 0.178), (1.37, 0.004, 0.18, 0.214), (1.44, 0.006, 0.196, 0.24), (1.52, 0.006, 0.2, 0.248), (1.6, 0.006, 0.194, 0.242), (1.668, 0.004, 0.176, 0.218), (1.722, 0.002, 0.148, 0.182), (1.764, 0.0, 0.11, 0.136), (1.788, 0.0, 0.07, 0.086), (1.8, 0.0, 0.036, 0.044)])
    elif s == 1:
        k.egg("head", "head", "cream", SKIN, "y", [(1.272, 0.0, 0.066, 0.082), (1.302, 0.0, 0.136, 0.16), (1.38, 0.004, 0.184, 0.218), (1.51, 0.006, 0.2, 0.248), (1.63, 0.006, 0.186, 0.232), (1.722, 0.002, 0.148, 0.182), (1.778, 0.0, 0.09, 0.11), (1.8, 0.0, 0.042, 0.05)])
    else:
        k.bead("head", "head", "cream", SKIN, (0.006, 1.536, 0.0), (0.2, 0.264, 0.248))
    top = {"f": 0.1}
    if s <= 1:
        k.rope("tuft-a", "head", "shade", HAIR, (-0.02, 1.77, 0.0), (pick(-0.05, -0.048), pick(1.862, 1.856), 0.0), pick(0.036, 0.04), near=top)
        k.rope("tuft-b", "head", "shade", HAIR, (-0.03, 1.756, 0.07), (pick(-0.07, -0.066), pick(1.816, 1.812), pick(0.15, 0.146)), pick(0.034, 0.038), near=top)
        k.rope("tuft-c", "head", "shade", HAIR, (-0.03, 1.756, -0.07), (pick(-0.01, -0.012), pick(1.822, 1.818), pick(-0.14, -0.136)), pick(0.034, 0.038), near=top)
    else:
        k.bead("tuft-a", "head", "shade", HAIR, (-0.03, pick(0, 0, 1.79, 1.77), 0.0), pick(0, 0, (0.07, 0.07, 0.13), (0.1, 0.08, 0.15)), near=top)
    if s <= 2:
        eye = pick((0.014, 0.034, 0.03), (0.016, 0.04, 0.032), (0.02, 0.044, 0.042))
        for side, m in SIDES:
            k.bead("eye-" + side, "head", "ink", SKIN, (pick(0.187, 0.187, 0.18), 1.566, m * pick(0.082, 0.086, 0.094)), eye, role="detail")
    k.bead("nose", "head", "cherry", SKIN, (pick(0.2, 0.198, 0.196, 0.19), 1.49, 0.0), pick((0.036, 0.036, 0.04), (0.046, 0.045, 0.048), (0.06, 0.058, 0.062), (0.072, 0.07, 0.076)))
    if s == 0:
        k.bend("smile", "head", "ink", SKIN, [(0.166, 1.414, -0.08, 0.008), (0.178, 1.404, -0.045, 0.015), (0.186, 1.4, 0.0, 0.018), (0.178, 1.404, 0.045, 0.015), (0.166, 1.414, 0.08, 0.008)], role="detail", sagittal=False)
    for side, m in SIDES:
        hand = "hand-" + side
        if s == 0:
            k.own("palm-" + side, hand, "cream", SKIN, [(-0.004, 0.0, 0.03, 0.03), (0.024, 0.0, 0.054, 0.046), (0.066, 0.0, 0.062, 0.052), (0.106, 0.0, 0.052, 0.044), (0.126, 0.0, 0.03, 0.03)])
            k.own_rope("thumb-" + side, hand, "cream", SKIN, (0.036, 0.046, 0.0), (0.07, 0.1, 0.0), 0.025)
            for name, v in (("index", 0.042), ("middle", 0.0), ("little", -0.042)):
                k.noodle(name + "-" + side, hand, "cream", SKIN, 0.106, 0.154, 0.026, v=v)
        elif s == 1:
            k.own("palm-" + side, hand, "cream", SKIN, [(-0.01, 0.0, 0.036, 0.034), (0.03, 0.0, 0.062, 0.052), (0.086, 0.0, 0.07, 0.058), (0.14, 0.0, 0.06, 0.05), (0.174, 0.0, 0.034, 0.03)])
            k.own_rope("thumb-" + side, hand, "cream", SKIN, (0.04, 0.05, 0.0), (0.07, 0.096, 0.0), 0.034)
        else:
            k.own_bead("palm-" + side, hand, "cream", SKIN, (pick(0, 0, 0.066, 0.06), 0.0, 0.0), pick(0, 0, (0.094, 0.08, 0.07), (0.11, 0.1, 0.09)))
    k.own_rope("handle", "iv-grip", "ink", STEEL, (0.0, 0.0, -0.2), (0.0, 0.0, 0.0), pick(0.014, 0.02, 0.03, 0.03), near={"f": -0.05})
    k.noodle("pole", "iv-pole", "ink", STEEL, -0.94, pick(1.0, 1.0, 1.0, 0.98), rod)
    if s <= 2:
        for name, v, w in STAR:
            k.own_rope("leg-" + name, "iv-pole", "ink", STEEL, (pick(-0.95, -0.95, -0.966), 0.0, 0.0), (pick(-0.958, -0.956, -0.966), v, w), pick(0.014, 0.02, 0.034))
            if s <= 1:
                k.own_bead("castor-" + name, "iv-pole", "sunflower", CASTOR, (pick(-0.964, -0.958), v, w), pick((0.036, 0.036, 0.036), (0.042, 0.042, 0.042)), near={"e": 0.02, "f": 0.02})
        k.own_bend("hook", "iv-pole", "ink", STEEL, [(pick(1.04, 1.04, 1.03), 0.0, -0.16, rod), (0.99, 0.0, -0.13, rod), (1.0, 0.0, 0.0, rod), (0.99, 0.0, 0.13, rod), (pick(1.04, 1.04, 1.03), 0.0, 0.16, rod)])
    else:
        k.own_bead("star", "iv-pole", "ink", STEEL, (-0.955, 0.0, 0.0), (0.045, 0.24, 0.24))
    if s == 0:
        k.own("drip-bag", "iv-pole", "cream", SALINE, [(0.98, 0.0, 0.018, 0.024), (0.966, 0.0, 0.036, 0.05), (0.93, 0.0, 0.054, 0.074), (0.88, 0.0, 0.064, 0.082), (0.82, 0.0, 0.062, 0.078), (0.78, 0.0, 0.044, 0.056), (0.762, 0.0, 0.02, 0.026)], w=0.11, near={"e": 0.03})
        k.own_bend("tube", "iv-pole", "ink", SALINE, [(0.765, 0.0, 0.11, 0.0125), (0.68, 0.0, 0.118, 0.0125), (0.56, 0.0, 0.1, 0.0125), (0.44, 0.0, 0.06, 0.0125), (0.34, 0.0, 0.03, 0.0125)])
        k.own("pump", "iv-pole", "sunflower", PUMP, [(0.14, 0.03, 0.05, 0.05), (0.152, 0.03, 0.078, 0.08), (0.19, 0.03, 0.09, 0.09), (0.25, 0.03, 0.092, 0.092), (0.31, 0.03, 0.088, 0.09), (0.336, 0.03, 0.07, 0.074), (0.346, 0.03, 0.04, 0.042)], exponent=3, near={"e": 0.03, "f": 0.03})
        k.own_bead("pump-button", "iv-pole", "cherry", PUMP, (0.27, -0.064, 0.0), (0.028, 0.012, 0.028), role="detail", near={"e": 0.04, "f": 0.3})
    elif s == 1:
        k.own("drip-bag", "iv-pole", "cream", SALINE, [(0.98, 0.0, 0.022, 0.03), (0.95, 0.0, 0.052, 0.07), (0.88, 0.0, 0.07, 0.084), (0.8, 0.0, 0.056, 0.07), (0.762, 0.0, 0.022, 0.028)], w=0.11, near={"e": 0.03})
        k.own_bend("tube", "iv-pole", "ink", SALINE, [(0.765, 0.0, 0.11, 0.02), (0.6, 0.0, 0.112, 0.02), (0.44, 0.0, 0.06, 0.02), (0.34, 0.0, 0.03, 0.02)])
        k.own("pump", "iv-pole", "sunflower", PUMP, [(0.14, 0.03, 0.054, 0.054), (0.17, 0.03, 0.088, 0.09), (0.25, 0.03, 0.094, 0.094), (0.32, 0.03, 0.086, 0.088), (0.346, 0.03, 0.044, 0.046)], exponent=3, near={"e": 0.03, "f": 0.03})
    else:
        k.own_bead("drip-bag", "iv-pole", "cream", SALINE, (pick(0, 0, 0.87, 0.86), 0.0, pick(0, 0, 0.11, 0.1)), pick(0, 0, (0.11, 0.09, 0.086), (0.12, 0.1, 0.1)), near={"e": 0.03})
        k.own_bead("pump", "iv-pole", "sunflower", PUMP, (0.245, pick(0, 0, 0.03, 0.0), 0.0), pick(0, 0, (0.104, 0.094, 0.094), (0.115, 0.105, 0.105)), near={"e": 0.03, "f": 0.03})
    k.finish()
    essence = pick(
        text("A sleepy bobble-headed patient out for a stroll: bed-hair tufts, a sky gown bell with a bow at the back, bare ink legs in pompom slippers, one hand on a wobbly ink pole with a drip bag, a pump and a star of castors.", "Ein verschlafener Patient mit Wackelkopf beim Spaziergang: Bettfrisur, eine himmelblaue Hemdglocke mit Schleife am Rücken, nackte Tuschebeine in Bommelpantoffeln, eine Hand an einer wackeligen Tuschestange mit Tropfbeutel, Pumpe und Rollenstern."),
        text("The toy patient: bobble head with three tufts, gown and skirt with a cream collar, hoses, mittens, pompom slippers and the pole with star, castors, hook bar, bag, tube and pump.", "Der Spielzeug-Patient: Wackelkopf mit drei Büscheln, Hemd und Schoß mit cremefarbenem Kragen, Schläuche, Fäustlinge, Bommelpantoffeln und die Stange mit Stern, Rollen, Hakenbügel, Beutel, Schlauch und Pumpe."),
        text("The pictogram patient: a big head with a tuft on two sky balls, hoses with ball hands and pompom slippers, and a fat ink pole on a five-legged star with a cream bag and a sunflower pump.", "Das Piktogramm des Patienten: ein großer Kopf mit Büschel auf zwei himmelblauen Kugeln, Schläuche mit Kugelhänden und Bommelpantoffeln sowie eine dicke Tuschestange auf fünfbeinigem Stern mit cremefarbenem Beutel und gelber Pumpe."),
        text("Confetti: a cream head ball with a cocoa tuft and cherry nose on two sky balls, fat ink hoses, grass slipper dots, and an ink pole on an ink disc with a cream and a sunflower ball.", "Konfetti: eine cremefarbene Kopfkugel mit Kakaobüschel und Kirschnase auf zwei himmelblauen Kugeln, dicke Tuscheschläuche, grüne Pantoffelpunkte und eine Tuschestange auf einer Tuschescheibe mit einer cremefarbenen und einer gelben Kugel."))
    proportions = pick(
        text("Head 0.53 m of 1.80 m, 0.50 m wide and 0.40 m deep; gown skirt 0.42 m wide at the hem, 0.60 m above the floor; slippers 0.33 m long with 0.09 m pompoms; pole 2.04 m high and 0.03 m thick, star 0.48 m across with 0.07 m castors, bag 0.22 m by 0.16 m and 0.13 m thick, pump 0.21 m; hip, shoulder, hand and pole pivots are those of the rig.", "Kopf 0,53 m von 1,80 m, 0,50 m breit und 0,40 m tief; Hemdschoß am Saum 0,42 m breit, 0,60 m über dem Boden; Pantoffeln 0,33 m lang mit 0,09-m-Bommeln; Stange 2,04 m hoch und 0,03 m dick, Stern 0,48 m breit mit 0,07-m-Rollen, Beutel 0,22 m mal 0,16 m und 0,13 m dick, Pumpe 0,21 m; Hüft-, Schulter-, Hand- und Stangendrehpunkte sind die des Rigs."),
        text("Head as at 1:50; eyes 0.06 m wide, nose 0.09 m, tufts 0.08 m thick, pole, legs, tube and handle 0.04 m, castors 0.08 m, pompoms 0.1 m.", "Kopf wie bei 1:50; Augen 0,06 m breit, Nase 0,09 m, Büschel 0,08 m dick, Stange, Beine, Schlauch und Griff 0,04 m, Rollen 0,08 m, Bommeln 0,1 m."),
        text("Head as at 1:50; nose swollen to 0.12 m, eye dots 0.08 m, hoses 1.2 times, hands 0.15 m balls, pompoms 0.12 m, pole and handle 0.06 m, star legs 0.07 m, bag 0.22 m by 0.17 m, pump 0.2 m.", "Kopf wie bei 1:50; Nase auf 0,12 m geschwollen, Augenpunkte 0,08 m, Schläuche 1,2-fach, Hände 0,15-m-Kugeln, Bommeln 0,12 m, Stange und Griff 0,06 m, Sternbeine 0,07 m, Beutel 0,22 m mal 0,17 m, Pumpe 0,2 m."),
        text("Head as at 1:50; nose swollen to 0.15 m (twice), hoses 1.5 times, hands and slippers 0.2 m balls, pole 0.06 m, bag and pump swollen to 0.2 m balls (1.3 times); drawn with the 0.04 mm pen of small figures.", "Kopf wie bei 1:50; Nase auf 0,15 m geschwollen (doppelt), Schläuche 1,5-fach, Hände und Pantoffeln 0,2-m-Kugeln, Stange 0,06 m, Beutel und Pumpe auf 0,2-m-Kugeln geschwollen (1,3-fach); mit dem 0,04-mm-Stift kleiner Figuren gezeichnet."))
    simplified = pick(
        text("The gown is a bell on the torso and a flared skirt on the pelvis with a cream collar roll and a two-loop bow at the back; the hair is three tufts; bare arms and legs are ink hoses; the hand is palm, thumb and three finger bumps; the pole is one ink hose with a hooked bar, five ink legs with ball castors, a pear bag, one tube and a soft pump with one button; the handle is one hose from hand to pole.", "Das Hemd ist eine Glocke am Rumpf und ein ausgestellter Schoß am Becken mit cremefarbenem Kragenwulst und einer Schleife aus zwei Schlaufen am Rücken; das Haar sind drei Büschel; nackte Arme und Beine sind Tuscheschläuche; die Hand ist Handfläche, Daumen und drei Fingerhöcker; die Stange ist ein Tuscheschlauch mit Hakenbügel, fünf Tuschebeinen mit Kugelrollen, einem Birnenbeutel, einem Schlauch und einer weichen Pumpe mit einem Knopf; der Griff ist ein Schlauch von der Hand zur Stange."),
        text("Fingers merged into a mitten with a thumb; fewer sections on head, gown, skirt, slippers, bag and pump.", "Die Finger sind zum Fäustling mit Daumen verschmolzen; weniger Schnitte an Kopf, Hemd, Schoß, Pantoffeln, Beutel und Pumpe."),
        text("Mitten and thumb merged into one ball per hand; head, gown, skirt, bag and pump are balls, each slipper a heel ball and a toe ball; the three tufts merged into one, the collar into the gown, the castors into the star legs, the tube into the pole.", "Fäustling und Daumen sind zu einer Kugel je Hand verschmolzen; Kopf, Hemd, Schoß, Beutel und Pumpe sind Kugeln, jeder Pantoffel eine Fersen- und eine Zehenkugel; die drei Büschel sind zu einem verschmolzen, der Kragen ist im Hemd, die Rollen sind in den Sternbeinen, der Schlauch ist in der Stange aufgegangen."),
        text("The five star legs merged into one ink disc, the hook bar into the pole, the pompoms into the slippers.", "Die fünf Sternbeine sind zu einer Tuschescheibe verschmolzen, der Hakenbügel ist in der Stange, die Bommeln sind in den Pantoffeln aufgegangen."))
    omitted = pick(
        text("Neck, ears, lapels, the shirt under the gown, the clamp of the handle, the pump display, finger joints, toes and every hatch.", "Hals, Ohren, Revers, das Hemd unter dem Kittel, die Klemme des Griffs, die Pumpenanzeige, Fingergelenke, Zehen und jede Schraffur."),
        text("As at 1:50, and the smile, the bow, the pump button and the fingers.", "Wie bei 1:50, dazu Lächeln, Schleife, Pumpenknopf und Finger."),
        text("As at 1:100, and the thumbs.", "Wie bei 1:100, dazu die Daumen."),
        text("As at 1:200, and the eyes.", "Wie bei 1:200, dazu die Augen."))
    notes = text("Drawn by hand as a rubber-hose character on the patient's own rig, one figure for drawing and body at each of the four scales: every part is one round body in space whose projections are the three views, so the slow walk rolls pole, drawing and model alike.", "Von Hand als Gummischlauch-Figur auf dem Rig des Patienten gezeichnet, je Maßstab eine Figur für Zeichnung und Körper: jedes Teil ist ein runder Körper im Raum, dessen Projektionen die drei Ansichten sind, sodass der langsame Gang Stange, Zeichnung und Modell gleich rollt.")
    decisions = {"essence": essence, "proportions": proportions, "simplified": simplified, "omitted": omitted}
    k.write(decisions, decisions, notes)


for value in sys.argv[1:] or ("50", "100", "200", "500"):
    build(int(value))
