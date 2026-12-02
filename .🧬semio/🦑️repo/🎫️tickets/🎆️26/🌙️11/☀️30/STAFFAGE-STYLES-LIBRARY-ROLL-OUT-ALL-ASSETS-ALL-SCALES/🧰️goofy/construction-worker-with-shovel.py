"""👷 Goofy construction worker with a shovel at 1:50, 1:100, 1:200 and 1:500: every number below is placed by hand in standing rest-pose metres (ahead, up, left; the rig rests with its hips at the origin and is lifted by the leg length) or in the frame of a bone.

Usage: python3 construction-worker-with-shovel.py [scale…]
See ./b_more.py, ./board.py and ../🎚️goofy-scale-rules.md
"""
import sys

from b_more import Y, Fig, text

SLUG = "👤️humans/construction-worker-with-shovel"
LIFT = 0.9293
SKIN, HAIR, COTTON, BOOT, GLOVE, VEST, TAPE, SHELL, WOOD, GRIP, STEEL = "skin", "hair", "cotton-clothing", "leather-shoe", "glove", "hi-vis-polyester", "retroreflective", "hdpe-shell", "ash-wood", "pp-grip", "blade-steel"
ARM = {50: 0.029, 100: 0.029, 200: 0.035, 500: 0.044}
LEG = {50: 0.032, 100: 0.032, 200: 0.038, 500: 0.048}
SHAFT = {50: 0.022, 100: 0.022, 200: 0.026, 500: 0.033}


