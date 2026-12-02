"""💉 Goofy walking nurse, handcrafted at 1:50, 1:100, 1:200 and 1:500: a cream bobble head under a cocoa hair bowl with a knot, a grass-green scrub tunic bell with puff sleeves and a cream V-neck over grass bloomers, ink hose limbs, cream compression socks, cream mittens and sunflower clogs.

Every number is placed by hand in rest-pose metres (ahead, up, left; the floor lies at 0) or in the frame of the bone; each part is one round body that is the solid and its drawing (`c_kit.py`), so the brisk walk swings drawing and model alike.

Usage: python3 nurse-walking.py [50 100 200 500]
"""
import sys

from c_kit import Kit, text

SLUG = "👤️humans/nurse-walking"
SKIN, HAIR, TUNIC, TROUSER, CLOG, SOCK = "skin", "hair", "scrub-twill", "scrub-trouser", "clog-eva", "compression-sock"
SIDES = (("l", 1), ("r", -1))


def build(scale):
    k = Kit(SLUG, scale, pen=0.04 if scale == 500 else None)
    s = {50: 0, 100: 1, 200: 2, 500: 3}[scale]
    pick = lambda *values: values[s]
    arm, leg = pick(0.028, 0.03, 0.034, 0.042), pick(0.031, 0.033, 0.037, 0.046)
    under = {"e": -0.3}
    for side, m in SIDES:
        k.noodle("thigh-" + side, "thigh-" + side, "ink", TROUSER, 0.02, 0.435, leg, near=under)
        k.noodle("shank-" + side, "shank-" + side, "ink", TROUSER, 0.0, 0.425, leg, near=under)
        if s <= 1:
            k.noodle("sock-" + side, "shank-" + side, "cream", SOCK, pick(0.27, 0.26), 0.37, pick(0.042, 0.046))
        z = m * 0.092
        if s == 0:
            k.egg("clog-" + side, "foot-" + side, "sunflower", CLOG, "x", [(-0.082, 0.052, 0.036, 0.044), (-0.058, 0.066, 0.066, 0.072), (0.0, 0.074, 0.074, 0.082), (0.07, 0.076, 0.076, 0.086), (0.13, 0.07, 0.066, 0.08), (0.16, 0.06, 0.04, 0.05)], cz=z)
            k.egg("clog-toe-" + side, "toe-" + side, "sunflower", CLOG, "x", [(0.1, 0.064, 0.05, 0.06), (0.125, 0.072, 0.072, 0.086), (0.17, 0.074, 0.074, 0.092), (0.215, 0.06, 0.06, 0.076), (0.246, 0.042, 0.036, 0.046)], cz=z)
        elif s == 1:
            k.egg("clog-" + side, "foot-" + side, "sunflower", CLOG, "x", [(-0.08, 0.054, 0.042, 0.052), (-0.036, 0.074, 0.074, 0.084), (0.07, 0.076, 0.076, 0.088), (0.15, 0.064, 0.05, 0.06)], cz=z)
            k.egg("clog-toe-" + side, "toe-" + side, "sunflower", CLOG, "x", [(0.105, 0.066, 0.054, 0.064), (0.165, 0.076, 0.076, 0.092), (0.246, 0.044, 0.038, 0.048)], cz=z)
        elif s == 2:
            k.bead("clog-" + side, "foot-" + side, "sunflower", CLOG, (0.055, 0.084, m * 0.1), (0.15, 0.084, 0.092), along="x")
        else:
            k.bead("clog-" + side, "foot-" + side, "sunflower", CLOG, (0.07, 0.1, m * 0.11), (0.168, 0.1, 0.102), along="x")
    if s == 0:
        k.egg("bloomers", "pelvis", "grass", TROUSER, "y", [(0.79, 0.0, 0.058, 0.072), (0.804, 0.0, 0.104, 0.128), (0.84, 0.0, 0.138, 0.166), (0.9, 0.0, 0.152, 0.182), (0.97, 0.0, 0.15, 0.178), (1.03, 0.0, 0.134, 0.156), (1.07, 0.0, 0.1, 0.116), (1.09, 0.0, 0.054, 0.062)], exponent=2.3)
        k.egg("tunic", "torso", "grass", TUNIC, "y", [(0.985, 0.0, 0.07, 0.086), (1.0, 0.0, 0.122, 0.148), (1.035, 0.0, 0.15, 0.182), (1.1, 0.0, 0.154, 0.186), (1.18, 0.0, 0.14, 0.168), (1.26, 0.0, 0.12, 0.142), (1.325, 0.0, 0.094, 0.108), (1.362, 0.0, 0.056, 0.064)])
        k.bead("v-neck", "torso", "cream", TUNIC, (0.106, 1.262, 0.0), (0.024, 0.054, 0.046), role="detail")
        k.bead("badge", "torso", "cherry", TUNIC, (0.148, 1.13, 0.072), (0.016, 0.03, 0.03), role="detail")
    elif s == 1:
        k.egg("bloomers", "pelvis", "grass", TROUSER, "y", [(0.79, 0.0, 0.066, 0.082), (0.82, 0.0, 0.128, 0.154), (0.91, 0.0, 0.152, 0.182), (1.01, 0.0, 0.14, 0.164), (1.07, 0.0, 0.1, 0.116), (1.09, 0.0, 0.054, 0.062)], exponent=2.3)
        k.egg("tunic", "torso", "grass", TUNIC, "y", [(0.985, 0.0, 0.074, 0.09), (1.015, 0.0, 0.14, 0.17), (1.09, 0.0, 0.154, 0.186), (1.22, 0.0, 0.13, 0.154), (1.32, 0.0, 0.096, 0.11), (1.362, 0.0, 0.056, 0.064)])
        k.bead("v-neck", "torso", "cream", TUNIC, (0.104, 1.262, 0.0), (0.03, 0.058, 0.052), role="detail")
    elif s == 2:
        k.bead("bloomers", "pelvis", "grass", TROUSER, (0.0, 0.93, 0.0), (0.154, 0.15, 0.184))
        k.bead("tunic", "torso", "grass", TUNIC, (0.0, 1.17, 0.0), (0.15, 0.2, 0.18))
    else:
        k.bead("bloomers", "pelvis", "grass", TROUSER, (0.0, 0.92, 0.0), (0.168, 0.17, 0.2))
        k.bead("tunic", "torso", "grass", TUNIC, (0.0, 1.17, 0.0), (0.166, 0.2, 0.21))
    for side, m in SIDES:
        k.noodle("arm-" + side, "arm-" + side, "ink", SKIN, 0.0, 0.33, arm, w0=0.0, w1=m * 0.02, near=under)
        k.noodle("forearm-" + side, "forearm-" + side, "ink", SKIN, 0.0, 0.26, arm, w0=m * 0.02, w1=m * 0.031)
        if s <= 2:
            k.bead("puff-" + side, "arm-" + side, "grass", TUNIC, (0.0, pick(1.375, 1.375, 1.37), m * 0.186), pick((0.06, 0.072, 0.058), (0.064, 0.076, 0.06), (0.07, 0.08, 0.064)), near={"e": -0.25, "f": -0.05})
    if s == 0:
        k.egg("head", "head", "cream", SKIN, "y", [(1.276, 0.0, 0.058, 0.07), (1.29, 0.0, 0.108, 0.128), (1.32, 0.002, 0.15, 0.178), (1.37, 0.004, 0.18, 0.214), (1.44, 0.006, 0.196, 0.242), (1.52, 0.006, 0.2, 0.25), (1.6, 0.006, 0.195, 0.244), (1.67, 0.004, 0.178, 0.22), (1.725, 0.002, 0.15, 0.184), (1.768, 0.0, 0.112, 0.138), (1.792, 0.0, 0.072, 0.088), (1.804, 0.0, 0.038, 0.046)])
    elif s == 1:
        k.egg("head", "head", "cream", SKIN, "y", [(1.276, 0.0, 0.068, 0.084), (1.305, 0.0, 0.136, 0.162), (1.38, 0.004, 0.184, 0.22), (1.51, 0.006, 0.2, 0.25), (1.63, 0.006, 0.188, 0.234), (1.725, 0.002, 0.15, 0.184), (1.782, 0.0, 0.092, 0.112), (1.804, 0.0, 0.044, 0.052)])
    else:
        k.bead("head", "head", "cream", SKIN, (0.006, 1.54, 0.0), (0.2, 0.265, 0.25))
    top = {"f": 0.1}
    k.bead("hair", "head", "shade", HAIR, (-0.034, pick(1.742, 1.742, 1.738, 1.722), 0.0), pick((0.166, 0.082, 0.208), (0.166, 0.082, 0.208), (0.168, 0.088, 0.21), (0.174, 0.105, 0.216)), near=top)
    if s <= 2:
        k.bead("knot", "head", "shade", HAIR, (pick(-0.178, -0.176, -0.172), pick(1.7, 1.7, 1.705), 0.0), pick((0.046, 0.056, 0.058), (0.05, 0.058, 0.06), (0.058, 0.064, 0.066)), near=top)
        eye = pick((0.014, 0.05, 0.026), (0.016, 0.052, 0.03), (0.02, 0.048, 0.042))
        for side, m in SIDES:
            k.bead("eye-" + side, "head", "ink", SKIN, (pick(0.186, 0.186, 0.18), 1.565, m * pick(0.084, 0.088, 0.096)), eye, role="detail")
    k.bead("nose", "head", "cherry", SKIN, (pick(0.2, 0.198, 0.196, 0.19), 1.486, 0.0), pick((0.038, 0.036, 0.042), (0.046, 0.045, 0.048), (0.06, 0.058, 0.062), (0.072, 0.07, 0.076)))
    if s == 0:
        k.bend("smile", "head", "ink", SKIN, [(0.16, 1.436, -0.108, 0.008), (0.174, 1.408, -0.07, 0.016), (0.188, 1.39, 0.0, 0.02), (0.174, 1.408, 0.07, 0.016), (0.16, 1.436, 0.108, 0.008)], role="detail", sagittal=False)
    for side, m in SIDES:
        hand = "hand-" + side
        if s == 0:
            k.noodle("cuff-" + side, hand, "cream", SKIN, -0.014, 0.01, 0.045)
            k.own("palm-" + side, hand, "cream", SKIN, [(0.0, 0.0, 0.033, 0.03), (0.03, 0.0, 0.057, 0.047), (0.074, 0.0, 0.065, 0.053), (0.114, 0.0, 0.055, 0.045), (0.134, 0.0, 0.033, 0.03)])
            k.own_rope("thumb-" + side, hand, "cream", SKIN, (0.04, 0.05, 0.0), (0.076, 0.106, 0.0), 0.025)
            for name, v in (("index", 0.045), ("middle", 0.0), ("little", -0.045)):
                k.noodle(name + "-" + side, hand, "cream", SKIN, 0.114, 0.166, 0.026, v=v)
        elif s == 1:
            k.own("palm-" + side, hand, "cream", SKIN, [(-0.01, 0.0, 0.036, 0.034), (0.03, 0.0, 0.062, 0.052), (0.09, 0.0, 0.072, 0.058), (0.148, 0.0, 0.062, 0.05), (0.184, 0.0, 0.034, 0.03)])
            k.own_rope("thumb-" + side, hand, "cream", SKIN, (0.04, 0.05, 0.0), (0.074, 0.1, 0.0), 0.034)
        else:
            k.own_bead("palm-" + side, hand, "cream", SKIN, (pick(0, 0, 0.08, 0.075), 0.0, 0.0), pick(0, 0, (0.1, 0.08, 0.07), (0.115, 0.1, 0.09)))
    k.finish()
    essence = pick(
        text("A brisk bobble-headed nurse: hair knot, a grass-green tunic bell with puff sleeves over bloomers, striding on ink hoses in cream socks and fat sunflower clogs.", "Eine flotte Pflegekraft mit Wackelkopf: Haarknoten, eine grasgrüne Kasackglocke mit Puffärmeln über Pluderhosen, auf Tuscheschläuchen in cremefarbenen Strümpfen und dicken gelben Clogs unterwegs."),
        text("The toy nurse: bobble head with knot, tunic with V-neck and puff sleeves, bloomers, hoses, socks, mittens and clogs.", "Die Spielzeug-Pflegekraft: Wackelkopf mit Knoten, Kasack mit V-Ausschnitt und Puffärmeln, Pluderhose, Schläuche, Strümpfe, Fäustlinge und Clogs."),
        text("The pictogram nurse: a big head with a knot on two grass balls with shoulder puffs, striding hoses with ball hands and sunflower clogs.", "Das Piktogramm der Pflegekraft: ein großer Kopf mit Knoten auf zwei grünen Kugeln mit Schulterpuffen, schreitende Schläuche mit Kugelhänden und gelben Clogs."),
        text("Confetti: a cream head ball with a cocoa top and cherry nose on two grass balls, fat ink hoses, cream and sunflower dots at their ends.", "Konfetti: eine cremefarbene Kopfkugel mit Kakaohaube und Kirschnase auf zwei grünen Kugeln, dicke Tuscheschläuche, cremefarbene und gelbe Punkte an ihren Enden."))
    proportions = pick(
        text("Head 0.53 m of 1.80 m, 0.50 m wide and 0.40 m deep; tunic 0.37 m wide at its hem, bloomers 0.36 m; puff sleeves 0.14 m; clogs 0.33 m long and 0.16 m high; hip, shoulder, hand and ankle pivots are those of the rig.", "Kopf 0,53 m von 1,80 m, 0,50 m breit und 0,40 m tief; Kasack am Saum 0,37 m breit, Pluderhose 0,36 m; Puffärmel 0,14 m; Clogs 0,33 m lang und 0,16 m hoch; Hüft-, Schulter-, Hand- und Knöcheldrehpunkte sind die des Rigs."),
        text("Head as at 1:50; eyes 0.06 m wide, nose 0.09 m, knot 0.12 m, V-neck 0.1 m, socks 0.09 m thick, hoses 0.06 m.", "Kopf wie bei 1:50; Augen 0,06 m breit, Nase 0,09 m, Knoten 0,12 m, V-Ausschnitt 0,1 m, Strümpfe 0,09 m dick, Schläuche 0,06 m."),
        text("Head as at 1:50; nose swollen to 0.12 m, eye dots 0.08 m, knot 0.13 m, puffs 0.16 m, hoses 1.2 times, hands 0.15 m balls, clogs 0.3 m by 0.17 m.", "Kopf wie bei 1:50; Nase auf 0,12 m geschwollen, Augenpunkte 0,08 m, Knoten 0,13 m, Puffe 0,16 m, Schläuche 1,2-fach, Hände 0,15-m-Kugeln, Clogs 0,3 m mal 0,17 m."),
        text("Head as at 1:50; nose swollen to 0.15 m (twice), hoses 1.5 times, hands and clogs 0.2 m balls; drawn with the 0.04 mm pen of small figures.", "Kopf wie bei 1:50; Nase auf 0,15 m geschwollen (doppelt), Schläuche 1,5-fach, Hände und Clogs 0,2-m-Kugeln; mit dem 0,04-mm-Stift kleiner Figuren gezeichnet."))
    simplified = pick(
        text("Tunic and trousers are a bell on the torso and bloomers on the pelvis; the short sleeves are two puffs on the upper arms; the V-neck is a cream drop, the name badge a cherry dot; bare arms and trouser legs are ink hoses, the compression socks cream cuffs on the shanks; the hand is cuff, palm, thumb and three finger bumps; the hair is a bowl with a knot; each clog is a heel bump on the foot bone and a toe bump on the toe bone, so the toe stays on the floor when the heel lifts.", "Kasack und Hose sind eine Glocke am Rumpf und eine Pluderhose am Becken; die kurzen Ärmel sind zwei Puffe an den Oberarmen; der V-Ausschnitt ist ein cremefarbener Tropfen, das Namensschild ein Kirschpunkt; nackte Arme und Hosenbeine sind Tuscheschläuche, die Kompressionsstrümpfe cremefarbene Stulpen an den Unterschenkeln; die Hand ist Manschette, Handfläche, Daumen und drei Fingerhöcker; das Haar ist eine Schale mit Knoten; jeder Clog ist ein Fersenknubbel am Fußknochen und ein Zehenknubbel am Zehenknochen, sodass die Spitze am Boden bleibt, wenn die Ferse abhebt."),
        text("Fingers and cuff merged into a mitten with a thumb; fewer sections on head, tunic, bloomers and clogs.", "Finger und Manschette sind zum Fäustling mit Daumen verschmolzen; weniger Schnitte an Kopf, Kasack, Pluderhose und Clogs."),
        text("Mitten and thumb merged into one ball per hand; head, tunic and bloomers are balls, each clog one blob on the foot bone; the socks merged into the hoses, the V-neck into the tunic.", "Fäustling und Daumen sind zu einer Kugel je Hand verschmolzen; Kopf, Kasack und Pluderhose sind Kugeln, jeder Clog ein Klecks; die Strümpfe sind in den Schläuchen, der V-Ausschnitt ist im Kasack aufgegangen."),
        text("The puff sleeves merged into the tunic ball, the knot into the hair cap.", "Die Puffärmel sind in der Kasackkugel, der Knoten ist in der Haarkappe aufgegangen."))
    omitted = pick(
        text("Neck, ears, the drawstring, pockets, the fob watch, finger joints, toes and every hatch.", "Hals, Ohren, der Kordelzug, Taschen, die Schwesternuhr, Fingergelenke, Zehen und jede Schraffur."),
        text("As at 1:50, and the smile, the badge, the cuffs and the fingers.", "Wie bei 1:50, dazu Lächeln, Namensschild, Manschetten und Finger."),
        text("As at 1:100, and the thumbs.", "Wie bei 1:100, dazu die Daumen."),
        text("As at 1:200, and the eyes.", "Wie bei 1:200, dazu die Augen."))
    notes = text("Drawn by hand as a rubber-hose character on the nurse's own rig, one figure for drawing and body at each of the four scales: every part is one round body in space whose projections are the three views, so every instant of the brisk walk moves drawing and model alike.", "Von Hand als Gummischlauch-Figur auf dem Rig der Pflegekraft gezeichnet, je Maßstab eine Figur für Zeichnung und Körper: jedes Teil ist ein runder Körper im Raum, dessen Projektionen die drei Ansichten sind, sodass jeder Augenblick des zügigen Gangs Zeichnung und Modell gleich bewegt.")
    decisions = {"essence": essence, "proportions": proportions, "simplified": simplified, "omitted": omitted}
    k.write(decisions, decisions, notes)


for value in sys.argv[1:] or ("50", "100", "200", "500"):
    build(int(value))
