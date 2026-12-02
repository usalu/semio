"""🛴 Goofy child on a kick scooter at 1:50, 1:100, 1:200 and 1:500: every number below is placed by hand in standing rest-pose metres (ahead, up, left) or in the frame of a bone.

Usage: python3 child-on-kick-scooter.py [scale…]
See ./b_more.py, ./board.py and ../🎚️goofy-scale-rules.md
"""
import sys

from b_more import Y, Fig, text

SLUG = "👤️humans/child-on-kick-scooter"
SKIN, HAIR, HELMET, JACKET, KNIT, SHOE, PACK, DECK, STEM, GRIP, WHEEL = "skin-child", "hair-blond", "helmet-eps", "zip-jacket", "leggings-knit", "sneaker-textile", "nylon-backpack", "alu-deck", "alu-stem", "rubber-grip", "pu-wheel"
ARM = {50: 0.024, 100: 0.024, 200: 0.029, 500: 0.036}
LEG = {50: 0.027, 100: 0.027, 200: 0.032, 500: 0.04}
STEM_R = {50: 0.02, 100: 0.02, 200: 0.024, 500: 0.03}
BAR_R = {50: 0.018, 100: 0.018, 200: 0.022, 500: 0.027}


def build(d):
    f = Fig(SLUG, d, pen=0.04 if d == 500 else None)
    for s, m in (("l", 1), ("r", -1)):
        f.limb("thigh-" + s, "thigh-" + s, "ink", KNIT, 0.015, 0.302, LEG[d])
        f.limb("shank-" + s, "shank-" + s, "ink", KNIT, 0.0, 0.28, LEG[d])
        f.limb("arm-" + s, "arm-" + s, "ink", JACKET, 0.0, 0.2286, ARM[d])
        f.limb("forearm-" + s, "forearm-" + s, "ink", JACKET, 0.0, 0.1794, ARM[d])
        if d == 50:
            f.lump("shoe-" + s, "foot-" + s, "sunflower", SHOE, "x", [(-0.07, 0.04, 0.026, 0.03), (-0.055, 0.048, 0.046, 0.046), (-0.015, 0.054, 0.054, 0.052), (0.045, 0.057, 0.057, 0.055), (0.105, 0.054, 0.054, 0.062), (0.16, 0.046, 0.046, 0.06), (0.19, 0.034, 0.032, 0.044), (0.2, 0.024, 0.018, 0.024)], cz=m * 0.07)
            f.own_orb("cuff-" + s, "hand-" + s, "cream", SKIN, [0.0, 0, 0], [0.02, 0.042, 0.042])
            f.own_orb("palm-" + s, "hand-" + s, "cream", SKIN, [0.064, 0, 0], [0.06, 0.06, 0.046])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", SKIN, [0.036, 0.045, 0], [0.07, 0.098, 0], 0.024)
            for name, v in (("index", 0.043), ("middle", 0.0), ("little", -0.043)):
                f.own_pill(name + "-" + s, "hand-" + s, "cream", SKIN, [0.1, v, 0], [0.148, v * 1.08, 0], 0.025)
            f.worb("grip-" + s, "frame", "cherry", GRIP, (0.2956, 0.78, m * 0.16), (0.03, 0.03, 0.045))
            f.worb("cheek-" + s, "head", "cherry", SKIN, (0.112, 1.0, m * 0.15), (0.02, 0.028, 0.03), role="detail", views="f")
        elif d == 100:
            f.lump("shoe-" + s, "foot-" + s, "sunflower", SHOE, "x", [(-0.07, 0.04, 0.026, 0.03), (-0.052, 0.05, 0.048, 0.048), (0.0, 0.056, 0.056, 0.053), (0.095, 0.055, 0.055, 0.062), (0.165, 0.045, 0.045, 0.058), (0.2, 0.026, 0.02, 0.028)], cz=m * 0.07)
            f.own_lump("palm-" + s, "hand-" + s, "cream", SKIN, [(-0.012, 0, 0.024, 0.022), (0.0, 0, 0.042, 0.035), (0.028, 0, 0.056, 0.045), (0.076, 0, 0.063, 0.049), (0.12, 0, 0.058, 0.046), (0.144, 0, 0.043, 0.036), (0.156, 0, 0.024, 0.022)])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", SKIN, [0.04, 0.05, 0], [0.072, 0.1, 0], 0.026)
            f.worb("grip-" + s, "frame", "cherry", GRIP, (0.2956, 0.78, m * 0.16), (0.04, 0.04, 0.05))
        elif d == 200:
            f.worb("shoe-" + s, "foot-" + s, "sunflower", SHOE, (0.06, 0.066, m * 0.07), (0.135, 0.066, 0.068))
            f.own_orb("palm-" + s, "hand-" + s, "cream", SKIN, [0.065, 0, 0], [0.078, 0.072, 0.066])
            f.worb("grip-" + s, "frame", "cherry", GRIP, (0.2956, 0.78, m * 0.15), (0.06, 0.06, 0.06))
        else:
            f.worb("shoe-" + s, "foot-" + s, "sunflower", SHOE, (0.05, 0.1, m * 0.08), (0.14, 0.1, 0.1))
            f.own_orb("palm-" + s, "hand-" + s, "cream", SKIN, [0.06, 0, 0], [0.1, 0.1, 0.1])
    f.wpill("stem", "frame", "ink", STEM, (0.412, 0.11, 0), (0.297, 0.772, 0), STEM_R[d])
    f.wpill("bar", "frame", "ink", STEM, (0.2956, 0.78, -0.165), (0.2956, 0.78, 0.165), BAR_R[d])
    if d == 50:
        f.lump("shorts", "pelvis", "cherry", KNIT, "y", [(0.5, 0.0, 0.04, 0.05), (0.511, 0.0, 0.074, 0.09), (0.535, 0.0, 0.1, 0.12), (0.575, 0.0, 0.114, 0.138), (0.625, 0.0, 0.118, 0.142), (0.675, 0.0, 0.11, 0.13), (0.715, 0.0, 0.092, 0.106), (0.74, 0.0, 0.066, 0.074), (0.752, 0.0, 0.04, 0.046)], exponent=2.3)
        f.lump("jacket", "torso", "grass", JACKET, "y", [(0.69, 0.0, 0.04, 0.048), (0.702, 0.0, 0.072, 0.086), (0.725, 0.0, 0.098, 0.116), (0.765, 0.0, 0.112, 0.134), (0.82, 0.0, 0.118, 0.14), (0.88, 0.0, 0.114, 0.134), (0.94, 0.0, 0.104, 0.12), (1.0, 0.0, 0.09, 0.102), (1.045, 0.0, 0.07, 0.078), (1.068, 0.0, 0.044, 0.05)])
        f.worb("button-top", "torso", "sunflower", JACKET, (0.112, 0.9, 0), (0.014, 0.027, 0.027), role="detail", views="f")
        f.worb("button-low", "torso", "sunflower", JACKET, (0.116, 0.81, 0), (0.014, 0.027, 0.027), role="detail", views="f")
        f.worb("pack", "torso", "sky", PACK, (-0.165, 0.9, 0), (0.095, 0.15, 0.125))
        f.lump("head", "head", "cream", SKIN, "y", [(0.912, 0.0, 0.054, 0.064), (0.924, 0.0, 0.096, 0.114), (0.946, 0.0, 0.128, 0.152), (0.98, 0.0, 0.152, 0.182), (1.03, 0.0, 0.168, 0.205), (1.09, 0.0, 0.175, 0.215), (1.15, 0.0, 0.173, 0.213), (1.205, 0.0, 0.163, 0.198), (1.25, 0.0, 0.145, 0.172), (1.282, 0.0, 0.118, 0.14), (1.302, 0.0, 0.086, 0.1), (1.312, 0.0, 0.048, 0.056)])
        f.lump("helmet", "head", "cherry", HELMET, "y", [(1.16, -0.004, 0.184, 0.224), (1.175, -0.004, 0.192, 0.232), (1.215, -0.005, 0.186, 0.224), (1.262, -0.007, 0.164, 0.194), (1.303, -0.009, 0.126, 0.148), (1.333, -0.011, 0.076, 0.09), (1.345, -0.011, 0.034, 0.04)])
        f.worb("pony", "head", "sunflower", HAIR, (-0.19, 1.03, 0), (0.07, 0.1, 0.065))
        for s, m in (("l", 1), ("r", -1)):
            f.worb("eye-" + s, "head", "ink", SKIN, (0.165, 1.105, m * 0.072), (0.013, 0.045, 0.022), role="detail", turn=(Y, m * -22), views="f")
        f.ell("e", "eye-r", "head", "ink", 0.118, 1.105, 0.019, 0.043, role="detail")
        f.worb("nose", "head", "cherry", SKIN, (0.178, 1.035, 0), (0.033, 0.033, 0.038))
        f.rope("smile", "head", "ink", SKIN, [(0.14, 0.995, -0.1, 0.006, 0.005), (0.143, 0.983, -0.086, 0.012, 0.009), (0.146, 0.96, -0.052, 0.018, 0.012), (0.15, 0.948, 0.0, 0.021, 0.013), (0.146, 0.96, 0.052, 0.018, 0.012), (0.143, 0.983, 0.086, 0.012, 0.009), (0.14, 0.995, 0.1, 0.006, 0.005)], role="detail", views="f")
        f.blob("e", "smile", "head", "ink", [(0.05, 0.99), (0.098, 0.971), (0.146, 0.988), (0.118, 0.945), (0.076, 0.95)], role="detail")
        f.lump("deck", "frame", "sky", DECK, "x", [(-0.075, 0.085, 0.02, 0.03), (-0.055, 0.085, 0.034, 0.055), (0.0, 0.085, 0.038, 0.066), (0.2, 0.085, 0.038, 0.066), (0.265, 0.085, 0.034, 0.055), (0.285, 0.085, 0.02, 0.03)], exponent=2.5)
        f.rope("neck", "frame", "sky", DECK, [(0.25, 0.088, 0, 0.03, 0.03), (0.31, 0.105, 0, 0.028, 0.028), (0.36, 0.14, 0, 0.027, 0.027), (0.395, 0.185, 0, 0.027, 0.027)], sagittal=True)
        for name, x in (("rear", -0.14), ("front", 0.42)):
            f.worb("tyre-" + name, "wheel-" + name, "ink", WHEEL, (x, 0.0775, 0), (0.0775, 0.0775, 0.032))
            f.worb("hub-" + name, "wheel-" + name, "sunflower", WHEEL, (x, 0.0775, 0), (0.034, 0.034, 0.038))
    elif d == 100:
        f.lump("shorts", "pelvis", "cherry", KNIT, "y", [(0.501, 0.0, 0.046, 0.056), (0.52, 0.0, 0.088, 0.106), (0.565, 0.0, 0.112, 0.136), (0.625, 0.0, 0.118, 0.142), (0.69, 0.0, 0.104, 0.122), (0.735, 0.0, 0.072, 0.082), (0.751, 0.0, 0.042, 0.048)], exponent=2.3)
        f.lump("jacket", "torso", "grass", JACKET, "y", [(0.691, 0.0, 0.044, 0.052), (0.712, 0.0, 0.086, 0.102), (0.76, 0.0, 0.111, 0.133), (0.83, 0.0, 0.118, 0.14), (0.93, 0.0, 0.106, 0.122), (1.02, 0.0, 0.082, 0.092), (1.067, 0.0, 0.046, 0.052)])
        f.worb("pack", "torso", "sky", PACK, (-0.165, 0.9, 0), (0.095, 0.15, 0.125))
        f.lump("head", "head", "cream", SKIN, "y", [(0.913, 0.0, 0.058, 0.07), (0.93, 0.0, 0.11, 0.132), (0.972, 0.0, 0.148, 0.178), (1.04, 0.0, 0.17, 0.208), (1.11, 0.0, 0.175, 0.215), (1.2, 0.0, 0.164, 0.2), (1.265, 0.0, 0.134, 0.16), (1.311, 0.0, 0.056, 0.064)])
        f.lump("helmet", "head", "cherry", HELMET, "y", [(1.158, -0.004, 0.182, 0.222), (1.178, -0.004, 0.192, 0.232), (1.235, -0.006, 0.18, 0.214), (1.295, -0.009, 0.136, 0.16), (1.334, -0.011, 0.076, 0.09), (1.345, -0.011, 0.036, 0.042)])
        f.worb("pony", "head", "sunflower", HAIR, (-0.19, 1.03, 0), (0.07, 0.1, 0.065))
        for s, m in (("l", 1), ("r", -1)):
            f.worb("eye-" + s, "head", "ink", SKIN, (0.163, 1.105, m * 0.074), (0.019, 0.047, 0.026), role="detail", turn=(Y, m * -22), views="f")
        f.ell("e", "eye-r", "head", "ink", 0.118, 1.105, 0.023, 0.047, role="detail")
        f.worb("nose", "head", "cherry", SKIN, (0.178, 1.033, 0), (0.04, 0.04, 0.043))
        f.rope("smile", "head", "ink", SKIN, [(0.14, 0.99, -0.09, 0.011, 0.009), (0.146, 0.96, -0.05, 0.025, 0.016), (0.151, 0.947, 0.0, 0.029, 0.018), (0.146, 0.96, 0.05, 0.025, 0.016), (0.14, 0.99, 0.09, 0.011, 0.009)], role="detail", views="f")
        f.blob("e", "smile", "head", "ink", [(0.048, 0.994), (0.098, 0.972), (0.148, 0.992), (0.12, 0.938), (0.074, 0.944)], role="detail")
        f.lump("deck", "frame", "sky", DECK, "x", [(-0.076, 0.085, 0.022, 0.032), (-0.05, 0.085, 0.038, 0.06), (0.1, 0.085, 0.04, 0.068), (0.262, 0.085, 0.038, 0.058), (0.3, 0.09, 0.022, 0.03)], exponent=2.5)
        for name, x in (("rear", -0.14), ("front", 0.42)):
            f.worb("tyre-" + name, "wheel-" + name, "ink", WHEEL, (x, 0.0775, 0), (0.0775, 0.0775, 0.034))
            f.worb("hub-" + name, "wheel-" + name, "sunflower", WHEEL, (x, 0.0775, 0), (0.04, 0.04, 0.042))
    else:
        f.worb("shorts", "pelvis", "cherry", KNIT, (0.0, 0.625, 0), (0.118, 0.128, 0.142))
        f.worb("jacket", "torso", "grass", JACKET, (0.0, 0.875, 0), (0.118, 0.195, 0.14))
        f.worb("head", "head", "cream", SKIN, (0.0, 1.11, 0), (0.175, 0.2, 0.215))
        if d == 200:
            f.worb("pack", "torso", "sky", PACK, (-0.165, 0.9, 0), (0.095, 0.15, 0.125))
            f.worb("helmet", "head", "cherry", HELMET, (-0.004, 1.25, 0), (0.19, 0.1, 0.23))
            f.worb("pony", "head", "sunflower", HAIR, (-0.19, 1.03, 0), (0.07, 0.1, 0.07))
            for s, m in (("l", 1), ("r", -1)):
                f.worb("eye-" + s, "head", "ink", SKIN, (0.16, 1.105, m * 0.076), (0.021, 0.04, 0.03), role="detail", turn=(Y, m * -22), views="f")
            f.ell("e", "eye-r", "head", "ink", 0.112, 1.105, 0.03, 0.04, role="detail")
            f.worb("nose", "head", "cherry", SKIN, (0.166, 1.03, 0), (0.06, 0.06, 0.06))
            f.worb("deck", "frame", "sky", DECK, (0.105, 0.085, 0), (0.19, 0.06, 0.07))
            for name, x in (("rear", -0.14), ("front", 0.42)):
                f.worb("tyre-" + name, "wheel-" + name, "ink", WHEEL, (x, 0.08, 0), (0.08, 0.08, 0.04))
        else:
            f.worb("pack", "torso", "sky", PACK, (-0.165, 0.9, 0), (0.1, 0.15, 0.125))
            f.worb("helmet", "head", "cherry", HELMET, (-0.004, 1.24, 0), (0.19, 0.11, 0.23))
            f.worb("pony", "head", "sunflower", HAIR, (-0.2, 1.03, 0), (0.1, 0.11, 0.1))
            f.worb("nose", "head", "cherry", SKIN, (0.165, 1.03, 0), (0.07, 0.07, 0.07))
            f.worb("deck", "frame", "sky", DECK, (0.105, 0.08, 0), (0.2, 0.075, 0.1))
            for name, x in (("rear", -0.14), ("front", 0.42)):
                f.worb("tyre-" + name, "wheel-" + name, "ink", WHEEL, (x, 0.085, 0), (0.085, 0.085, 0.05))
    hand = lambda s: ["cuff-" + s, "index-" + s, "middle-" + s, "little-" + s, "thumb-" + s, "palm-" + s]
    leg = lambda s: ["thigh-" + s, "shank-" + s, "shoe-" + s]
    wheels = ["tyre-rear", "hub-rear", "tyre-front", "hub-front"]
    f.order("e", "arm-l", "forearm-l", "grip-l", *hand("l"), *leg("l"), *wheels, "deck", "neck", "stem", "bar", *leg("r"), "pack", "shorts", "jacket", "arm-r", "pony", "head", "eye-r", "smile", "nose", "helmet", "grip-r", "forearm-r", *hand("r"))
    f.order("f", "tyre-rear", "hub-rear", "deck", "pack", "pony", "thigh-l", "shank-l", "thigh-r", "shank-r", "shoe-l", "shoe-r", "shorts", "jacket", "button-top", "button-low", "arm-l", "arm-r", "head", "cheek-l", "cheek-r", "eye-l", "eye-r", "smile", "nose", "helmet", "tyre-front", "hub-front", "neck", "stem", "bar", "grip-l", "grip-r", "forearm-l", *hand("l"), "forearm-r", *hand("r"))
    f.order("p", *wheels, "deck", "neck", "shoe-l", "shoe-r", "shank-l", "thigh-l", "shank-r", "thigh-r", "shorts", "stem", *hand("l"), *hand("r"), "forearm-l", "forearm-r", "bar", "grip-l", "grip-r", "pack", "jacket", "arm-l", "arm-r", "pony", "nose", "head", "helmet")
    return f