def build(d):
    f = Fig(SLUG, d, lift=LIFT, pen=0.04 if d == 500 else None)
    for s, m in (("l", 1), ("r", -1)):
        f.limb("thigh-" + s, "thigh-" + s, "ink", COTTON, 0.02, 0.4149, LEG[d])
        f.limb("shank-" + s, "shank-" + s, "ink", COTTON, 0.0, 0.4, LEG[d])
        f.limb("arm-" + s, "upper-arm-" + s, "ink", COTTON, 0.0, 0.3097, ARM[d])
        f.limb("forearm-" + s, "forearm-" + s, "ink", COTTON, 0.0, 0.2698, ARM[d])
        if d == 50:
            f.lump("boot-" + s, "foot-" + s, "shade", BOOT, "x", [(-0.1, 0.07, 0.04, 0.04), (-0.085, 0.085, 0.075, 0.062), (-0.04, 0.1, 0.1, 0.072), (0.02, 0.1, 0.1, 0.076), (0.07, 0.085, 0.085, 0.08), (0.14, 0.075, 0.075, 0.09), (0.215, 0.066, 0.066, 0.088), (0.26, 0.048, 0.046, 0.062), (0.272, 0.034, 0.026, 0.034)], cz=m * 0.092)
            f.own_orb("cuff-" + s, "hand-" + s, "cream", GLOVE, [0.0, 0, 0], [0.024, 0.05, 0.05])
            f.own_orb("palm-" + s, "hand-" + s, "cream", GLOVE, [0.078, 0, 0], [0.07, 0.07, 0.054])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", GLOVE, [0.044, 0.054, 0], [0.084, 0.115, 0], 0.027)
            for name, v in (("index", 0.05), ("middle", 0.0), ("little", -0.05)):
                f.own_pill(name + "-" + s, "hand-" + s, "cream", GLOVE, [0.12, v, 0], [0.18, v * 1.08, 0], 0.028)
        elif d == 100:
            f.lump("boot-" + s, "foot-" + s, "shade", BOOT, "x", [(-0.1, 0.07, 0.04, 0.04), (-0.08, 0.09, 0.082, 0.066), (-0.01, 0.1, 0.1, 0.076), (0.08, 0.084, 0.084, 0.082), (0.2, 0.068, 0.068, 0.088), (0.258, 0.048, 0.046, 0.06), (0.272, 0.034, 0.026, 0.034)], cz=m * 0.092)
            f.own_lump("palm-" + s, "hand-" + s, "cream", GLOVE, [(-0.015, 0, 0.028, 0.026), (0.0, 0, 0.05, 0.042), (0.034, 0, 0.066, 0.054), (0.092, 0, 0.074, 0.058), (0.145, 0, 0.068, 0.054), (0.174, 0, 0.05, 0.042), (0.188, 0, 0.028, 0.026)])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", GLOVE, [0.05, 0.058, 0], [0.086, 0.118, 0], 0.03)
        elif d == 200:
            f.worb("boot-" + s, "foot-" + s, "shade", BOOT, (0.08, 0.085, m * 0.092), (0.185, 0.085, 0.09))
            f.own_orb("palm-" + s, "hand-" + s, "cream", GLOVE, [0.08, 0, 0], [0.09, 0.082, 0.074])
        else:
            f.worb("boot-" + s, "foot-" + s, "shade", BOOT, (0.07, 0.1, m * 0.1), (0.18, 0.1, 0.105))
            f.own_orb("palm-" + s, "hand-" + s, "cream", GLOVE, [0.075, 0, 0], [0.105, 0.1, 0.1])
    f.own_pill("shaft", "shovel", "ink", WOOD, [0.0, 0, 0], [0.93, 0, 0], SHAFT[d])
    if d == 50:
        f.lump("trousers", "pelvis", "sky", COTTON, "y", [(0.63, -0.005, 0.05, 0.062), (0.643, -0.005, 0.092, 0.112), (0.672, -0.005, 0.128, 0.154), (0.725, -0.006, 0.148, 0.178), (0.79, -0.008, 0.156, 0.186), (0.87, -0.01, 0.15, 0.18), (0.95, -0.014, 0.136, 0.162), (1.005, -0.018, 0.11, 0.128), (1.035, -0.02, 0.062, 0.07)], exponent=2.3)
        f.lump("vest", "torso", "sunflower", VEST, "y", [(1.0, -0.035, 0.05, 0.06), (1.012, -0.035, 0.09, 0.108), (1.04, -0.035, 0.126, 0.15), (1.09, -0.035, 0.145, 0.172), (1.15, -0.034, 0.152, 0.18), (1.22, -0.033, 0.148, 0.174), (1.3, -0.031, 0.136, 0.158), (1.37, -0.03, 0.12, 0.136), (1.43, -0.03, 0.094, 0.104), (1.468, -0.03, 0.056, 0.064)])
        f.lump("band-low", "torso", "cream", TAPE, "y", [(1.098, -0.035, 0.14, 0.166), (1.11, -0.035, 0.158, 0.186), (1.135, -0.034, 0.162, 0.19), (1.16, -0.034, 0.158, 0.186), (1.172, -0.034, 0.14, 0.166)])
        f.lump("band-high", "torso", "cream", TAPE, "y", [(1.288, -0.031, 0.128, 0.148), (1.3, -0.031, 0.146, 0.168), (1.325, -0.031, 0.148, 0.17), (1.35, -0.03, 0.142, 0.162), (1.362, -0.03, 0.122, 0.14)])
        f.lump("head", "head", "cream", SKIN, "y", [(1.277, -0.025, 0.06, 0.07), (1.29, -0.025, 0.106, 0.128), (1.315, -0.024, 0.142, 0.17), (1.355, -0.023, 0.168, 0.2), (1.412, -0.021, 0.186, 0.227), (1.48, -0.02, 0.194, 0.24), (1.55, -0.02, 0.192, 0.238), (1.613, -0.02, 0.182, 0.222), (1.667, -0.021, 0.162, 0.193), (1.706, -0.021, 0.13, 0.155), (1.731, -0.021, 0.095, 0.112), (1.744, -0.021, 0.052, 0.06)])
        f.lump("hat", "head", "sunflower", SHELL, "y", [(1.615, -0.02, 0.19, 0.235), (1.63, -0.02, 0.2, 0.245), (1.67, -0.02, 0.19, 0.23), (1.72, -0.022, 0.165, 0.196), (1.76, -0.024, 0.125, 0.148), (1.787, -0.026, 0.075, 0.09), (1.797, -0.026, 0.035, 0.042)])
        f.worb("brim", "head", "sunflower", SHELL, (0.012, 1.622, 0), (0.24, 0.022, 0.262))
        f.worb("ridge", "head", "sunflower", SHELL, (-0.022, 1.782, 0), (0.12, 0.03, 0.03))
        for s, m in (("l", 1), ("r", -1)):
            f.worb("eye-" + s, "head", "ink", SKIN, (0.165, 1.53, m * 0.08), (0.014, 0.046, 0.024), role="detail", turn=(Y, m * -22), views="f")
        f.ell("e", "eye-r", "head", "ink", 0.113, 1.53, 0.02, 0.044, role="detail")
        f.worb("nose", "head", "cherry", SKIN, (0.179, 1.46, 0), (0.038, 0.037, 0.043))
        f.worb("moustache", "head", "shade", HAIR, (0.16, 1.412, 0), (0.03, 0.028, 0.088))
        f.rope("smile", "head", "ink", SKIN, [(0.13, 1.385, -0.09, 0.006, 0.005), (0.134, 1.372, -0.07, 0.012, 0.009), (0.14, 1.352, -0.036, 0.017, 0.011), (0.143, 1.345, 0.0, 0.019, 0.012), (0.14, 1.352, 0.036, 0.017, 0.011), (0.134, 1.372, 0.07, 0.012, 0.009), (0.13, 1.385, 0.09, 0.006, 0.005)], role="detail", views="f")
        f.blob("e", "smile", "head", "ink", [(0.05, 1.378), (0.095, 1.36), (0.14, 1.376), (0.112, 1.335), (0.074, 1.34)], role="detail")
        f.own_pill("grip", "shovel", "cherry", GRIP, [0, -0.085, 0], [0, 0.085, 0], 0.03)
        f.own_lump("blade", "shovel", "sky", STEEL, [(0.9, 0, 0.03, 0.02), (0.925, 0, 0.085, 0.024), (0.965, 0, 0.122, 0.025), (1.04, 0, 0.13, 0.025), (1.11, 0, 0.116, 0.024), (1.17, 0, 0.076, 0.022), (1.205, 0, 0.035, 0.018), (1.216, 0, 0.014, 0.01)])
    elif d == 100:
        f.lump("trousers", "pelvis", "sky", COTTON, "y", [(0.631, -0.005, 0.056, 0.068), (0.654, -0.005, 0.108, 0.132), (0.71, -0.006, 0.144, 0.174), (0.79, -0.008, 0.156, 0.186), (0.9, -0.012, 0.146, 0.174), (0.99, -0.017, 0.118, 0.138), (1.034, -0.02, 0.064, 0.072)], exponent=2.3)
        f.lump("vest", "torso", "sunflower", VEST, "y", [(1.001, -0.035, 0.056, 0.066), (1.024, -0.035, 0.108, 0.128), (1.08, -0.035, 0.142, 0.168), (1.16, -0.034, 0.152, 0.18), (1.29, -0.031, 0.138, 0.16), (1.4, -0.03, 0.108, 0.122), (1.467, -0.03, 0.058, 0.066)])
        f.lump("band-low", "torso", "cream", TAPE, "y", [(1.094, -0.035, 0.14, 0.166), (1.108, -0.035, 0.16, 0.188), (1.135, -0.034, 0.164, 0.192), (1.162, -0.034, 0.16, 0.188), (1.176, -0.034, 0.14, 0.166)])
        f.lump("band-high", "torso", "cream", TAPE, "y", [(1.284, -0.031, 0.128, 0.148), (1.298, -0.031, 0.148, 0.17), (1.325, -0.031, 0.15, 0.172), (1.352, -0.03, 0.144, 0.164), (1.366, -0.03, 0.122, 0.14)])
        f.lump("head", "head", "cream", SKIN, "y", [(1.278, -0.025, 0.064, 0.076), (1.298, -0.025, 0.124, 0.15), (1.345, -0.023, 0.164, 0.196), (1.42, -0.021, 0.188, 0.23), (1.51, -0.02, 0.195, 0.24), (1.61, -0.02, 0.183, 0.223), (1.685, -0.021, 0.15, 0.178), (1.743, -0.021, 0.06, 0.07)])
        f.lump("hat", "head", "sunflower", SHELL, "y", [(1.613, -0.02, 0.188, 0.233), (1.635, -0.02, 0.2, 0.245), (1.695, -0.021, 0.18, 0.216), (1.752, -0.024, 0.134, 0.158), (1.788, -0.026, 0.074, 0.088), (1.797, -0.026, 0.036, 0.042)])
        f.worb("brim", "head", "sunflower", SHELL, (0.012, 1.626, 0), (0.24, 0.04, 0.262))
        f.worb("ridge", "head", "sunflower", SHELL, (-0.022, 1.775, 0), (0.12, 0.04, 0.04))
        for s, m in (("l", 1), ("r", -1)):
            f.worb("eye-" + s, "head", "ink", SKIN, (0.163, 1.528, m * 0.082), (0.02, 0.046, 0.027), role="detail", turn=(Y, m * -22), views="f")
        f.ell("e", "eye-r", "head", "ink", 0.113, 1.528, 0.024, 0.046, role="detail")
        f.worb("nose", "head", "cherry", SKIN, (0.18, 1.458, 0), (0.043, 0.042, 0.046))
        f.worb("moustache", "head", "shade", HAIR, (0.158, 1.404, 0), (0.035, 0.04, 0.092))
        f.own_orb("grip", "shovel", "cherry", GRIP, [0, 0, 0], [0.04, 0.1, 0.04])
        f.own_lump("blade", "shovel", "sky", STEEL, [(0.9, 0, 0.034, 0.022), (0.935, 0, 0.1, 0.026), (1.0, 0, 0.13, 0.027), (1.1, 0, 0.12, 0.026), (1.18, 0, 0.07, 0.024), (1.216, 0, 0.02, 0.014)])
    else:
        f.worb("trousers", "pelvis", "sky", COTTON, (-0.01, 0.835, 0), (0.156, 0.21, 0.186))
        f.worb("vest", "torso", "sunflower", VEST, (-0.033, 1.235, 0), (0.152, 0.24, 0.18))
        f.worb("head", "head", "cream", SKIN, (-0.02, 1.51, 0), (0.195, 0.235, 0.24))
        if d == 200:
            f.worb("band-low", "torso", "cream", TAPE, (-0.034, 1.15, 0), (0.166, 0.06, 0.196))
            f.worb("hat", "head", "sunflower", SHELL, (-0.02, 1.69, 0), (0.2, 0.105, 0.245))
            for s, m in (("l", 1), ("r", -1)):
                f.worb("eye-" + s, "head", "ink", SKIN, (0.16, 1.528, m * 0.084), (0.022, 0.04, 0.032), role="detail", turn=(Y, m * -22), views="f")
            f.ell("e", "eye-r", "head", "ink", 0.11, 1.528, 0.032, 0.04, role="detail")
            f.worb("nose", "head", "cherry", SKIN, (0.168, 1.455, 0), (0.06, 0.06, 0.06))
            f.own_orb("blade", "shovel", "sky", STEEL, [1.06, 0, 0], [0.155, 0.14, 0.04])
        else:
            f.worb("hat", "head", "sunflower", SHELL, (-0.015, 1.685, 0), (0.2, 0.11, 0.25))
            f.worb("nose", "head", "cherry", SKIN, (0.166, 1.455, 0), (0.07, 0.07, 0.07))
            f.own_orb("blade", "shovel", "sky", STEEL, [1.05, 0, 0], [0.165, 0.15, 0.06])
    hand = lambda s: ["cuff-" + s, "index-" + s, "middle-" + s, "little-" + s, "thumb-" + s, "palm-" + s]
    leg = lambda s: ["thigh-" + s, "shank-" + s, "boot-" + s]
    f.order("e", "blade", "arm-l", "forearm-l", *hand("l"), *leg("l"), *leg("r"), "trousers", "vest", "band-low", "band-high", "arm-r", "head", "eye-r", "smile", "moustache", "nose", "hat", "brim", "ridge", "shaft", "grip", "forearm-r", *hand("r"))
    f.order("f", "thigh-l", "shank-l", "thigh-r", "shank-r", "boot-l", "boot-r", "trousers", "vest", "band-low", "band-high", "arm-l", "arm-r", "head", "eye-l", "eye-r", "smile", "moustache", "nose", "hat", "brim", "ridge", "forearm-l", *hand("l"), "forearm-r", "shaft", "blade", "grip", *hand("r"))
    f.order("p", "boot-l", "boot-r", "shank-l", "thigh-l", "shank-r", "thigh-r", "shaft", "blade", "grip", *hand("l"), *hand("r"), "forearm-l", "forearm-r", "trousers", "vest", "band-low", "band-high", "arm-l", "arm-r", "nose", "moustache", "head", "brim", "hat", "ridge")
    return f


