"""⌚ Goofy person checking the watch at 1:50, 1:100, 1:200 and 1:500: every number below is placed by hand in standing rest-pose metres (ahead, up, left) or in the frame of a bone.

Usage: python3 person-checking-watch.py [scale…]
See ./b_more.py, ./board.py and ../🎚️goofy-scale-rules.md
"""
import sys

from b_more import Y, Fig, text

SLUG = "👤️humans/person-checking-watch"
SKIN, HAIR, FLEECE, DENIM, SHOE, PHONES, STEEL, STRAP = "skin", "hair", "fleece-sweatshirt", "denim", "canvas-sneaker", "headphone-polymer", "brushed-steel", "leather-strap"
ARM = {50: 0.028, 100: 0.028, 200: 0.034, 500: 0.042}
LEG = {50: 0.031, 100: 0.031, 200: 0.037, 500: 0.047}


def build(d):
    f = Fig(SLUG, d, pen=0.04 if d == 500 else None)
    for s, m in (("l", 1), ("r", -1)):
        f.limb("thigh-" + s, "thigh-" + s, "ink", DENIM, 0.02, 0.4279, LEG[d])
        f.limb("shank-" + s, "shank-" + s, "ink", DENIM, 0.0, 0.4, LEG[d])
        f.limb("arm-" + s, "arm-" + s, "ink", FLEECE, 0.0, 0.3246, ARM[d])
        f.limb("forearm-" + s, "forearm-" + s, "ink", FLEECE, 0.0, 0.2558, ARM[d])
        if d == 50:
            f.lump("shoe-" + s, "foot-" + s, "sunflower", SHOE, "x", [(-0.095, 0.05, 0.03, 0.036), (-0.078, 0.06, 0.056, 0.058), (-0.03, 0.068, 0.068, 0.066), (0.045, 0.073, 0.073, 0.07), (0.13, 0.07, 0.07, 0.082), (0.205, 0.06, 0.06, 0.08), (0.25, 0.044, 0.042, 0.058), (0.262, 0.03, 0.022, 0.03)], cz=m * 0.092)
            f.own_orb("cuff-" + s, "hand-" + s, "cream", SKIN, [0.0, 0, 0], [0.024, 0.05, 0.05])
            f.own_orb("palm-" + s, "hand-" + s, "cream", SKIN, [0.078, 0, 0], [0.07, 0.07, 0.054])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", SKIN, [0.044, 0.054, 0], [0.084, 0.115, 0], 0.027)
            for name, v in (("index", 0.05), ("middle", 0.0), ("little", -0.05)):
                f.own_pill(name + "-" + s, "hand-" + s, "cream", SKIN, [0.12, v, 0], [0.18, v * 1.08, 0], 0.028)
            f.worb("phone-" + s, "torso", "cherry", PHONES, (0.118, 1.235, m * 0.078), (0.036, 0.05, 0.045))
            f.wpill("wire-" + s, "torso", "ink", PHONES, (0.112, 1.262, m * 0.082), (0.082, 1.33, m * 0.112), 0.0125, role="detail")
        elif d == 100:
            f.lump("shoe-" + s, "foot-" + s, "sunflower", SHOE, "x", [(-0.095, 0.05, 0.03, 0.036), (-0.074, 0.062, 0.058, 0.06), (0.0, 0.071, 0.071, 0.068), (0.12, 0.071, 0.071, 0.082), (0.21, 0.058, 0.058, 0.078), (0.26, 0.032, 0.026, 0.034)], cz=m * 0.092)
            f.own_lump("palm-" + s, "hand-" + s, "cream", SKIN, [(-0.015, 0, 0.028, 0.026), (0.0, 0, 0.05, 0.042), (0.034, 0, 0.066, 0.054), (0.092, 0, 0.074, 0.058), (0.145, 0, 0.068, 0.054), (0.174, 0, 0.05, 0.042), (0.188, 0, 0.028, 0.026)])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", SKIN, [0.05, 0.058, 0], [0.086, 0.118, 0], 0.03)
            f.worb("phone-" + s, "torso", "cherry", PHONES, (0.118, 1.235, m * 0.08), (0.04, 0.055, 0.05))
        elif d == 200:
            f.worb("shoe-" + s, "foot-" + s, "sunflower", SHOE, (0.08, 0.075, m * 0.092), (0.175, 0.075, 0.08))
            f.own_orb("palm-" + s, "hand-" + s, "cream", SKIN, [0.08, 0, 0], [0.09, 0.082, 0.074])
            f.worb("phone-" + s, "torso", "cherry", PHONES, (0.118, 1.23, m * 0.085), (0.06, 0.06, 0.06))
        else:
            f.worb("shoe-" + s, "foot-" + s, "sunflower", SHOE, (0.07, 0.1, m * 0.1), (0.17, 0.1, 0.1))
            f.own_orb("palm-" + s, "hand-" + s, "cream", SKIN, [0.075, 0, 0], [0.105, 0.1, 0.1])
    if d == 50:
        f.lump("jeans", "pelvis", "sky", DENIM, "y", [(0.64, 0.0, 0.05, 0.06), (0.653, 0.0, 0.09, 0.11), (0.682, 0.0, 0.124, 0.15), (0.735, 0.0, 0.143, 0.174), (0.8, 0.0, 0.15, 0.182), (0.88, -0.002, 0.145, 0.176), (0.96, -0.006, 0.131, 0.158), (1.015, -0.01, 0.106, 0.126), (1.045, -0.012, 0.06, 0.068)], exponent=2.3)
        f.lump("hoodie", "torso", "grass", FLEECE, "y", [(1.005, -0.03, 0.05, 0.06), (1.017, -0.03, 0.09, 0.108), (1.045, -0.03, 0.124, 0.148), (1.095, -0.03, 0.142, 0.17), (1.155, -0.029, 0.15, 0.178), (1.225, -0.028, 0.146, 0.172), (1.305, -0.026, 0.134, 0.156), (1.375, -0.024, 0.118, 0.134), (1.435, -0.022, 0.092, 0.102), (1.473, -0.022, 0.054, 0.062)])
        f.worb("hood", "torso", "grass", FLEECE, (-0.15, 1.36, 0), (0.07, 0.1, 0.13))
        f.lump("head", "head", "cream", SKIN, "y", [(1.272, 0.002, 0.06, 0.07), (1.285, 0.002, 0.106, 0.128), (1.31, 0.003, 0.142, 0.17), (1.35, 0.004, 0.168, 0.2), (1.407, 0.005, 0.186, 0.227), (1.475, 0.005, 0.195, 0.24), (1.545, 0.005, 0.193, 0.238), (1.608, 0.005, 0.183, 0.222), (1.662, 0.004, 0.162, 0.193), (1.701, 0.004, 0.13, 0.155), (1.726, 0.004, 0.095, 0.112), (1.739, 0.004, 0.052, 0.06)])
        f.lump("hair", "head", "shade", HAIR, "y", [(1.61, -0.006, 0.188, 0.232), (1.625, -0.006, 0.196, 0.242), (1.665, -0.008, 0.186, 0.224), (1.71, -0.012, 0.158, 0.186), (1.745, -0.016, 0.116, 0.134), (1.768, -0.018, 0.056, 0.066)])
        f.worb("pony", "ponytail", "shade", HAIR, (-0.195, 1.6, 0), (0.055, 0.085, 0.06))
        for s, m in (("l", 1), ("r", -1)):
            f.worb("eye-" + s, "head", "ink", SKIN, (0.19, 1.528, m * 0.08), (0.014, 0.046, 0.024), role="detail", turn=(Y, m * -22), views="f")
        f.ell("e", "eye-r", "head", "ink", 0.138, 1.528, 0.02, 0.044, role="detail")
        f.worb("nose", "head", "cherry", SKIN, (0.204, 1.452, 0), (0.036, 0.036, 0.042))
        f.rope("smile", "head", "ink", SKIN, [(0.168, 1.398, -0.085, 0.006, 0.005), (0.171, 1.388, -0.07, 0.012, 0.009), (0.174, 1.372, -0.038, 0.017, 0.011), (0.177, 1.366, 0.0, 0.019, 0.012), (0.174, 1.372, 0.038, 0.017, 0.011), (0.171, 1.388, 0.07, 0.012, 0.009), (0.168, 1.398, 0.085, 0.006, 0.005)], role="detail", views="f")
        f.blob("e", "smile", "head", "ink", [(0.075, 1.394), (0.118, 1.378), (0.162, 1.392), (0.136, 1.354), (0.098, 1.358)], role="detail")
        f.own_orb("strap", "forearm-l", "cherry", STRAP, [0.238, 0, 0], [0.026, 0.044, 0.044])
        f.own_orb("watch", "forearm-l", "cream", STEEL, [0.238, 0, 0.042], [0.03, 0.03, 0.022])
    elif d == 100:
        f.lump("jeans", "pelvis", "sky", DENIM, "y", [(0.641, 0.0, 0.056, 0.066), (0.664, 0.0, 0.106, 0.13), (0.72, 0.0, 0.14, 0.17), (0.8, 0.0, 0.15, 0.182), (0.91, -0.003, 0.141, 0.17), (1.0, -0.009, 0.114, 0.136), (1.044, -0.012, 0.062, 0.07)], exponent=2.3)
        f.lump("hoodie", "torso", "grass", FLEECE, "y", [(1.006, -0.03, 0.056, 0.066), (1.029, -0.03, 0.106, 0.128), (1.085, -0.03, 0.14, 0.166), (1.165, -0.029, 0.15, 0.178), (1.295, -0.026, 0.136, 0.158), (1.405, -0.023, 0.106, 0.12), (1.472, -0.022, 0.056, 0.064)])
        f.worb("hood", "torso", "grass", FLEECE, (-0.15, 1.36, 0), (0.07, 0.1, 0.13))
        f.lump("head", "head", "cream", SKIN, "y", [(1.273, 0.002, 0.064, 0.076), (1.293, 0.002, 0.124, 0.15), (1.34, 0.004, 0.164, 0.196), (1.415, 0.005, 0.188, 0.23), (1.505, 0.005, 0.195, 0.24), (1.605, 0.005, 0.184, 0.223), (1.68, 0.004, 0.15, 0.178), (1.738, 0.004, 0.06, 0.07)])
        f.lump("hair", "head", "shade", HAIR, "y", [(1.608, -0.006, 0.186, 0.23), (1.63, -0.006, 0.196, 0.242), (1.69, -0.01, 0.174, 0.208), (1.74, -0.015, 0.124, 0.144), (1.768, -0.018, 0.058, 0.068)])
        f.worb("pony", "ponytail", "shade", HAIR, (-0.195, 1.6, 0), (0.055, 0.085, 0.06))
        for s, m in (("l", 1), ("r", -1)):
            f.worb("eye-" + s, "head", "ink", SKIN, (0.188, 1.528, m * 0.082), (0.02, 0.046, 0.027), role="detail", turn=(Y, m * -22), views="f")
        f.ell("e", "eye-r", "head", "ink", 0.138, 1.528, 0.024, 0.046, role="detail")
        f.worb("nose", "head", "cherry", SKIN, (0.205, 1.45, 0), (0.042, 0.042, 0.046))
        f.rope("smile", "head", "ink", SKIN, [(0.167, 1.398, -0.08, 0.011, 0.009), (0.174, 1.372, -0.042, 0.025, 0.016), (0.178, 1.362, 0.0, 0.029, 0.018), (0.174, 1.372, 0.042, 0.025, 0.016), (0.167, 1.398, 0.08, 0.011, 0.009)], role="detail", views="f")
        f.blob("e", "smile", "head", "ink", [(0.072, 1.398), (0.118, 1.379), (0.164, 1.396), (0.138, 1.346), (0.096, 1.351)], role="detail")
        f.own_orb("watch", "forearm-l", "cream", STEEL, [0.238, 0, 0.04], [0.04, 0.04, 0.04])
    else:
        f.worb("jeans", "pelvis", "sky", DENIM, (0.0, 0.845, 0), (0.15, 0.21, 0.182))
        f.worb("hoodie", "torso", "grass", FLEECE, (-0.028, 1.24, 0), (0.15, 0.24, 0.178))
        f.worb("head", "head", "cream", SKIN, (0.005, 1.505, 0), (0.195, 0.235, 0.24))
        if d == 200:
            f.worb("hood", "torso", "grass", FLEECE, (-0.15, 1.36, 0), (0.07, 0.1, 0.13))
            f.worb("hair", "head", "shade", HAIR, (-0.008, 1.69, 0), (0.192, 0.082, 0.238))
            f.worb("pony", "ponytail", "shade", HAIR, (-0.195, 1.6, 0), (0.06, 0.085, 0.06))
            for s, m in (("l", 1), ("r", -1)):
                f.worb("eye-" + s, "head", "ink", SKIN, (0.186, 1.528, m * 0.085), (0.022, 0.04, 0.032), role="detail", turn=(Y, m * -22), views="f")
            f.ell("e", "eye-r", "head", "ink", 0.138, 1.528, 0.032, 0.04, role="detail")
            f.worb("nose", "head", "cherry", SKIN, (0.2, 1.448, 0), (0.06, 0.06, 0.06))
            f.own_orb("watch", "forearm-l", "cream", STEEL, [0.225, 0, 0.04], [0.06, 0.06, 0.06])
        else:
            f.worb("hair", "head", "shade", HAIR, (-0.008, 1.68, 0), (0.194, 0.1, 0.24))
            f.worb("pony", "ponytail", "shade", HAIR, (-0.15, 1.6, 0), (0.1, 0.1, 0.1))
            f.worb("nose", "head", "cherry", SKIN, (0.198, 1.448, 0), (0.07, 0.07, 0.07))
    hand = lambda s: ["cuff-" + s, "index-" + s, "middle-" + s, "little-" + s, "thumb-" + s, "palm-" + s]
    leg = lambda s: ["thigh-" + s, "shank-" + s, "shoe-" + s]
    f.order("e", "arm-l", "forearm-l", "strap", "watch", *hand("l"), *leg("l"), *leg("r"), "jeans", "hood", "wire-l", "phone-l", "hoodie", "arm-r", "pony", "head", "eye-r", "smile", "nose", "hair", "wire-r", "phone-r", "forearm-r", *hand("r"))
    f.order("f", "thigh-l", "shank-l", "thigh-r", "shank-r", "shoe-l", "shoe-r", "jeans", "hood", "pony", "hoodie", "arm-l", "arm-r", "head", "eye-l", "eye-r", "smile", "nose", "hair", "wire-l", "wire-r", "phone-l", "phone-r", "forearm-l", "strap", "watch", *hand("l"), "forearm-r", *hand("r"))
    f.order("p", "shoe-l", "shoe-r", "shank-l", "thigh-l", "shank-r", "thigh-r", *hand("l"), *hand("r"), "forearm-l", "strap", "watch", "forearm-r", "jeans", "phone-l", "phone-r", "hoodie", "hood", "arm-l", "arm-r", "pony", "nose", "head", "hair")
    return f


