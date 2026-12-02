"""🥾 Goofy hiker with trekking poles at 1:50, 1:100, 1:200 and 1:500: every number below is placed by hand in standing rest-pose metres (ahead, up, left) or in the frame of a bone.

Usage: python3 hiker-with-trekking-poles.py [scale…]
See ./b_more.py, ./board.py and ../🎚️goofy-scale-rules.md
"""
import sys

from b_more import Y, Fig, text

SLUG = "👤️humans/hiker-with-trekking-poles"
SKIN, SHELL, TROUSER, BOOT, GLOVE, CAP, PACK, POLE, CORK = "skin", "softshell", "trekking-trouser", "leather-hiking-boot", "liner-glove", "wool-cap", "pack-nylon", "pole-aluminium", "cork-grip"
ARM = {50: 0.03, 100: 0.03, 200: 0.036, 500: 0.045}
LEG = {50: 0.033, 100: 0.033, 200: 0.04, 500: 0.05}
STICK = {50: 0.016, 100: 0.016, 200: 0.019, 500: 0.024}


def build(d):
    f = Fig(SLUG, d, pen=0.04 if d == 500 else None)
    for s, m in (("l", 1), ("r", -1)):
        f.limb("thigh-" + s, "thigh-" + s, "ink", TROUSER, 0.02, 0.4437, LEG[d])
        f.limb("shank-" + s, "shank-" + s, "ink", TROUSER, 0.0, 0.41, LEG[d])
        f.limb("arm-" + s, "arm-" + s, "ink", SHELL, 0.0, 0.3366, ARM[d])
        f.limb("forearm-" + s, "forearm-" + s, "ink", SHELL, 0.0, 0.2652, ARM[d])
        f.own_pill("stick-" + s, "pole-" + s, "ink", POLE, [0.1, 0, 0], [1.1 - STICK[d], 0, 0], STICK[d])
        if d == 50:
            f.lump("boot-" + s, "foot-" + s, "shade", BOOT, "x", [(-0.098, 0.066, 0.038, 0.04), (-0.083, 0.08, 0.072, 0.062), (-0.04, 0.094, 0.094, 0.072), (0.02, 0.094, 0.094, 0.076), (0.07, 0.082, 0.082, 0.08), (0.14, 0.074, 0.074, 0.09), (0.215, 0.064, 0.064, 0.088), (0.26, 0.046, 0.044, 0.062), (0.272, 0.032, 0.024, 0.032)], cz=m * 0.1)
            f.own_orb("cuff-" + s, "hand-" + s, "cream", GLOVE, [0.0, 0, 0], [0.024, 0.05, 0.05])
            f.own_orb("palm-" + s, "hand-" + s, "cream", GLOVE, [0.078, 0, 0], [0.07, 0.07, 0.054])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", GLOVE, [0.044, 0.054, 0], [0.084, 0.115, 0], 0.027)
            for name, v in (("index", 0.05), ("middle", 0.0), ("little", -0.05)):
                f.own_pill(name + "-" + s, "hand-" + s, "cream", GLOVE, [0.12, v, 0], [0.18, v * 1.08, 0], 0.028)
            f.own_pill("grip-" + s, "pole-" + s, "cherry", CORK, [0.0, 0, 0], [0.13, 0, 0], 0.028)
            f.own_orb("basket-" + s, "pole-" + s, "cream", POLE, [1.03, 0, 0], [0.026, 0.045, 0.045])
        elif d == 100:
            f.lump("boot-" + s, "foot-" + s, "shade", BOOT, "x", [(-0.098, 0.066, 0.038, 0.04), (-0.078, 0.084, 0.078, 0.066), (-0.01, 0.094, 0.094, 0.076), (0.08, 0.08, 0.08, 0.082), (0.2, 0.066, 0.066, 0.088), (0.258, 0.046, 0.044, 0.06), (0.272, 0.032, 0.024, 0.032)], cz=m * 0.1)
            f.own_lump("palm-" + s, "hand-" + s, "cream", GLOVE, [(-0.015, 0, 0.028, 0.026), (0.0, 0, 0.05, 0.042), (0.034, 0, 0.066, 0.054), (0.092, 0, 0.074, 0.058), (0.145, 0, 0.068, 0.054), (0.174, 0, 0.05, 0.042), (0.188, 0, 0.028, 0.026)])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", GLOVE, [0.05, 0.058, 0], [0.086, 0.118, 0], 0.03)
            f.own_pill("grip-" + s, "pole-" + s, "cherry", CORK, [0.0, 0, 0], [0.12, 0, 0], 0.04)
            f.own_orb("basket-" + s, "pole-" + s, "cream", POLE, [1.02, 0, 0], [0.04, 0.048, 0.048])
        elif d == 200:
            f.worb("boot-" + s, "foot-" + s, "shade", BOOT, (0.08, 0.085, m * 0.1), (0.18, 0.085, 0.09))
            f.own_orb("palm-" + s, "hand-" + s, "cream", GLOVE, [0.08, 0, 0], [0.09, 0.082, 0.074])
            f.own_orb("basket-" + s, "pole-" + s, "cream", POLE, [1.01, 0, 0], [0.06, 0.06, 0.06])
        else:
            f.worb("boot-" + s, "foot-" + s, "shade", BOOT, (0.07, 0.1, m * 0.105), (0.175, 0.1, 0.1))
            f.own_orb("palm-" + s, "hand-" + s, "cream", GLOVE, [0.075, 0, 0], [0.105, 0.1, 0.1])
    if d == 50:
        f.lump("trousers", "pelvis", "sky", TROUSER, "y", [(0.66, 0.0, 0.05, 0.06), (0.673, 0.0, 0.09, 0.11), (0.702, 0.0, 0.124, 0.15), (0.755, 0.0, 0.143, 0.174), (0.82, 0.0, 0.15, 0.182), (0.9, -0.002, 0.145, 0.176), (0.98, -0.004, 0.132, 0.158), (1.035, -0.006, 0.106, 0.126), (1.065, -0.006, 0.06, 0.068)], exponent=2.3)
        f.lump("jacket", "torso", "sunflower", SHELL, "y", [(1.03, 0.0, 0.05, 0.06), (1.042, 0.0, 0.088, 0.106), (1.07, 0.0, 0.122, 0.146), (1.12, 0.0, 0.14, 0.168), (1.18, 0.0, 0.147, 0.176), (1.25, 0.0, 0.143, 0.17), (1.33, 0.0, 0.132, 0.154), (1.4, 0.0, 0.116, 0.132), (1.46, 0.0, 0.09, 0.1), (1.498, 0.0, 0.054, 0.062)])
        f.lump("pack", "daypack", "grass", PACK, "y", [(1.07, -0.225, 0.05, 0.07), (1.085, -0.228, 0.085, 0.115), (1.13, -0.232, 0.105, 0.145), (1.22, -0.235, 0.112, 0.155), (1.36, -0.232, 0.11, 0.15), (1.48, -0.225, 0.1, 0.135), (1.555, -0.218, 0.08, 0.105), (1.585, -0.214, 0.045, 0.06)], exponent=2.5)
        f.worb("pocket", "daypack", "cherry", PACK, (-0.335, 1.25, 0), (0.03, 0.08, 0.09))
        f.wpill("bedroll", "daypack", "cream", PACK, (-0.225, 1.612, -0.13), (-0.225, 1.612, 0.13), 0.045)
        f.lump("head", "head", "cream", SKIN, "y", [(1.29, 0.0, 0.062, 0.074), (1.303, 0.0, 0.11, 0.132), (1.329, 0.001, 0.147, 0.176), (1.369, 0.002, 0.174, 0.208), (1.429, 0.005, 0.191, 0.235), (1.499, 0.006, 0.2, 0.247), (1.569, 0.006, 0.198, 0.245), (1.634, 0.006, 0.187, 0.229), (1.689, 0.004, 0.167, 0.199), (1.729, 0.005, 0.135, 0.161), (1.755, 0.005, 0.099, 0.117), (1.769, 0.005, 0.056, 0.065)])
        f.lump("hat", "head", "cherry", CAP, "y", [(1.64, 0.0, 0.19, 0.236), (1.655, 0.0, 0.202, 0.25), (1.7, -0.002, 0.194, 0.236), (1.75, -0.006, 0.168, 0.2), (1.79, -0.01, 0.128, 0.15), (1.818, -0.012, 0.074, 0.088), (1.828, -0.012, 0.032, 0.038)])
        f.worb("pompom", "head", "cream", CAP, (-0.012, 1.85, 0), (0.04, 0.04, 0.04))
        for s, m in (("l", 1), ("r", -1)):
            f.worb("eye-" + s, "head", "ink", SKIN, (0.19, 1.545, m * 0.08), (0.014, 0.046, 0.024), role="detail", turn=(Y, m * -22), views="f")
        f.ell("e", "eye-r", "head", "ink", 0.138, 1.545, 0.02, 0.044, role="detail")
        f.worb("nose", "head", "cherry", SKIN, (0.204, 1.472, 0), (0.036, 0.036, 0.042))
        f.rope("smile", "head", "ink", SKIN, [(0.168, 1.424, -0.11, 0.007, 0.006), (0.17, 1.41, -0.094, 0.014, 0.01), (0.173, 1.386, -0.056, 0.02, 0.013), (0.177, 1.374, 0.0, 0.023, 0.014), (0.173, 1.386, 0.056, 0.02, 0.013), (0.17, 1.41, 0.094, 0.014, 0.01), (0.168, 1.424, 0.11, 0.007, 0.006)], role="detail", views="f")
        f.blob("e", "smile", "head", "ink", [(0.062, 1.418), (0.116, 1.397), (0.17, 1.416), (0.139, 1.368), (0.092, 1.374)], role="detail")
    elif d == 100:
        f.lump("trousers", "pelvis", "sky", TROUSER, "y", [(0.661, 0.0, 0.056, 0.066), (0.684, 0.0, 0.106, 0.13), (0.74, 0.0, 0.14, 0.17), (0.82, 0.0, 0.15, 0.182), (0.93, -0.003, 0.142, 0.17), (1.02, -0.006, 0.114, 0.136), (1.064, -0.006, 0.062, 0.07)], exponent=2.3)
        f.lump("jacket", "torso", "sunflower", SHELL, "y", [(1.031, 0.0, 0.056, 0.066), (1.054, 0.0, 0.104, 0.126), (1.11, 0.0, 0.138, 0.164), (1.19, 0.0, 0.147, 0.176), (1.32, 0.0, 0.134, 0.156), (1.43, 0.0, 0.104, 0.118), (1.497, 0.0, 0.056, 0.064)])
        f.lump("pack", "daypack", "grass", PACK, "y", [(1.071, -0.225, 0.056, 0.078), (1.1, -0.23, 0.096, 0.132), (1.2, -0.235, 0.112, 0.155), (1.37, -0.232, 0.11, 0.15), (1.5, -0.224, 0.096, 0.13), (1.584, -0.214, 0.048, 0.064)], exponent=2.5)
        f.worb("pocket", "daypack", "cherry", PACK, (-0.33, 1.25, 0), (0.04, 0.08, 0.09))
        f.wpill("bedroll", "daypack", "cream", PACK, (-0.225, 1.612, -0.13), (-0.225, 1.612, 0.13), 0.045)
        f.lump("head", "head", "cream", SKIN, "y", [(1.291, 0.0, 0.066, 0.08), (1.312, 0.0, 0.128, 0.154), (1.36, 0.002, 0.17, 0.204), (1.44, 0.005, 0.194, 0.239), (1.53, 0.006, 0.2, 0.247), (1.63, 0.006, 0.188, 0.23), (1.705, 0.005, 0.155, 0.185), (1.768, 0.005, 0.064, 0.074)])
        f.lump("hat", "head", "cherry", CAP, "y", [(1.638, 0.0, 0.188, 0.234), (1.66, 0.0, 0.202, 0.25), (1.725, -0.004, 0.184, 0.22), (1.785, -0.01, 0.136, 0.16), (1.82, -0.012, 0.072, 0.086), (1.828, -0.012, 0.034, 0.04)])
        f.worb("pompom", "head", "cream", CAP, (-0.012, 1.85, 0), (0.042, 0.042, 0.042))
        for s, m in (("l", 1), ("r", -1)):
            f.worb("eye-" + s, "head", "ink", SKIN, (0.188, 1.545, m * 0.082), (0.02, 0.046, 0.027), role="detail", turn=(Y, m * -22), views="f")
        f.ell("e", "eye-r", "head", "ink", 0.138, 1.545, 0.024, 0.046, role="detail")
        f.worb("nose", "head", "cherry", SKIN, (0.205, 1.47, 0), (0.042, 0.042, 0.046))
        f.rope("smile", "head", "ink", SKIN, [(0.166, 1.418, -0.1, 0.012, 0.01), (0.173, 1.386, -0.055, 0.026, 0.017), (0.178, 1.372, 0.0, 0.03, 0.019), (0.173, 1.386, 0.055, 0.026, 0.017), (0.166, 1.418, 0.1, 0.012, 0.01)], role="detail", views="f")
        f.blob("e", "smile", "head", "ink", [(0.06, 1.422), (0.116, 1.398), (0.172, 1.42), (0.141, 1.361), (0.09, 1.367)], role="detail")
    else:
        f.worb("trousers", "pelvis", "sky", TROUSER, (0.0, 0.865, 0), (0.15, 0.21, 0.182))
        f.worb("jacket", "torso", "sunflower", SHELL, (0.0, 1.265, 0), (0.147, 0.24, 0.176))
        f.worb("pack", "daypack", "grass", PACK, (-0.23, 1.33, 0), (0.112, 0.26, 0.155))
        f.worb("head", "head", "cream", SKIN, (0.005, 1.53, 0), (0.2, 0.24, 0.247))
        if d == 200:
            f.wpill("bedroll", "daypack", "cream", PACK, (-0.225, 1.625, -0.12), (-0.225, 1.625, 0.12), 0.06)
            f.worb("hat", "head", "cherry", CAP, (-0.004, 1.735, 0), (0.2, 0.1, 0.25))
            f.worb("pompom", "head", "cream", CAP, (-0.012, 1.86, 0), (0.06, 0.06, 0.06))
            for s, m in (("l", 1), ("r", -1)):
                f.worb("eye-" + s, "head", "ink", SKIN, (0.186, 1.545, m * 0.085), (0.022, 0.04, 0.032), role="detail", turn=(Y, m * -22), views="f")
            f.ell("e", "eye-r", "head", "ink", 0.138, 1.545, 0.032, 0.04, role="detail")
            f.worb("nose", "head", "cherry", SKIN, (0.2, 1.468, 0), (0.06, 0.06, 0.06))
        else:
            f.worb("hat", "head", "cherry", CAP, (-0.004, 1.73, 0), (0.205, 0.11, 0.25))
            f.worb("pompom", "head", "cream", CAP, (-0.012, 1.875, 0), (0.08, 0.08, 0.08))
            f.worb("nose", "head", "cherry", SKIN, (0.2, 1.468, 0), (0.07, 0.07, 0.07))
    hand = lambda s: ["cuff-" + s, "index-" + s, "middle-" + s, "little-" + s, "thumb-" + s, "palm-" + s]
    leg = lambda s: ["thigh-" + s, "shank-" + s, "boot-" + s]
    pole = lambda s: ["stick-" + s, "basket-" + s, "grip-" + s]
    f.order("e", *pole("l"), "arm-l", "forearm-l", *hand("l"), *leg("l"), "bedroll", "pack", "pocket", *leg("r"), "trousers", "jacket", "arm-r", "head", "eye-r", "smile", "nose", "hat", "pompom", "forearm-r", *pole("r"), *hand("r"))
    f.order("f", "pocket", "pack", "bedroll", "thigh-l", "shank-l", "thigh-r", "shank-r", "stick-l", "basket-l", "stick-r", "basket-r", "boot-l", "boot-r", "trousers", "jacket", "arm-l", "arm-r", "head", "eye-l", "eye-r", "smile", "nose", "hat", "pompom", "forearm-l", "grip-l", *hand("l"), "forearm-r", "grip-r", *hand("r"))
    f.order("p", "boot-l", "boot-r", "shank-l", "thigh-l", "shank-r", "thigh-r", *pole("l"), *pole("r"), *hand("l"), *hand("r"), "forearm-l", "forearm-r", "trousers", "jacket", "pocket", "pack", "bedroll", "arm-l", "arm-r", "nose", "head", "hat", "pompom")
    return f


