"""🏃 Goofy jogger at 1:50, 1:100, 1:200 and 1:500: every number below is placed by hand in standing rest-pose metres (ahead, up, left; the rig rests with its hips at the origin and is lifted by the leg length) or in the frame of a bone.

Usage: python3 jogger.py [scale…]
See ./b_more.py, ./board.py and ../🎚️goofy-scale-rules.md
"""
import sys

from b_more import Y, Fig, text

SLUG = "👤️humans/jogger"
LIFT = 0.962
SKIN, HAIR, NYLON, COTTON, SHOE = "skin", "hair", "nylon-clothing", "cotton-clothing", "leather-shoe"
ARM = {50: 0.028, 100: 0.028, 200: 0.034, 500: 0.042}
LEG = {50: 0.031, 100: 0.031, 200: 0.037, 500: 0.047}


def build(d):
    f = Fig(SLUG, d, lift=LIFT, pen=0.04 if d == 500 else None)
    for s, m in (("l", 1), ("r", -1)):
        f.limb("thigh-" + s, "thigh-" + s, "ink", SKIN, 0.02, 0.4447, LEG[d])
        f.limb("shank-" + s, "shank-" + s, "ink", SKIN, 0.0, 0.418, LEG[d])
        f.limb("arm-" + s, "upper-arm-" + s, "ink", SKIN, 0.0, 0.322, ARM[d])
        f.limb("forearm-" + s, "forearm-" + s, "ink", SKIN, 0.0, 0.268, ARM[d])
        if d == 50:
            f.lump("shoe-" + s, "foot-" + s, "sky", SHOE, "x", [(-0.095, 0.05, 0.03, 0.036), (-0.078, 0.058, 0.054, 0.056), (-0.03, 0.066, 0.066, 0.064), (0.045, 0.07, 0.07, 0.068), (0.13, 0.067, 0.067, 0.08), (0.205, 0.057, 0.057, 0.078), (0.25, 0.042, 0.04, 0.056), (0.262, 0.03, 0.022, 0.03)], cz=m * 0.095)
            f.own_orb("cuff-" + s, "hand-" + s, "cream", SKIN, [0.0, 0, 0], [0.022, 0.047, 0.047])
            f.own_orb("palm-" + s, "hand-" + s, "cream", SKIN, [0.072, 0, 0], [0.066, 0.066, 0.05])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", SKIN, [0.04, 0.05, 0], [0.078, 0.108, 0], 0.025)
            for name, v in (("index", 0.046), ("middle", 0.0), ("little", -0.046)):
                f.own_pill(name + "-" + s, "hand-" + s, "cream", SKIN, [0.112, v, 0], [0.168, v * 1.08, 0], 0.026)
        elif d == 100:
            f.lump("shoe-" + s, "foot-" + s, "sky", SHOE, "x", [(-0.095, 0.05, 0.03, 0.036), (-0.074, 0.06, 0.056, 0.058), (0.0, 0.069, 0.069, 0.066), (0.12, 0.068, 0.068, 0.08), (0.21, 0.056, 0.056, 0.076), (0.26, 0.032, 0.026, 0.034)], cz=m * 0.095)
            f.own_lump("palm-" + s, "hand-" + s, "cream", SKIN, [(-0.014, 0, 0.026, 0.024), (0.0, 0, 0.046, 0.038), (0.03, 0, 0.062, 0.05), (0.085, 0, 0.07, 0.054), (0.135, 0, 0.064, 0.05), (0.162, 0, 0.048, 0.04), (0.175, 0, 0.026, 0.024)])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", SKIN, [0.045, 0.055, 0], [0.08, 0.112, 0], 0.028)
        elif d == 200:
            f.worb("shoe-" + s, "foot-" + s, "sky", SHOE, (0.08, 0.075, m * 0.095), (0.175, 0.075, 0.08))
            f.own_orb("palm-" + s, "hand-" + s, "cream", SKIN, [0.075, 0, 0], [0.085, 0.078, 0.07])
        else:
            f.worb("shoe-" + s, "foot-" + s, "sky", SHOE, (0.07, 0.1, m * 0.1), (0.17, 0.1, 0.1))
            f.own_orb("palm-" + s, "hand-" + s, "cream", SKIN, [0.07, 0, 0], [0.1, 0.1, 0.1])
    if d == 50:
        f.lump("shorts", "pelvis", "sunflower", NYLON, "y", [(0.72, -0.005, 0.05, 0.062), (0.733, -0.005, 0.092, 0.114), (0.762, -0.005, 0.126, 0.154), (0.815, -0.006, 0.144, 0.176), (0.88, -0.008, 0.15, 0.184), (0.95, -0.01, 0.144, 0.176), (1.02, -0.014, 0.128, 0.154), (1.07, -0.018, 0.1, 0.118), (1.098, -0.02, 0.056, 0.064)], exponent=2.3)
        f.lump("singlet", "chest", "grass", NYLON, "y", [(1.075, -0.032, 0.048, 0.058), (1.087, -0.032, 0.086, 0.104), (1.115, -0.032, 0.116, 0.14), (1.165, -0.032, 0.132, 0.16), (1.24, -0.032, 0.14, 0.172), (1.32, -0.032, 0.142, 0.176), (1.4, -0.032, 0.136, 0.168), (1.475, -0.032, 0.12, 0.146), (1.53, -0.032, 0.092, 0.108), (1.558, -0.032, 0.054, 0.062)])
        f.own_orb("armband", "upper-arm-l", "sky", NYLON, [0.14, 0, 0.03], [0.045, 0.04, 0.036])
        f.lump("head", "head", "cream", SKIN, "y", [(1.322, -0.022, 0.06, 0.07), (1.335, -0.022, 0.104, 0.126), (1.36, -0.021, 0.14, 0.168), (1.4, -0.02, 0.165, 0.2), (1.457, -0.018, 0.182, 0.226), (1.525, -0.018, 0.19, 0.24), (1.595, -0.018, 0.188, 0.238), (1.658, -0.018, 0.178, 0.222), (1.712, -0.019, 0.158, 0.193), (1.751, -0.018, 0.127, 0.155), (1.776, -0.018, 0.093, 0.112), (1.789, -0.018, 0.051, 0.06)])
        f.lump("band", "head", "cherry", COTTON, "y", [(1.672, -0.018, 0.155, 0.19), (1.684, -0.018, 0.188, 0.232), (1.71, -0.018, 0.19, 0.232), (1.736, -0.019, 0.178, 0.214), (1.748, -0.019, 0.142, 0.17)])
        f.lump("hair", "head", "shade", HAIR, "y", [(1.74, -0.02, 0.158, 0.19), (1.77, -0.02, 0.152, 0.18), (1.802, -0.02, 0.128, 0.15), (1.825, -0.02, 0.09, 0.105), (1.838, -0.02, 0.04, 0.048)])
        for s, m in (("l", 1), ("r", -1)):
            f.worb("eye-" + s, "head", "ink", SKIN, (0.167, 1.58, m * 0.08), (0.014, 0.046, 0.024), role="detail", turn=(Y, m * -22), views="f")
        f.ell("e", "eye-r", "head", "ink", 0.116, 1.58, 0.02, 0.044, role="detail")
        f.worb("nose", "head", "cherry", SKIN, (0.18, 1.503, 0), (0.036, 0.036, 0.042))
        f.worb("mouth", "head", "ink", SKIN, (0.152, 1.42, 0), (0.02, 0.034, 0.036), role="detail")
    elif d == 100:
        f.lump("shorts", "pelvis", "sunflower", NYLON, "y", [(0.721, -0.005, 0.056, 0.068), (0.744, -0.005, 0.108, 0.132), (0.8, -0.006, 0.14, 0.172), (0.88, -0.008, 0.15, 0.184), (0.98, -0.012, 0.138, 0.168), (1.06, -0.017, 0.108, 0.128), (1.097, -0.02, 0.058, 0.066)], exponent=2.3)
        f.lump("singlet", "chest", "grass", NYLON, "y", [(1.076, -0.032, 0.054, 0.064), (1.1, -0.032, 0.102, 0.124), (1.155, -0.032, 0.13, 0.158), (1.26, -0.032, 0.141, 0.174), (1.39, -0.032, 0.137, 0.17), (1.495, -0.032, 0.112, 0.134), (1.557, -0.032, 0.056, 0.064)])
        f.own_orb("armband", "upper-arm-l", "sky", NYLON, [0.14, 0, 0.03], [0.05, 0.045, 0.04])
        f.lump("head", "head", "cream", SKIN, "y", [(1.323, -0.022, 0.064, 0.076), (1.343, -0.022, 0.122, 0.148), (1.39, -0.02, 0.162, 0.196), (1.465, -0.018, 0.184, 0.229), (1.555, -0.018, 0.19, 0.24), (1.655, -0.018, 0.179, 0.223), (1.73, -0.019, 0.146, 0.176), (1.788, -0.018, 0.06, 0.07)])
        f.lump("band", "head", "cherry", COTTON, "y", [(1.666, -0.018, 0.155, 0.19), (1.682, -0.018, 0.19, 0.234), (1.71, -0.018, 0.192, 0.234), (1.74, -0.019, 0.178, 0.214), (1.754, -0.019, 0.142, 0.17)])
        f.lump("hair", "head", "shade", HAIR, "y", [(1.744, -0.02, 0.158, 0.19), (1.782, -0.02, 0.146, 0.172), (1.818, -0.02, 0.104, 0.122), (1.838, -0.02, 0.044, 0.052)])
        for s, m in (("l", 1), ("r", -1)):
            f.worb("eye-" + s, "head", "ink", SKIN, (0.165, 1.58, m * 0.082), (0.02, 0.046, 0.027), role="detail", turn=(Y, m * -22), views="f")
        f.ell("e", "eye-r", "head", "ink", 0.116, 1.58, 0.024, 0.046, role="detail")
        f.worb("nose", "head", "cherry", SKIN, (0.181, 1.5, 0), (0.042, 0.042, 0.046))
        f.worb("mouth", "head", "ink", SKIN, (0.152, 1.412, 0), (0.026, 0.04, 0.042), role="detail")
    else:
        f.worb("shorts", "pelvis", "sunflower", NYLON, (-0.008, 0.905, 0), (0.15, 0.195, 0.184))
        f.worb("singlet", "chest", "grass", NYLON, (-0.032, 1.315, 0), (0.142, 0.245, 0.176))
        f.worb("head", "head", "cream", SKIN, (-0.018, 1.555, 0), (0.19, 0.235, 0.24))
        if d == 200:
            f.worb("band", "head", "cherry", COTTON, (-0.018, 1.708, 0), (0.186, 0.06, 0.23))
            f.worb("hair", "head", "shade", HAIR, (-0.02, 1.78, 0), (0.15, 0.06, 0.18))
            for s, m in (("l", 1), ("r", -1)):
                f.worb("eye-" + s, "head", "ink", SKIN, (0.162, 1.58, m * 0.084), (0.022, 0.04, 0.032), role="detail", turn=(Y, m * -22), views="f")
            f.ell("e", "eye-r", "head", "ink", 0.114, 1.58, 0.032, 0.04, role="detail")
            f.worb("nose", "head", "cherry", SKIN, (0.168, 1.498, 0), (0.06, 0.06, 0.06))
        else:
            f.worb("hair", "head", "shade", HAIR, (-0.02, 1.75, 0), (0.166, 0.09, 0.206))
            f.worb("nose", "head", "cherry", SKIN, (0.166, 1.498, 0), (0.07, 0.07, 0.07))
    hand = lambda s: ["cuff-" + s, "index-" + s, "middle-" + s, "little-" + s, "thumb-" + s, "palm-" + s]
    leg = lambda s: ["thigh-" + s, "shank-" + s, "shoe-" + s]
    f.order("e", "armband", "arm-l", "forearm-l", *hand("l"), *leg("l"), *leg("r"), "shorts", "singlet", "arm-r", "head", "eye-r", "mouth", "nose", "hair", "band", "forearm-r", *hand("r"))
    f.order("f", "thigh-l", "shank-l", "thigh-r", "shank-r", "shoe-l", "shoe-r", "shorts", "singlet", "arm-l", "armband", "arm-r", "head", "eye-l", "eye-r", "mouth", "nose", "hair", "band", "forearm-l", *hand("l"), "forearm-r", *hand("r"))
    f.order("p", "shoe-l", "shoe-r", "shank-l", "thigh-l", "shank-r", "thigh-r", *hand("l"), *hand("r"), "forearm-l", "forearm-r", "shorts", "singlet", "arm-l", "armband", "arm-r", "nose", "head", "band", "hair")
    return f


