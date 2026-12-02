"""🛴 Goofy e-scooter rider, handcrafted at 1:50, 1:100, 1:200 and 1:500: a cream bobble head under a cherry helmet with a cocoa ponytail, a sky jacket pear, sunflower shorts, ink hose limbs, cream mittens and cherry bump shoes on a grass-green scooter with fat ink wheels and sunflower hubs.

Every number is placed by hand in rest-pose metres (ahead, up, left; the scooter stands on y = 0) or in the frame of the bone; each part is one round body that is the solid and its drawing (`c_kit.py`), so cruising, kicking and braking move drawing and model alike.

Usage: python3 e-scooter-rider.py [50 100 200 500]
"""
import sys

from c_kit import Kit, text

SLUG = "👤️humans/e-scooter-rider"
SKIN, HAIR, SHELL, TROUSER, GLOVE, SHOE, HELMET, ALLOY, RUBBER, GRIP, MOTOR = "skin", "hair", "softshell", "stretch-trouser", "leather-glove", "canvas-sneaker", "eps-helmet", "anodised", "rubber", "griptape", "motor-alloy"
SIDES = (("l", 1), ("r", -1))
G = 0.165


def build(scale):
    k = Kit(SLUG, scale, pen=0.04 if scale == 500 else None)
    s = {50: 0, 100: 1, 200: 2, 500: 3}[scale]
    pick = lambda *values: values[s]
    arm, leg = pick(0.028, 0.03, 0.034, 0.042), pick(0.031, 0.033, 0.037, 0.046)
    under = {"e": -0.3}
    # scooter
    if s <= 1:
        k.egg("deck", "deck", "grass", GRIP, "x", pick([(-0.37, 0.125, 0.025, 0.05), (-0.35, 0.125, 0.04, 0.075), (-0.28, 0.125, 0.045, 0.085), (0.22, 0.125, 0.045, 0.085), (0.29, 0.13, 0.04, 0.075), (0.31, 0.135, 0.025, 0.05)], [(-0.37, 0.125, 0.03, 0.055), (-0.33, 0.125, 0.048, 0.088), (0.25, 0.125, 0.048, 0.088), (0.31, 0.135, 0.03, 0.055)]), exponent=3)
        k.rope("neck", "deck", "grass", ALLOY, (0.29, 0.15, 0.0), (0.372, 0.36, 0.0), pick(0.035, 0.04))
    else:
        k.bead("deck", "deck", "grass", GRIP, (-0.03, pick(0, 0, 0.125, 0.13), 0.0), pick(0, 0, (0.36, 0.06, 0.1), (0.37, 0.085, 0.12)), along="x")
    if s == 0:
        k.rope("fork", "fork", "grass", ALLOY, (0.385, 0.4, 0.0), (0.408, 0.26, 0.0), 0.032)
        for side, m in SIDES:
            k.rope("fork-leg-" + side, "fork", "grass", ALLOY, (0.408, 0.262, m * 0.05), (0.43, 0.108, m * 0.05), 0.025)
    else:
        k.rope("fork", "fork", "grass", ALLOY, (0.385, 0.4, 0.0), (0.425, pick(0, 0.14, 0.15, 0.17), 0.0), pick(0, 0.036, 0.04, 0.048))
    k.rope("stem", "stem", "grass", ALLOY, (0.365, 0.38, 0.0), (0.265, 1.089, 0.0), pick(0.03, 0.034, 0.04, 0.048))
    bar = pick(0.026, 0.03, 0.038, 0.048)
    k.rope("handlebar", "stem", "ink", GRIP, (0.265, 1.089, -(0.226 - bar)), (0.265, 1.089, 0.226 - bar), bar)
    tyre = pick((0.116, 0.108, 0.035), (0.118, 0.108, 0.04), (0.122, 0.112, 0.05), (0.135, 0.125, 0.06))
    k.wheel("tyre-f", "fork", "ink", RUBBER, (0.43, tyre[1], 0.0), *tyre)
    k.wheel("tyre-r", "deck", "ink", RUBBER, (-0.43, tyre[1], 0.0), *tyre)
    if s <= 1:
        hub = pick((0.05, 0.05, 0.048), (0.058, 0.058, 0.054))
        k.wheel("hub-f", "wheel-f", "sunflower", MOTOR, (0.43, 0.108, 0.0), *hub)
        k.wheel("hub-r", "wheel-r", "sunflower", ALLOY, (-0.43, 0.108, 0.0), *hub)
    # rider
    for side, m in SIDES:
        k.noodle("thigh-" + side, "thigh-" + side, "ink", TROUSER, 0.02, 0.418, leg, near=under)
        k.noodle("shank-" + side, "shank-" + side, "ink", TROUSER, 0.0, 0.438, leg, near=under)
        z = m * 0.094
        kick = side == "r"
        if s == 0:
            k.egg("shoe-" + side, "foot-" + side, "cherry", SHOE, "x", [(-0.185, G + 0.05, 0.034, 0.044), (-0.162, G + 0.062, 0.062, 0.07), (-0.1, G + 0.07, 0.07, 0.08), (-0.01, G + 0.066, 0.066, 0.084), (0.045 if kick else 0.07, G + 0.058, 0.058, 0.08), (0.078 if kick else 0.126, G + 0.046, 0.046, 0.062), (0.094 if kick else 0.15, G + 0.036, 0.03, 0.04)], cz=z)
        elif s == 1:
            k.egg("shoe-" + side, "foot-" + side, "cherry", SHOE, "x", [(-0.184, G + 0.052, 0.04, 0.05), (-0.14, G + 0.07, 0.07, 0.08), (-0.02, G + 0.07, 0.07, 0.086), (0.066 if kick else 0.1, G + 0.054, 0.054, 0.074), (0.094 if kick else 0.15, G + 0.038, 0.032, 0.044)], cz=z)
        elif s == 2:
            k.bead("shoe-" + side, "foot-" + side, "cherry", SHOE, (0.002 if kick else -0.02, G + 0.08, m * 0.1), (0.17, 0.08, 0.09), along="x")
        else:
            k.bead("shoe-" + side, "foot-" + side, "cherry", SHOE, (-0.004 if kick else -0.03, G + 0.1, m * 0.11), (0.17, 0.1, 0.1), along="x")
    sole=pick(.148,.148,.137,.150)
    k.egg("shoe-toe-r","toe-r","cherry",SHOE,"x",[(.012,sole+.035,.027,.049),(.036,sole+.036,.036,.065),(.083,sole+.028,.028,.058),(.112,sole+.022,.021,.043),(.122,sole+.021,.014,.028)],cz=-.094)
    if s == 0:
        k.own("shorts", "pelvis", "sunflower", TROUSER, [(-0.34, 0.0, 0.05, 0.062), (-0.325, 0.0, 0.09, 0.11), (-0.295, 0.0, 0.124, 0.148), (-0.24, 0.0, 0.142, 0.168), (-0.16, 0.0, 0.148, 0.174), (-0.08, 0.0, 0.142, 0.166), (0.0, 0.0, 0.128, 0.148), (0.06, 0.0, 0.1, 0.116), (0.09, 0.0, 0.06, 0.07)], exponent=2.3)
        k.own("jacket", "torso", "sky", SHELL, [(-0.13, 0.0, 0.045, 0.054), (-0.115, 0.0, 0.085, 0.1), (-0.085, 0.0, 0.118, 0.14), (-0.03, 0.0, 0.136, 0.162), (0.04, 0.0, 0.142, 0.168), (0.11, 0.0, 0.136, 0.16), (0.19, 0.0, 0.122, 0.14), (0.26, 0.0, 0.1, 0.112), (0.32, 0.0, 0.07, 0.078), (0.35, 0.0, 0.04, 0.045)])
        k.own_bead("zip", "torso", "sunflower", SHELL, (0.07, -0.136, 0.0), (0.085, 0.014, 0.026), role="detail")
    elif s == 1:
        k.own("shorts", "pelvis", "sunflower", TROUSER, [(-0.34, 0.0, 0.06, 0.074), (-0.3, 0.0, 0.122, 0.146), (-0.2, 0.0, 0.148, 0.174), (-0.06, 0.0, 0.14, 0.164), (0.04, 0.0, 0.11, 0.128), (0.09, 0.0, 0.06, 0.07)], exponent=2.3)
        k.own("jacket", "torso", "sky", SHELL, [(-0.13, 0.0, 0.05, 0.06), (-0.09, 0.0, 0.114, 0.136), (0.02, 0.0, 0.142, 0.168), (0.14, 0.0, 0.132, 0.154), (0.27, 0.0, 0.096, 0.108), (0.35, 0.0, 0.04, 0.045)])
    else:
        k.own_bead("shorts", "pelvis", "sunflower", TROUSER, (-0.125, 0.0, 0.0), pick(0, 0, (0.215, 0.15, 0.178), (0.23, 0.165, 0.2)))
        k.own_bead("jacket", "torso", "sky", SHELL, (0.11, 0.0, 0.0), pick(0, 0, (0.24, 0.144, 0.17), (0.25, 0.155, 0.19)))
    for side, m in SIDES:
        k.noodle("arm-" + side, "arm-" + side, "ink", SHELL, 0.0, 0.33, arm, w0=0.0, w1=m * 0.02, near=under)
        k.noodle("forearm-" + side, "forearm-" + side, "ink", SHELL, 0.0, 0.26, arm, w0=m * 0.02, w1=m * 0.04)
    if s == 0:
        k.own("head", "head", "cream", SKIN, [(-0.381, 0.0, 0.06, 0.072), (-0.367, 0.0, 0.11, 0.13), (-0.338, 0.0, 0.15, 0.176), (-0.293, 0.0, 0.178, 0.21), (-0.223, 0.0, 0.195, 0.24), (-0.143, 0.0, 0.2, 0.25), (-0.063, 0.0, 0.196, 0.244), (0.007, 0.0, 0.18, 0.222), (0.067, 0.0, 0.152, 0.186), (0.112, 0.0, 0.115, 0.14)])
    elif s == 1:
        k.own("head", "head", "cream", SKIN, [(-0.381, 0.0, 0.07, 0.085), (-0.35, 0.0, 0.136, 0.16), (-0.28, 0.0, 0.182, 0.216), (-0.15, 0.0, 0.2, 0.25), (-0.03, 0.0, 0.19, 0.236), (0.07, 0.0, 0.15, 0.184), (0.112, 0.0, 0.115, 0.14)])
    else:
        k.own_bead("head", "head", "cream", SKIN, (-0.116, 0.0, 0.0), (0.265, 0.2, 0.25))
    top = {"e": 0.02, "f": 0.25, "p": 0.3}
    if s <= 1:
        k.own_bead("ponytail", "head", "shade", HAIR, (-0.12, 0.2, 0.0), pick((0.09, 0.05, 0.06), (0.1, 0.055, 0.066)))
        k.own("helmet", "head", "cherry", HELMET, pick([(-0.02, 0.0, 0.205, 0.255), (0.03, 0.0, 0.2, 0.25), (0.09, 0.0, 0.17, 0.21), (0.14, 0.0, 0.12, 0.15), (0.17, 0.0, 0.06, 0.075)], [(-0.02, 0.0, 0.205, 0.255), (0.04, 0.0, 0.196, 0.246), (0.11, 0.0, 0.15, 0.186), (0.17, 0.0, 0.06, 0.075)]), near=top)
        k.own_bead("helmet-rim", "head", "cherry", HELMET, (-0.02, 0.0, 0.0), pick((0.03, 0.212, 0.262), (0.045, 0.214, 0.264)), near=top)
    else:
        k.own_bead("helmet", "head", "cherry", HELMET, (pick(0, 0, 0.055, 0.04), 0.0, 0.0), pick(0, 0, (0.125, 0.206, 0.256), (0.14, 0.21, 0.26)), near=top)
    if s <= 2:
        eye = pick((0.05, 0.014, 0.026), (0.052, 0.016, 0.03), (0.048, 0.02, 0.042))
        for side, m in SIDES:
            k.own_bead("eye-" + side, "head", "ink", SKIN, (-0.095, pick(-0.184, -0.184, -0.178), m * pick(0.085, 0.088, 0.096)), eye, role="detail")
    k.own_bead("nose", "head", "cherry", SKIN, (-0.175, pick(-0.2, -0.2, -0.2, -0.196), 0.0), pick((0.036, 0.038, 0.042), (0.045, 0.046, 0.048), (0.058, 0.06, 0.062), (0.072, 0.075, 0.078)))
    if s == 0:
        k.own_bend("smile", "head", "ink", SKIN, [(-0.228, -0.158, -0.11, 0.008), (-0.256, -0.172, -0.07, 0.016), (-0.273, -0.186, 0.0, 0.02), (-0.256, -0.172, 0.07, 0.016), (-0.228, -0.158, 0.11, 0.008)], role="detail")
    for side, m in SIDES:
        hand, w = "hand-" + side, m * 0.04
        if s == 0:
            k.noodle("cuff-" + side, hand, "cream", GLOVE, -0.014, 0.01, 0.046, w0=w, w1=w)
            k.own("palm-" + side, hand, "cream", GLOVE, [(0.0, 0.0, 0.034, 0.03), (0.03, 0.0, 0.058, 0.048), (0.075, 0.0, 0.066, 0.054), (0.115, 0.0, 0.056, 0.046), (0.135, 0.0, 0.034, 0.03)], w=w)
            k.own_rope("thumb-" + side, hand, "cream", GLOVE, (0.04, 0.05, w), (0.08, 0.106, w), 0.025)
            for name, v in (("index", 0.046), ("middle", 0.0), ("little", -0.046)):
                k.own_rope(name + "-" + side, hand, "cream", GLOVE, (0.113, v, w), (0.17, v * 1.06, w), 0.026)
        elif s == 1:
            k.own("palm-" + side, hand, "cream", GLOVE, [(-0.01, 0.0, 0.036, 0.034), (0.03, 0.0, 0.062, 0.052), (0.09, 0.0, 0.072, 0.058), (0.15, 0.0, 0.062, 0.05), (0.185, 0.0, 0.034, 0.03)], w=w)
            k.own_rope("thumb-" + side, hand, "cream", GLOVE, (0.04, 0.05, w), (0.074, 0.1, w), 0.034)
        else:
            k.own_bead("palm-" + side, hand, "cream", GLOVE, (pick(0, 0, 0.08, 0.075), 0.0, w), pick(0, 0, (0.1, 0.08, 0.07), (0.115, 0.1, 0.09)))
    k.finish()
    essence = pick(
        text("A grinning bobble-headed rider under a cherry helmet, leaning over the bar of a grass-green scooter on two fat ink wheels.", "Eine grinsende Fahrerin mit Wackelkopf unter kirschrotem Helm, über den Lenker eines grasgrünen Rollers auf zwei dicken Tuscherädern gebeugt."),
        text("The toy rider: bobble head, helmet with rim, ponytail, jacket, shorts and mittens on a green scooter with yellow hubs.", "Die Spielzeugfahrerin: Wackelkopf, Helm mit Rand, Pferdeschwanz, Jacke, Shorts und Fäustlinge auf grünem Roller mit gelben Naben."),
        text("The pictogram rider: a helmeted head on a sky ball and a sunflower ball, hoses down to a green board on two ink wheels.", "Die Piktogramm-Fahrerin: ein behelmter Kopf auf blauer und gelber Kugel, Schläuche hinab zu einem grünen Brett auf zwei Tuscherädern."),
        text("Confetti: head ball with cherry helmet and nose, a sky and a sunflower ball, fat ink hoses, a green bar and deck on two ink dots.", "Konfetti: Kopfkugel mit kirschrotem Helm und Nase, eine blaue und eine gelbe Kugel, dicke Tuscheschläuche, grüne Stange und Brett auf zwei Tuschepunkten."))
    proportions = pick(
        text("Head 0.53 m long on the head bone, 0.50 m wide and 0.40 m deep, with the helmet 1.88 m high (realistic 1.91 m); jacket 0.34 m, shorts 0.35 m wide. Wheel base 0.86 m, handlebar 0.45 m wide at 1.09 m and wheel radius 0.108 m are the scooter's own; the tyres are 0.07 m fat and 0.23 m long ovals, deck, stem and fork are 0.06 to 0.09 m hoses.", "Kopf 0,53 m lang am Kopfknochen, 0,50 m breit und 0,40 m tief, mit Helm 1,88 m hoch (realistisch 1,91 m); Jacke 0,34 m, Shorts 0,35 m breit. Radstand 0,86 m, Lenker 0,45 m breit auf 1,09 m und Radradius 0,108 m sind die des Rollers; die Reifen sind 0,07 m dicke, 0,23 m lange Ovale, Trittbrett, Lenkstange und Gabel sind Schläuche von 0,06 bis 0,09 m."),
        text("Head as at 1:50; eyes 0.06 m wide, nose 0.09 m, helmet rim 0.09 m, ponytail 0.2 m, tyres 0.08 m fat, hubs 0.12 m, hoses 0.06 m.", "Kopf wie bei 1:50; Augen 0,06 m breit, Nase 0,09 m, Helmrand 0,09 m, Pferdeschwanz 0,2 m, Reifen 0,08 m dick, Naben 0,12 m, Schläuche 0,06 m."),
        text("Head as at 1:50; nose swollen to 0.12 m, eye dots 0.08 m, hoses 1.2 times, hands 0.15 m balls, shoes 0.34 m, tyres 0.1 m fat, handlebar 0.08 m thick.", "Kopf wie bei 1:50; Nase auf 0,12 m geschwollen, Augenpunkte 0,08 m, Schläuche 1,2-fach, Hände 0,15-m-Kugeln, Schuhe 0,34 m, Reifen 0,1 m dick, Lenker 0,08 m dick."),
        text("Head as at 1:50; nose swollen to 0.15 m (twice), hoses 1.5 times, hands and shoes 0.2 m balls, tyres swollen to 0.25 m by 0.12 m, deck 0.17 m thick.", "Kopf wie bei 1:50; Nase auf 0,15 m geschwollen (doppelt), Schläuche 1,5-fach, Hände und Schuhe 0,2-m-Kugeln, Reifen auf 0,25 m mal 0,12 m geschwollen, Trittbrett 0,17 m dick."))
    simplified = pick(
        text("Jacket and trousers became a sky pear on the torso and sunflower shorts on the pelvis with one zip bump; legs and sleeves are ink hoses; the glove is cuff, palm, thumb and three finger bumps; the helmet is a dome with a rolled rim. The scooter is a rounded deck, a neck, a fork with two legs, a stem and an ink handlebar; each tyre sits on the part that carries its wheel (fork, deck) so it stays oval on the ground, the hubs turn on the wheel bones.", "Jacke und Hose wurden zu einer blauen Birne am Rumpf und gelben Shorts am Becken mit einem Reißverschlusshöcker; Beine und Ärmel sind Tuscheschläuche; der Handschuh ist Manschette, Handfläche, Daumen und drei Fingerhöcker; der Helm ist eine Kuppel mit Rollrand. Der Roller ist ein rundes Trittbrett, ein Hals, eine Gabel mit zwei Beinen, eine Lenkstange und ein Tuschelenker; jeder Reifen sitzt am Teil, das sein Rad trägt (Gabel, Trittbrett), und bleibt so oval am Boden, die Naben drehen an den Radknochen."),
        text("Fingers and cuff merged into a mitten with a thumb; the fork legs merged into the fork hose; fewer sections on head, helmet, jacket, shorts, shoes and deck.", "Finger und Manschette sind zum Fäustling mit Daumen verschmolzen; die Gabelbeine zum Gabelschlauch; weniger Schnitte an Kopf, Helm, Jacke, Shorts, Schuhen und Trittbrett."),
        text("Mitten and thumb merged into one ball per hand; head, helmet, jacket and shorts are balls; the neck merged into the deck, the hubs into the tyres.", "Fäustling und Daumen sind zu einer Kugel je Hand verschmolzen; Kopf, Helm, Jacke und Shorts sind Kugeln; der Hals ist im Trittbrett, die Naben sind in den Reifen aufgegangen."),
        text("As at 1:200 with every part swollen; the scooter is deck, fork, stem, bar and two wheels.", "Wie bei 1:200 mit geschwollenen Teilen; der Roller ist Trittbrett, Gabel, Lenkstange, Lenker und zwei Räder."))
    omitted = pick(
        text("Neck, ears, helmet vents and straps, reflective stripes, seams, the brake lever, display, mudguards, kickstand, brake disc, folding latch, cables and every hatch.", "Hals, Ohren, Helmschlitze und Riemen, Reflexstreifen, Nähte, Bremshebel, Anzeige, Schutzbleche, Ständer, Bremsscheibe, Klappverschluss, Kabel und jede Schraffur."),
        text("As at 1:50, and the smile, the zip, the cuffs and the fingers.", "Wie bei 1:50, dazu Lächeln, Reißverschluss, Manschetten und Finger."),
        text("As at 1:100, and the thumbs, the ponytail and the helmet rim.", "Wie bei 1:100, dazu Daumen, Pferdeschwanz und Helmrand."),
        text("As at 1:200, and the eyes.", "Wie bei 1:200, dazu die Augen."))
    notes = text("Drawn by hand as a rubber-hose character on the rider's own rig, one figure for drawing and body at each of the four scales: every part is one round body in space whose projections are the three views, so the rider leans, kicks and steers and the hubs turn in drawing and model alike.", "Von Hand als Gummischlauch-Figur auf dem Rig der Fahrerin gezeichnet, je Maßstab eine Figur für Zeichnung und Körper: jedes Teil ist ein runder Körper im Raum, dessen Projektionen die drei Ansichten sind, sodass die Fahrerin sich in Zeichnung und Modell gleich neigt, abstößt und lenkt und die Naben drehen.")
    decisions = {"essence": essence, "proportions": proportions, "simplified": simplified, "omitted": omitted}
    k.write(decisions, decisions, notes)


for value in sys.argv[1:] or ("50", "100", "200", "500"):
    build(int(value))
