"""💼 Goofy office worker carrying a laptop, handcrafted at 1:50, 1:100, 1:200 and 1:500: a cream bobble head under a cocoa side parting, a cherry scarf ring with a hanging tail, a sky overcoat bell in two swells with sunflower buttons, ink hose limbs, cream mittens, cocoa bump shoes and a fat cream laptop cushion with a sunflower dot under the arm.

Every number is placed by hand in rest-pose metres (ahead, up, left; the floor lies at 0) or in the frame of the bone; each part is one round body that is the solid and its drawing (`c_kit.py`), so the walk cycle moves drawing and model alike.

Usage: python3 office-worker-carrying-laptop.py [50 100 200 500]
"""
import sys

from c_kit import Kit, text

SLUG = "👤️humans/office-worker-carrying-laptop"
SKIN, HAIR, COAT, SCARF, TROUSER, SHOE, LAPTOP = "skin", "hair", "wool-coat", "wool-scarf", "wool-trouser", "leather-shoe", "laptop-aluminium"
SIDES = (("l", 1), ("r", -1))


def build(scale):
    k = Kit(SLUG, scale, pen=0.04 if scale == 500 else None)
    s = {50: 0, 100: 1, 200: 2, 500: 3}[scale]
    pick = lambda *values: values[s]
    arm, leg = pick(0.029, 0.031, 0.035, 0.043), pick(0.032, 0.034, 0.038, 0.047)
    under = {"e": -0.3}
    for side, m in SIDES:
        k.noodle("thigh-" + side, "thigh-" + side, "ink", TROUSER, 0.02, 0.446, leg, near=under)
        k.noodle("shank-" + side, "shank-" + side, "ink", TROUSER, 0.0, 0.436, leg, near=under)
        z = m * 0.096
        if s == 0:
            k.egg("shoe-" + side, "foot-" + side, "shade", SHOE, "x", [(-0.088, 0.05, 0.034, 0.044), (-0.062, 0.062, 0.062, 0.07), (0.0, 0.068, 0.068, 0.08), (0.08, 0.066, 0.066, 0.084), (0.14, 0.06, 0.056, 0.074), (0.168, 0.05, 0.034, 0.044)], cz=z)
            k.egg("shoe-toe-" + side, "toe-" + side, "shade", SHOE, "x", [(0.11, 0.056, 0.044, 0.056), (0.14, 0.06, 0.06, 0.078), (0.19, 0.056, 0.056, 0.076), (0.246, 0.042, 0.042, 0.058), (0.272, 0.032, 0.028, 0.036)], cz=z)
        elif s == 1:
            k.egg("shoe-" + side, "foot-" + side, "shade", SHOE, "x", [(-0.086, 0.052, 0.04, 0.05), (-0.04, 0.07, 0.07, 0.08), (0.08, 0.068, 0.068, 0.086), (0.165, 0.054, 0.04, 0.05)], cz=z)
            k.egg("shoe-toe-" + side, "toe-" + side, "shade", SHOE, "x", [(0.115, 0.058, 0.048, 0.06), (0.18, 0.062, 0.062, 0.08), (0.27, 0.036, 0.032, 0.042)], cz=z)
        elif s == 2:
            k.bead("shoe-" + side, "foot-" + side, "shade", SHOE, (0.06, 0.08, m * 0.102), (0.156, 0.08, 0.09), along="x")
        else:
            k.bead("shoe-" + side, "foot-" + side, "shade", SHOE, (0.08, 0.1, m * 0.112), (0.18, 0.1, 0.1), along="x")
    if s == 0:
        k.egg("coat-skirt", "pelvis", "sky", COAT, "y", [(0.5, 0.0, 0.07, 0.086), (0.515, 0.0, 0.132, 0.158), (0.55, 0.0, 0.17, 0.202), (0.63, 0.0, 0.18, 0.212), (0.76, 0.0, 0.172, 0.202), (0.89, 0.0, 0.158, 0.186), (0.99, 0.0, 0.142, 0.166), (1.06, 0.0, 0.112, 0.132), (1.09, 0.0, 0.06, 0.07)], exponent=2.3)
        k.egg("coat", "torso", "sky", COAT, "y", [(0.99, 0.0, 0.06, 0.07), (1.005, 0.0, 0.104, 0.124), (1.03, 0.0, 0.132, 0.156), (1.09, 0.0, 0.146, 0.174), (1.17, 0.0, 0.144, 0.17), (1.25, 0.0, 0.132, 0.154), (1.32, 0.0, 0.112, 0.128), (1.375, 0.0, 0.084, 0.094), (1.405, 0.0, 0.046, 0.052)])
        k.bead("button-top", "torso", "sunflower", COAT, (0.146, 1.1, -0.03), (0.016, 0.032, 0.032), role="detail")
        k.bead("button-low", "pelvis", "sunflower", COAT, (0.158, 0.92, -0.03), (0.016, 0.032, 0.032), role="detail")
    elif s == 1:
        k.egg("coat-skirt", "pelvis", "sky", COAT, "y", [(0.5, 0.0, 0.08, 0.096), (0.53, 0.0, 0.162, 0.194), (0.63, 0.0, 0.18, 0.212), (0.84, 0.0, 0.164, 0.192), (0.99, 0.0, 0.142, 0.166), (1.07, 0.0, 0.1, 0.118), (1.09, 0.0, 0.06, 0.07)], exponent=2.3)
        k.egg("coat", "torso", "sky", COAT, "y", [(0.99, 0.0, 0.06, 0.07), (1.02, 0.0, 0.126, 0.15), (1.1, 0.0, 0.146, 0.174), (1.23, 0.0, 0.136, 0.158), (1.335, 0.0, 0.106, 0.12), (1.405, 0.0, 0.046, 0.052)])
    elif s == 2:
        k.egg("coat-skirt", "pelvis", "sky", COAT, "y", [(0.49, 0.0, 0.08, 0.096), (0.53, 0.0, 0.156, 0.186), (0.61, 0.0, 0.18, 0.212), (0.76, 0.0, 0.174, 0.204), (0.92, 0.0, 0.154, 0.18), (1.03, 0.0, 0.12, 0.14), (1.09, 0.0, 0.06, 0.07)])
        k.bead("coat", "torso", "sky", COAT, (0.0, 1.19, 0.0), (0.15, 0.22, 0.176))
    else:
        k.bead("coat-skirt", "pelvis", "sky", COAT, (0.0, 0.78, 0.0), (0.19, 0.3, 0.224))
        k.bead("coat", "torso", "sky", COAT, (0.0, 1.2, 0.0), (0.166, 0.2, 0.204))
    over = {"e": 0.05, "f": 0.05}
    k.bead("scarf", "torso", "cherry", SCARF, (0.004, pick(1.338, 1.338, 1.34, 1.345), 0.0), pick((0.136, 0.05, 0.158), (0.14, 0.054, 0.162), (0.146, 0.062, 0.17), (0.156, 0.07, 0.18)), near=over)
    if s <= 2:
        k.rope("scarf-tail", "torso", "cherry", SCARF, (pick(0.132, 0.134, 0.136), 1.31, 0.062), (pick(0.168, 0.168, 0.166), pick(1.1, 1.12, 1.14), 0.078), pick(0.036, 0.044, 0.06), near=over)
    for side, m in SIDES:
        k.noodle("arm-" + side, "arm-" + side, "ink", COAT, 0.0, 0.338, arm, w0=0.0, w1=m * 0.02, near=under)
        k.noodle("forearm-" + side, "forearm-" + side, "ink", COAT, 0.0, 0.2665, arm, w0=m * 0.02, w1=m * 0.032)
    if s == 0:
        k.egg("head", "head", "cream", SKIN, "y", [(1.312, 0.004, 0.06, 0.072), (1.326, 0.004, 0.11, 0.13), (1.356, 0.006, 0.152, 0.18), (1.405, 0.008, 0.182, 0.216), (1.478, 0.01, 0.198, 0.244), (1.56, 0.01, 0.203, 0.253), (1.642, 0.01, 0.198, 0.247), (1.714, 0.008, 0.181, 0.224), (1.772, 0.006, 0.152, 0.187), (1.814, 0.004, 0.114, 0.14), (1.838, 0.004, 0.074, 0.09), (1.85, 0.004, 0.039, 0.047)])
    elif s == 1:
        k.egg("head", "head", "cream", SKIN, "y", [(1.312, 0.004, 0.07, 0.086), (1.342, 0.004, 0.138, 0.164), (1.416, 0.008, 0.186, 0.222), (1.55, 0.01, 0.203, 0.253), (1.672, 0.01, 0.191, 0.237), (1.77, 0.006, 0.153, 0.188), (1.828, 0.004, 0.094, 0.114), (1.85, 0.004, 0.045, 0.054)])
    else:
        k.bead("head", "head", "cream", SKIN, (0.01, 1.58, 0.0), (0.203, 0.27, 0.253))
    top = {"f": 0.1}
    k.bead("hair", "head", "shade", HAIR, (pick(-0.02, -0.02, -0.02, -0.022), pick(1.784, 1.784, 1.78, 1.764), 0.0), pick((0.176, 0.084, 0.214), (0.176, 0.084, 0.214), (0.178, 0.09, 0.216), (0.18, 0.106, 0.22)), near=top)
    if s <= 1:
        k.bead("parting", "head", "shade", HAIR, (pick(0.1, 0.098), pick(1.79, 1.788), 0.09), pick((0.08, 0.05, 0.11), (0.084, 0.056, 0.114)), near=top)
    if s <= 2:
        eye = pick((0.014, 0.05, 0.026), (0.016, 0.052, 0.03), (0.02, 0.048, 0.042))
        for side, m in SIDES:
            k.bead("eye-" + side, "head", "ink", SKIN, (pick(0.192, 0.192, 0.186), 1.606, m * pick(0.086, 0.09, 0.098)), eye, role="detail")
    k.bead("nose", "head", "cherry", SKIN, (pick(0.208, 0.206, 0.204, 0.198), 1.526, 0.0), pick((0.039, 0.037, 0.043), (0.047, 0.046, 0.049), (0.061, 0.059, 0.063), (0.074, 0.072, 0.078)))
    if s == 0:
        k.bend("smile", "head", "ink", SKIN, [(0.166, 1.476, -0.11, 0.008), (0.18, 1.448, -0.072, 0.016), (0.194, 1.43, 0.0, 0.02), (0.18, 1.448, 0.072, 0.016), (0.166, 1.476, 0.11, 0.008)], role="detail", sagittal=False)
    for side, m in SIDES:
        hand = "hand-" + side
        if s == 0:
            k.noodle("cuff-" + side, hand, "cream", SKIN, -0.014, 0.01, 0.046)
            k.own("palm-" + side, hand, "cream", SKIN, [(0.0, 0.0, 0.034, 0.03), (0.03, 0.0, 0.058, 0.048), (0.076, 0.0, 0.066, 0.054), (0.116, 0.0, 0.056, 0.046), (0.136, 0.0, 0.034, 0.03)])
            k.own_rope("thumb-" + side, hand, "cream", SKIN, (0.04, 0.05, 0.0), (0.078, 0.108, 0.0), 0.025)
            for name, v in (("index", 0.046), ("middle", 0.0), ("little", -0.046)):
                k.noodle(name + "-" + side, hand, "cream", SKIN, 0.116, 0.17, 0.026, v=v)
        elif s == 1:
            k.own("palm-" + side, hand, "cream", SKIN, [(-0.01, 0.0, 0.036, 0.034), (0.03, 0.0, 0.063, 0.053), (0.092, 0.0, 0.073, 0.059), (0.152, 0.0, 0.063, 0.051), (0.188, 0.0, 0.034, 0.03)])
            k.own_rope("thumb-" + side, hand, "cream", SKIN, (0.04, 0.05, 0.0), (0.075, 0.102, 0.0), 0.034)
        else:
            k.own_bead("palm-" + side, hand, "cream", SKIN, (pick(0, 0, 0.082, 0.077), 0.0, 0.0), pick(0, 0, (0.102, 0.082, 0.072), (0.117, 0.1, 0.09)))
    half = pick(0.03, 0.04, 0.06, 0.07)
    if s <= 2:
        k.own("laptop", "laptop", "cream", LAPTOP, [(-0.076, 0.146, 0.082, half * 0.7), (-0.056, 0.146, 0.108, half * 0.94), (-0.01, 0.146, 0.114, half), (0.216, 0.146, 0.114, half), (0.262, 0.146, 0.108, half * 0.94), (0.282, 0.146, 0.082, half * 0.7)], w=0.03, exponent=3)
    else:
        k.own_bead("laptop", "laptop", "cream", LAPTOP, (0.103, 0.146, 0.03), (0.185, 0.118, half))
    if s <= 1:
        k.own_bead("laptop-dot", "laptop", "sunflower", LAPTOP, (0.103, 0.148, 0.03 - half), pick((0.032, 0.032, 0.014), (0.042, 0.042, 0.02)), role="detail", near={"e": 0.3})
    k.finish()
    essence = pick(
        text("A cheerful bobble-headed commuter: side parting, a cherry scarf ring with a flying tail, a sky overcoat bell to the knee, and a fat cream laptop cushion clamped under one ink hose arm.", "Ein fröhlicher Pendler mit Wackelkopf: Seitenscheitel, ein kirschroter Schalring mit fliegendem Ende, eine knielange himmelblaue Mantelglocke und ein dickes cremefarbenes Laptopkissen unter einem Tuscheschlaucharm."),
        text("The toy commuter: bobble head with parting, scarf ring and tail, coat in two swells, hoses, mittens, shoes and the laptop cushion with its dot.", "Der Spielzeugpendler: Wackelkopf mit Scheitel, Schalring mit Ende, Mantel in zwei Schwellungen, Schläuche, Fäustlinge, Schuhe und das Laptopkissen mit Punkt."),
        text("The pictogram commuter: a big head on a cherry ring, a sky ball over a sky bell, hoses with ball hands and shoes, a cream slab under the arm.", "Der Piktogramm-Pendler: ein großer Kopf auf kirschrotem Ring, eine blaue Kugel über einer blauen Glocke, Schläuche mit Kugelhänden und Schuhen, ein cremefarbenes Kissen unter dem Arm."),
        text("Confetti: a cream head ball with a cocoa top and cherry nose, a cherry ring, two sky balls, fat ink hoses with cream and cocoa dots, one cream laptop blob.", "Konfetti: eine cremefarbene Kopfkugel mit Kakaohaube und Kirschnase, ein Kirschring, zwei blaue Kugeln, dicke Tuscheschläuche mit cremefarbenen und kakaobraunen Punkten, ein cremefarbener Laptopklecks."))
    proportions = pick(
        text("Head 0.54 m of 1.85 m, 0.51 m wide and 0.41 m deep; coat 0.35 m wide at the chest and 0.42 m at the knee-length hem; scarf ring 0.32 m; the laptop keeps its 0.36 m by 0.23 m and swells to 0.06 m thick; shoes 0.36 m long; hip, shoulder, hand and ankle pivots are those of the rig.", "Kopf 0,54 m von 1,85 m, 0,51 m breit und 0,41 m tief; Mantel 0,35 m breit an der Brust und 0,42 m am knielangen Saum; Schalring 0,32 m; der Laptop behält 0,36 m mal 0,23 m und schwillt auf 0,06 m Dicke; Schuhe 0,36 m lang; Hüft-, Schulter-, Hand- und Knöcheldrehpunkte sind die des Rigs."),
        text("Head as at 1:50; eyes 0.06 m wide, nose 0.09 m, scarf tail 0.09 m thick, laptop 0.08 m thick with a 0.08 m dot, hoses 0.06 m.", "Kopf wie bei 1:50; Augen 0,06 m breit, Nase 0,09 m, Schalende 0,09 m dick, Laptop 0,08 m dick mit 0,08-m-Punkt, Schläuche 0,06 m."),
        text("Head as at 1:50; nose swollen to 0.12 m, eye dots 0.08 m, scarf tail and laptop 0.12 m thick, hoses 1.2 times, hands 0.16 m balls, shoes 0.31 m by 0.16 m.", "Kopf wie bei 1:50; Nase auf 0,12 m geschwollen, Augenpunkte 0,08 m, Schalende und Laptop 0,12 m dick, Schläuche 1,2-fach, Hände 0,16-m-Kugeln, Schuhe 0,31 m mal 0,16 m."),
        text("Head as at 1:50; nose swollen to 0.15 m (twice), scarf ring 0.14 m high, laptop 0.14 m thick, hoses 1.5 times, hands and shoes 0.2 m balls; drawn with the 0.04 mm pen of small figures.", "Kopf wie bei 1:50; Nase auf 0,15 m geschwollen (doppelt), Schalring 0,14 m hoch, Laptop 0,14 m dick, Schläuche 1,5-fach, Hände und Schuhe 0,2-m-Kugeln; mit dem 0,04-mm-Stift kleiner Figuren gezeichnet."))
    simplified = pick(
        text("The overcoat is a pear on the torso and a bell skirt on the pelvis with two sunflower buttons; the scarf is a ring under the chin and one tail; sleeves and trouser legs are ink hoses; the hand is cuff, palm, thumb and three finger bumps; the hair is a bowl with a parting bump; the closed laptop is a rounded cushion on its own bone with a sunflower logo dot; each shoe is a heel bump on the foot bone and a toe bump on the toe bone, so the toe stays on the floor when the heel lifts.", "Der Mantel ist eine Birne am Rumpf und ein Glockenrock am Becken mit zwei gelben Knöpfen; der Schal ist ein Ring unter dem Kinn und ein Ende; Ärmel und Hosenbeine sind Tuscheschläuche; die Hand ist Manschette, Handfläche, Daumen und drei Fingerhöcker; das Haar ist eine Schale mit Scheitelhöcker; der geschlossene Laptop ist ein rundes Kissen an seinem eigenen Knochen mit gelbem Logopunkt; jeder Schuh ist ein Fersenknubbel am Fußknochen und ein Zehenknubbel am Zehenknochen, sodass die Spitze am Boden bleibt, wenn die Ferse abhebt."),
        text("Fingers and cuff merged into a mitten with a thumb; fewer sections on head, coat, skirt and shoes.", "Finger und Manschette sind zum Fäustling mit Daumen verschmolzen; weniger Schnitte an Kopf, Mantel, Rock und Schuhen."),
        text("Mitten and thumb merged into one ball per hand; head and coat are balls, each shoe one blob on the foot bone; the parting merged into the hair, the logo dot into the laptop.", "Fäustling und Daumen sind zu einer Kugel je Hand verschmolzen; Kopf und Mantel sind Kugeln, jeder Schuh ein Klecks; der Scheitel ist im Haar, der Logopunkt im Laptop aufgegangen."),
        text("The scarf tail merged into the ring; the coat skirt and the laptop are balls.", "Das Schalende ist im Ring aufgegangen; Mantelrock und Laptop sind Kugeln."))
    omitted = pick(
        text("Neck, ears, lapels, pockets, shirt and suit under the coat, laces, finger joints and every hatch.", "Hals, Ohren, Revers, Taschen, Hemd und Anzug unter dem Mantel, Schnürsenkel, Fingergelenke und jede Schraffur."),
        text("As at 1:50, and the smile, the buttons, the cuffs and the fingers.", "Wie bei 1:50, dazu Lächeln, Knöpfe, Manschetten und Finger."),
        text("As at 1:100, and the thumbs.", "Wie bei 1:100, dazu die Daumen."),
        text("As at 1:200, and the eyes.", "Wie bei 1:200, dazu die Augen."))
    notes = text("Drawn by hand as a rubber-hose character on the office worker's own rig, one figure for drawing and body at each of the four scales: every part is one round body in space whose projections are the three views, so the walk cycle and the laptop on its forearm bone move drawing and model alike.", "Von Hand als Gummischlauch-Figur auf dem Rig der büroangestellten Person gezeichnet, je Maßstab eine Figur für Zeichnung und Körper: jedes Teil ist ein runder Körper im Raum, dessen Projektionen die drei Ansichten sind, sodass der Gangzyklus und der Laptop an seinem Unterarmknochen Zeichnung und Modell gleich bewegen.")
    decisions = {"essence": essence, "proportions": proportions, "simplified": simplified, "omitted": omitted}
    k.write(decisions, decisions, notes)


for value in sys.argv[1:] or ("50", "100", "200", "500"):
    build(int(value))
