"""🩺 Goofy doctor with clipboard, handcrafted at 1:50, 1:100, 1:200 and 1:500: a cream bobble head under a cocoa bowl of hair, a cream bell coat in two swells, a sky stethoscope with a sunflower chest piece, ink hose limbs, cream mittens, cocoa bump shoes, a sunflower clipboard with cream paper and a cherry crayon.

Every number is placed by hand in rest-pose metres (ahead, up, left) or in the frame of the bone; each part is one round body that is the solid and its drawing (`c_kit.py`).

Usage: python3 doctor-with-clipboard.py [50 100 200 500]
"""
import sys

from c_kit import Kit, text

SLUG = "👤️humans/doctor-with-clipboard"
SKIN, HAIR, COAT, CHINO, SHOE, TUBE, STEEL, BOARD, PAPER, PEN = "skin", "hair", "lab-coat", "cotton-chino", "leather-shoe", "pvc-tubing", "stainless-steel", "hardboard", "paper", "pen-plastic"
SIDES = (("l", 1), ("r", -1))


class Doctor(Kit):
    def point(self,bone,p):
        if bone=="head" and self.scale=="50":
            p=(p[0]-.027,p[1]+.153,p[2])
        return super().point(bone,p)


def build(scale):
    k = Doctor(SLUG, scale, pen=0.04 if scale == 500 else None)
    s = {50: 0, 100: 1, 200: 2, 500: 3}[scale]
    pick = lambda *values: values[s]
    arm, leg = pick(0.028, 0.03, 0.034, 0.042), pick(0.031, 0.033, 0.037, 0.046)
    under = {"e": -0.3}
    for side, m in SIDES:
        k.noodle("thigh-" + side, "thigh-" + side, "ink", CHINO, 0.02, 0.435, leg, near=under)
        k.noodle("shank-" + side, "shank-" + side, "ink", CHINO, 0.0, 0.425, leg, near=under)
        z = m * 0.094
        if s == 0:
            k.egg("shoe-" + side, "foot-" + side, "shade", SHOE, "x", [(-0.086, 0.05, 0.034, 0.044), (-0.062, 0.062, 0.062, 0.07), (0.0, 0.07, 0.07, 0.08), (0.09, 0.066, 0.066, 0.084), (0.17, 0.058, 0.058, 0.08), (0.226, 0.046, 0.046, 0.062), (0.25, 0.036, 0.03, 0.04)], cz=z)
        elif s == 1:
            k.egg("shoe-" + side, "foot-" + side, "shade", SHOE, "x", [(-0.084, 0.052, 0.04, 0.05), (-0.04, 0.07, 0.07, 0.08), (0.08, 0.07, 0.07, 0.086), (0.2, 0.054, 0.054, 0.074), (0.25, 0.038, 0.032, 0.044)], cz=z)
        elif s == 2:
            k.bead("shoe-" + side, "foot-" + side, "shade", SHOE, (0.08, 0.08, m * 0.1), (0.17, 0.08, 0.09), along="x")
        else:
            k.bead("shoe-" + side, "foot-" + side, "shade", SHOE, (0.07, 0.1, m * 0.11), (0.17, 0.1, 0.1), along="x")
    if s == 0:
        k.egg("coat-skirt", "pelvis", "cream", COAT, "y", [(0.47, 0.0, 0.07, 0.085), (0.485, 0.0, 0.13, 0.155), (0.52, 0.0, 0.165, 0.198), (0.6, 0.0, 0.172, 0.205), (0.72, 0.0, 0.165, 0.195), (0.85, 0.0, 0.152, 0.18), (0.95, 0.0, 0.138, 0.162), (1.02, 0.0, 0.11, 0.13), (1.05, 0.0, 0.06, 0.07)], exponent=2.3)
        k.egg("coat", "torso", "cream", COAT, "y", [(0.96, 0.0, 0.06, 0.07), (0.975, 0.0, 0.1, 0.12), (1.0, 0.0, 0.128, 0.152), (1.06, 0.0, 0.142, 0.17), (1.14, 0.0, 0.14, 0.166), (1.22, 0.0, 0.128, 0.15), (1.29, 0.0, 0.108, 0.124), (1.34, 0.0, 0.08, 0.09), (1.37, 0.0, 0.045, 0.05)])
        k.bead("button-top", "torso", "cherry", COAT, (0.14, 1.06, 0.0), (0.016, 0.03, 0.03), role="detail")
        k.bead("button-mid", "pelvis", "cherry", COAT, (0.146, 0.9, 0.0), (0.016, 0.03, 0.03), role="detail")
        k.bead("button-low", "pelvis", "cherry", COAT, (0.162, 0.74, 0.0), (0.016, 0.03, 0.03), role="detail")
    elif s == 1:
        k.egg("coat-skirt", "pelvis", "cream", COAT, "y", [(0.47, 0.0, 0.08, 0.095), (0.5, 0.0, 0.158, 0.19), (0.6, 0.0, 0.172, 0.205), (0.8, 0.0, 0.158, 0.186), (0.95, 0.0, 0.138, 0.162), (1.03, 0.0, 0.1, 0.118), (1.05, 0.0, 0.06, 0.07)], exponent=2.3)
        k.egg("coat", "torso", "cream", COAT, "y", [(0.96, 0.0, 0.06, 0.07), (0.99, 0.0, 0.122, 0.146), (1.07, 0.0, 0.142, 0.17), (1.2, 0.0, 0.132, 0.154), (1.3, 0.0, 0.104, 0.118), (1.37, 0.0, 0.045, 0.05)])
    elif s == 2:
        k.egg("coat-skirt", "pelvis", "cream", COAT, "y", [(0.46, 0.0, 0.08, 0.095), (0.5, 0.0, 0.15, 0.178), (0.58, 0.0, 0.172, 0.203), (0.72, 0.0, 0.168, 0.198), (0.88, 0.0, 0.15, 0.176), (0.99, 0.0, 0.118, 0.138), (1.05, 0.0, 0.06, 0.07)])
        k.bead("coat", "torso", "cream", COAT, (0.0, 1.16, 0.0), (0.146, 0.215, 0.172))
    else:
        k.bead("coat-skirt", "pelvis", "cream", COAT, (0.0, 0.9, 0.0), (0.19, 0.45, 0.225))
    if s <= 1:
        tube = pick(0.025, 0.034)
        for side, m in SIDES:
            k.rope("stethoscope-" + side, "torso", "sky", TUBE, (0.06, 1.3, m * 0.1), (0.136, 1.2, m * 0.03), tube)
        k.bead("chest-piece", "torso", "sunflower", STEEL, (0.152, 1.168, 0.0), pick((0.02, 0.036, 0.036), (0.026, 0.05, 0.05)), role="detail")
    for side, m in SIDES:
        k.noodle("arm-" + side, "arm-" + side, "ink", COAT, 0.0, 0.33, arm, w0=0.0, w1=m * 0.02, near=under)
        k.noodle("forearm-" + side, "forearm-" + side, "ink", COAT, 0.0, 0.26, arm, w0=m * 0.02, w1=m * 0.031)
    if s == 0:
        k.egg("head", "head", "cream", SKIN, "y", [(1.272, 0.0, 0.06, 0.072), (1.286, 0.0, 0.11, 0.13), (1.315, 0.0, 0.15, 0.176), (1.36, 0.002, 0.178, 0.21), (1.43, 0.004, 0.195, 0.24), (1.51, 0.004, 0.2, 0.25), (1.59, 0.004, 0.196, 0.244), (1.66, 0.002, 0.18, 0.222), (1.72, 0.0, 0.152, 0.186), (1.765, 0.0, 0.115, 0.14), (1.79, 0.0, 0.075, 0.09), (1.802, 0.0, 0.04, 0.048)])
    elif s == 1:
        k.egg("head", "head", "cream", SKIN, "y", [(1.272, 0.0, 0.07, 0.085), (1.3, 0.0, 0.136, 0.16), (1.37, 0.002, 0.182, 0.216), (1.5, 0.004, 0.2, 0.25), (1.62, 0.004, 0.19, 0.236), (1.72, 0.0, 0.152, 0.186), (1.78, 0.0, 0.094, 0.114), (1.802, 0.0, 0.045, 0.054)])
    else:
        k.bead("head", "head", "cream", SKIN, (0.004, 1.537, 0.0), (0.2, 0.265, 0.25))
    hair_near = {"f": 0.1}
    k.bead("hair", "head", "shade", HAIR, pick((-0.03, 1.74, 0.0), (-0.03, 1.74, 0.0), (-0.03, 1.735, 0.0), (-0.03, 1.72, 0.0)), pick((0.17, 0.085, 0.21), (0.17, 0.085, 0.21), (0.172, 0.09, 0.212), (0.176, 0.105, 0.216)), near=hair_near)
    if s == 0:
        k.bead("quiff", "head", "shade", HAIR, (0.09, 1.795, 0.0), (0.07, 0.045, 0.08), near=hair_near)
    if s <= 2:
        eye = pick((0.014, 0.05, 0.026), (0.016, 0.052, 0.03), (0.02, 0.048, 0.042))
        for side, m in SIDES:
            k.bead("eye-" + side, "head", "ink", SKIN, (pick(0.184, 0.184, 0.178), 1.56, m * pick(0.085, 0.088, 0.096)), eye, role="detail")
    k.bead("nose", "head", "cherry", SKIN, (pick(0.2, 0.2, 0.2, 0.196), 1.48, 0.0), pick((0.038, 0.036, 0.042), (0.046, 0.045, 0.048), (0.06, 0.058, 0.062), (0.075, 0.072, 0.078)))
    if s == 0:
        k.bend("smile", "head", "ink", SKIN, [(0.158, 1.43, -0.11, 0.008), (0.172, 1.402, -0.07, 0.016), (0.186, 1.385, 0.0, 0.02), (0.172, 1.402, 0.07, 0.016), (0.158, 1.43, 0.11, 0.008)], role="detail", sagittal=False)
    for side, m in SIDES:
        hand = "hand-" + side
        if s == 0:
            k.noodle("cuff-" + side, hand, "cream", SKIN, -0.014, 0.01, 0.046)
            k.own("palm-" + side, hand, "cream", SKIN, [(0.0, 0.0, 0.034, 0.03), (0.03, 0.0, 0.058, 0.048), (0.075, 0.0, 0.066, 0.054), (0.115, 0.0, 0.056, 0.046), (0.135, 0.0, 0.034, 0.03)])
            k.own_rope("thumb-" + side, hand, "cream", SKIN, (0.04, 0.05, 0.0), (0.078, 0.108, 0.0), 0.025)
            for name, v in (("index", 0.046), ("middle", 0.0), ("little", -0.046)):
                k.noodle(name + "-" + side, hand, "cream", SKIN, 0.115, 0.168, 0.026, v=v)
        elif s == 1:
            k.own("palm-" + side, hand, "cream", SKIN, [(-0.01, 0.0, 0.036, 0.034), (0.03, 0.0, 0.062, 0.052), (0.09, 0.0, 0.072, 0.058), (0.15, 0.0, 0.062, 0.05), (0.185, 0.0, 0.034, 0.03)])
            k.own_rope("thumb-" + side, hand, "cream", SKIN, (0.04, 0.05, 0.0), (0.074, 0.1, 0.0), 0.034)
        else:
            k.own_bead("palm-" + side, hand, "cream", SKIN, (pick(0, 0, 0.08, 0.075), 0.0, 0.0), pick(0, 0, (0.1, 0.08, 0.07), (0.115, 0.1, 0.09)))
    if s == 0:
        k.own("clipboard", "clipboard", "sunflower", BOARD, [(-0.09, 0.0, 0.016, 0.09), (-0.075, 0.0, 0.022, 0.118), (-0.03, 0.0, 0.022, 0.128), (0.18, 0.0, 0.022, 0.128), (0.225, 0.0, 0.022, 0.118), (0.24, 0.0, 0.016, 0.09)], w=0.175, exponent=3)
        k.own("paper", "clipboard", "cream", PAPER, [(-0.055, 0.022, 0.012, 0.084), (-0.04, 0.022, 0.016, 0.104), (0.15, 0.022, 0.016, 0.104), (0.165, 0.022, 0.012, 0.084)], w=0.175, exponent=3, near={"p": 0.05})
        k.own_bead("clip", "clipboard", "cherry", STEEL, (0.2, 0.028, 0.175), (0.032, 0.024, 0.052), role="detail", near={"p": 0.06})
        k.own_rope("pen", "hand-l", "cherry", PEN, (0.08, 0.03, -0.02), (0.08, 0.03, -0.15), 0.024, role="detail")
    elif s == 1:
        k.own("clipboard", "clipboard", "sunflower", BOARD, [(-0.09, 0.0, 0.02, 0.094), (-0.06, 0.0, 0.028, 0.128), (0.21, 0.0, 0.028, 0.128), (0.24, 0.0, 0.02, 0.094)], w=0.175, exponent=3)
        k.own("paper", "clipboard", "cream", PAPER, [(-0.05, 0.026, 0.014, 0.08), (-0.03, 0.026, 0.02, 0.1), (0.13, 0.026, 0.02, 0.1), (0.15, 0.026, 0.014, 0.08)], w=0.175, exponent=3, near={"p": 0.05})
        k.own_bead("clip", "clipboard", "cherry", STEEL, (0.2, 0.034, 0.175), (0.045, 0.03, 0.062), role="detail", near={"p": 0.06})
        k.own_rope("pen", "hand-l", "cherry", PEN, (0.08, 0.03, -0.03), (0.08, 0.03, -0.14), 0.036, role="detail")
    elif s == 2:
        k.own("clipboard", "clipboard", "sunflower", BOARD, [(-0.09, 0.0, 0.028, 0.1), (-0.05, 0.0, 0.04, 0.13), (0.2, 0.0, 0.04, 0.13), (0.24, 0.0, 0.028, 0.1)], w=0.175, exponent=3)
    else:
        k.own_bead("clipboard", "clipboard", "sunflower", BOARD, (0.075, 0.0, 0.175), (0.175, 0.06, 0.15))
    if s==0:
        k.egg("neck-link","neck","cream",SKIN,"y",[(1.28,0,.052,.054),(1.38,-.019,.067,.067),(1.47,-.034,.063,.071)])
        for solid in k.solids:
            if solid["bone"]=="head":
                x,y,z=k.centre[solid["id"]]
                k.centre[solid["id"]]=(x-.027,y+.153,z)
    k.finish()
    essence = pick(
        text("A cheerful bobble-headed doctor in a cream bell coat who reads a sunflower clipboard, stethoscope round the neck, crayon ready.", "Ein fröhlicher Arzt mit Wackelkopf im cremefarbenen Glockenkittel, der ein gelbes Klemmbrett liest, das Stethoskop um den Hals, den Stift bereit."),
        text("The toy doctor: bobble head, bell coat, a fat sky stethoscope and the clipboard with its paper.", "Der Spielzeugarzt: Wackelkopf, Glockenkittel, ein dickes blaues Stethoskop und das Klemmbrett mit Papier."),
        text("The pictogram doctor: a big head on a cream bell with a sunflower board held out in front.", "Der Piktogramm-Arzt: ein großer Kopf auf einer cremefarbenen Glocke mit vorgehaltenem gelbem Brett."),
        text("Confetti: a cream head ball with a cocoa top and cherry nose on two cream balls, ink hoses and a sunflower dot for the clipboard.", "Konfetti: eine cremefarbene Kopfkugel mit Kakaohaube und Kirschnase auf zwei cremefarbenen Kugeln, Tuscheschläuche und ein gelber Punkt als Klemmbrett."))
    proportions = pick(
        text("Head 0.53 m of 1.80 m, 0.50 m wide and 0.40 m deep; the coat is 0.41 m wide at the hem (knee height 0.47 m) and 0.34 m at the chest; shoulder, hip, hand and foot pivots are those of the rig. The clipboard keeps its 0.33 m by 0.26 m but is 0.044 m thick, the pen is a 0.05 m crayon.", "Kopf 0,53 m von 1,80 m, 0,50 m breit und 0,40 m tief; der Kittel ist am Saum (Kniehöhe 0,47 m) 0,41 m und an der Brust 0,34 m breit; Schulter-, Hüft-, Hand- und Fußdrehpunkte sind die des Rigs. Das Klemmbrett behält 0,33 m mal 0,26 m, ist aber 0,044 m dick, der Stift ist eine 0,05-m-Kreide."),
        text("Head as at 1:50; eyes 0.06 m wide, nose 0.09 m, stethoscope tube 0.07 m thick with a 0.10 m chest piece, clipboard 0.056 m thick, crayon 0.07 m, hoses 0.06 m.", "Kopf wie bei 1:50; Augen 0,06 m breit, Nase 0,09 m, Stethoskopschlauch 0,07 m dick mit 0,10-m-Bruststück, Klemmbrett 0,056 m dick, Stift 0,07 m, Schläuche 0,06 m."),
        text("Head as at 1:50; nose swollen to 0.12 m, eye dots 0.08 m, hoses 1.2 times, hands 0.15 m balls, shoes 0.34 m by 0.16 m, clipboard 0.08 m thick.", "Kopf wie bei 1:50; Nase auf 0,12 m geschwollen, Augenpunkte 0,08 m, Schläuche 1,2-fach, Hände 0,15-m-Kugeln, Schuhe 0,34 m mal 0,16 m, Klemmbrett 0,08 m dick."),
        text("Head as at 1:50; nose swollen to 0.15 m (twice), hoses 1.5 times, hands and shoes 0.2 m balls, the clipboard a 0.35 m by 0.30 m cushion 0.12 m thick.", "Kopf wie bei 1:50; Nase auf 0,15 m geschwollen (doppelt), Schläuche 1,5-fach, Hände und Schuhe 0,2-m-Kugeln, das Klemmbrett ein Kissen von 0,35 m mal 0,30 m und 0,12 m Dicke."))
    simplified = pick(
        text("The lab coat became two cream swells (chest on the torso, bell on the pelvis) with three cherry buttons; sleeves and trousers are ink hoses; the hand is cuff, palm, thumb and three finger bumps on the hand bone (the finger bones carry nothing); the stethoscope is two sky hoses meeting at a sunflower ball; the hair is one bowl with a quiff.", "Der Kittel wurde zu zwei cremefarbenen Schwellungen (Brust am Rumpf, Glocke am Becken) mit drei Kirschknöpfen; Ärmel und Hose sind Tuscheschläuche; die Hand ist Manschette, Handfläche, Daumen und drei Fingerhöcker am Handknochen (die Fingerknochen tragen nichts); das Stethoskop sind zwei blaue Schläuche, die sich an einer gelben Kugel treffen; das Haar ist eine Schale mit Tolle."),
        text("Fingers and cuff merged into a mitten with a thumb; the quiff merged into the hair bowl; coat swells and head have fewer sections.", "Finger und Manschette sind zum Fäustling mit Daumen verschmolzen; die Tolle zur Haarschale; Kittelschwellungen und Kopf haben weniger Schnitte."),
        text("Mitten and thumb merged into one ball per hand; head and coat chest are balls, shoes one blob each; paper and clip merged into the board.", "Fäustling und Daumen sind zu einer Kugel je Hand verschmolzen; Kopf und Kittelbrust sind Kugeln, die Schuhe je ein Klecks; Papier und Klemme sind im Brett aufgegangen."),
        text("The head is a ball, the coat one long cream egg from knee to chin; the clipboard is one cushion.", "Der Kopf ist eine Kugel, der Kittel ein langes cremefarbenes Ei vom Knie bis zum Kinn; das Klemmbrett ist ein Kissen."))
    omitted = pick(
        text("Ears, collar, lapels, pockets, shirt and pullover, finger joints, the ear pieces of the stethoscope, chart lines and every hatch.", "Ohren, Kragen, Revers, Taschen, Hemd und Pullover, Fingergelenke, die Ohrbügel des Stethoskops, Zeilen des Krankenblatts und jede Schraffur."),
        text("As at 1:50, and the smile, the buttons, the cuffs and the fingers.", "Wie bei 1:50, dazu Lächeln, Knöpfe, Manschetten und Finger."),
        text("As at 1:100, and the stethoscope, the pen, the thumbs, the paper and the clip.", "Wie bei 1:100, dazu Stethoskop, Stift, Daumen, Papier und Klemme."),
        text("As at 1:200, and the eyes.", "Wie bei 1:200, dazu die Augen."))
    notes = text("Drawn by hand as a rubber-hose character on the doctor's own rig, one figure for drawing and body at each of the four scales: every part is one round body in space whose projections are the three views, so the reading, writing and talking poses and the clips move drawing and model alike.", "Von Hand als Gummischlauch-Figur auf dem Rig des Arztes gezeichnet, je Maßstab eine Figur für Zeichnung und Körper: jedes Teil ist ein runder Körper im Raum, dessen Projektionen die drei Ansichten sind, sodass Lese-, Schreib- und Gesprächspose und die Clips Zeichnung und Modell gleich bewegen.")
    decisions = {"essence": essence, "proportions": proportions, "simplified": simplified, "omitted": omitted}
    k.write(decisions, decisions, notes)


for value in sys.argv[1:] or ("50", "100", "200", "500"):
    build(int(value))