NOTES = text(
    "Drawn by hand as a rubber-hose character on the child's own rig: a cream bobble head one third of the height with blush cheeks under a cherry helmet, a sunflower ponytail, a grass pear jacket with two buttons, a sky backpack, cherry shorts, ink hose limbs, cream mitten gloves and sunflower bump shoes, on a scooter with a sky sausage deck, an ink hose stem and handlebar with cherry grips and two ink doughnut wheels with sunflower hubs on the wheel bones. Every part is one round body that stands in the drawing and in the model alike, so the three views agree in every pose.",
    "Von Hand als Gummischlauch-Figur auf dem Rig des Kindes gezeichnet: ein cremefarbener Wackelkopf von einem Drittel der Höhe mit roten Bäckchen unter kirschrotem Helm, ein gelber Pferdeschwanz, eine grasgrüne Birnenjacke mit zwei Knöpfen, ein himmelblauer Rucksack, kirschrote Shorts, Tuscheschlauch-Glieder, cremefarbene Fäustlinge und gelbe Knubbelschuhe, auf einem Roller mit himmelblauem Wurst-Trittbrett, Tuscheschlauch-Lenkstange und -Lenker mit kirschroten Griffen und zwei Tusche-Donut-Rädern mit gelben Naben an den Radknochen. Jedes Teil ist ein runder Körper, der in Zeichnung und Modell gleich steht, die drei Ansichten stimmen daher in jeder Pose überein.")
