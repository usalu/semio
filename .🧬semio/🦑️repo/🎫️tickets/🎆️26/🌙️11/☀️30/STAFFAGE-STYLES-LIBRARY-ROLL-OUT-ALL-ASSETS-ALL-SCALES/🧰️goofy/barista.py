"""☕ Goofy barista at 1:50, 1:100, 1:200 and 1:500: every number below is placed by hand in standing rest-pose metres (ahead, up, left) or in the frame of a bone.

Usage: python3 barista.py [scale…]
See ./b_more.py, ./board.py and ../🎚️goofy-scale-rules.md
"""
import sys

from b_more import Y, Fig, text

SLUG = "👤️humans/barista"
SKIN, HAIR, KNIT, APRON, DENIM, SHOE, STEEL, CHINA = "skin", "hair", "cotton-jersey", "waxed-canvas", "denim", "canvas-sneaker", "stainless-steel", "porcelain"
ARM = {50: 0.028, 100: 0.028, 200: 0.034, 500: 0.042}
LEG = {50: 0.031, 100: 0.031, 200: 0.037, 500: 0.047}


def build(d):
    f = Fig(SLUG, d, pen=0.04 if d == 500 else None)
    for s, m in (("l", 1), ("r", -1)):
        f.limb("thigh-" + s, "thigh-" + s, "ink", DENIM, 0.02, 0.4157, LEG[d])
        f.limb("shank-" + s, "shank-" + s, "ink", DENIM, 0.0, 0.39, LEG[d])
        f.limb("arm-" + s, "arm-" + s, "ink", KNIT, 0.0, 0.31536, ARM[d])
        f.limb("forearm-" + s, "forearm-" + s, "ink", KNIT, 0.0, 0.24846, ARM[d])
        if d == 50:
            f.lump("shoe-" + s, "foot-" + s, "sunflower", SHOE, "x", [(-0.088, 0.05, 0.03, 0.035), (-0.07, 0.058, 0.055, 0.056), (-0.025, 0.066, 0.066, 0.064), (0.05, 0.07, 0.07, 0.068), (0.13, 0.068, 0.068, 0.08), (0.2, 0.058, 0.058, 0.078), (0.24, 0.042, 0.04, 0.056), (0.252, 0.03, 0.022, 0.03)], cz=m * 0.09)
            f.own_orb("cuff-" + s, "hand-" + s, "cream", SKIN, [0.0, 0, 0], [0.022, 0.047, 0.047])
            f.own_orb("palm-" + s, "hand-" + s, "cream", SKIN, [0.072, 0, 0], [0.066, 0.066, 0.05])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", SKIN, [0.04, 0.05, 0], [0.078, 0.108, 0], 0.025)
            for name, v in (("index", 0.046), ("middle", 0.0), ("little", -0.046)):
                f.own_pill(name + "-" + s, "hand-" + s, "cream", SKIN, [0.112, v, 0], [0.168, v * 1.08, 0], 0.026)
        elif d == 100:
            f.lump("shoe-" + s, "foot-" + s, "sunflower", SHOE, "x", [(-0.088, 0.05, 0.03, 0.035), (-0.066, 0.06, 0.057, 0.058), (0.0, 0.068, 0.068, 0.066), (0.12, 0.069, 0.069, 0.08), (0.205, 0.057, 0.057, 0.076), (0.25, 0.034, 0.028, 0.036)], cz=m * 0.09)
            f.own_lump("palm-" + s, "hand-" + s, "cream", SKIN, [(-0.014, 0, 0.026, 0.024), (0.0, 0, 0.046, 0.038), (0.03, 0, 0.062, 0.05), (0.085, 0, 0.07, 0.054), (0.135, 0, 0.064, 0.05), (0.162, 0, 0.048, 0.04), (0.175, 0, 0.026, 0.024)])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", SKIN, [0.045, 0.055, 0], [0.08, 0.112, 0], 0.028)
        elif d == 200:
            f.worb("shoe-" + s, "foot-" + s, "sunflower", SHOE, (0.08, 0.075, m * 0.09), (0.165, 0.075, 0.08))
            f.own_orb("palm-" + s, "hand-" + s, "cream", SKIN, [0.075, 0, 0], [0.085, 0.078, 0.07])
        else:
            f.worb("shoe-" + s, "foot-" + s, "sunflower", SHOE, (0.07, 0.1, m * 0.095), (0.16, 0.1, 0.1))
            f.own_orb("palm-" + s, "hand-" + s, "cream", SKIN, [0.07, 0, 0], [0.1, 0.1, 0.1])
    if d == 50:
        f.lump("jeans", "pelvis", "sky", DENIM, "y", [(0.7, -0.01, 0.05, 0.06), (0.712, -0.01, 0.09, 0.108), (0.74, -0.01, 0.124, 0.146), (0.79, -0.01, 0.142, 0.166), (0.85, -0.01, 0.147, 0.172), (0.92, -0.008, 0.136, 0.158), (0.975, -0.006, 0.12, 0.138), (1.008, -0.005, 0.092, 0.106), (1.022, -0.005, 0.05, 0.058)], exponent=2.3)
        f.lump("skirt", "pelvis", "grass", APRON, "y", [(0.5, 0.085, 0.05, 0.07), (0.513, 0.086, 0.085, 0.115), (0.55, 0.088, 0.106, 0.14), (0.64, 0.09, 0.113, 0.15), (0.78, 0.088, 0.112, 0.148), (0.9, 0.082, 0.106, 0.136), (0.985, 0.076, 0.09, 0.112), (1.012, 0.074, 0.05, 0.062)], exponent=2.3)
        f.lump("jumper", "torso", "cherry", KNIT, "y", [(0.965, -0.005, 0.045, 0.052), (0.977, -0.005, 0.08, 0.094), (1.004, -0.005, 0.112, 0.13), (1.05, -0.006, 0.13, 0.148), (1.11, -0.008, 0.137, 0.156), (1.17, -0.01, 0.134, 0.152), (1.24, -0.012, 0.124, 0.14), (1.31, -0.014, 0.11, 0.122), (1.37, -0.015, 0.088, 0.096), (1.41, -0.015, 0.054, 0.062)])
        f.lump("bib", "torso", "grass", APRON, "y", [(1.0, 0.075, 0.06, 0.07), (1.02, 0.078, 0.09, 0.105), (1.08, 0.08, 0.1, 0.118), (1.18, 0.074, 0.1, 0.118), (1.27, 0.064, 0.096, 0.108), (1.32, 0.058, 0.08, 0.09), (1.345, 0.055, 0.05, 0.056)], exponent=2.3)
        f.worb("pocket", "torso", "cream", APRON, (0.168, 1.16, 0), (0.016, 0.045, 0.06), role="detail")
        f.lump("head", "head", "cream", SKIN, "y", [(1.22, 0.0, 0.06, 0.072), (1.233, 0.0, 0.108, 0.13), (1.259, 0.001, 0.145, 0.174), (1.299, 0.002, 0.172, 0.206), (1.359, 0.005, 0.19, 0.234), (1.429, 0.006, 0.199, 0.247), (1.499, 0.006, 0.197, 0.245), (1.564, 0.006, 0.186, 0.228), (1.619, 0.004, 0.166, 0.198), (1.659, 0.005, 0.134, 0.16), (1.685, 0.005, 0.098, 0.116), (1.699, 0.005, 0.055, 0.064)])
        f.lump("hair", "head", "shade", HAIR, "y", [(1.585, -0.004, 0.186, 0.243), (1.6, -0.004, 0.192, 0.25), (1.635, -0.006, 0.182, 0.232), (1.675, -0.01, 0.154, 0.19), (1.705, -0.014, 0.116, 0.138), (1.724, -0.016, 0.06, 0.07)])
        f.worb("nape", "head", "shade", HAIR, (-0.114, 1.5, 0), (0.08, 0.13, 0.2))
        f.worb("bun", "hair-bun", "shade", HAIR, (-0.112, 1.705, 0), (0.07, 0.07, 0.07))
        for s, m in (("l", 1), ("r", -1)):
            f.worb("eye-" + s, "head", "ink", SKIN, (0.19, 1.484, m * 0.08), (0.014, 0.048, 0.024), role="detail", turn=(Y, m * -22), views="f")
        f.ell("e", "eye-r", "head", "ink", 0.138, 1.484, 0.02, 0.046, role="detail")
        f.worb("nose", "head", "cherry", SKIN, (0.204, 1.407, 0), (0.036, 0.036, 0.042))
        f.rope("smile", "head", "ink", SKIN, [(0.166, 1.359, -0.116, 0.007, 0.006), (0.169, 1.345, -0.1, 0.014, 0.01), (0.172, 1.318, -0.06, 0.02, 0.013), (0.176, 1.305, 0.0, 0.023, 0.014), (0.172, 1.318, 0.06, 0.02, 0.013), (0.169, 1.345, 0.1, 0.014, 0.01), (0.166, 1.359, 0.116, 0.007, 0.006)], role="detail", views="f")
        f.blob("e", "smile", "head", "ink", [(0.06, 1.351), (0.115, 1.329), (0.17, 1.349), (0.138, 1.299), (0.09, 1.305)], role="detail")
        f.own_lump("cup", "cup", "cherry", CHINA, [(0.0, 0, 0.03, 0.03), (0.01, 0, 0.045, 0.045), (0.035, 0, 0.056, 0.056), (0.062, 0, 0.061, 0.061), (0.074, 0, 0.058, 0.058)])
        f.own_orb("coffee", "cup", "shade", CHINA, [0.072, 0, 0], [0.014, 0.047, 0.047], role="detail")
        f.own_orb("cup-handle", "cup", "cherry", CHINA, [0.04, 0.07, 0], [0.024, 0.022, 0.014])
        f.own_lump("jug", "milk-jug", "sky", STEEL, [(0.0, 0, 0.034, 0.034), (0.012, 0, 0.05, 0.05), (0.05, 0, 0.057, 0.057), (0.095, 0, 0.05, 0.05), (0.125, 0, 0.048, 0.048), (0.136, 0, 0.036, 0.036)])
        f.own_orb("spout", "milk-jug", "sky", STEEL, [0.118, 0.052, 0], [0.022, 0.026, 0.022])
        f.own_pill("jug-handle", "milk-jug", "sky", STEEL, [0.03, -0.068, 0], [0.1, -0.068, 0], 0.016)
        f.own_orb("milk", "milk-jug", "cream", STEEL, [0.132, 0, 0], [0.012, 0.034, 0.034], role="detail")
    elif d == 100:
        f.lump("jeans", "pelvis", "sky", DENIM, "y", [(0.701, -0.01, 0.056, 0.066), (0.722, -0.01, 0.106, 0.126), (0.77, -0.01, 0.138, 0.162), (0.85, -0.01, 0.147, 0.172), (0.94, -0.007, 0.132, 0.152), (0.995, -0.005, 0.104, 0.12), (1.021, -0.005, 0.056, 0.064)], exponent=2.3)
        f.lump("skirt", "pelvis", "grass", APRON, "y", [(0.501, 0.085, 0.056, 0.076), (0.522, 0.087, 0.094, 0.126), (0.58, 0.089, 0.11, 0.146), (0.72, 0.09, 0.113, 0.15), (0.9, 0.082, 0.106, 0.136), (0.985, 0.076, 0.088, 0.11), (1.011, 0.074, 0.052, 0.064)], exponent=2.3)
        f.lump("jumper", "torso", "cherry", KNIT, "y", [(0.966, -0.005, 0.052, 0.06), (0.99, -0.005, 0.1, 0.116), (1.04, -0.006, 0.128, 0.146), (1.12, -0.008, 0.137, 0.156), (1.24, -0.012, 0.124, 0.14), (1.34, -0.015, 0.1, 0.11), (1.408, -0.015, 0.055, 0.062)])
        f.lump("bib", "torso", "grass", APRON, "y", [(1.001, 0.075, 0.056, 0.066), (1.024, 0.078, 0.09, 0.106), (1.09, 0.08, 0.1, 0.118), (1.21, 0.071, 0.099, 0.115), (1.3, 0.061, 0.086, 0.096), (1.344, 0.055, 0.052, 0.058)], exponent=2.3)
        f.lump("head", "head", "cream", SKIN, "y", [(1.221, 0.0, 0.064, 0.078), (1.242, 0.0, 0.126, 0.152), (1.29, 0.002, 0.168, 0.202), (1.37, 0.005, 0.193, 0.238), (1.46, 0.006, 0.2, 0.247), (1.56, 0.006, 0.187, 0.229), (1.635, 0.005, 0.154, 0.184), (1.698, 0.005, 0.064, 0.074)])
        f.lump("hair", "head", "shade", HAIR, "y", [(1.588, -0.004, 0.188, 0.245), (1.63, -0.006, 0.186, 0.236), (1.69, -0.012, 0.14, 0.168), (1.724, -0.016, 0.06, 0.07)])
        f.worb("nape", "head", "shade", HAIR, (-0.114, 1.5, 0), (0.08, 0.13, 0.2))
        f.worb("bun", "hair-bun", "shade", HAIR, (-0.112, 1.705, 0), (0.07, 0.07, 0.07))
        for s, m in (("l", 1), ("r", -1)):
            f.worb("eye-" + s, "head", "ink", SKIN, (0.188, 1.484, m * 0.082), (0.02, 0.05, 0.027), role="detail", turn=(Y, m * -22), views="f")
        f.ell("e", "eye-r", "head", "ink", 0.138, 1.484, 0.024, 0.05, role="detail")
        f.worb("nose", "head", "cherry", SKIN, (0.205, 1.405, 0), (0.042, 0.042, 0.046))
        f.rope("smile", "head", "ink", SKIN, [(0.165, 1.352, -0.105, 0.012, 0.01), (0.172, 1.318, -0.058, 0.026, 0.017), (0.177, 1.303, 0.0, 0.03, 0.019), (0.172, 1.318, 0.058, 0.026, 0.017), (0.165, 1.352, 0.105, 0.012, 0.01)], role="detail", views="f")
        f.blob("e", "smile", "head", "ink", [(0.058, 1.356), (0.115, 1.33), (0.172, 1.352), (0.14, 1.292), (0.088, 1.298)], role="detail")
        f.own_lump("cup", "cup", "cherry", CHINA, [(0.0, 0, 0.034, 0.034), (0.02, 0, 0.052, 0.052), (0.06, 0, 0.062, 0.062), (0.076, 0, 0.056, 0.056)])
        f.own_orb("coffee", "cup", "shade", CHINA, [0.074, 0, 0], [0.02, 0.046, 0.046], role="detail")
        f.own_lump("jug", "milk-jug", "sky", STEEL, [(0.0, 0, 0.036, 0.036), (0.03, 0, 0.058, 0.058), (0.1, 0, 0.052, 0.052), (0.136, 0, 0.04, 0.04)])
        f.own_orb("spout", "milk-jug", "sky", STEEL, [0.116, 0.054, 0], [0.03, 0.03, 0.03])
    else:
        f.worb("jeans", "pelvis", "sky", DENIM, (-0.01, 0.86, 0), (0.147, 0.165, 0.172))
        f.worb("jumper", "torso", "cherry", KNIT, (-0.008, 1.185, 0), (0.137, 0.225, 0.156))
        f.worb("head", "head", "cream", SKIN, (0.005, 1.46, 0), (0.2, 0.24, 0.247))
        f.worb("hair", "head", "shade", HAIR, (-0.006, 1.632, 0), (0.188, 0.098, 0.245))
        if d == 200:
            f.worb("skirt", "pelvis", "grass", APRON, (0.088, 0.755, 0), (0.113, 0.255, 0.15))
            f.worb("bib", "torso", "grass", APRON, (0.07, 1.17, 0), (0.1, 0.17, 0.115))
            f.worb("bun", "hair-bun", "shade", HAIR, (-0.112, 1.708, 0), (0.075, 0.075, 0.075))
            for s, m in (("l", 1), ("r", -1)):
                f.worb("eye-" + s, "head", "ink", SKIN, (0.186, 1.484, m * 0.085), (0.022, 0.042, 0.032), role="detail", turn=(Y, m * -22), views="f")
            f.ell("e", "eye-r", "head", "ink", 0.138, 1.484, 0.032, 0.042, role="detail")
            f.worb("nose", "head", "cherry", SKIN, (0.2, 1.4, 0), (0.06, 0.06, 0.06))
            f.own_orb("cup", "cup", "cherry", CHINA, [0.04, 0, 0], [0.06, 0.075, 0.075])
            f.own_orb("jug", "milk-jug", "sky", STEEL, [0.065, 0, 0], [0.082, 0.072, 0.072])
        else:
            f.worb("skirt", "pelvis", "grass", APRON, (0.085, 0.76, 0), (0.12, 0.25, 0.155))
            f.worb("bun", "hair-bun", "shade", HAIR, (-0.118, 1.72, 0), (0.09, 0.09, 0.09))
            f.worb("nose", "head", "cherry", SKIN, (0.2, 1.4, 0), (0.07, 0.07, 0.07))
            f.own_orb("jug", "milk-jug", "sky", STEEL, [0.06, 0, 0], [0.1, 0.095, 0.095])
    hand = lambda s: ["cuff-" + s, "index-" + s, "middle-" + s, "little-" + s, "thumb-" + s, "palm-" + s]
    leg = lambda s: ["thigh-" + s, "shank-" + s, "shoe-" + s]
    cup, jug = ["cup", "coffee", "cup-handle"], ["jug-handle", "jug", "spout", "milk"]
    f.order("e", "arm-l", "forearm-l", *hand("l"), *cup, *leg("l"), *leg("r"), "skirt", "jeans", "bib", "jumper", "arm-r", "bun", "nape", "head", "eye-r", "smile", "nose", "hair", *jug, "forearm-r", *hand("r"))
    f.order("f", "thigh-l", "shank-l", "thigh-r", "shank-r", "shoe-l", "shoe-r", "jeans", "skirt", "bun", "nape", "jumper", "bib", "pocket", "arm-l", "arm-r", "head", "eye-l", "eye-r", "smile", "nose", "hair", "forearm-l", *hand("l"), *cup, "forearm-r", *hand("r"), *jug)
    f.order("p", "shoe-l", "shoe-r", "shank-l", "thigh-l", "shank-r", "thigh-r", "skirt", "jeans", *hand("l"), *cup, *hand("r"), *jug, "forearm-l", "forearm-r", "bib", "jumper", "arm-l", "arm-r", "nose", "nape", "head", "hair", "bun")
    return f


