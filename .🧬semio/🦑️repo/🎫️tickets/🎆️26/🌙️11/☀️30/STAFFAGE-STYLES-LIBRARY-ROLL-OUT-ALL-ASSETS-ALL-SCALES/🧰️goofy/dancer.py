"""🩰 Goofy dancer, handcrafted at 1:50, 1:100, 1:200 and 1:500: a cream bobble head with a sunflower headband under a cocoa hair bowl and bun, a cherry leotard pear, sky shorts, ink hose limbs, cream mittens and sunflower slippers.

Every number is placed by hand in rest-pose metres (ahead, up, left; the pelvis of the rig is the origin, the floor lies at -0.962) or in the frame of the bone; each part is one round body that is the solid and its drawing (`c_kit.py`), so the arabesque and the pirouette turn drawing and model alike.

Usage: python3 dancer.py [50 100 200 500]
"""
import sys

from c_kit import Kit, text

SLUG = "👤️humans/dancer"
SKIN, COTTON, SHOE, HAIR, NYLON = "skin", "cotton-clothing", "leather-shoe", "hair", "nylon-clothing"
SIDES = (("l", 1), ("r", -1))
F = -0.962


def build(scale):
    k = Kit(SLUG, scale, pen=0.04 if scale == 500 else None)
    s = {50: 0, 100: 1, 200: 2, 500: 3}[scale]
    pick = lambda *values: values[s]
    arm, leg = pick(0.027, 0.029, 0.033, 0.041), pick(0.03, 0.032, 0.036, 0.045)
    under = {"e": -0.3}
    for side, m in SIDES:
        k.noodle("thigh-" + side, "thigh-" + side, "ink", SKIN, 0.02, 0.4447, leg, near=under)
        k.noodle("shank-" + side, "shank-" + side, "ink", SKIN, 0.0, 0.4343, leg, near=under)
        z = m * 0.09
        if s == 0:
            k.egg("shoe-" + side, "foot-" + side, "sunflower", SHOE, "x", [(-0.075, F + 0.045, 0.03, 0.04), (-0.055, F + 0.056, 0.056, 0.062), (0.0, F + 0.064, 0.064, 0.07), (0.08, F + 0.06, 0.06, 0.074), (0.16, F + 0.052, 0.052, 0.07), (0.215, F + 0.042, 0.042, 0.056), (0.24, F + 0.033, 0.028, 0.036)], cz=z)
        elif s == 1:
            k.egg("shoe-" + side, "foot-" + side, "sunflower", SHOE, "x", [(-0.074, F + 0.048, 0.036, 0.046), (-0.035, F + 0.064, 0.064, 0.072), (0.07, F + 0.064, 0.064, 0.078), (0.19, F + 0.05, 0.05, 0.068), (0.24, F + 0.035, 0.03, 0.04)], cz=z)
        elif s == 2:
            k.bead("shoe-" + side, "foot-" + side, "sunflower", SHOE, (0.08, F + 0.078, m * 0.098), (0.16, 0.078, 0.088), along="x")
        else:
            k.bead("shoe-" + side, "foot-" + side, "sunflower", SHOE, (0.07, F + 0.1, m * 0.11), (0.165, 0.1, 0.1), along="x")
    if s == 0:
        k.egg("shorts", "pelvis", "sky", NYLON, "y", [(-0.3, -0.01, 0.05, 0.062), (-0.288, -0.01, 0.09, 0.11), (-0.26, -0.01, 0.124, 0.15), (-0.2, -0.01, 0.142, 0.17), (-0.12, -0.01, 0.146, 0.174), (-0.04, -0.012, 0.138, 0.162), (0.03, -0.014, 0.12, 0.14), (0.08, -0.016, 0.09, 0.105), (0.1, -0.016, 0.05, 0.058)], exponent=2.3)
        k.egg("leotard", "chest", "cherry", COTTON, "y", [(0.03, -0.02, 0.05, 0.06), (0.045, -0.02, 0.09, 0.108), (0.08, -0.02, 0.118, 0.142), (0.15, -0.022, 0.132, 0.16), (0.24, -0.024, 0.13, 0.156), (0.32, -0.024, 0.118, 0.14), (0.39, -0.022, 0.1, 0.116), (0.44, -0.02, 0.075, 0.085), (0.47, -0.02, 0.04, 0.046)])
    elif s == 1:
        k.egg("shorts", "pelvis", "sky", NYLON, "y", [(-0.3, -0.01, 0.06, 0.074), (-0.27, -0.01, 0.12, 0.146), (-0.18, -0.01, 0.146, 0.174), (-0.05, -0.012, 0.14, 0.164), (0.04, -0.014, 0.116, 0.134), (0.1, -0.016, 0.05, 0.058)], exponent=2.3)
        k.egg("leotard", "chest", "cherry", COTTON, "y", [(0.03, -0.02, 0.05, 0.06), (0.07, -0.02, 0.114, 0.138), (0.16, -0.022, 0.134, 0.162), (0.28, -0.024, 0.126, 0.15), (0.39, -0.022, 0.1, 0.116), (0.47, -0.02, 0.04, 0.046)])
    elif s == 2:
        k.bead("shorts", "pelvis", "sky", NYLON, (-0.01, -0.1, 0.0), (0.15, 0.205, 0.178))
        k.bead("leotard", "chest", "cherry", COTTON, (-0.022, 0.245, 0.0), (0.136, 0.225, 0.164))
    else:
        k.bead("shorts", "pelvis", "sky", NYLON, (-0.01, -0.1, 0.0), (0.165, 0.22, 0.2))
        k.bead("leotard", "chest", "cherry", COTTON, (-0.022, 0.25, 0.0), (0.15, 0.23, 0.185))
    for side, m in SIDES:
        k.noodle("arm-" + side, "upper-arm-" + side, "ink", SKIN, 0.0, 0.322, arm, w0=0.0, w1=m * 0.03, near=under)
        k.noodle("forearm-" + side, "forearm-" + side, "ink", SKIN, 0.0, 0.268, arm, w0=m * 0.03, w1=m * 0.055)
    if s == 0:
        k.egg("head", "head", "cream", SKIN, "y", [(0.342, -0.02, 0.055, 0.066), (0.356, -0.02, 0.105, 0.126), (0.385, -0.02, 0.146, 0.174), (0.43, -0.019, 0.176, 0.21), (0.5, -0.018, 0.194, 0.24), (0.58, -0.018, 0.198, 0.248), (0.66, -0.018, 0.192, 0.24), (0.73, -0.019, 0.174, 0.216), (0.79, -0.02, 0.144, 0.178), (0.835, -0.02, 0.105, 0.13), (0.86, -0.02, 0.066, 0.08), (0.872, -0.02, 0.036, 0.044)])
    elif s == 1:
        k.egg("head", "head", "cream", SKIN, "y", [(0.342, -0.02, 0.065, 0.08), (0.37, -0.02, 0.132, 0.158), (0.44, -0.019, 0.18, 0.216), (0.57, -0.018, 0.198, 0.248), (0.69, -0.018, 0.186, 0.232), (0.79, -0.02, 0.144, 0.178), (0.85, -0.02, 0.085, 0.104), (0.872, -0.02, 0.04, 0.05)])
    else:
        k.bead("head", "head", "cream", SKIN, (-0.018, 0.607, 0.0), (0.198, 0.265, 0.248))
    top = {"f": 0.1}
    if s <= 2:
        k.bead("headband", "head", "sunflower", COTTON, (-0.019, 0.7, 0.0), pick((0.197, 0.034, 0.245), (0.199, 0.046, 0.247), (0.2, 0.06, 0.25)), near=top)
    k.bead("hair", "head", "shade", HAIR, (-0.03, pick(0.795, 0.795, 0.8, 0.775), 0.0), pick((0.16, 0.08, 0.2), (0.16, 0.08, 0.2), (0.162, 0.08, 0.2), (0.172, 0.11, 0.212)), near=top)
    if s <= 2:
        k.bead("bun", "head", "shade", HAIR, (pick(-0.165, -0.155, -0.148), pick(0.83, 0.832, 0.835), 0.0), pick((0.055, 0.055, 0.06), (0.06, 0.06, 0.064), (0.068, 0.068, 0.072)), near=top)
        eye = pick((0.014, 0.05, 0.026), (0.016, 0.052, 0.03), (0.02, 0.048, 0.042))
        for side, m in SIDES:
            k.bead("eye-" + side, "head", "ink", SKIN, (pick(0.164, 0.164, 0.158), 0.62, m * pick(0.085, 0.088, 0.096)), eye, role="detail")
    k.bead("nose", "head", "cherry", SKIN, (pick(0.18, 0.18, 0.18, 0.176), 0.545, 0.0), pick((0.038, 0.036, 0.042), (0.046, 0.045, 0.048), (0.06, 0.058, 0.062), (0.075, 0.072, 0.078)))
    if s == 0:
        k.bend("smile", "head", "ink", SKIN, [(0.137, 0.5, -0.11, 0.008), (0.151, 0.472, -0.07, 0.016), (0.165, 0.455, 0.0, 0.02), (0.151, 0.472, 0.07, 0.016), (0.137, 0.5, 0.11, 0.008)], role="detail", sagittal=False)
    for side, m in SIDES:
        hand, w = "hand-" + side, m * 0.055
        if s == 0:
            k.noodle("cuff-" + side, hand, "cream", SKIN, -0.012, 0.01, 0.044, w0=w, w1=w)
            k.own("palm-" + side, hand, "cream", SKIN, [(0.0, 0.0, 0.032, 0.028), (0.028, 0.0, 0.056, 0.046), (0.07, 0.0, 0.064, 0.052), (0.108, 0.0, 0.054, 0.044), (0.128, 0.0, 0.032, 0.028)], w=w)
            k.own_rope("thumb-" + side, hand, "cream", SKIN, (0.038, 0.048, w), (0.072, 0.104, w), 0.024)
            for name, v in (("index", 0.044), ("middle", 0.0), ("little", -0.044)):
                k.own_rope(name + "-" + side, hand, "cream", SKIN, (0.108, v, w), (0.166, v * 1.1, w), 0.025)
        elif s == 1:
            k.own("palm-" + side, hand, "cream", SKIN, [(-0.01, 0.0, 0.034, 0.032), (0.03, 0.0, 0.06, 0.05), (0.088, 0.0, 0.07, 0.056), (0.148, 0.0, 0.06, 0.048), (0.182, 0.0, 0.032, 0.028)], w=w)
            k.own_rope("thumb-" + side, hand, "cream", SKIN, (0.04, 0.05, w), (0.072, 0.098, w), 0.034)
        else:
            k.own_bead("palm-" + side, hand, "cream", SKIN, (pick(0, 0, 0.08, 0.075), 0.0, w), pick(0, 0, (0.1, 0.08, 0.07), (0.115, 0.1, 0.09)))
    k.finish()
    essence = pick(
        text("A beaming bobble-headed dancer: headband, bun, a cherry leotard pear over sky shorts, and four ink hoses that fly into the arabesque.", "Eine strahlende Tänzerin mit Wackelkopf: Stirnband, Dutt, eine kirschrote Trikotbirne über blauen Shorts und vier Tuscheschläuche, die in die Arabesque fliegen."),
        text("The toy dancer: bobble head with band and bun, leotard, shorts, hoses, mittens and slippers.", "Die Spielzeugtänzerin: Wackelkopf mit Band und Dutt, Trikot, Shorts, Schläuche, Fäustlinge und Schläppchen."),
        text("The pictogram dancer: a big head with a band on a cherry ball and a sky ball, flying hoses with ball hands and sunflower feet.", "Die Piktogramm-Tänzerin: ein großer Kopf mit Band auf einer Kirschkugel und einer blauen Kugel, fliegende Schläuche mit Kugelhänden und gelben Füßen."),
        text("Confetti: a cream head ball with a cocoa top and cherry nose, a cherry and a sky ball, fat ink hoses, cream and sunflower dots at their ends.", "Konfetti: eine cremefarbene Kopfkugel mit Kakaohaube und Kirschnase, eine kirschrote und eine blaue Kugel, dicke Tuscheschläuche, cremefarbene und gelbe Punkte an ihren Enden."))
    proportions = pick(
        text("Head 0.53 m of 1.83 m, 0.50 m wide and 0.40 m deep; leotard 0.32 m, shorts 0.35 m wide; the arms bow 0.055 m outwards so the mittens hang beside the shorts; hip, shoulder, hand and ankle pivots are those of the rig, the slippers are 0.32 m long.", "Kopf 0,53 m von 1,83 m, 0,50 m breit und 0,40 m tief; Trikot 0,32 m, Shorts 0,35 m breit; die Arme biegen sich 0,055 m nach außen, damit die Fäustlinge neben den Shorts hängen; Hüft-, Schulter-, Hand- und Knöcheldrehpunkte sind die des Rigs, die Schläppchen sind 0,32 m lang."),
        text("Head as at 1:50; eyes 0.06 m wide, nose 0.09 m, headband 0.09 m high, bun 0.12 m, hoses 0.06 m.", "Kopf wie bei 1:50; Augen 0,06 m breit, Nase 0,09 m, Stirnband 0,09 m hoch, Dutt 0,12 m, Schläuche 0,06 m."),
        text("Head as at 1:50; nose swollen to 0.12 m, eye dots 0.08 m, headband 0.12 m, bun 0.14 m, hoses 1.2 times, hands 0.15 m balls, slippers 0.32 m by 0.16 m.", "Kopf wie bei 1:50; Nase auf 0,12 m geschwollen, Augenpunkte 0,08 m, Stirnband 0,12 m, Dutt 0,14 m, Schläuche 1,2-fach, Hände 0,15-m-Kugeln, Schläppchen 0,32 m mal 0,16 m."),
        text("Head as at 1:50; nose swollen to 0.15 m (twice), hoses 1.5 times, hands and slippers 0.2 m balls.", "Kopf wie bei 1:50; Nase auf 0,15 m geschwollen (doppelt), Schläuche 1,5-fach, Hände und Schläppchen 0,2-m-Kugeln."))
    simplified = pick(
        text("Top and shorts are two swells on chest and pelvis; bare arms and legs are ink hoses; the hand is cuff, palm, thumb and three finger bumps on the hand bone; the hair is a bowl and a bun above the band; the split-sole shoe is one slipper on the foot bone.", "Top und Shorts sind zwei Schwellungen an Brust und Becken; nackte Arme und Beine sind Tuscheschläuche; die Hand ist Manschette, Handfläche, Daumen und drei Fingerhöcker am Handknochen; das Haar ist Schale und Dutt über dem Band; der Schuh mit geteilter Sohle ist ein Schläppchen am Fußknochen."),
        text("Fingers and cuff merged into a mitten with a thumb; fewer sections on head, leotard, shorts and slippers.", "Finger und Manschette sind zum Fäustling mit Daumen verschmolzen; weniger Schnitte an Kopf, Trikot, Shorts und Schläppchen."),
        text("Mitten and thumb merged into one ball per hand; head, leotard and shorts are balls, each slipper one blob.", "Fäustling und Daumen sind zu einer Kugel je Hand verschmolzen; Kopf, Trikot und Shorts sind Kugeln, jedes Schläppchen ein Klecks."),
        text("Band and bun merged into the hair cap.", "Band und Dutt sind in der Haarkappe aufgegangen."))
    omitted = pick(
        text("Neck, ears, the armband, ankle socks, finger joints, the rib knit of the top, toes and every hatch.", "Hals, Ohren, die Armbinde, Knöchelsocken, Fingergelenke, die Rippung des Tops, Zehen und jede Schraffur."),
        text("As at 1:50, and the smile, the cuffs and the fingers.", "Wie bei 1:50, dazu Lächeln, Manschetten und Finger."),
        text("As at 1:100, and the thumbs.", "Wie bei 1:100, dazu die Daumen."),
        text("As at 1:200, and the eyes, the headband and the bun.", "Wie bei 1:200, dazu Augen, Stirnband und Dutt."))
    notes = text("Drawn by hand as a rubber-hose character on the dancer's own rig, one figure for drawing and body at each of the four scales: every part is one round body in space whose projections are the three views, so arabesque, relevé, passé and the pirouette move drawing and model alike.", "Von Hand als Gummischlauch-Figur auf dem Rig der Tänzerin gezeichnet, je Maßstab eine Figur für Zeichnung und Körper: jedes Teil ist ein runder Körper im Raum, dessen Projektionen die drei Ansichten sind, sodass Arabesque, Relevé, Passé und die Pirouette Zeichnung und Modell gleich bewegen.")
    decisions = {"essence": essence, "proportions": proportions, "simplified": simplified, "omitted": omitted}
    k.write(decisions, decisions, notes)


for value in sys.argv[1:] or ("50", "100", "200", "500"):
    build(int(value))
