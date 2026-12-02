"""🧱 Goofy person leaning on a wall at 1:50, 1:100, 1:200 and 1:500: every number below is placed by hand in standing rest-pose metres (ahead, up, left; the rig rests with its hips at the origin and is lifted by the leg length) or in the frame of a bone.

Usage: python3 leaning-person.py [scale…]
See ./b_more.py, ./board.py and ../🎚️goofy-scale-rules.md
"""
import sys

from b_more import Y, Fig, text

SLUG = "👤️humans/leaning-person"
LIFT = 0.9187
SKIN, COTTON, SHOE, HAT, PHONE, WALL = "skin", "cotton-clothing", "leather-shoe", "wool-hat", "phone-glass", "masonry"
ARM = {50: 0.028, 100: 0.028, 200: 0.034, 500: 0.042}
LEG = {50: 0.031, 100: 0.031, 200: 0.037, 500: 0.047}
SPINE = [{"bone": "torso", "weight": 0.65}, {"bone": "lumbar", "weight": 0.35}]


def build(d):
    f = Fig(SLUG, d, lift=LIFT, pen=0.04 if d == 500 else None)
    for s, m in (("l", 1), ("r", -1)):
        f.limb("thigh-" + s, "thigh-" + s, "ink", COTTON, 0.02, 0.4202, LEG[d])
        f.limb("shank-" + s, "shank-" + s, "ink", COTTON, 0.0, 0.395, LEG[d])
        f.limb("arm-" + s, "upper-arm-" + s, "ink", COTTON, 0.0, 0.318, ARM[d])
        f.limb("forearm-" + s, "forearm-" + s, "ink", COTTON, 0.0, 0.252, ARM[d])
        if d == 50:
            f.lump("shoe-" + s, "foot-" + s, "sunflower", SHOE, "x", [(-0.095, 0.05, 0.03, 0.036), (-0.078, 0.06, 0.056, 0.058), (-0.03, 0.068, 0.068, 0.066), (0.045, 0.073, 0.073, 0.07), (0.13, 0.07, 0.07, 0.082), (0.205, 0.06, 0.06, 0.08), (0.25, 0.044, 0.042, 0.058), (0.262, 0.03, 0.022, 0.03)], cz=m * 0.095)
            f.own_orb("cuff-" + s, "hand-" + s, "cream", SKIN, [0.0, 0, 0], [0.022, 0.047, 0.047])
            f.own_orb("palm-" + s, "hand-" + s, "cream", SKIN, [0.072, 0, 0], [0.066, 0.066, 0.05])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", SKIN, [0.04, 0.05, 0], [0.078, 0.108, 0], 0.025)
            for name, v in (("index", 0.046), ("middle", 0.0), ("little", -0.046)):
                f.own_pill(name + "-" + s, "hand-" + s, "cream", SKIN, [0.112, v, 0], [0.168, v * 1.08, 0], 0.026)
            f.worb("string-" + s, "torso", "cream", COTTON, (0.132, 1.32, m * 0.04), (0.014, 0.034, 0.025), role="detail", views="f")
        elif d == 100:
            f.lump("shoe-" + s, "foot-" + s, "sunflower", SHOE, "x", [(-0.095, 0.05, 0.03, 0.036), (-0.074, 0.062, 0.058, 0.06), (0.0, 0.071, 0.071, 0.068), (0.12, 0.071, 0.071, 0.082), (0.21, 0.058, 0.058, 0.078), (0.26, 0.032, 0.026, 0.034)], cz=m * 0.095)
            f.own_lump("palm-" + s, "hand-" + s, "cream", SKIN, [(-0.014, 0, 0.026, 0.024), (0.0, 0, 0.046, 0.038), (0.03, 0, 0.062, 0.05), (0.085, 0, 0.07, 0.054), (0.135, 0, 0.064, 0.05), (0.162, 0, 0.048, 0.04), (0.175, 0, 0.026, 0.024)])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", SKIN, [0.045, 0.055, 0], [0.08, 0.112, 0], 0.028)
        elif d == 200:
            f.worb("shoe-" + s, "foot-" + s, "sunflower", SHOE, (0.08, 0.075, m * 0.095), (0.175, 0.075, 0.08))
            f.own_orb("palm-" + s, "hand-" + s, "cream", SKIN, [0.075, 0, 0], [0.085, 0.078, 0.07])
        else:
            f.worb("shoe-" + s, "foot-" + s, "sunflower", SHOE, (0.07, 0.1, m * 0.1), (0.17, 0.1, 0.1))
            f.own_orb("palm-" + s, "hand-" + s, "cream", SKIN, [0.07, 0, 0], [0.1, 0.1, 0.1])
    if d == 50:
        f.own_lump("wall", "wall", "cream", WALL, [(-0.38, 0.95, 0.9, 0.56), (-0.36, 0.95, 0.935, 0.588), (-0.33, 0.95, 0.95, 0.6), (-0.05, 0.95, 0.95, 0.6), (-0.02, 0.95, 0.935, 0.588), (0.0, 0.95, 0.9, 0.56)], exponent=3, role="ground")
        f.lump("trousers", "pelvis", "shade", COTTON, "y", [(0.63, 0.0, 0.05, 0.06), (0.643, 0.0, 0.09, 0.11), (0.672, 0.0, 0.124, 0.15), (0.725, 0.0, 0.143, 0.174), (0.79, 0.0, 0.15, 0.182), (0.87, 0.0, 0.145, 0.176), (0.95, 0.0, 0.131, 0.158), (1.005, 0.0, 0.106, 0.126), (1.035, 0.0, 0.06, 0.068)], exponent=2.3)
        f.lump("hoodie", "torso", "cherry", COTTON, "y", [(1.0, 0.0, 0.05, 0.06), (1.012, 0.0, 0.09, 0.108), (1.04, 0.0, 0.124, 0.148), (1.09, 0.0, 0.142, 0.17), (1.15, 0.0, 0.15, 0.178), (1.22, 0.0, 0.146, 0.172), (1.3, 0.0, 0.134, 0.156), (1.37, 0.0, 0.118, 0.134), (1.43, 0.0, 0.092, 0.102), (1.468, 0.0, 0.054, 0.062)], weights=SPINE)
        f.lump("head", "head", "cream", SKIN, "y", [(1.247, 0.032, 0.06, 0.07), (1.26, 0.032, 0.106, 0.128), (1.285, 0.033, 0.142, 0.17), (1.325, 0.034, 0.168, 0.2), (1.382, 0.035, 0.186, 0.227), (1.45, 0.035, 0.195, 0.24), (1.52, 0.035, 0.193, 0.238), (1.583, 0.035, 0.183, 0.222), (1.637, 0.034, 0.162, 0.193), (1.676, 0.034, 0.13, 0.155), (1.701, 0.034, 0.095, 0.112), (1.714, 0.034, 0.052, 0.06)])
        f.lump("beanie", "head", "sky", HAT, "y", [(1.59, 0.032, 0.188, 0.232), (1.605, 0.032, 0.196, 0.244), (1.65, 0.028, 0.19, 0.232), (1.7, 0.02, 0.166, 0.198), (1.74, 0.01, 0.126, 0.148), (1.768, 0.002, 0.074, 0.088), (1.778, 0.0, 0.032, 0.038)])
        f.lump("cuff", "head", "sky", HAT, "y", [(1.585, 0.034, 0.16, 0.2), (1.597, 0.034, 0.2, 0.25), (1.622, 0.034, 0.202, 0.252), (1.647, 0.032, 0.194, 0.238), (1.659, 0.032, 0.16, 0.19)])
        for s, m in (("l", 1), ("r", -1)):
            f.worb("eye-" + s, "head", "ink", SKIN, (0.22, 1.495, m * 0.08), (0.014, 0.046, 0.024), role="detail", turn=(Y, m * -22), views="f")
        f.ell("e", "eye-r", "head", "ink", 0.168, 1.495, 0.02, 0.044, role="detail")
        f.worb("nose", "head", "cherry", SKIN, (0.233, 1.425, 0), (0.036, 0.036, 0.042))
        f.rope("smile", "head", "ink", SKIN, [(0.192, 1.375, -0.095, 0.006, 0.005), (0.195, 1.363, -0.08, 0.012, 0.009), (0.199, 1.341, -0.046, 0.018, 0.012), (0.203, 1.331, 0.0, 0.021, 0.013), (0.199, 1.341, 0.046, 0.018, 0.012), (0.195, 1.363, 0.08, 0.012, 0.009), (0.192, 1.375, 0.095, 0.006, 0.005)], role="detail", views="f")
        f.blob("e", "smile", "head", "ink", [(0.098, 1.371), (0.148, 1.352), (0.198, 1.369), (0.168, 1.325), (0.126, 1.331)], role="detail")
        f.own_orb("phone", "hand-r", "grass", PHONE, [0.097, 0.035, 0.032], [0.05, 0.085, 0.026])
    elif d == 100:
        f.own_lump("wall", "wall", "cream", WALL, [(-0.38, 0.95, 0.9, 0.56), (-0.345, 0.95, 0.945, 0.596), (-0.19, 0.95, 0.95, 0.6), (-0.035, 0.95, 0.945, 0.596), (0.0, 0.95, 0.9, 0.56)], exponent=3, role="ground")
        f.lump("trousers", "pelvis", "shade", COTTON, "y", [(0.631, 0.0, 0.056, 0.066), (0.654, 0.0, 0.106, 0.13), (0.71, 0.0, 0.14, 0.17), (0.79, 0.0, 0.15, 0.182), (0.9, 0.0, 0.141, 0.17), (0.99, 0.0, 0.114, 0.136), (1.034, 0.0, 0.062, 0.07)], exponent=2.3)
        f.lump("hoodie", "torso", "cherry", COTTON, "y", [(1.001, 0.0, 0.056, 0.066), (1.024, 0.0, 0.106, 0.128), (1.08, 0.0, 0.14, 0.166), (1.16, 0.0, 0.15, 0.178), (1.29, 0.0, 0.136, 0.158), (1.4, 0.0, 0.106, 0.12), (1.467, 0.0, 0.056, 0.064)], weights=SPINE)
        f.lump("head", "head", "cream", SKIN, "y", [(1.248, 0.032, 0.064, 0.076), (1.268, 0.032, 0.124, 0.15), (1.315, 0.034, 0.164, 0.196), (1.39, 0.035, 0.188, 0.23), (1.48, 0.035, 0.195, 0.24), (1.58, 0.035, 0.184, 0.223), (1.655, 0.034, 0.15, 0.178), (1.713, 0.034, 0.06, 0.07)])
        f.lump("beanie", "head", "sky", HAT, "y", [(1.588, 0.032, 0.186, 0.23), (1.61, 0.032, 0.196, 0.244), (1.675, 0.024, 0.18, 0.216), (1.735, 0.01, 0.132, 0.156), (1.77, 0.002, 0.072, 0.086), (1.778, 0.0, 0.034, 0.04)])
        f.lump("cuff", "head", "sky", HAT, "y", [(1.58, 0.034, 0.16, 0.2), (1.594, 0.034, 0.2, 0.25), (1.622, 0.034, 0.202, 0.252), (1.65, 0.032, 0.194, 0.238), (1.664, 0.032, 0.16, 0.19)])
        for s, m in (("l", 1), ("r", -1)):
            f.worb("eye-" + s, "head", "ink", SKIN, (0.218, 1.495, m * 0.082), (0.02, 0.046, 0.027), role="detail", turn=(Y, m * -22), views="f")
        f.ell("e", "eye-r", "head", "ink", 0.168, 1.495, 0.024, 0.046, role="detail")
        f.worb("nose", "head", "cherry", SKIN, (0.234, 1.423, 0), (0.042, 0.042, 0.046))
        f.rope("smile", "head", "ink", SKIN, [(0.191, 1.372, -0.088, 0.011, 0.009), (0.199, 1.341, -0.048, 0.025, 0.016), (0.204, 1.328, 0.0, 0.029, 0.018), (0.199, 1.341, 0.048, 0.025, 0.016), (0.191, 1.372, 0.088, 0.011, 0.009)], role="detail", views="f")
        f.blob("e", "smile", "head", "ink", [(0.096, 1.375), (0.148, 1.353), (0.2, 1.373), (0.17, 1.317), (0.124, 1.323)], role="detail")
        f.own_orb("phone", "hand-r", "grass", PHONE, [0.097, 0.035, 0.04], [0.055, 0.085, 0.04])
    else:
        f.own_lump("wall", "wall", "cream", WALL, [(-0.38, 0.95, 0.9, 0.56), (-0.33, 0.95, 0.95, 0.6), (-0.05, 0.95, 0.95, 0.6), (0.0, 0.95, 0.9, 0.56)], exponent=3, role="ground")
        f.worb("trousers", "pelvis", "shade", COTTON, (0.0, 0.835, 0), (0.15, 0.21, 0.182))
        f.worb("hoodie", "torso", "cherry", COTTON, (0.0, 1.235, 0), (0.15, 0.24, 0.178), weights=SPINE)
        f.worb("head", "head", "cream", SKIN, (0.035, 1.48, 0), (0.195, 0.235, 0.24))
        if d == 200:
            f.worb("beanie", "head", "sky", HAT, (0.028, 1.685, 0), (0.196, 0.1, 0.245))
            for s, m in (("l", 1), ("r", -1)):
                f.worb("eye-" + s, "head", "ink", SKIN, (0.216, 1.495, m * 0.085), (0.022, 0.04, 0.032), role="detail", turn=(Y, m * -22), views="f")
            f.ell("e", "eye-r", "head", "ink", 0.168, 1.495, 0.032, 0.04, role="detail")
            f.worb("nose", "head", "cherry", SKIN, (0.228, 1.42, 0), (0.06, 0.06, 0.06))
            f.own_orb("phone", "hand-r", "grass", PHONE, [0.097, 0.035, 0.05], [0.06, 0.09, 0.06])
        else:
            f.worb("beanie", "head", "sky", HAT, (0.028, 1.68, 0), (0.198, 0.11, 0.248))
            f.worb("nose", "head", "cherry", SKIN, (0.226, 1.42, 0), (0.07, 0.07, 0.07))
    hand = lambda s: ["cuff-" + s, "index-" + s, "middle-" + s, "little-" + s, "thumb-" + s, "palm-" + s]
    leg = lambda s: ["thigh-" + s, "shank-" + s, "shoe-" + s]
    f.order("e", "wall", "arm-l", "forearm-l", *hand("l"), *leg("l"), *leg("r"), "trousers", "hoodie", "arm-r", "head", "eye-r", "smile", "nose", "beanie", "cuff", "forearm-r", "phone", *hand("r"))
    f.order("f", "wall", "thigh-l", "shank-l", "thigh-r", "shank-r", "shoe-l", "shoe-r", "trousers", "hoodie", "string-l", "string-r", "arm-l", "arm-r", "head", "eye-l", "eye-r", "smile", "nose", "beanie", "cuff", "forearm-l", *hand("l"), "forearm-r", *hand("r"), "phone")
    f.order("p", "wall", "shoe-l", "shoe-r", "shank-l", "thigh-l", "shank-r", "thigh-r", *hand("l"), *hand("r"), "phone", "forearm-l", "forearm-r", "trousers", "hoodie", "arm-l", "arm-r", "nose", "head", "cuff", "beanie")
    return f


