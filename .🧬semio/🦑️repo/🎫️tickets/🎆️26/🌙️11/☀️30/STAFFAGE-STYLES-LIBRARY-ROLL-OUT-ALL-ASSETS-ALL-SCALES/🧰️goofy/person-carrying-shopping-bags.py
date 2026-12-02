"""🛍️ Goofy shopper with two paper bags, handcrafted at 1:50, 1:100, 1:200 and 1:500: a cream bobble head under a cocoa quiff, a grass scarf roll, a cherry coat bell with a flared skirt, ink hose limbs, cream mittens, sunflower shoes and two fat cocoa sacks on ink loops, a sunflower baguette in the left and a leek in the right.

Every number is placed by hand in rest-pose metres (ahead, up, left; the floor lies at 0) or in the frame of the bone (the bags hang along their own bones: along is down, normal is ahead); each part is one round body that is the solid and its drawing (`e_kit.py`).

Usage: python3 person-carrying-shopping-bags.py [50 100 200 500]
"""
import sys

from e_kit import Carry, text

SLUG = "👤️humans/person-carrying-shopping-bags"
SKIN, HAIR, COAT, SCARF, TROUSER, SHOE, KRAFT, TWIST, BREAD, LEEK = "skin", "hair", "wool-coat", "wool-scarf", "wool-trouser", "leather-shoe", "kraft-paper", "paper-twist", "bread-crust", "leek"
SIDES = (("l", 1), ("r", -1))