NOTES = text(
    "Drawn by hand as a rubber-hose character on the barista's own rig: a cream bobble head one third of the height under a cocoa hair cap with a bun, a cherry pear jumper, sky jeans, a grass apron of bib and skirt, ink hose limbs, cream mitten gloves and sunflower bump shoes; the cream cup and the sky milk jug ride on their own bones. Every part is one round body that stands in the drawing and in the model alike, so the three views agree in every pose.",
    "Von Hand als Gummischlauch-Figur auf dem Rig der Barista gezeichnet: ein cremefarbener Wackelkopf von einem Drittel der Höhe unter kakaobrauner Haarkappe mit Dutt, ein kirschroter Birnenpulli, himmelblaue Jeans, eine grasgrüne Schürze aus Latz und Rock, Tuscheschlauch-Glieder, cremefarbene Fäustlinge und gelbe Knubbelschuhe; die cremefarbene Tasse und das himmelblaue Milchkännchen sitzen auf ihren eigenen Knochen. Jedes Teil ist ein runder Körper, der in Zeichnung und Modell gleich steht, die drei Ansichten stimmen daher in jeder Pose überein.")
DECISIONS = {
    50: (
        {"essence": text("A bobble-headed barista pouring milk: the head with its bun is the figure, the apron says the trade, cup and jug are two fat toys in mitten gloves.", "Eine Barista mit Wackelkopf beim Milchgießen: der Kopf mit Dutt ist die Figur, die Schürze nennt den Beruf, Tasse und Kännchen sind zwei dicke Spielzeuge in Fäustlingen."),
         "proportions": text("Head 0.48 m of 1.73 m, 0.40 m deep and 0.49 m wide, hair cap to 1.72 m and a 0.14 m bun above it; jumper 0.31 m, jeans 0.34 m wide; the apron stands 0.05 m proud of the body; cup 0.12 m and jug 0.11 m across instead of 0.09 and 0.08 m. Shoulder, hip, hand and foot positions are those of the realistic barista.", "Kopf 0,48 m von 1,73 m, 0,40 m tief und 0,49 m breit, Haarkappe bis 1,72 m und ein 0,14-m-Dutt darüber; Pulli 0,31 m, Jeans 0,34 m breit; die Schürze steht 0,05 m vor dem Körper; Tasse 0,12 m und Kännchen 0,11 m dick statt 0,09 und 0,08 m. Schulter-, Hüft-, Hand- und Fußlage sind die der realistischen Barista."),
         "simplified": text("Limbs are uniform ink hoses, one per bone; each hand is a cuff, a palm, a thumb and three finger bumps on the hand bone; the face is two pie eyes, a ball nose and one smile; the apron is a bib blob and a skirt blob; cup and jug are turned blobs with a ball handle, a ball spout and a sausage handle.", "Glieder sind gleichmäßige Tuscheschläuche, einer je Knochen; jede Hand ist Bündchen, Handballen, Daumen und drei Fingerhöcker am Handknochen; das Gesicht sind zwei Pie-Augen, eine Kugelnase und ein Lächeln; die Schürze ist ein Latzklecks und ein Rockklecks; Tasse und Kännchen sind gedrehte Kleckse mit Kugelhenkel, Kugelschnaupe und Wursthenkel."),
         "omitted": text("Neck, ears, finger joints and the finger bones' own motion, apron straps and ties, seams, folds, laces, the latte art and every hatch.", "Hals, Ohren, Fingergelenke und die Eigenbewegung der Fingerknochen, Schürzenbänder, Nähte, Falten, Schnürsenkel, die Latte-Art und jede Schraffur.")},
        {"essence": text("A bobble head on a pear in an apron: every solid is a ball, a hose or a stack of round sections.", "Ein Wackelkopf auf einer Birne mit Schürze: jeder Körper ist eine Kugel, ein Schlauch oder ein Stapel runder Schnitte."),
         "proportions": text("Head a stack of twelve sections 0.48 m high, hair a dome of six sections that overhangs it like a mushroom cap, bun a 0.14 m ball on the bun bone; bib and skirt are stacks set 0.08 m ahead of the body axis.", "Kopf ein Stapel aus zwölf Schnitten von 0,48 m Höhe, Haar eine Kuppel aus sechs Schnitten, die wie ein Pilzhut übersteht, Dutt eine 0,14-m-Kugel am Duttknochen; Latz und Rock sind Stapel 0,08 m vor der Körperachse."),
         "simplified": text("One ink capsule per limb bone; glove of cuff ball, palm ball, thumb and three finger capsules; shoe one stack of eight sections on the foot bone; cup and jug stacks along their bones.", "Eine Tuschekapsel je Gliedknochen; Handschuh aus Bündchenkugel, Ballenkugel, Daumen und drei Fingerkapseln; Schuh ein Stapel aus acht Schnitten am Fußknochen; Tasse und Kännchen Stapel entlang ihrer Knochen."),
         "omitted": text("Neck, ears, finger joints, straps, seams, folds and the hollow of cup and jug.", "Hals, Ohren, Fingergelenke, Bänder, Nähte, Falten und die Höhlung von Tasse und Kännchen.")}),
    100: (
        {"essence": text("The toy barista: bobble head with bun, apron, mittens holding a cup and a jug.", "Die Spielzeug-Barista: Wackelkopf mit Dutt, Schürze, Fäustlinge mit Tasse und Kännchen."),
         "proportions": text("Head, hair and bun keep their 1:50 size; nose swollen to 0.09 m, eyes to 0.05 m across, the smile is 0.06 m thick; hoses keep their radius.", "Kopf, Haar und Dutt behalten ihre 1:50-Größe; Nase auf 0,09 m, Augen auf 0,05 m Breite geschwollen, das Lächeln ist 0,06 m dick; Schläuche behalten ihren Radius."),
         "simplified": text("Cuff and fingers merged into one mitten with a thumb; blobs with six to eight sections; the jug keeps a swollen spout.", "Bündchen und Finger zu einem Fäustling mit Daumen verschmolzen; Kleckse mit sechs bis acht Schnitten; das Kännchen behält eine geschwollene Schnaupe."),
         "omitted": text("Apron pocket, cup handle, jug handle and the milk.", "Schürzentasche, Tassenhenkel, Kännchenhenkel und die Milch.")},
        {"essence": text("The toy body: stacks of four to eight sections, mittens, blob shoes.", "Der Spielzeugkörper: Stapel aus vier bis acht Schnitten, Fäustlinge, Klecksschuhe."),
         "proportions": text("As the drawing: big top unchanged, face marks swollen to the 0.4 mm contour.", "Wie die Zeichnung: großer Kopf unverändert, Gesichtsmarken auf die 0,4-mm-Kontur geschwollen."),
         "simplified": text("Mitten as one stack and a thumb capsule; shoe a stack of six sections; cup and jug stacks of four.", "Fäustling als ein Stapel und eine Daumenkapsel; Schuh ein Stapel aus sechs Schnitten; Tasse und Kännchen Stapel aus vier."),
         "omitted": text("Pocket, handles, milk.", "Tasche, Henkel, Milch.")}),
    200: (
        {"essence": text("The pictogram barista: balls on hoses, a green apron, a cup ball and a jug ball.", "Die Piktogramm-Barista: Kugeln auf Schläuchen, grüne Schürze, Tassenkugel und Kännchenkugel."),
         "proportions": text("Hoses 1.2 times thicker; nose swollen to 0.12 m, eye dots to 0.06 m; hands 0.15 m balls, cup and jug 0.15 m.", "Schläuche 1,2-mal dicker; Nase auf 0,12 m, Augenpunkte auf 0,06 m geschwollen; Hände 0,15-m-Kugeln, Tasse und Kännchen 0,15 m."),
         "simplified": text("Every blob is one ball; hand one ball; shoe one ball; nape merged into the hair cap.", "Jeder Klecks ist eine Kugel; Hand eine Kugel; Schuh eine Kugel; Nacken in die Haarkappe verschmolzen."),
         "omitted": text("Smile, thumbs, coffee and spout.", "Lächeln, Daumen, Kaffee und Schnaupe.")},
        {"essence": text("The pictogram body: ellipsoids and capsules only.", "Der Piktogrammkörper: nur Ellipsoide und Kapseln."),
         "proportions": text("As the drawing; every ball is typed once and stands in body and views.", "Wie die Zeichnung; jede Kugel ist einmal gesetzt und steht in Körper und Ansichten."),
         "simplified": text("Head, hair, jumper, jeans, bib and skirt one ellipsoid each.", "Kopf, Haar, Pulli, Jeans, Latz und Rock je ein Ellipsoid."),
         "omitted": text("Smile, thumbs, coffee, spout.", "Lächeln, Daumen, Kaffee, Schnaupe.")}),
    500: (
        {"essence": text("The confetti barista: a big cream head with a bun over red, green and blue balls on fat ink hoses.", "Die Konfetti-Barista: ein großer cremefarbener Kopf mit Dutt über roten, grünen und blauen Kugeln auf dicken Tuscheschläuchen."),
         "proportions": text("Hoses 1.5 times thicker; hands and shoes swollen to 0.2 m, nose to 0.14 m, bun to 0.18 m, jug to 0.19 m.", "Schläuche 1,5-mal dicker; Hände und Schuhe auf 0,2 m, Nase auf 0,14 m, Dutt auf 0,18 m, Kännchen auf 0,19 m geschwollen."),
         "simplified": text("The cup merged into the left hand ball; the apron is its skirt ball alone.", "Die Tasse ist in die linke Handkugel verschmolzen; die Schürze ist nur noch ihre Rockkugel."),
         "omitted": text("Eyes, bib and everything smaller.", "Augen, Latz und alles Kleinere.")},
        {"essence": text("The confetti body: eighteen balls and capsules.", "Der Konfettikörper: achtzehn Kugeln und Kapseln."),
         "proportions": text("As the drawing.", "Wie die Zeichnung."),
         "simplified": text("Cup merged into the hand, apron one ball.", "Tasse in die Hand verschmolzen, Schürze eine Kugel."),
         "omitted": text("Eyes, bib.", "Augen, Latz.")}),
}

for scale in [int(a) for a in sys.argv[1:]] or [50, 100, 200, 500]:
    build(scale).write(*DECISIONS[scale], notes=NOTES)