NOTES = text(
    "Drawn by hand as a rubber-hose character on the rig of the leaning person: a cream bobble head under a sky slouch beanie with a rolled cuff, a cherry pear hoodie with two cream cord ends, cocoa trousers, ink hose limbs, cream mitten gloves, sunflower bump shoes and a grass phone in the right mitten, against a cream pillow of a wall that stays ground. Every part is one round body that stands in the drawing and in the model alike, so the three views agree in every pose.",
    "Von Hand als Gummischlauch-Figur auf dem Rig der lehnenden Person gezeichnet: ein cremefarbener Wackelkopf unter himmelblauer Schlabbermütze mit Rollrand, ein kirschroter Birnen-Hoodie mit zwei cremefarbenen Kordelenden, kakaobraune Hose, Tuscheschlauch-Glieder, cremefarbene Fäustlinge, gelbe Knubbelschuhe und ein grasgrünes Handy im rechten Fäustling, an einem cremefarbenen Wandkissen, das Boden bleibt. Jedes Teil ist ein runder Körper, der in Zeichnung und Modell gleich steht, die drei Ansichten stimmen daher in jeder Pose überein.")
DECISIONS = {
    50: (
        {"essence": text("A bobble-headed idler with a phone: the big head in its beanie sinks a little into a wall that is a soft pillow, the phone is a green pebble in a mitten.", "Ein Müßiggänger mit Wackelkopf und Handy: der große Kopf mit Mütze sinkt ein wenig in eine Wand, die ein weiches Kissen ist, das Handy ist ein grüner Kiesel im Fäustling."),
         "proportions": text("Head 0.47 m of the 1.78 m he measures at rest (1.74 m leaning), 0.39 m deep and 0.48 m wide, the beanie slouches back to 1.78 m; hoodie 0.36 m and trousers 0.36 m wide; phone 0.17 by 0.10 m and 0.05 m thick instead of 0.008 m; the wall keeps its 0.38 by 1.9 by 1.2 m with every edge rounded. Shoulder, hip, hand and foot positions are those of the realistic asset.", "Kopf 0,47 m der 1,78 m, die er in Ruhe misst (1,74 m angelehnt), 0,39 m tief und 0,48 m breit, die Mütze hängt nach hinten bis 1,78 m; Hoodie 0,36 m und Hose 0,36 m breit; Handy 0,17 mal 0,10 m und 0,05 m dick statt 0,008 m; die Wand behält ihre 0,38 mal 1,9 mal 1,2 m mit gerundeten Kanten. Schulter-, Hüft-, Hand- und Fußlage sind die des realistischen Assets."),
         "simplified": text("Limbs are uniform ink hoses, one per bone; each hand is a cuff, a palm, a thumb and three finger bumps on the hand bone; the face is two pie eyes, a ball nose and one smile; the hood, pocket and cords of the hoodie became two cord balls; the wall is one pillow without courses.", "Glieder sind gleichmäßige Tuscheschläuche, einer je Knochen; jede Hand ist Bündchen, Handballen, Daumen und drei Fingerhöcker am Handknochen; das Gesicht sind zwei Pie-Augen, eine Kugelnase und ein Lächeln; Kapuze, Tasche und Kordeln des Hoodies wurden zwei Kordelkugeln; die Wand ist ein Kissen ohne Fugen."),
         "omitted": text("Neck, ears, the finger bones' own motion, hood, kangaroo pocket, phone screen, laces, masonry courses and every hatch.", "Hals, Ohren, die Eigenbewegung der Fingerknochen, Kapuze, Kängurutasche, Handybildschirm, Schnürsenkel, Mauerfugen und jede Schraffur.")},
        {"essence": text("A bobble head on a pear beside a pillow slab: every solid is a ball, a hose or a stack of round sections.", "Ein Wackelkopf auf einer Birne neben einer Kissenplatte: jeder Körper ist eine Kugel, ein Schlauch oder ein Stapel runder Schnitte."),
         "proportions": text("Head a stack of twelve sections, beanie a dome of seven that leans back, its cuff a roll of five; the hoodie is blended over torso and lumbar bone; the wall is a ground solid: a stack of six super-elliptic sections (exponent 3).", "Kopf ein Stapel aus zwölf Schnitten, Mütze eine nach hinten geneigte Kuppel aus sieben, ihr Rand eine Rolle aus fünf; der Hoodie ist über Rumpf- und Lendenknochen gemischt; die Wand ist ein Bodenkörper: ein Stapel aus sechs superelliptischen Schnitten (Exponent 3)."),
         "simplified": text("One ink capsule per limb bone; glove of cuff ball, palm ball, thumb and three finger capsules; shoe one stack of eight sections on the foot bone; phone one flat ellipsoid on the hand bone.", "Eine Tuschekapsel je Gliedknochen; Handschuh aus Bündchenkugel, Ballenkugel, Daumen und drei Fingerkapseln; Schuh ein Stapel aus acht Schnitten am Fußknochen; Handy ein flaches Ellipsoid am Handknochen."),
         "omitted": text("Neck, ears, hood, pocket, screen, laces and courses.", "Hals, Ohren, Kapuze, Tasche, Bildschirm, Schnürsenkel und Fugen.")}),
    100: (
        {"essence": text("The toy idler: bobble head with beanie, hoodie, mittens, a green phone, a pillow wall.", "Der Spielzeug-Müßiggänger: Wackelkopf mit Mütze, Hoodie, Fäustlinge, grünes Handy, Kissenwand."),
         "proportions": text("Head and beanie keep their 1:50 size; nose swollen to 0.09 m, eyes to 0.05 m across, the phone to 0.08 m thick; hoses keep their radius.", "Kopf und Mütze behalten ihre 1:50-Größe; Nase auf 0,09 m, Augen auf 0,05 m Breite, das Handy auf 0,08 m Dicke geschwollen; Schläuche behalten ihren Radius."),
         "simplified": text("Cuff and fingers merged into one mitten with a thumb; blobs with five to eight sections.", "Bündchen und Finger zu einem Fäustling mit Daumen verschmolzen; Kleckse mit fünf bis acht Schnitten."),
         "omitted": text("The cord ends of the hoodie.", "Die Kordelenden des Hoodies.")},
        {"essence": text("The toy body: stacks of five to eight sections, mittens, blob shoes.", "Der Spielzeugkörper: Stapel aus fünf bis acht Schnitten, Fäustlinge, Klecksschuhe."),
         "proportions": text("As the drawing: big top unchanged, small parts swollen to the 0.4 mm contour.", "Wie die Zeichnung: großer Kopf unverändert, kleine Teile auf die 0,4-mm-Kontur geschwollen."),
         "simplified": text("Mitten as one stack and a thumb capsule; shoe a stack of six sections; wall a stack of five.", "Fäustling als ein Stapel und eine Daumenkapsel; Schuh ein Stapel aus sechs Schnitten; Wand ein Stapel aus fünf."),
         "omitted": text("Cord ends.", "Kordelenden.")}),
    200: (
        {"essence": text("The pictogram idler: balls on hoses with a blue cap and a green dot at the hand, beside a pillow wall.", "Der Piktogramm-Müßiggänger: Kugeln auf Schläuchen mit blauer Kappe und grünem Punkt an der Hand, neben einer Kissenwand."),
         "proportions": text("Hoses 1.2 times thicker; nose swollen to 0.12 m, eye dots to 0.06 m, the phone to a 0.12 m pebble; hands 0.15 m balls, shoes 0.15 m high.", "Schläuche 1,2-mal dicker; Nase auf 0,12 m, Augenpunkte auf 0,06 m, das Handy zum 0,12-m-Kiesel geschwollen; Hände 0,15-m-Kugeln, Schuhe 0,15 m hoch."),
         "simplified": text("Every blob is one ball; the cuff merged into the beanie ball.", "Jeder Klecks ist eine Kugel; der Rollrand in die Mützenkugel verschmolzen."),
         "omitted": text("Smile, thumbs and beanie cuff.", "Lächeln, Daumen und Mützenrand.")},
        {"essence": text("The pictogram body: ellipsoids, capsules and the wall stack.", "Der Piktogrammkörper: Ellipsoide, Kapseln und der Wandstapel."),
         "proportions": text("As the drawing; every ball is typed once and stands in body and views.", "Wie die Zeichnung; jede Kugel ist einmal gesetzt und steht in Körper und Ansichten."),
         "simplified": text("Head, beanie, hoodie and trousers one ellipsoid each; wall a stack of four.", "Kopf, Mütze, Hoodie und Hose je ein Ellipsoid; Wand ein Stapel aus vier."),
         "omitted": text("Smile, thumbs, cuff.", "Lächeln, Daumen, Rand.")}),
    500: (
        {"essence": text("The confetti idler: a big cream head in a blue cap over a red and a brown ball on fat ink hoses, beside a pillow wall.", "Der Konfetti-Müßiggänger: ein großer cremefarbener Kopf mit blauer Kappe über einer roten und einer braunen Kugel auf dicken Tuscheschläuchen, neben einer Kissenwand."),
         "proportions": text("Hoses 1.5 times thicker; hands and shoes swollen to 0.2 m, nose to 0.14 m.", "Schläuche 1,5-mal dicker; Hände und Schuhe auf 0,2 m, Nase auf 0,14 m geschwollen."),
         "simplified": text("The phone merged into the right hand ball.", "Das Handy ist in die rechte Handkugel verschmolzen."),
         "omitted": text("Eyes, phone and everything smaller.", "Augen, Handy und alles Kleinere.")},
        {"essence": text("The confetti body: sixteen balls and capsules and the wall stack.", "Der Konfettikörper: sechzehn Kugeln und Kapseln und der Wandstapel."),
         "proportions": text("As the drawing.", "Wie die Zeichnung."),
         "simplified": text("Phone merged into the hand.", "Handy in die Hand verschmolzen."),
         "omitted": text("Eyes, phone.", "Augen, Handy.")}),
}

for scale in [int(a) for a in sys.argv[1:]] or [50, 100, 200, 500]:
    build(scale).write(*DECISIONS[scale], notes=NOTES)