DECISIONS = {
    50: (
        {"essence": text("A helmeted bobble-headed kid gliding on a toy scooter: the head and helmet are the figure, the scooter is three hoses and two doughnuts.", "Ein Kind mit Helm und Wackelkopf, das auf einem Spielzeugroller gleitet: Kopf und Helm sind die Figur, der Roller sind drei Schläuche und zwei Donuts."),
         "proportions": text("Head 0.40 m of 1.34 m, 0.35 m deep and 0.43 m wide, the helmet a dome to 1.345 m that overhangs the brow; jacket 0.28 m and shorts 0.28 m wide; gloves 0.12 m mittens on 0.05 m hoses; wheels 0.155 m instead of 0.145 m with 0.07 m hubs, deck 0.076 m thick instead of 0.028 m, stem 0.04 m instead of 0.03 m. Hand, foot, handlebar and axle positions are those of the realistic asset.", "Kopf 0,40 m von 1,34 m, 0,35 m tief und 0,43 m breit, der Helm eine Kuppel bis 1,345 m, die über die Stirn ragt; Jacke 0,28 m und Shorts 0,28 m breit; Handschuhe 0,12-m-Fäustlinge an 0,05-m-Schläuchen; Räder 0,155 m statt 0,145 m mit 0,07-m-Naben, Trittbrett 0,076 m dick statt 0,028 m, Lenkstange 0,04 m statt 0,03 m. Hand-, Fuß-, Lenker- und Achslage sind die des realistischen Assets."),
         "simplified": text("Limbs are uniform ink hoses, one per bone; each hand is a cuff, a palm, a thumb and three finger bumps; the face is two pie eyes, a ball nose, a smile and two blush balls; fork, hinge and clamp became the bend of the neck and one stem hose; each wheel is a squashed ink ball with a hub ball.", "Glieder sind gleichmäßige Tuscheschläuche, einer je Knochen; jede Hand ist Bündchen, Handballen, Daumen und drei Fingerhöcker; das Gesicht sind zwei Pie-Augen, eine Kugelnase, ein Lächeln und zwei Bäckchenkugeln; Gabel, Gelenk und Klemme wurden zur Biegung des Halses und einem Stangenschlauch; jedes Rad ist eine gequetschte Tuschekugel mit Nabenkugel."),
         "omitted": text("Neck, ears, helmet vents and straps, backpack straps, zip, fender, brake, grip tape, spokes, axles, laces and every hatch.", "Hals, Ohren, Helmschlitze und -riemen, Rucksackgurte, Reißverschluss, Schutzblech, Bremse, Griptape, Speichen, Achsen, Schnürsenkel und jede Schraffur.")},
        {"essence": text("A bobble head in a helmet on a pear on a toy scooter: every solid is a ball, a hose or a stack of round sections.", "Ein Wackelkopf im Helm auf einer Birne auf einem Spielzeugroller: jeder Körper ist eine Kugel, ein Schlauch oder ein Stapel runder Schnitte."),
         "proportions": text("Head a stack of twelve sections 0.40 m high, helmet a dome of seven sections 0.02 m proud of it; deck a stack of six flat-oval sections; tyres 0.155 m ellipsoids 0.064 m wide that stand on the ground.", "Kopf ein Stapel aus zwölf Schnitten von 0,40 m Höhe, Helm eine Kuppel aus sieben Schnitten 0,02 m davor; Trittbrett ein Stapel aus sechs flachovalen Schnitten; Reifen 0,155-m-Ellipsoide von 0,064 m Breite, die auf dem Boden stehen."),
         "simplified": text("One ink capsule per limb bone, one for the stem and one for the handlebar; glove of cuff ball, palm ball, thumb and three finger capsules; shoe one stack of eight sections on the foot bone; tyre and hub on the wheel bone, so they turn.", "Eine Tuschekapsel je Gliedknochen, eine für die Stange und eine für den Lenker; Handschuh aus Bündchenkugel, Ballenkugel, Daumen und drei Fingerkapseln; Schuh ein Stapel aus acht Schnitten am Fußknochen; Reifen und Nabe am Radknochen, sie drehen sich also."),
         "omitted": text("Neck, ears, vents, straps, fender, brake, spokes and axles.", "Hals, Ohren, Schlitze, Gurte, Schutzblech, Bremse, Speichen und Achsen.")}),
    100: (
        {"essence": text("The toy scooter kid: bobble head in a helmet, ponytail, backpack, mittens on the bar.", "Das Spielzeug-Rollerkind: Wackelkopf im Helm, Pferdeschwanz, Rucksack, Fäustlinge am Lenker."),
         "proportions": text("Head and helmet keep their 1:50 size; nose swollen to 0.08 m, eyes to 0.05 m across, grips to 0.08 m, hubs to 0.08 m; hoses keep their radius.", "Kopf und Helm behalten ihre 1:50-Größe; Nase auf 0,08 m, Augen auf 0,05 m Breite, Griffe auf 0,08 m, Naben auf 0,08 m geschwollen; Schläuche behalten ihren Radius."),
         "simplified": text("Cuff and fingers merged into one mitten with a thumb; the neck of the scooter merged into the deck; blobs with five to eight sections.", "Bündchen und Finger zu einem Fäustling mit Daumen verschmolzen; der Rollerhals ins Trittbrett verschmolzen; Kleckse mit fünf bis acht Schnitten."),
         "omitted": text("Jacket buttons and the blush cheeks.", "Jackenknöpfe und die Bäckchen.")},
        {"essence": text("The toy body: stacks of five to eight sections, mittens, blob shoes, doughnut wheels.", "Der Spielzeugkörper: Stapel aus fünf bis acht Schnitten, Fäustlinge, Klecksschuhe, Donut-Räder."),
         "proportions": text("As the drawing: big top unchanged, small marks swollen to the 0.4 mm contour.", "Wie die Zeichnung: großer Kopf unverändert, kleine Marken auf die 0,4-mm-Kontur geschwollen."),
         "simplified": text("Mitten as one stack and a thumb capsule; shoe a stack of six sections; deck a stack of five with the neck in it.", "Fäustling als ein Stapel und eine Daumenkapsel; Schuh ein Stapel aus sechs Schnitten; Trittbrett ein Stapel aus fünf mit dem Hals darin."),
         "omitted": text("Buttons, cheeks.", "Knöpfe, Bäckchen.")}),
    200: (
        {"essence": text("The pictogram scooter kid: balls on hoses, a red helmet, a blue deck between two ink wheels.", "Das Piktogramm-Rollerkind: Kugeln auf Schläuchen, roter Helm, blaues Trittbrett zwischen zwei Tuscherädern."),
         "proportions": text("Hoses 1.2 times thicker; nose swollen to 0.12 m, eye dots to 0.06 m, grips to 0.12 m; hands 0.14 m balls, shoes 0.13 m high, deck 0.12 m thick.", "Schläuche 1,2-mal dicker; Nase auf 0,12 m, Augenpunkte auf 0,06 m, Griffe auf 0,12 m geschwollen; Hände 0,14-m-Kugeln, Schuhe 0,13 m hoch, Trittbrett 0,12 m dick."),
         "simplified": text("Every blob is one ball; hand one ball; shoe one ball; wheels are ink balls.", "Jeder Klecks ist eine Kugel; Hand eine Kugel; Schuh eine Kugel; Räder sind Tuschekugeln."),
         "omitted": text("Smile, thumbs and hubs.", "Lächeln, Daumen und Naben.")},
        {"essence": text("The pictogram body: ellipsoids and capsules only.", "Der Piktogrammkörper: nur Ellipsoide und Kapseln."),
         "proportions": text("As the drawing; every ball is typed once and stands in body and views.", "Wie die Zeichnung; jede Kugel ist einmal gesetzt und steht in Körper und Ansichten."),
         "simplified": text("Head, helmet, jacket, shorts, backpack and deck one ellipsoid each.", "Kopf, Helm, Jacke, Shorts, Rucksack und Trittbrett je ein Ellipsoid."),
         "omitted": text("Smile, thumbs, hubs.", "Lächeln, Daumen, Naben.")}),
    500: (
        {"essence": text("The confetti scooter kid: a big cream head in a red cap over green and red balls, on a blue bean with two ink wheels.", "Das Konfetti-Rollerkind: ein großer cremefarbener Kopf mit roter Kappe über grünen und roten Kugeln, auf einer blauen Bohne mit zwei Tuscherädern."),
         "proportions": text("Hoses 1.5 times thicker; hands and shoes swollen to 0.2 m, nose to 0.14 m, ponytail to 0.2 m, deck to 0.15 m thick and 0.2 m wide.", "Schläuche 1,5-mal dicker; Hände und Schuhe auf 0,2 m, Nase auf 0,14 m, Pferdeschwanz auf 0,2 m, Trittbrett auf 0,15 m Dicke und 0,2 m Breite geschwollen."),
         "simplified": text("The grips merged into the hand balls.", "Die Griffe sind in die Handkugeln verschmolzen."),
         "omitted": text("Eyes, grips and everything smaller.", "Augen, Griffe und alles Kleinere.")},
        {"essence": text("The confetti body: twenty-two balls and capsules.", "Der Konfettikörper: zweiundzwanzig Kugeln und Kapseln."),
         "proportions": text("As the drawing.", "Wie die Zeichnung."),
         "simplified": text("Grips merged into the hands.", "Griffe in die Hände verschmolzen."),
         "omitted": text("Eyes, grips.", "Augen, Griffe.")}),
}

for scale in [int(a) for a in sys.argv[1:]] or [50, 100, 200, 500]:
    build(scale).write(*DECISIONS[scale], notes=NOTES)