def build(scale):
    k = Carry(SLUG, scale, pen=0.04 if scale == 500 else None)
    s = {50: 0, 100: 1, 200: 2, 500: 3}[scale]
    pick = lambda *values: values[s]
    arm, leg = pick(0.027, 0.029, 0.033, 0.041), pick(0.032, 0.034, 0.038, 0.048)
    under = {"e": -0.3}
    for side, m in SIDES:
        k.noodle("thigh-" + side, "thigh-" + side, "ink", TROUSER, 0.02, 0.435, leg, near=under)
        k.noodle("shank-" + side, "shank-" + side, "ink", TROUSER, 0.0, 0.425, leg, near=under)
        z, foot, toe = m * 0.094, "foot-" + side, "toe-" + side
        if s == 0:
            k.egg("shoe-" + side, foot, "sunflower", SHOE, "x", [(-0.088, 0.05, 0.034, 0.042), (-0.064, 0.062, 0.062, 0.068), (-0.01, 0.07, 0.07, 0.078), (0.07, 0.07, 0.07, 0.082), (0.14, 0.06, 0.06, 0.082), (0.186, 0.042, 0.04, 0.056)], cz=z)
            k.egg("shoe-toe-" + side, toe, "sunflower", SHOE, "x", [(0.128, 0.044, 0.04, 0.058), (0.156, 0.06, 0.06, 0.082), (0.2, 0.064, 0.064, 0.088), (0.24, 0.054, 0.054, 0.074), (0.266, 0.036, 0.03, 0.04)], cz=z)
        elif s == 1:
            k.egg("shoe-" + side, foot, "sunflower", SHOE, "x", [(-0.086, 0.052, 0.04, 0.05), (-0.04, 0.07, 0.07, 0.078), (0.08, 0.07, 0.07, 0.084), (0.186, 0.042, 0.04, 0.056)], cz=z)
            k.egg("shoe-toe-" + side, toe, "sunflower", SHOE, "x", [(0.128, 0.044, 0.04, 0.058), (0.19, 0.064, 0.064, 0.088), (0.266, 0.038, 0.032, 0.042)], cz=z)
        elif s == 2:
            k.bead("shoe-" + side, foot, "sunflower", SHOE, (0.03, 0.08, m * 0.1), (0.125, 0.08, 0.088), along="x")
            k.bead("shoe-toe-" + side, toe, "sunflower", SHOE, (0.2, 0.066, m * 0.1), (0.074, 0.066, 0.09), along="x")
        else:
            k.bead("shoe-" + side, foot, "sunflower", SHOE, (0.02, 0.1, m * 0.11), (0.115, 0.1, 0.1), along="x")
            k.bead("shoe-toe-" + side, toe, "sunflower", SHOE, (0.19, 0.082, m * 0.11), (0.085, 0.082, 0.1), along="x")
    if s == 0:
        k.egg("skirt", "pelvis", "cherry", COAT, "y", [(0.69, 0.0, 0.07, 0.09), (0.7, 0.0, 0.134, 0.164), (0.725, 0.0, 0.166, 0.2), (0.78, 0.0, 0.174, 0.208), (0.86, 0.0, 0.168, 0.2), (0.95, 0.0, 0.156, 0.186), (1.03, 0.0, 0.14, 0.166), (1.08, 0.0, 0.11, 0.13), (1.1, 0.0, 0.06, 0.07)], exponent=2.3)
        k.egg("coat", "torso", "cherry", COAT, "y", [(0.99, 0.0, 0.066, 0.08), (1.004, 0.0, 0.118, 0.142), (1.04, 0.0, 0.15, 0.18), (1.1, 0.0, 0.158, 0.188), (1.18, 0.0, 0.146, 0.172), (1.26, 0.0, 0.124, 0.146), (1.32, 0.0, 0.098, 0.112), (1.356, 0.0, 0.058, 0.066)])
        for name, y in (("button-a", 1.2), ("button-b", 1.08)):
            k.bead(name, "torso", "ink", COAT, (0.15, y, 0.0), (0.014, 0.022, 0.022), role="detail")
    elif s == 1:
        k.egg("skirt", "pelvis", "cherry", COAT, "y", [(0.69, 0.0, 0.08, 0.1), (0.715, 0.0, 0.16, 0.194), (0.79, 0.0, 0.174, 0.208), (0.94, 0.0, 0.158, 0.188), (1.06, 0.0, 0.122, 0.144), (1.1, 0.0, 0.06, 0.07)], exponent=2.3)
        k.egg("coat", "torso", "cherry", COAT, "y", [(0.99, 0.0, 0.07, 0.086), (1.02, 0.0, 0.138, 0.166), (1.1, 0.0, 0.158, 0.188), (1.23, 0.0, 0.132, 0.156), (1.32, 0.0, 0.098, 0.112), (1.356, 0.0, 0.058, 0.066)])
    elif s == 2:
        k.bead("skirt", "pelvis", "cherry", COAT, (0.0, 0.89, 0.0), (0.174, 0.2, 0.208))
        k.bead("coat", "torso", "cherry", COAT, (0.0, 1.17, 0.0), (0.156, 0.2, 0.186))
    else:
        k.bead("skirt", "pelvis", "cherry", COAT, (0.0, 0.89, 0.0), (0.18, 0.2, 0.215))
        k.bead("coat", "torso", "cherry", COAT, (0.0, 1.17, 0.0), (0.166, 0.2, 0.2))
    if s <= 2:
        k.bead("scarf", "torso", "grass", SCARF, (0.006, pick(1.315, 1.315, 1.31), 0.0), pick((0.15, 0.052, 0.176), (0.152, 0.056, 0.178), (0.156, 0.066, 0.182)), near={"e": 0.05, "f": 0.05})
    if s <= 1:
        k.rope("scarf-tail", "torso", "grass", SCARF, (0.14, 1.29, 0.07), (pick(0.168, 0.166), pick(1.15, 1.17), 0.085), pick(0.04, 0.044), near={"f": 0.1})
    for side, m in SIDES:
        k.noodle("arm-" + side, "arm-" + side, "ink", COAT, 0.0, 0.33, arm, w0=0.0, w1=m * 0.02, near=under)
        k.noodle("forearm-" + side, "forearm-" + side, "ink", COAT, 0.0, 0.26, arm, w0=m * 0.02, w1=m * 0.031)
    if s == 0:
        k.egg("head", "head", "cream", SKIN, "y", [(1.27, 0.0, 0.056, 0.068), (1.284, 0.0, 0.106, 0.126), (1.314, 0.002, 0.148, 0.176), (1.364, 0.004, 0.178, 0.212), (1.434, 0.006, 0.195, 0.24), (1.514, 0.006, 0.2, 0.25), (1.594, 0.006, 0.196, 0.245), (1.664, 0.004, 0.18, 0.222), (1.72, 0.002, 0.152, 0.186), (1.764, 0.0, 0.114, 0.14), (1.789, 0.0, 0.072, 0.088), (1.801, 0.0, 0.038, 0.046)])
    elif s == 1:
        k.egg("head", "head", "cream", SKIN, "y", [(1.27, 0.0, 0.066, 0.082), (1.3, 0.0, 0.134, 0.16), (1.375, 0.004, 0.183, 0.218), (1.505, 0.006, 0.2, 0.25), (1.625, 0.006, 0.189, 0.235), (1.72, 0.002, 0.152, 0.186), (1.778, 0.0, 0.092, 0.112), (1.801, 0.0, 0.044, 0.052)])
    else:
        k.bead("head", "head", "cream", SKIN, (0.006, 1.536, 0.0), (0.2, 0.265, 0.25))
    top = {"f": 0.1}
    k.bead("hair", "head", "shade", HAIR, (-0.05, pick(1.724, 1.724, 1.722, 1.71), 0.0), pick((0.158, 0.09, 0.206), (0.158, 0.09, 0.206), (0.16, 0.094, 0.208), (0.168, 0.11, 0.214)), near=top)
    if s <= 2:
        k.bead("quiff", "head", "shade", HAIR, (pick(0.092, 0.09, 0.086), pick(1.778, 1.778, 1.772), 0.0), pick((0.07, 0.044, 0.084), (0.072, 0.046, 0.088), (0.078, 0.052, 0.096)), near=top)
        eye = pick((0.014, 0.048, 0.027), (0.016, 0.05, 0.031), (0.02, 0.048, 0.042))
        for side, m in SIDES:
            k.bead("eye-" + side, "head", "ink", SKIN, (pick(0.186, 0.186, 0.18), 1.57, m * pick(0.08, 0.084, 0.094)), eye, role="detail")
    k.bead("nose", "head", "cherry", SKIN, (pick(0.2, 0.198, 0.196, 0.19), 1.492, 0.0), pick((0.038, 0.036, 0.042), (0.046, 0.045, 0.048), (0.06, 0.058, 0.062), (0.072, 0.07, 0.076)))
    if s == 0:
        k.bend("smile", "head", "ink", SKIN, [(0.158, 1.442, -0.1, 0.008), (0.172, 1.416, -0.064, 0.016), (0.186, 1.4, 0.0, 0.02), (0.172, 1.416, 0.064, 0.016), (0.158, 1.442, 0.1, 0.008)], role="detail", sagittal=False)
    for side, m in SIDES:
        hand, bag = "hand-" + side, "bag-" + side
        if s == 0:
            k.noodle("cuff-" + side, hand, "cream", SKIN, -0.014, 0.01, 0.044)
            k.own("palm-" + side, hand, "cream", SKIN, [(0.0, 0.0, 0.032, 0.03), (0.028, 0.0, 0.056, 0.046), (0.07, 0.0, 0.064, 0.052), (0.11, 0.0, 0.054, 0.044), (0.13, 0.0, 0.032, 0.03)])
            k.own_rope("thumb-" + side, hand, "cream", SKIN, (0.038, 0.048, 0.0), (0.072, 0.102, 0.0), 0.025)
            for name, v in (("index", 0.044), ("middle", 0.0), ("little", -0.044)):
                k.noodle(name + "-" + side, hand, "cream", SKIN, 0.11, 0.158, 0.026, v=v)
        elif s == 1:
            k.own("palm-" + side, hand, "cream", SKIN, [(-0.01, 0.0, 0.036, 0.034), (0.03, 0.0, 0.062, 0.052), (0.088, 0.0, 0.07, 0.058), (0.144, 0.0, 0.06, 0.05), (0.178, 0.0, 0.034, 0.03)])
            k.own_rope("thumb-" + side, hand, "cream", SKIN, (0.04, 0.05, 0.0), (0.072, 0.098, 0.0), 0.034)
        else:
            k.own_bead("palm-" + side, hand, "cream", SKIN, (pick(0, 0, 0.07, 0.06), 0.0, 0.0), pick(0, 0, (0.096, 0.08, 0.07), (0.11, 0.1, 0.09)))
        if s <= 1:
            k.own_bend("loop-" + side, bag, "ink", TWIST, [(0.17, -0.085, 0.0, 0.014), (0.07, -0.05, 0.0, 0.014), (0.012, 0.0, 0.0, 0.014), (0.07, 0.05, 0.0, 0.014), (0.17, 0.085, 0.0, 0.014)], near={"e": -0.02, "f": -0.02})
        if s == 0:
            k.own("sack-" + side, bag, "shade", KRAFT, [(0.15, 0.0, 0.075, 0.04), (0.165, 0.0, 0.118, 0.064), (0.2, 0.0, 0.138, 0.078), (0.27, 0.0, 0.148, 0.086), (0.35, 0.0, 0.152, 0.09), (0.41, 0.0, 0.146, 0.088), (0.445, 0.0, 0.118, 0.074), (0.458, 0.0, 0.066, 0.042)], exponent=2.8)
        elif s == 1:
            k.own("sack-" + side, bag, "shade", KRAFT, [(0.15, 0.0, 0.08, 0.044), (0.18, 0.0, 0.13, 0.074), (0.29, 0.0, 0.15, 0.088), (0.4, 0.0, 0.148, 0.09), (0.458, 0.0, 0.07, 0.046)], exponent=2.8)
        else:
            k.own_bead("sack-" + side, bag, "shade", KRAFT, (pick(0, 0, 0.3, 0.3), 0.0, 0.0), pick(0, 0, (0.16, 0.152, 0.092), (0.16, 0.158, 0.104)))
    crumb, stalk, leaf = pick(0.036, 0.038, 0.044, 0.052), pick(0.024, 0.026, 0.034, 0.05), pick(0.022, 0.024, 0.032, 0.0)
    k.own_rope("baguette", "bag-l", "sunflower", BREAD, (0.24, 0.06, 0.0), (pick(-0.1, -0.1, -0.09, -0.06), pick(0.13, 0.13, 0.126, 0.12), 0.0), crumb, near={"e": -0.01})
    if s <= 2:
        k.own_rope("leek", "bag-r", "cream", LEEK, (0.24, -0.04, 0.0), (0.02, -0.1, 0.0), stalk, near={"e": 0.01})
        k.own_rope("leek-leaf-a", "bag-r", "grass", LEEK, (0.0, -0.106, 0.0), (pick(-0.13, -0.13, -0.12), pick(-0.17, -0.17, -0.16), -0.01), leaf, near={"e": 0.01})
    else:
        k.own_rope("leek", "bag-r", "grass", LEEK, (0.24, -0.04, 0.0), (-0.07, -0.12, 0.0), stalk)
    if s <= 1:
        k.own_rope("leek-leaf-b", "bag-r", "grass", LEEK, (0.0, -0.1, 0.0), (-0.14, -0.07, 0.02), leaf, near={"e": 0.01})
    k.finish()
    essence = pick(
        text("A bobble-headed shopper trudging home: quiff, scarf roll, a cherry coat bell with a flared skirt, and two fat paper sacks on ink loops with a baguette and a leek poking out.", "Ein Einkäufer mit Wackelkopf auf dem Heimweg: Tolle, Schalwulst, eine kirschrote Mantelglocke mit ausgestelltem Schoß und zwei dicke Papiersäcke an Tuscheschlaufen, aus denen Baguette und Lauch ragen."),
        text("The toy shopper: bobble head with quiff, scarf with a tail, coat and skirt, hoses, mittens, shoes and two sacks on loops with baguette and leek.", "Der Spielzeug-Einkäufer: Wackelkopf mit Tolle, Schal mit Zipfel, Mantel und Schoß, Schläuche, Fäustlinge, Schuhe und zwei Säcke an Schlaufen mit Baguette und Lauch."),
        text("The pictogram shopper: a big head on two cherry balls with a grass collar, hoses with ball hands, and a cocoa ball on each hand with a yellow stick and a green one.", "Das Piktogramm des Einkäufers: ein großer Kopf auf zwei Kirschkugeln mit grünem Kragen, Schläuche mit Kugelhänden und an jeder Hand eine Kakaokugel mit einem gelben und einem grünen Stab."),
        text("Confetti: a cream head ball with a cocoa top and cherry nose on two cherry balls, fat ink hoses, and two cocoa balls with a sunflower and a grass stick.", "Konfetti: eine cremefarbene Kopfkugel mit Kakaohaube und Kirschnase auf zwei Kirschkugeln, dicke Tuscheschläuche und zwei Kakaokugeln mit einem gelben und einem grünen Stab."))
    proportions = pick(
        text("Head 0.53 m of 1.80 m, 0.50 m wide and 0.40 m deep; coat skirt 0.42 m wide at the hem; sacks 0.31 m high, 0.30 m deep and 0.18 m wide, hanging 0.15 m below the hands; baguette 0.07 m thick; shoes 0.35 m long; hip, shoulder, hand and bag pivots are those of the rig.", "Kopf 0,53 m von 1,80 m, 0,50 m breit und 0,40 m tief; Mantelschoß am Saum 0,42 m breit; Säcke 0,31 m hoch, 0,30 m tief und 0,18 m breit, 0,15 m unter den Händen hängend; Baguette 0,07 m dick; Schuhe 0,35 m lang; Hüft-, Schulter-, Hand- und Taschendrehpunkte sind die des Rigs."),
        text("Head as at 1:50; eyes 0.06 m wide, nose 0.09 m, scarf tail 0.09 m thick, hoses 0.06 m, loops 0.03 m, leek 0.05 m.", "Kopf wie bei 1:50; Augen 0,06 m breit, Nase 0,09 m, Schalzipfel 0,09 m dick, Schläuche 0,06 m, Schlaufen 0,03 m, Lauch 0,05 m."),
        text("Head as at 1:50; nose swollen to 0.12 m, eye dots 0.08 m, scarf roll 0.13 m, hoses 1.2 times, hands 0.15 m balls, baguette 0.09 m, leek 0.07 m.", "Kopf wie bei 1:50; Nase auf 0,12 m geschwollen, Augenpunkte 0,08 m, Schalwulst 0,13 m, Schläuche 1,2-fach, Hände 0,15-m-Kugeln, Baguette 0,09 m, Lauch 0,07 m."),
        text("Head as at 1:50; nose swollen to 0.15 m (twice), hoses 1.5 times, hands and shoes 0.2 m balls, sacks 0.21 m wide, baguette and leek 0.1 m sticks; drawn with the 0.04 mm pen of small figures.", "Kopf wie bei 1:50; Nase auf 0,15 m geschwollen (doppelt), Schläuche 1,5-fach, Hände und Schuhe 0,2-m-Kugeln, Säcke 0,21 m breit, Baguette und Lauch 0,1-m-Stäbe; mit dem 0,04-mm-Stift kleiner Figuren gezeichnet."))
    simplified = pick(
        text("The coat is a bell on the torso and a flared skirt on the pelvis with two ink buttons; the scarf is a roll with one tail; sleeves and trouser legs are ink hoses; the hand is cuff, palm, thumb and three finger bumps; each bag is a soft sack on one ink loop; the baguette is one hose, the leek a cream stalk with two green leaves.", "Der Mantel ist eine Glocke am Rumpf und ein ausgestellter Schoß am Becken mit zwei Tuscheknöpfen; der Schal ist ein Wulst mit einem Zipfel; Ärmel und Hosenbeine sind Tuscheschläuche; die Hand ist Manschette, Handfläche, Daumen und drei Fingerhöcker; jede Tasche ist ein weicher Sack an einer Tuscheschlaufe; das Baguette ist ein Schlauch, der Lauch ein cremefarbener Schaft mit zwei grünen Blättern."),
        text("Fingers and cuff merged into a mitten with a thumb; fewer sections on head, coat, skirt, shoes and sacks.", "Finger und Manschette sind zum Fäustling mit Daumen verschmolzen; weniger Schnitte an Kopf, Mantel, Schoß, Schuhen und Säcken."),
        text("Mitten and thumb merged into one ball per hand; head, coat, skirt and sacks are balls, each shoe a heel ball and a toe ball; the scarf tail merged into the roll, the second leek leaf into the first, the loops into the hands.", "Fäustling und Daumen sind zu einer Kugel je Hand verschmolzen; Kopf, Mantel, Schoß und Säcke sind Kugeln, jeder Schuh eine Fersen- und eine Zehenkugel; der Schalzipfel ist im Wulst, das zweite Lauchblatt im ersten, die Schlaufen sind in den Händen aufgegangen."),
        text("The scarf merged into the coat ball, the quiff into the hair cap, the leek into one green stick.", "Der Schal ist in der Mantelkugel, die Tolle in der Haarkappe aufgegangen, der Lauch ist ein grüner Stab."))
    omitted = pick(
        text("Neck, ears, lapels, the bag folds and rims, the second handle of each bag, finger joints, toes and every hatch.", "Hals, Ohren, Revers, Falten und Ränder der Taschen, der zweite Henkel jeder Tasche, Fingergelenke, Zehen und jede Schraffur."),
        text("As at 1:50, and the smile, the buttons, the cuffs and the fingers.", "Wie bei 1:50, dazu Lächeln, Knöpfe, Manschetten und Finger."),
        text("As at 1:100, and the thumbs and the bag loops.", "Wie bei 1:100, dazu die Daumen und die Taschenschlaufen."),
        text("As at 1:200, and the eyes.", "Wie bei 1:200, dazu die Augen."))
    notes = text("Drawn by hand as a rubber-hose character on the shopper's own rig, one figure for drawing and body at each of the four scales: every part is one round body in space whose projections are the three views, so the walk swings bags, drawing and model alike.", "Von Hand als Gummischlauch-Figur auf dem Rig des Einkäufers gezeichnet, je Maßstab eine Figur für Zeichnung und Körper: jedes Teil ist ein runder Körper im Raum, dessen Projektionen die drei Ansichten sind, sodass der Gang Taschen, Zeichnung und Modell gleich schwingt.")
    decisions = {"essence": essence, "proportions": proportions, "simplified": simplified, "omitted": omitted}
    k.write(decisions, decisions, notes)


for value in sys.argv[1:] or ("50", "100", "200", "500"):
    build(int(value))