NOTES = text(
    "Drawn by hand as a rubber-hose character on the jogger's own rig: a cream bobble head with a puffing round mouth under a cherry sweatband and a cocoa tuft, a grass pear singlet, sunflower shorts, a sky armband on the left arm, ink hose limbs, cream mitten gloves and sky bump shoes. Every part is one round body that stands in the drawing and in the model alike, so the three views agree in every pose.",
    "Von Hand als Gummischlauch-Figur auf dem Rig des Joggers gezeichnet: ein cremefarbener Wackelkopf mit schnaufendem rundem Mund unter kirschrotem Schweißband und kakaobraunem Schopf, ein grasgrünes Birnen-Laufshirt, gelbe Shorts, ein himmelblaues Armband am linken Arm, Tuscheschlauch-Glieder, cremefarbene Fäustlinge und himmelblaue Knubbelschuhe. Jedes Teil ist ein runder Körper, der in Zeichnung und Modell gleich steht, die drei Ansichten stimmen daher in jeder Pose überein.")
DECISIONS = {
    50: (
        {"essence": text("A puffing bobble-headed runner: all hoses in full stride under a head with a sweatband, the mouth a round O.", "Ein schnaufender Läufer mit Wackelkopf: lauter Schläuche in vollem Schritt unter einem Kopf mit Schweißband, der Mund ein rundes O."),
         "proportions": text("Head 0.47 m of the 1.84 m he measures at rest (1.76 m in the stride), 0.38 m deep and 0.48 m wide, sweatband and tuft to 1.84 m; singlet 0.35 m and shorts 0.37 m wide, the shorts end at 0.72 m; shoes 0.36 m long. Shoulder, hip, hand and foot positions are those of the realistic jogger.", "Kopf 0,47 m der 1,84 m, die er in Ruhe misst (1,76 m im Schritt), 0,38 m tief und 0,48 m breit, Schweißband und Schopf bis 1,84 m; Laufshirt 0,35 m und Shorts 0,37 m breit, die Shorts enden bei 0,72 m; Schuhe 0,36 m lang. Schulter-, Hüft-, Hand- und Fußlage sind die des realistischen Joggers."),
         "simplified": text("Limbs are uniform ink hoses, one per bone; each hand is a cuff, a palm, a thumb and three finger bumps on the hand bone; the face is two pie eyes, a ball nose and a ball mouth; the phone armband is one ball on the upper arm.", "Glieder sind gleichmäßige Tuscheschläuche, einer je Knochen; jede Hand ist Bündchen, Handballen, Daumen und drei Fingerhöcker am Handknochen; das Gesicht sind zwei Pie-Augen, eine Kugelnase und ein Kugelmund; das Handy-Armband ist eine Kugel am Oberarm."),
         "omitted": text("Neck, ears, muscles, knee and elbow joints, the finger bone's own motion, shirt stripes, laces, socks and every hatch.", "Hals, Ohren, Muskeln, Knie- und Ellbogengelenke, die Eigenbewegung des Fingerknochens, Shirtstreifen, Schnürsenkel, Socken und jede Schraffur.")},
        {"essence": text("A bobble head on a pear on running hoses: every solid is a ball, a hose or a stack of round sections.", "Ein Wackelkopf auf einer Birne auf laufenden Schläuchen: jeder Körper ist eine Kugel, ein Schlauch oder ein Stapel runder Schnitte."),
         "proportions": text("Head a stack of twelve sections, the sweatband a roll of five sections 0.01 m proud of it, the tuft a dome of five; singlet and shorts stacks of ten and nine.", "Kopf ein Stapel aus zwölf Schnitten, das Schweißband eine Rolle aus fünf Schnitten 0,01 m davor, der Schopf eine Kuppel aus fünf; Laufshirt und Shorts Stapel aus zehn und neun."),
         "simplified": text("One ink capsule per limb bone; glove of cuff ball, palm ball, thumb and three finger capsules; shoe one stack of eight sections on the foot bone.", "Eine Tuschekapsel je Gliedknochen; Handschuh aus Bündchenkugel, Ballenkugel, Daumen und drei Fingerkapseln; Schuh ein Stapel aus acht Schnitten am Fußknochen."),
         "omitted": text("Neck, ears, joints, stripes, laces and socks.", "Hals, Ohren, Gelenke, Streifen, Schnürsenkel und Socken.")}),
    100: (
        {"essence": text("The toy runner: bobble head with sweatband and O mouth, singlet, mittens, blob shoes.", "Der Spielzeug-Läufer: Wackelkopf mit Schweißband und O-Mund, Laufshirt, Fäustlinge, Klecksschuhe."),
         "proportions": text("Head, band and tuft keep their 1:50 size; nose swollen to 0.09 m, eyes to 0.05 m across, mouth and armband to 0.08 m; hoses keep their radius.", "Kopf, Band und Schopf behalten ihre 1:50-Größe; Nase auf 0,09 m, Augen auf 0,05 m Breite, Mund und Armband auf 0,08 m geschwollen; Schläuche behalten ihren Radius."),
         "simplified": text("Cuff and fingers merged into one mitten with a thumb; blobs with six to eight sections.", "Bündchen und Finger zu einem Fäustling mit Daumen verschmolzen; Kleckse mit sechs bis acht Schnitten."),
         "omitted": text("Nothing further.", "Nichts Weiteres.")},
        {"essence": text("The toy body: stacks of four to eight sections, mittens, blob shoes.", "Der Spielzeugkörper: Stapel aus vier bis acht Schnitten, Fäustlinge, Klecksschuhe."),
         "proportions": text("As the drawing: big top unchanged, small parts swollen to the 0.4 mm contour.", "Wie die Zeichnung: großer Kopf unverändert, kleine Teile auf die 0,4-mm-Kontur geschwollen."),
         "simplified": text("Mitten as one stack and a thumb capsule; shoe a stack of six sections.", "Fäustling als ein Stapel und eine Daumenkapsel; Schuh ein Stapel aus sechs Schnitten."),
         "omitted": text("Nothing further.", "Nichts Weiteres.")}),
    200: (
        {"essence": text("The pictogram runner: balls on striding hoses, a red band on the head.", "Der Piktogramm-Läufer: Kugeln auf schreitenden Schläuchen, rotes Band am Kopf."),
         "proportions": text("Hoses 1.2 times thicker; nose swollen to 0.12 m, eye dots to 0.06 m, the band to 0.12 m high; hands 0.15 m balls, shoes 0.15 m high.", "Schläuche 1,2-mal dicker; Nase auf 0,12 m, Augenpunkte auf 0,06 m, das Band auf 0,12 m Höhe geschwollen; Hände 0,15-m-Kugeln, Schuhe 0,15 m hoch."),
         "simplified": text("Every blob is one ball; hand one ball; shoe one ball.", "Jeder Klecks ist eine Kugel; Hand eine Kugel; Schuh eine Kugel."),
         "omitted": text("Mouth, thumbs and armband.", "Mund, Daumen und Armband.")},
        {"essence": text("The pictogram body: ellipsoids and capsules only.", "Der Piktogrammkörper: nur Ellipsoide und Kapseln."),
         "proportions": text("As the drawing; every ball is typed once and stands in body and views.", "Wie die Zeichnung; jede Kugel ist einmal gesetzt und steht in Körper und Ansichten."),
         "simplified": text("Head, band, hair, singlet and shorts one ellipsoid each.", "Kopf, Band, Haar, Laufshirt und Shorts je ein Ellipsoid."),
         "omitted": text("Mouth, thumbs, armband.", "Mund, Daumen, Armband.")}),
    500: (
        {"essence": text("The confetti runner: a big cream head over a green and a yellow ball on fat striding ink hoses with blue dots for feet.", "Der Konfetti-Läufer: ein großer cremefarbener Kopf über einer grünen und einer gelben Kugel auf dicken schreitenden Tuscheschläuchen mit blauen Punkten als Füßen."),
         "proportions": text("Hoses 1.5 times thicker; hands and shoes swollen to 0.2 m, nose to 0.14 m, the tuft to 0.18 m high.", "Schläuche 1,5-mal dicker; Hände und Schuhe auf 0,2 m, Nase auf 0,14 m, der Schopf auf 0,18 m Höhe geschwollen."),
         "simplified": text("The sweatband is dropped under the swollen hair cap.", "Das Schweißband entfällt unter der geschwollenen Haarkappe."),
         "omitted": text("Eyes, band and everything smaller.", "Augen, Band und alles Kleinere.")},
        {"essence": text("The confetti body: sixteen balls and capsules.", "Der Konfettikörper: sechzehn Kugeln und Kapseln."),
         "proportions": text("As the drawing.", "Wie die Zeichnung."),
         "simplified": text("Hair cap one ball, no band.", "Haarkappe eine Kugel, kein Band."),
         "omitted": text("Eyes, band.", "Augen, Band.")}),
}

for scale in [int(a) for a in sys.argv[1:]] or [50, 100, 200, 500]:
    build(scale).write(*DECISIONS[scale], notes=NOTES)