NOTES = text(
    "Drawn by hand as a rubber-hose character on the hiker's own rig: a cream bobble head under a cherry bobble hat with a cream pompom, a sunflower pear jacket, sky trousers, ink hose limbs, cream mitten gloves and cocoa bump boots, a grass pack with a cherry pocket and a cream bedroll on the pack bone, and two poles on their own bones: ink hoses with cherry grips and cream baskets. Every part is one round body that stands in the drawing and in the model alike, so the three views agree in every pose.",
    "Von Hand als Gummischlauch-Figur auf dem Rig des Wanderers gezeichnet: ein cremefarbener Wackelkopf unter kirschroter Bommelmütze mit cremefarbenem Bommel, eine gelbe Birnenjacke, himmelblaue Hose, Tuscheschlauch-Glieder, cremefarbene Fäustlinge und kakaobraune Knubbelstiefel, ein grasgrüner Rucksack mit kirschroter Tasche und cremefarbener Schlafrolle am Rucksackknochen und zwei Stöcke auf eigenen Knochen: Tuscheschläuche mit kirschroten Griffen und cremefarbenen Tellern. Jedes Teil ist ein runder Körper, der in Zeichnung und Modell gleich steht, die drei Ansichten stimmen daher in jeder Pose überein.")
DECISIONS = {
    50: (
        {"essence": text("A bobble-headed hiker between two sticks: bobble hat on top, a green bean of a pack behind, boots like loaves.", "Ein Wanderer mit Wackelkopf zwischen zwei Stöcken: Bommelmütze oben, eine grüne Bohne von Rucksack hinten, Stiefel wie Brotlaibe."),
         "proportions": text("Head 0.48 m of 1.83 m, 0.40 m deep and 0.49 m wide, the hat a dome to 1.83 m with a 0.08 m pompom above; jacket 0.35 m and trousers 0.36 m wide; pack 0.52 m high, 0.31 m wide and 0.22 m deep with a 0.09 m bedroll on top; boots 0.37 m long and 0.19 m high; poles keep their 1.1 m, their shafts are 0.032 m instead of 0.018 m, grips 0.056 m, baskets 0.09 m instead of 0.056 m. Shoulder, hip, hand, foot and pole positions are those of the realistic hiker.", "Kopf 0,48 m von 1,83 m, 0,40 m tief und 0,49 m breit, die Mütze eine Kuppel bis 1,83 m mit 0,08-m-Bommel darüber; Jacke 0,35 m und Hose 0,36 m breit; Rucksack 0,52 m hoch, 0,31 m breit und 0,22 m tief mit 0,09-m-Schlafrolle obenauf; Stiefel 0,37 m lang und 0,19 m hoch; die Stöcke behalten ihre 1,1 m, ihre Schäfte sind 0,032 m statt 0,018 m, Griffe 0,056 m, Teller 0,09 m statt 0,056 m. Schulter-, Hüft-, Hand-, Fuß- und Stocklage sind die des realistischen Wanderers."),
         "simplified": text("Limbs are uniform ink hoses, one per bone; each hand is a cuff, a palm, a thumb and three finger bumps on the hand bone; the face is two pie eyes, a ball nose and one smile; body, lid and pocket of the pack became one bean and one pocket ball; a pole is one hose, one grip sausage and one basket ball.", "Glieder sind gleichmäßige Tuscheschläuche, einer je Knochen; jede Hand ist Bündchen, Handballen, Daumen und drei Fingerhöcker am Handknochen; das Gesicht sind zwei Pie-Augen, eine Kugelnase und ein Lächeln; Korpus, Deckel und Tasche des Rucksacks wurden eine Bohne und eine Taschenkugel; ein Stock ist ein Schlauch, eine Griffwurst und eine Tellerkugel."),
         "omitted": text("Neck, ears, the finger bones' own motion, cap brim, jacket zip and hood, pack straps and chest strap, thigh pockets, laces, pole locks, straps and tips and every hatch.", "Hals, Ohren, die Eigenbewegung der Fingerknochen, Mützenschirm, Reißverschluss und Kapuze, Rucksack- und Brustgurte, Beintaschen, Schnürung, Stockklemmen, Schlaufen und Spitzen und jede Schraffur.")},
        {"essence": text("A bobble head on a pear with a bean on its back and two hoses in its mittens: every solid is a ball, a hose or a stack of round sections.", "Ein Wackelkopf auf einer Birne mit einer Bohne am Rücken und zwei Schläuchen in den Fäustlingen: jeder Körper ist eine Kugel, ein Schlauch oder ein Stapel runder Schnitte."),
         "proportions": text("Head a stack of twelve sections, hat a dome of seven with a pompom ball; pack a stack of eight super-elliptic sections (exponent 2.5) 0.23 m behind the spine; boot a stack of nine sections 0.19 m high at the ankle.", "Kopf ein Stapel aus zwölf Schnitten, Mütze eine Kuppel aus sieben mit Bommelkugel; Rucksack ein Stapel aus acht superelliptischen Schnitten (Exponent 2,5) 0,23 m hinter der Wirbelsäule; Stiefel ein Stapel aus neun Schnitten, am Knöchel 0,19 m hoch."),
         "simplified": text("One ink capsule per limb bone and per pole; glove of cuff ball, palm ball, thumb and three finger capsules; the bedroll is one capsule across the pack.", "Eine Tuschekapsel je Gliedknochen und je Stock; Handschuh aus Bündchenkugel, Ballenkugel, Daumen und drei Fingerkapseln; die Schlafrolle ist eine Kapsel quer über dem Rucksack."),
         "omitted": text("Neck, ears, brim, zip, hood, straps, pockets, laces, locks and tips.", "Hals, Ohren, Schirm, Reißverschluss, Kapuze, Gurte, Taschen, Schnürung, Klemmen und Spitzen.")}),
    100: (
        {"essence": text("The toy hiker: bobble head with bobble hat, pack with bedroll, mittens on two sticks.", "Der Spielzeug-Wanderer: Wackelkopf mit Bommelmütze, Rucksack mit Schlafrolle, Fäustlinge an zwei Stöcken."),
         "proportions": text("Head and hat keep their 1:50 size; nose swollen to 0.09 m, eyes to 0.05 m across, pompom, pocket, grips and baskets to 0.08 m; hoses keep their radius.", "Kopf und Mütze behalten ihre 1:50-Größe; Nase auf 0,09 m, Augen auf 0,05 m Breite, Bommel, Tasche, Griffe und Teller auf 0,08 m geschwollen; Schläuche behalten ihren Radius."),
         "simplified": text("Cuff and fingers merged into one mitten with a thumb; blobs with six to eight sections.", "Bündchen und Finger zu einem Fäustling mit Daumen verschmolzen; Kleckse mit sechs bis acht Schnitten."),
         "omitted": text("Nothing further.", "Nichts Weiteres.")},
        {"essence": text("The toy body: stacks of six to eight sections, mittens, blob boots.", "Der Spielzeugkörper: Stapel aus sechs bis acht Schnitten, Fäustlinge, Klecksstiefel."),
         "proportions": text("As the drawing: big top unchanged, small parts swollen to the 0.4 mm contour.", "Wie die Zeichnung: großer Kopf unverändert, kleine Teile auf die 0,4-mm-Kontur geschwollen."),
         "simplified": text("Mitten as one stack and a thumb capsule; boot a stack of seven sections; pack a stack of six.", "Fäustling als ein Stapel und eine Daumenkapsel; Stiefel ein Stapel aus sieben Schnitten; Rucksack ein Stapel aus sechs."),
         "omitted": text("Nothing further.", "Nichts Weiteres.")}),
    200: (
        {"essence": text("The pictogram hiker: balls on hoses, a red cap with a white dot, a green ball behind, two hoses with white dots at the feet.", "Der Piktogramm-Wanderer: Kugeln auf Schläuchen, rote Kappe mit weißem Punkt, grüne Kugel dahinter, zwei Schläuche mit weißen Punkten an den Füßen."),
         "proportions": text("Hoses and poles 1.2 times thicker; nose, pompom, bedroll and baskets swollen to 0.12 m, eye dots to 0.06 m; hands 0.16 m balls, boots 0.17 m high.", "Schläuche und Stöcke 1,2-mal dicker; Nase, Bommel, Schlafrolle und Teller auf 0,12 m, Augenpunkte auf 0,06 m geschwollen; Hände 0,16-m-Kugeln, Stiefel 0,17 m hoch."),
         "simplified": text("Every blob is one ball; the grips are inside the hand balls.", "Jeder Klecks ist eine Kugel; die Griffe liegen in den Handkugeln."),
         "omitted": text("Smile, thumbs, pocket and grips.", "Lächeln, Daumen, Tasche und Griffe.")},
        {"essence": text("The pictogram body: ellipsoids and capsules only.", "Der Piktogrammkörper: nur Ellipsoide und Kapseln."),
         "proportions": text("As the drawing; every ball is typed once and stands in body and views.", "Wie die Zeichnung; jede Kugel ist einmal gesetzt und steht in Körper und Ansichten."),
         "simplified": text("Head, hat, jacket, trousers and pack one ellipsoid each.", "Kopf, Mütze, Jacke, Hose und Rucksack je ein Ellipsoid."),
         "omitted": text("Smile, thumbs, pocket, grips.", "Lächeln, Daumen, Tasche, Griffe.")}),
    500: (
        {"essence": text("The confetti hiker: a big cream head in a red cap over a yellow and a blue ball, a green ball behind, on fat ink hoses between two fat sticks.", "Der Konfetti-Wanderer: ein großer cremefarbener Kopf mit roter Kappe über einer gelben und einer blauen Kugel, dahinter eine grüne, auf dicken Tuscheschläuchen zwischen zwei dicken Stöcken."),
         "proportions": text("Hoses and poles 1.5 times thicker; hands and boots swollen to 0.2 m, nose to 0.14 m, pompom to 0.16 m.", "Schläuche und Stöcke 1,5-mal dicker; Hände und Stiefel auf 0,2 m, Nase auf 0,14 m, Bommel auf 0,16 m geschwollen."),
         "simplified": text("A pole is one capsule.", "Ein Stock ist eine Kapsel."),
         "omitted": text("Eyes, bedroll, baskets and everything smaller.", "Augen, Schlafrolle, Teller und alles Kleinere.")},
        {"essence": text("The confetti body: twenty-one balls and capsules.", "Der Konfettikörper: einundzwanzig Kugeln und Kapseln."),
         "proportions": text("As the drawing.", "Wie die Zeichnung."),
         "simplified": text("Pole one capsule.", "Stock eine Kapsel."),
         "omitted": text("Eyes, bedroll, baskets.", "Augen, Schlafrolle, Teller.")}),
}

for scale in [int(a) for a in sys.argv[1:]] or [50, 100, 200, 500]:
    build(scale).write(*DECISIONS[scale], notes=NOTES)