NOTES = text(
    "Drawn by hand as a rubber-hose character on the worker's own rig: a cream bobble head with a cocoa moustache under a sunflower hard hat with brim and ridge, a sunflower pear vest with two cream reflective rolls, sky trousers, ink hose limbs, cream work mittens and cocoa bump boots, with a shovel on its own bone: an ink hose shaft, a cherry cross grip and a sky spade. Every part is one round body that stands in the drawing and in the model alike, so the three views agree in every pose.",
    "Von Hand als Gummischlauch-Figur auf dem Rig des Arbeiters gezeichnet: ein cremefarbener Wackelkopf mit kakaobraunem Schnauzer unter gelbem Schutzhelm mit Krempe und Kamm, eine gelbe Birnenweste mit zwei cremefarbenen Reflexwülsten, himmelblaue Hose, Tuscheschlauch-Glieder, cremefarbene Arbeitsfäustlinge und kakaobraune Knubbelstiefel, dazu eine Schaufel auf eigenem Knochen: Tuscheschlauch-Stiel, kirschroter Quergriff und himmelblaues Blatt. Jedes Teil ist ein runder Körper, der in Zeichnung und Modell gleich steht, die drei Ansichten stimmen daher in jeder Pose überein.")
DECISIONS = {
    50: (
        {"essence": text("A moustached bobble-headed digger: hard hat and vest shout the trade in yellow, the shovel is a hose with a blue spoon on its end.", "Ein schnauzbärtiger Gräber mit Wackelkopf: Helm und Weste rufen den Beruf in Gelb, die Schaufel ist ein Schlauch mit blauem Löffel am Ende."),
         "proportions": text("Head 0.47 m of the 1.80 m he measures at rest, 0.39 m deep and 0.48 m wide, the hat a dome to 1.80 m on a 0.52 m brim; vest 0.36 m and trousers 0.37 m wide; boots 0.37 m long and 0.20 m high; the shovel keeps its 1.22 m, its shaft is 0.044 m instead of 0.038 m, its blade 0.26 m wide and 0.05 m thick instead of 0.011 m. Shoulder, hip, hand and foot positions are those of the realistic worker.", "Kopf 0,47 m der 1,80 m, die er in Ruhe misst, 0,39 m tief und 0,48 m breit, der Helm eine Kuppel bis 1,80 m auf 0,52-m-Krempe; Weste 0,36 m und Hose 0,37 m breit; Stiefel 0,37 m lang und 0,20 m hoch; die Schaufel behält ihre 1,22 m, ihr Stiel ist 0,044 m statt 0,038 m, ihr Blatt 0,26 m breit und 0,05 m dick statt 0,011 m. Schulter-, Hüft-, Hand- und Fußlage sind die des realistischen Arbeiters."),
         "simplified": text("Limbs are uniform ink hoses, one per bone; each hand is a cuff, a palm, a thumb and three finger bumps; the face is two pie eyes, a ball nose, a moustache sausage and a smile; the D-grip became one cross sausage, socket and blade one spoon; the reflective tape is two rolls round the vest.", "Glieder sind gleichmäßige Tuscheschläuche, einer je Knochen; jede Hand ist Bündchen, Handballen, Daumen und drei Fingerhöcker; das Gesicht sind zwei Pie-Augen, eine Kugelnase, eine Schnauzerwurst und ein Lächeln; der D-Griff wurde eine Querwurst, Tülle und Blatt ein Löffel; das Reflexband sind zwei Wülste um die Weste."),
         "omitted": text("Neck, ears, hat harness, vest braces and closures, knee pads, pockets, harness, boot laces and soles, blade rib and every hatch.", "Hals, Ohren, Helmgurt, Westenträger und Verschlüsse, Knieschoner, Taschen, Gurt, Schnürung und Sohlen, Blattrippe und jede Schraffur.")},
        {"essence": text("A bobble head in a hard hat on a pear with a hose shovel: every solid is a ball, a hose or a stack of round sections.", "Ein Wackelkopf im Schutzhelm auf einer Birne mit Schlauchschaufel: jeder Körper ist eine Kugel, ein Schlauch oder ein Stapel runder Schnitte."),
         "proportions": text("Head a stack of twelve sections, hat a dome of seven with a flat ellipsoid brim and a ridge ball; the reflective rolls stand 0.01 m proud of the vest; the blade is a stack of eight flat-oval sections along the shovel bone.", "Kopf ein Stapel aus zwölf Schnitten, Helm eine Kuppel aus sieben mit flacher Ellipsoidkrempe und Kammkugel; die Reflexwülste stehen 0,01 m vor der Weste; das Blatt ist ein Stapel aus acht flachovalen Schnitten entlang des Schaufelknochens."),
         "simplified": text("One ink capsule per limb bone and one for the shaft; glove of cuff ball, palm ball, thumb and three finger capsules; boot one stack of nine sections on the foot bone.", "Eine Tuschekapsel je Gliedknochen und eine für den Stiel; Handschuh aus Bündchenkugel, Ballenkugel, Daumen und drei Fingerkapseln; Stiefel ein Stapel aus neun Schnitten am Fußknochen."),
         "omitted": text("Neck, ears, braces, knee pads, pockets, laces and the blade rib.", "Hals, Ohren, Träger, Knieschoner, Taschen, Schnürung und die Blattrippe.")}),
    100: (
        {"essence": text("The toy digger: bobble head with moustache and hard hat, banded vest, mittens on a hose shovel.", "Der Spielzeug-Gräber: Wackelkopf mit Schnauzer und Helm, Weste mit Bändern, Fäustlinge an der Schlauchschaufel."),
         "proportions": text("Head and hat keep their 1:50 size; nose swollen to 0.09 m, eyes to 0.05 m across, moustache, brim, ridge and the rolls to 0.08 m, the grip to a 0.08 m ball sausage; hoses keep their radius.", "Kopf und Helm behalten ihre 1:50-Größe; Nase auf 0,09 m, Augen auf 0,05 m Breite, Schnauzer, Krempe, Kamm und Wülste auf 0,08 m, der Griff zur 0,08-m-Kugelwurst geschwollen; Schläuche behalten ihren Radius."),
         "simplified": text("Cuff and fingers merged into one mitten with a thumb; blobs with five to eight sections; the blade a stack of six.", "Bündchen und Finger zu einem Fäustling mit Daumen verschmolzen; Kleckse mit fünf bis acht Schnitten; das Blatt ein Stapel aus sechs."),
         "omitted": text("The smile under the moustache.", "Das Lächeln unter dem Schnauzer.")},
        {"essence": text("The toy body: stacks of five to eight sections, mittens, blob boots, a spoon shovel.", "Der Spielzeugkörper: Stapel aus fünf bis acht Schnitten, Fäustlinge, Klecksstiefel, Löffelschaufel."),
         "proportions": text("As the drawing: big top unchanged, small parts swollen to the 0.4 mm contour.", "Wie die Zeichnung: großer Kopf unverändert, kleine Teile auf die 0,4-mm-Kontur geschwollen."),
         "simplified": text("Mitten as one stack and a thumb capsule; boot a stack of seven sections; grip one ellipsoid.", "Fäustling als ein Stapel und eine Daumenkapsel; Stiefel ein Stapel aus sieben Schnitten; Griff ein Ellipsoid."),
         "omitted": text("Smile.", "Lächeln.")}),
    200: (
        {"essence": text("The pictogram digger: yellow cap and yellow belly with one white band on hoses, a hose with a blue blob.", "Der Piktogramm-Gräber: gelbe Kappe und gelber Bauch mit einem weißen Band auf Schläuchen, ein Schlauch mit blauem Klecks."),
         "proportions": text("Hoses and shaft 1.2 times thicker; nose swollen to 0.12 m, eye dots to 0.06 m, the band to 0.12 m; hands 0.16 m balls, boots 0.17 m high, blade 0.08 m thick.", "Schläuche und Stiel 1,2-mal dicker; Nase auf 0,12 m, Augenpunkte auf 0,06 m, das Band auf 0,12 m geschwollen; Hände 0,16-m-Kugeln, Stiefel 0,17 m hoch, Blatt 0,08 m dick."),
         "simplified": text("Every blob is one ball; brim and ridge merged into the hat ball; one band instead of two; the grip is inside the hand ball.", "Jeder Klecks ist eine Kugel; Krempe und Kamm in die Helmkugel verschmolzen; ein Band statt zwei; der Griff liegt in der Handkugel."),
         "omitted": text("Moustache, thumbs, upper band and grip.", "Schnauzer, Daumen, oberes Band und Griff.")},
        {"essence": text("The pictogram body: ellipsoids and capsules only.", "Der Piktogrammkörper: nur Ellipsoide und Kapseln."),
         "proportions": text("As the drawing; every ball is typed once and stands in body and views.", "Wie die Zeichnung; jede Kugel ist einmal gesetzt und steht in Körper und Ansichten."),
         "simplified": text("Head, hat, vest, band, trousers and blade one ellipsoid each.", "Kopf, Helm, Weste, Band, Hose und Blatt je ein Ellipsoid."),
         "omitted": text("Moustache, thumbs, upper band, grip.", "Schnauzer, Daumen, oberes Band, Griff.")}),
    500: (
        {"essence": text("The confetti digger: a big cream head in a yellow cap over a yellow and a blue ball on fat ink hoses, with a fat hose and a blue dot.", "Der Konfetti-Gräber: ein großer cremefarbener Kopf mit gelber Kappe über einer gelben und einer blauen Kugel auf dicken Tuscheschläuchen, mit dickem Schlauch und blauem Punkt."),
         "proportions": text("Hoses and shaft 1.5 times thicker; hands and boots swollen to 0.2 m, nose to 0.14 m, blade to 0.12 m thick.", "Schläuche und Stiel 1,5-mal dicker; Hände und Stiefel auf 0,2 m, Nase auf 0,14 m, Blatt auf 0,12 m Dicke geschwollen."),
         "simplified": text("The band is gone into the vest ball.", "Das Band ist in der Westenkugel aufgegangen."),
         "omitted": text("Eyes, band and everything smaller.", "Augen, Band und alles Kleinere.")},
        {"essence": text("The confetti body: eighteen balls and capsules.", "Der Konfettikörper: achtzehn Kugeln und Kapseln."),
         "proportions": text("As the drawing.", "Wie die Zeichnung."),
         "simplified": text("No band.", "Kein Band."),
         "omitted": text("Eyes, band.", "Augen, Band.")}),
}

for scale in [int(a) for a in sys.argv[1:]] or [50, 100, 200, 500]:
    build(scale).write(*DECISIONS[scale], notes=NOTES)