NOTES = text(
    "Drawn by hand as a rubber-hose character on the rig of the person checking the watch: a cream bobble head under a cocoa hair cap with a ponytail ball on the ponytail bone, a grass pear hoodie with a hood ball, cherry headphone cups hanging on ink wires under the chin, sky jeans, ink hose limbs, cream mitten gloves, sunflower bump shoes and a cream watch on a cherry strap on the left forearm. Every part is one round body that stands in the drawing and in the model alike, so the three views agree in every pose.",
    "Von Hand als Gummischlauch-Figur auf dem Rig der Person mit Uhr gezeichnet: ein cremefarbener Wackelkopf unter kakaobrauner Haarkappe mit Pferdeschwanzkugel am Pferdeschwanzknochen, ein grasgrüner Birnen-Hoodie mit Kapuzenkugel, kirschrote Kopfhörermuscheln an Tuschekabeln unter dem Kinn, himmelblaue Jeans, Tuscheschlauch-Glieder, cremefarbene Fäustlinge, gelbe Knubbelschuhe und eine cremefarbene Uhr an kirschrotem Band am linken Unterarm. Jedes Teil ist ein runder Körper, der in Zeichnung und Modell gleich steht, die drei Ansichten stimmen daher in jeder Pose überein.")
DECISIONS = {
    50: (
        {"essence": text("A bobble-headed waiter-for-someone: the forearm hose lifts a watch like a fried egg up to the big nodding head.", "Jemand mit Wackelkopf, der wartet: der Unterarmschlauch hebt eine Uhr wie ein Spiegelei zum großen nickenden Kopf."),
         "proportions": text("Head 0.47 m of 1.77 m, 0.39 m deep and 0.48 m wide, hair cap to 1.77 m with a 0.17 m ponytail ball behind; hoodie 0.36 m and jeans 0.36 m wide; headphone cups 0.1 m; watch face 0.06 m on a 0.09 m strap bead instead of a 0.04 m case. Shoulder, hip, hand and foot positions are those of the realistic asset.", "Kopf 0,47 m von 1,77 m, 0,39 m tief und 0,48 m breit, Haarkappe bis 1,77 m mit 0,17-m-Pferdeschwanzkugel dahinter; Hoodie 0,36 m und Jeans 0,36 m breit; Kopfhörermuscheln 0,1 m; Zifferblatt 0,06 m auf 0,09-m-Bandperle statt eines 0,04-m-Gehäuses. Schulter-, Hüft-, Hand- und Fußlage sind die des realistischen Assets."),
         "simplified": text("Limbs are uniform ink hoses, one per bone; each hand is a cuff, a palm, a thumb and three finger bumps; the face is two pie eyes, a ball nose and a small smile; the headphones are two cup balls on two ink wires (the band is inside the head); the watch is a face ball on a strap bead.", "Glieder sind gleichmäßige Tuscheschläuche, einer je Knochen; jede Hand ist Bündchen, Handballen, Daumen und drei Fingerhöcker; das Gesicht sind zwei Pie-Augen, eine Kugelnase und ein kleines Lächeln; die Kopfhörer sind zwei Muschelkugeln an zwei Tuschekabeln (der Bügel liegt im Kopf); die Uhr ist eine Zifferblattkugel auf einer Bandperle."),
         "omitted": text("Neck, ears, kneecaps, hoodie pocket and cords, headphone band and cushions, laces and every hatch.", "Hals, Ohren, Kniescheiben, Hoodietasche und Kordeln, Kopfhörerbügel und Polster, Schnürsenkel und jede Schraffur.")},
        {"essence": text("A bobble head on a pear with a watch on a hose: every solid is a ball, a hose or a stack of round sections.", "Ein Wackelkopf auf einer Birne mit einer Uhr am Schlauch: jeder Körper ist eine Kugel, ein Schlauch oder ein Stapel runder Schnitte."),
         "proportions": text("Head a stack of twelve sections, hair a dome of six, ponytail a ball on its own bone; hoodie and jeans stacks of ten and nine; the strap bead is an ellipsoid round the forearm capsule, the face a flat ellipsoid on its outer side.", "Kopf ein Stapel aus zwölf Schnitten, Haar eine Kuppel aus sechs, Pferdeschwanz eine Kugel am eigenen Knochen; Hoodie und Jeans Stapel aus zehn und neun; die Bandperle ist ein Ellipsoid um die Unterarmkapsel, das Zifferblatt ein flaches Ellipsoid an ihrer Außenseite."),
         "simplified": text("One ink capsule per limb bone; glove of cuff ball, palm ball, thumb and three finger capsules; shoe one stack of eight sections on the foot bone.", "Eine Tuschekapsel je Gliedknochen; Handschuh aus Bündchenkugel, Ballenkugel, Daumen und drei Fingerkapseln; Schuh ein Stapel aus acht Schnitten am Fußknochen."),
         "omitted": text("Neck, ears, kneecaps, pocket, cords, band and laces.", "Hals, Ohren, Kniescheiben, Tasche, Kordeln, Bügel und Schnürsenkel.")}),
    100: (
        {"essence": text("The toy watch-checker: bobble head with ponytail, hoodie, red headphone balls, a watch ball on the forearm.", "Der Spielzeug-Uhrgucker: Wackelkopf mit Pferdeschwanz, Hoodie, rote Kopfhörerkugeln, eine Uhrkugel am Unterarm."),
         "proportions": text("Head and hair keep their 1:50 size; nose swollen to 0.09 m, eyes to 0.05 m across, the smile is 0.06 m thick, headphone cups 0.11 m, the watch a 0.08 m ball; hoses keep their radius.", "Kopf und Haar behalten ihre 1:50-Größe; Nase auf 0,09 m, Augen auf 0,05 m Breite geschwollen, das Lächeln ist 0,06 m dick, Kopfhörermuscheln 0,11 m, die Uhr eine 0,08-m-Kugel; Schläuche behalten ihren Radius."),
         "simplified": text("Cuff and fingers merged into one mitten with a thumb; strap merged into the watch ball; blobs with five to eight sections.", "Bündchen und Finger zu einem Fäustling mit Daumen verschmolzen; Band in die Uhrkugel verschmolzen; Kleckse mit fünf bis acht Schnitten."),
         "omitted": text("Headphone wires and the watch strap.", "Kopfhörerkabel und das Uhrband.")},
        {"essence": text("The toy body: stacks of five to eight sections, mittens, blob shoes.", "Der Spielzeugkörper: Stapel aus fünf bis acht Schnitten, Fäustlinge, Klecksschuhe."),
         "proportions": text("As the drawing: big top unchanged, small parts swollen to the 0.4 mm contour.", "Wie die Zeichnung: großer Kopf unverändert, kleine Teile auf die 0,4-mm-Kontur geschwollen."),
         "simplified": text("Mitten as one stack and a thumb capsule; shoe a stack of six sections.", "Fäustling als ein Stapel und eine Daumenkapsel; Schuh ein Stapel aus sechs Schnitten."),
         "omitted": text("Wires, strap.", "Kabel, Band.")}),
    200: (
        {"essence": text("The pictogram watch-checker: balls on hoses, two red dots under the chin, a white dot on the raised forearm.", "Der Piktogramm-Uhrgucker: Kugeln auf Schläuchen, zwei rote Punkte unter dem Kinn, ein weißer Punkt am gehobenen Unterarm."),
         "proportions": text("Hoses 1.2 times thicker; nose, headphone cups and watch swollen to 0.12 m, eye dots to 0.06 m; hands 0.16 m balls, shoes 0.15 m high.", "Schläuche 1,2-mal dicker; Nase, Kopfhörermuscheln und Uhr auf 0,12 m, Augenpunkte auf 0,06 m geschwollen; Hände 0,16-m-Kugeln, Schuhe 0,15 m hoch."),
         "simplified": text("Every blob is one ball; hand one ball; shoe one ball.", "Jeder Klecks ist eine Kugel; Hand eine Kugel; Schuh eine Kugel."),
         "omitted": text("Smile and thumbs.", "Lächeln und Daumen.")},
        {"essence": text("The pictogram body: ellipsoids and capsules only.", "Der Piktogrammkörper: nur Ellipsoide und Kapseln."),
         "proportions": text("As the drawing; every ball is typed once and stands in body and views.", "Wie die Zeichnung; jede Kugel ist einmal gesetzt und steht in Körper und Ansichten."),
         "simplified": text("Head, hair, hood, hoodie and jeans one ellipsoid each.", "Kopf, Haar, Kapuze, Hoodie und Jeans je ein Ellipsoid."),
         "omitted": text("Smile, thumbs.", "Lächeln, Daumen.")}),
    500: (
        {"essence": text("The confetti watch-checker: a big cream head with a brown cap and tail over a green and a blue ball on fat ink hoses, one arm raised.", "Der Konfetti-Uhrgucker: ein großer cremefarbener Kopf mit brauner Kappe und Zopf über einer grünen und einer blauen Kugel auf dicken Tuscheschläuchen, ein Arm gehoben."),
         "proportions": text("Hoses 1.5 times thicker; hands and shoes swollen to 0.2 m, nose to 0.14 m, the ponytail to 0.2 m.", "Schläuche 1,5-mal dicker; Hände und Schuhe auf 0,2 m, Nase auf 0,14 m, der Pferdeschwanz auf 0,2 m geschwollen."),
         "simplified": text("The hood merged into the hoodie ball.", "Die Kapuze ist in die Hoodiekugel verschmolzen."),
         "omitted": text("Eyes, headphones, watch, hood and everything smaller.", "Augen, Kopfhörer, Uhr, Kapuze und alles Kleinere.")},
        {"essence": text("The confetti body: seventeen balls and capsules.", "Der Konfettikörper: siebzehn Kugeln und Kapseln."),
         "proportions": text("As the drawing.", "Wie die Zeichnung."),
         "simplified": text("Hood merged into the hoodie.", "Kapuze in den Hoodie verschmolzen."),
         "omitted": text("Eyes, headphones, watch.", "Augen, Kopfhörer, Uhr.")}),
}

for scale in [int(a) for a in sys.argv[1:]] or [50, 100, 200, 500]:
    build(scale).write(*DECISIONS[scale], notes=NOTES)
