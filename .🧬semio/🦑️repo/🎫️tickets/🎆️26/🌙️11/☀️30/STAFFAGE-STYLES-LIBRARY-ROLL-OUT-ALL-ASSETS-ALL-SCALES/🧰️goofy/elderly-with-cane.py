"""🦯 Goofy elderly person with a cane at 1:50, 1:100, 1:200 and 1:500: every number below is placed by hand in rest-pose metres (ahead, up, left; the rig rests stooped) or in the frame of a bone.

Usage: python3 elderly-with-cane.py [scale…]
See ./b_more.py, ./board.py and ../🎚️goofy-scale-rules.md
"""
import math
import sys

from b_more import Y, Z, Fig, text

SLUG = "👤️humans/elderly-with-cane"
SKIN, KNIT, TROUSER, SHOE, WOOD, RUBBER, CAP, FRAME = "skin", "wool-knit", "wool-trouser", "leather-shoe", "ash-wood", "rubber", "cap-tweed", "spectacle-frame"
ARM = {50: 0.027, 100: 0.027, 200: 0.032, 500: 0.04}
LEG = {50: 0.03, 100: 0.03, 200: 0.036, 500: 0.045}
SHAFT = {50: 0.018, 100: 0.018, 200: 0.022, 500: 0.027}


def lens(side, radius, r, steps):
    return [(0.315, 1.372 + radius * math.cos(math.radians(i * 360 / steps)), side * 0.085 + radius * math.sin(math.radians(i * 360 / steps)), r, r) for i in range(steps + 1)]


def build(d):
    f = Fig(SLUG, d, pen=0.04 if d == 500 else None)
    for s, m in (("l", 1), ("r", -1)):
        f.limb("thigh-" + s, "thigh-" + s, "ink", TROUSER, 0.02, 0.4046, LEG[d])
        f.limb("shank-" + s, "shank-" + s, "ink", TROUSER, 0.0, 0.375, LEG[d])
        f.limb("arm-" + s, "arm-" + s, "ink", KNIT, 0.0, 0.3069, ARM[d])
        f.limb("forearm-" + s, "forearm-" + s, "ink", KNIT, 0.0, 0.2418, ARM[d])
        if d == 50:
            f.lump("shoe-" + s, "foot-" + s, "shade", SHOE, "x", [(-0.085, 0.036, 0.03, 0.035), (-0.068, 0.044, 0.054, 0.054), (-0.025, 0.05, 0.062, 0.062), (0.045, 0.053, 0.065, 0.066), (0.125, 0.05, 0.062, 0.076), (0.195, 0.042, 0.054, 0.074), (0.235, 0.03, 0.04, 0.054), (0.247, 0.02, 0.022, 0.03)], cz=m * 0.09)
            f.own_orb("cuff-" + s, "hand-" + s, "cream", SKIN, [0.0, 0, 0], [0.022, 0.046, 0.046])
            f.own_orb("palm-" + s, "hand-" + s, "cream", SKIN, [0.07, 0, 0], [0.064, 0.064, 0.05])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", SKIN, [0.04, 0.05, 0], [0.076, 0.106, 0], 0.025)
            for name, v in (("index", 0.045), ("middle", 0.0), ("little", -0.045)):
                f.own_pill(name + "-" + s, "hand-" + s, "cream", SKIN, [0.11, v, 0], [0.164, v * 1.08, 0], 0.026)
            f.worb("eye-" + s, "head", "ink", SKIN, (0.322, 1.372, m * 0.085), (0.008, 0.03, 0.018), role="detail", views="f")
            f.rope("lens-" + s, "head", "ink", FRAME, lens(m, 0.058, 0.0125, 14), role="detail", views="ef" if m < 0 else "f")
            f.worb("glass-" + s, "head", "cream", FRAME, (0.316, 1.372, m * 0.085), (0.006, 0.046, 0.046), role="glazing", views="f")
        elif d == 100:
            f.lump("shoe-" + s, "foot-" + s, "shade", SHOE, "x", [(-0.085, 0.036, 0.03, 0.035), (-0.064, 0.046, 0.056, 0.056), (0.0, 0.052, 0.064, 0.064), (0.115, 0.051, 0.063, 0.076), (0.198, 0.042, 0.054, 0.072), (0.246, 0.022, 0.026, 0.034)], cz=m * 0.09)
            f.own_lump("palm-" + s, "hand-" + s, "cream", SKIN, [(-0.014, 0, 0.026, 0.024), (0.0, 0, 0.046, 0.038), (0.03, 0, 0.062, 0.05), (0.085, 0, 0.07, 0.054), (0.135, 0, 0.064, 0.05), (0.162, 0, 0.048, 0.04), (0.175, 0, 0.026, 0.024)])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", SKIN, [0.045, 0.055, 0], [0.08, 0.112, 0], 0.028)
            f.worb("eye-" + s, "head", "ink", SKIN, (0.326, 1.372, m * 0.087), (0.01, 0.03, 0.022), role="detail", views="f")
            f.rope("lens-" + s, "head", "ink", FRAME, lens(m, 0.066, 0.02, 12), role="detail", views="ef" if m < 0 else "f")
            f.worb("glass-" + s, "head", "cream", FRAME, (0.318, 1.372, m * 0.087), (0.008, 0.046, 0.046), role="glazing", views="f")
        elif d == 200:
            f.worb("shoe-" + s, "foot-" + s, "shade", SHOE, (0.075, 0.058, m * 0.09), (0.165, 0.07, 0.075))
            f.own_orb("palm-" + s, "hand-" + s, "cream", SKIN, [0.075, 0, 0], [0.085, 0.078, 0.07])
            f.worb("eye-" + s, "head", "ink", SKIN, (0.298, 1.372, m * 0.085), (0.022, 0.04, 0.032), role="detail", views="f")
        else:
            f.worb("shoe-" + s, "foot-" + s, "shade", SHOE, (0.065, 0.088, m * 0.095), (0.16, 0.1, 0.1))
            f.own_orb("palm-" + s, "hand-" + s, "cream", SKIN, [0.07, 0, 0], [0.1, 0.1, 0.1])
    f.own_pill("shaft", "cane", "ink", WOOD, [0.02, 0, 0], [0.772 - SHAFT[d], 0, 0], SHAFT[d])
    if d == 50:
        f.lump("trousers", "pelvis", "sky", TROUSER, "y", [(0.6, 0.0, 0.048, 0.058), (0.612, 0.0, 0.086, 0.104), (0.64, 0.0, 0.118, 0.142), (0.69, 0.0, 0.136, 0.162), (0.75, 0.0, 0.143, 0.17), (0.82, -0.003, 0.138, 0.164), (0.89, -0.008, 0.126, 0.148), (0.94, -0.012, 0.104, 0.12), (0.972, -0.014, 0.06, 0.068)], exponent=2.3)
        f.rope("cardigan", "chest", "grass", KNIT, [(-0.012, 0.955, 0, 0.05, 0.06), (-0.014, 0.97, 0, 0.09, 0.106), (-0.016, 1.0, 0, 0.122, 0.146), (-0.014, 1.05, 0, 0.14, 0.166), (-0.004, 1.12, 0, 0.148, 0.172), (0.02, 1.2, 0, 0.142, 0.166), (0.045, 1.28, 0, 0.128, 0.148), (0.066, 1.34, 0, 0.106, 0.12), (0.08, 1.385, 0, 0.076, 0.086), (0.088, 1.41, 0, 0.046, 0.052)], sagittal=True)
        f.worb("button-top", "chest", "sunflower", KNIT, (0.158, 1.2, 0), (0.014, 0.028, 0.028), role="detail", views="f")
        f.worb("button-low", "chest", "sunflower", KNIT, (0.14, 1.11, 0), (0.014, 0.028, 0.028), role="detail", views="f")
        f.lump("head", "head", "cream", SKIN, "y", [(1.118, 0.118, 0.058, 0.07), (1.131, 0.118, 0.104, 0.126), (1.156, 0.119, 0.14, 0.168), (1.195, 0.12, 0.164, 0.198), (1.252, 0.121, 0.181, 0.224), (1.32, 0.122, 0.19, 0.236), (1.388, 0.122, 0.188, 0.234), (1.45, 0.122, 0.178, 0.218), (1.503, 0.121, 0.158, 0.19), (1.541, 0.12, 0.128, 0.153), (1.565, 0.12, 0.094, 0.11), (1.577, 0.12, 0.052, 0.06)])
        f.lump("cap", "head", "shade", CAP, "y", [(1.5, 0.125, 0.186, 0.228), (1.515, 0.126, 0.196, 0.238), (1.55, 0.128, 0.19, 0.228), (1.59, 0.128, 0.16, 0.19), (1.615, 0.127, 0.11, 0.13), (1.627, 0.126, 0.05, 0.06)])
        f.worb("peak", "head", "shade", CAP, (0.305, 1.515, 0), (0.085, 0.022, 0.13))
        f.ell("e", "eye-r", "head", "ink", 0.255, 1.372, 0.016, 0.03, role="detail")
        f.wpill("bridge", "head", "ink", FRAME, (0.318, 1.376, -0.03), (0.318, 1.376, 0.03), 0.0125, role="detail", views="f")
        f.worb("nose", "head", "cherry", SKIN, (0.325, 1.3, 0), (0.036, 0.036, 0.04))
        f.rope("smile", "head", "ink", SKIN, [(0.283, 1.245, -0.09, 0.006, 0.005), (0.287, 1.232, -0.07, 0.012, 0.009), (0.292, 1.212, -0.036, 0.017, 0.011), (0.295, 1.205, 0.0, 0.019, 0.012), (0.292, 1.212, 0.036, 0.017, 0.011), (0.287, 1.232, 0.07, 0.012, 0.009), (0.283, 1.245, 0.09, 0.006, 0.005)], role="detail", views="f")
        f.blob("e", "smile", "head", "ink", [(0.2, 1.238), (0.245, 1.22), (0.29, 1.236), (0.262, 1.195), (0.224, 1.2)], role="detail")
        f.own_pill("handle", "cane", "shade", WOOD, [0.0, 0.035, 0], [0.0, -0.1, 0], 0.028)
        f.own_orb("tip", "cane", "cherry", RUBBER, [0.742, 0, 0], [0.03, 0.03, 0.03])
    elif d == 100:
        f.lump("trousers", "pelvis", "sky", TROUSER, "y", [(0.601, 0.0, 0.054, 0.064), (0.624, 0.0, 0.104, 0.126), (0.68, 0.0, 0.134, 0.16), (0.75, 0.0, 0.143, 0.17), (0.85, -0.005, 0.134, 0.158), (0.93, -0.011, 0.11, 0.128), (0.971, -0.014, 0.062, 0.07)], exponent=2.3)
        f.rope("cardigan", "chest", "grass", KNIT, [(-0.012, 0.956, 0, 0.056, 0.066), (-0.015, 0.98, 0, 0.104, 0.124), (-0.015, 1.04, 0, 0.138, 0.164), (-0.004, 1.12, 0, 0.148, 0.172), (0.035, 1.25, 0, 0.134, 0.156), (0.07, 1.35, 0, 0.1, 0.112), (0.088, 1.41, 0, 0.05, 0.056)], sagittal=True)
        f.lump("head", "head", "cream", SKIN, "y", [(1.119, 0.118, 0.062, 0.076), (1.139, 0.118, 0.122, 0.148), (1.186, 0.12, 0.162, 0.196), (1.26, 0.121, 0.184, 0.228), (1.35, 0.122, 0.19, 0.236), (1.448, 0.122, 0.178, 0.218), (1.522, 0.121, 0.146, 0.174), (1.576, 0.12, 0.06, 0.07)])
        f.lump("cap", "head", "shade", CAP, "y", [(1.498, 0.125, 0.184, 0.226), (1.518, 0.126, 0.196, 0.238), (1.565, 0.128, 0.18, 0.216), (1.608, 0.127, 0.124, 0.146), (1.627, 0.126, 0.052, 0.062)])
        f.worb("peak", "head", "shade", CAP, (0.305, 1.52, 0), (0.085, 0.04, 0.13))
        f.ell("e", "eye-r", "head", "ink", 0.25, 1.372, 0.02, 0.032, role="detail")
        f.worb("nose", "head", "cherry", SKIN, (0.326, 1.298, 0), (0.042, 0.042, 0.045))
        f.rope("smile", "head", "ink", SKIN, [(0.282, 1.24, -0.082, 0.011, 0.009), (0.29, 1.21, -0.045, 0.025, 0.016), (0.295, 1.198, 0.0, 0.029, 0.018), (0.29, 1.21, 0.045, 0.025, 0.016), (0.282, 1.24, 0.082, 0.011, 0.009)], role="detail", views="f")
        f.blob("e", "smile", "head", "ink", [(0.198, 1.242), (0.245, 1.22), (0.292, 1.24), (0.264, 1.188), (0.222, 1.194)], role="detail")
        f.own_pill("handle", "cane", "shade", WOOD, [0.0, 0.03, 0], [0.0, -0.09, 0], 0.04)
        f.own_orb("tip", "cane", "cherry", RUBBER, [0.732, 0, 0], [0.04, 0.04, 0.04])
    else:
        f.worb("trousers", "pelvis", "sky", TROUSER, (-0.004, 0.79, 0), (0.143, 0.195, 0.17))
        f.worb("cardigan", "chest", "grass", KNIT, (0.03, 1.185, 0), (0.145, 0.235, 0.172), turn=(Z, -13))
        f.worb("head", "head", "cream", SKIN, (0.12, 1.347, 0), (0.19, 0.23, 0.236))
        if d == 200:
            f.worb("cap", "head", "shade", CAP, (0.127, 1.56, 0), (0.195, 0.07, 0.235))
            f.ell("e", "eye-r", "head", "ink", 0.246, 1.372, 0.032, 0.04, role="detail")
            f.worb("nose", "head", "cherry", SKIN, (0.31, 1.3, 0), (0.06, 0.06, 0.06))
            f.own_orb("handle", "cane", "shade", WOOD, [0.0, -0.03, 0], [0.06, 0.09, 0.06])
            f.own_orb("tip", "cane", "cherry", RUBBER, [0.712, 0, 0], [0.06, 0.06, 0.06])
        else:
            f.worb("cap", "head", "shade", CAP, (0.127, 1.555, 0), (0.2, 0.085, 0.24))
            f.worb("nose", "head", "cherry", SKIN, (0.31, 1.3, 0), (0.07, 0.07, 0.07))
    hand = lambda s: ["cuff-" + s, "index-" + s, "middle-" + s, "little-" + s, "thumb-" + s, "palm-" + s]
    leg = lambda s: ["thigh-" + s, "shank-" + s, "shoe-" + s]
    cane = ["shaft", "tip", "handle"]
    f.order("e", "arm-l", "forearm-l", *hand("l"), *leg("l"), *leg("r"), "trousers", "cardigan", "arm-r", "head", "eye-r", "smile", "lens-r", "nose", "cap", "peak", "forearm-r", *cane, *hand("r"))
    f.order("f", "thigh-l", "shank-l", "thigh-r", "shank-r", "shoe-l", "shoe-r", "trousers", "cardigan", "button-low", "button-top", "arm-l", "arm-r", "head", "lens-l", "lens-r", "bridge", "glass-l", "glass-r", "eye-l", "eye-r", "smile", "nose", "cap", "peak", "forearm-l", *hand("l"), "forearm-r", *cane, *hand("r"))
    f.order("p", "shoe-l", "shoe-r", "shank-l", "thigh-l", "shank-r", "thigh-r", *cane, *hand("l"), *hand("r"), "forearm-l", "forearm-r", "trousers", "cardigan", "arm-l", "arm-r", "nose", "head", "peak", "cap")
    return f


NOTES = text(
    "Drawn by hand as a rubber-hose character on the stooped rig of the elderly person: a cream bobble head with round ink spectacles under a cocoa flat cap, a grass cardigan that follows the bent back, sky trousers, ink hose limbs, cream mitten gloves and cocoa bump shoes, and a cane on its own bone: an ink hose with a cocoa crook and a cherry rubber ball. Every part is one round body that stands in the drawing and in the model alike, so the three views agree in every pose.",
    "Von Hand als Gummischlauch-Figur auf dem gebeugten Rig der älteren Person gezeichnet: ein cremefarbener Wackelkopf mit runder Tuschebrille unter kakaobrauner Schiebermütze, eine grasgrüne Strickjacke, die dem krummen Rücken folgt, himmelblaue Hose, Tuscheschlauch-Glieder, cremefarbene Fäustlinge und kakaobraune Knubbelschuhe, dazu ein Stock auf eigenem Knochen: ein Tuscheschlauch mit kakaobraunem Griff und kirschroter Gummikugel. Jedes Teil ist ein runder Körper, der in Zeichnung und Modell gleich steht, die drei Ansichten stimmen daher in jeder Pose überein.")
DECISIONS = {
    50: (
        {"essence": text("A stooped bobble-headed grandpa: the big head with flat cap and round glasses hangs ahead of the feet, the cane with its red ball catches it.", "Ein gebeugter Opa mit Wackelkopf: der große Kopf mit Schiebermütze und runder Brille hängt vor den Füßen, der Stock mit seiner roten Kugel fängt ihn auf."),
         "proportions": text("Head 0.46 m of 1.63 m, 0.38 m deep and 0.47 m wide, carried 0.12 m ahead of the hips as the rig stoops; cap to 1.63 m with a 0.17 m peak; cardigan 0.34 m and trousers 0.34 m wide; spectacle rings 0.14 m; cane shaft 0.036 m instead of 0.022 m, crook 0.056 m thick, rubber ball 0.06 m. Shoulder, hip, hand, foot and cane positions are those of the realistic asset.", "Kopf 0,46 m von 1,63 m, 0,38 m tief und 0,47 m breit, 0,12 m vor der Hüfte getragen, wie das Rig sich beugt; Mütze bis 1,63 m mit 0,17-m-Schirm; Strickjacke 0,34 m und Hose 0,34 m breit; Brillenringe 0,14 m; Stockschaft 0,036 m statt 0,022 m, Griff 0,056 m dick, Gummikugel 0,06 m. Schulter-, Hüft-, Hand-, Fuß- und Stocklage sind die des realistischen Assets."),
         "simplified": text("Limbs are uniform ink hoses, one per bone; each hand is a cuff, a palm, a thumb and three finger bumps on the hand bone; the face is two small pie eyes behind two cream lenses in ink rings with a bridge, a ball nose and one smile; the cardigan is one bent blob with two buttons; the crook is one cross sausage.", "Glieder sind gleichmäßige Tuscheschläuche, einer je Knochen; jede Hand ist Bündchen, Handballen, Daumen und drei Fingerhöcker am Handknochen; das Gesicht sind zwei kleine Pie-Augen hinter zwei cremefarbenen Gläsern in Tuscheringen mit Steg, eine Kugelnase und ein Lächeln; die Strickjacke ist ein gebogener Klecks mit zwei Knöpfen; der Griff ist eine Querwurst."),
         "omitted": text("Neck, ears, hair, spectacle temples, the finger bones' own motion, shirt collar, jacket lapels and pockets, quilting, laces, cane collar and every hatch.", "Hals, Ohren, Haare, Brillenbügel, die Eigenbewegung der Fingerknochen, Hemdkragen, Revers und Taschen, Steppung, Schnürsenkel, Stockmanschette und jede Schraffur.")},
        {"essence": text("A bobble head hanging ahead of a bent pear, propped by a hose: every solid is a ball, a hose, a ring or a stack of round sections.", "Ein Wackelkopf, der vor einer gebogenen Birne hängt, gestützt von einem Schlauch: jeder Körper ist eine Kugel, ein Schlauch, ein Ring oder ein Stapel runder Schnitte."),
         "proportions": text("Head a stack of twelve sections, cap a low dome of six with a flat ellipsoid peak; the cardigan is a loft of ten sections along the bent spine; the spectacle rings are two closed lofts 0.01 m ahead of the face.", "Kopf ein Stapel aus zwölf Schnitten, Mütze eine flache Kuppel aus sechs mit flachem Ellipsoidschirm; die Strickjacke ist ein Loft aus zehn Schnitten entlang der gebogenen Wirbelsäule; die Brillenringe sind zwei geschlossene Lofts 0,01 m vor dem Gesicht."),
         "simplified": text("One ink capsule per limb bone and one for the cane; glove of cuff ball, palm ball, thumb and three finger capsules; shoe one stack of eight sections on the foot bone.", "Eine Tuschekapsel je Gliedknochen und eine für den Stock; Handschuh aus Bündchenkugel, Ballenkugel, Daumen und drei Fingerkapseln; Schuh ein Stapel aus acht Schnitten am Fußknochen."),
         "omitted": text("Neck, ears, hair, temples, collar, lapels, pockets and laces.", "Hals, Ohren, Haare, Bügel, Kragen, Revers, Taschen und Schnürsenkel.")}),
    100: (
        {"essence": text("The toy grandpa: stooped bobble head with cap and fat glasses, cardigan, mittens, a cane with a red ball.", "Der Spielzeug-Opa: gebeugter Wackelkopf mit Mütze und dicker Brille, Strickjacke, Fäustlinge, Stock mit roter Kugel."),
         "proportions": text("Head and cap keep their 1:50 size; nose swollen to 0.09 m, the spectacle rings are 0.04 m thick and 0.17 m across, peak, crook and rubber ball swollen to 0.08 m; hoses keep their radius.", "Kopf und Mütze behalten ihre 1:50-Größe; Nase auf 0,09 m geschwollen, die Brillenringe sind 0,04 m dick und 0,17 m groß, Schirm, Griff und Gummikugel auf 0,08 m geschwollen; Schläuche behalten ihren Radius."),
         "simplified": text("Cuff and fingers merged into one mitten with a thumb; blobs with five to eight sections; the bridge is in the touching rings.", "Bündchen und Finger zu einem Fäustling mit Daumen verschmolzen; Kleckse mit fünf bis acht Schnitten; der Steg liegt in den sich berührenden Ringen."),
         "omitted": text("Cardigan buttons and the bridge.", "Jackenknöpfe und der Steg.")},
        {"essence": text("The toy body: stacks of five to eight sections, mittens, blob shoes, ring glasses.", "Der Spielzeugkörper: Stapel aus fünf bis acht Schnitten, Fäustlinge, Klecksschuhe, Ringbrille."),
         "proportions": text("As the drawing: big top unchanged, small parts swollen to the 0.4 mm contour.", "Wie die Zeichnung: großer Kopf unverändert, kleine Teile auf die 0,4-mm-Kontur geschwollen."),
         "simplified": text("Mitten as one stack and a thumb capsule; shoe a stack of six sections; cardigan a loft of seven.", "Fäustling als ein Stapel und eine Daumenkapsel; Schuh ein Stapel aus sechs Schnitten; Strickjacke ein Loft aus sieben."),
         "omitted": text("Buttons, bridge.", "Knöpfe, Steg.")}),
    200: (
        {"essence": text("The pictogram grandpa: a head ball ahead of a leaning green ball on hoses, a hose with a red and a brown ball.", "Der Piktogramm-Opa: eine Kopfkugel vor einer geneigten grünen Kugel auf Schläuchen, ein Schlauch mit roter und brauner Kugel."),
         "proportions": text("Hoses and cane 1.2 times thicker; nose swollen to 0.12 m, eye dots to 0.06 m, crook and rubber ball to 0.12 m; hands 0.15 m balls, shoes 0.14 m high.", "Schläuche und Stock 1,2-mal dicker; Nase auf 0,12 m, Augenpunkte auf 0,06 m, Griff und Gummikugel auf 0,12 m geschwollen; Hände 0,15-m-Kugeln, Schuhe 0,14 m hoch."),
         "simplified": text("Every blob is one ball; the cardigan one ellipsoid leaning 13 degrees; the peak merged into the cap ball.", "Jeder Klecks ist eine Kugel; die Strickjacke ein um 13 Grad geneigtes Ellipsoid; der Schirm in die Mützenkugel verschmolzen."),
         "omitted": text("Spectacles, smile, thumbs and peak.", "Brille, Lächeln, Daumen und Schirm.")},
        {"essence": text("The pictogram body: ellipsoids and capsules only.", "Der Piktogrammkörper: nur Ellipsoide und Kapseln."),
         "proportions": text("As the drawing; every ball is typed once and stands in body and views.", "Wie die Zeichnung; jede Kugel ist einmal gesetzt und steht in Körper und Ansichten."),
         "simplified": text("Head, cap, cardigan and trousers one ellipsoid each.", "Kopf, Mütze, Strickjacke und Hose je ein Ellipsoid."),
         "omitted": text("Spectacles, smile, thumbs, peak.", "Brille, Lächeln, Daumen, Schirm.")}),
    500: (
        {"essence": text("The confetti grandpa: a big cream head with a brown cap ahead of a green and a blue ball on fat ink hoses, with a third leg.", "Der Konfetti-Opa: ein großer cremefarbener Kopf mit brauner Kappe vor einer grünen und einer blauen Kugel auf dicken Tuscheschläuchen, mit drittem Bein."),
         "proportions": text("Hoses and cane 1.5 times thicker; hands and shoes swollen to 0.2 m, nose to 0.14 m.", "Schläuche und Stock 1,5-mal dicker; Hände und Schuhe auf 0,2 m, Nase auf 0,14 m geschwollen."),
         "simplified": text("The crook merged into the right hand ball.", "Der Griff ist in die rechte Handkugel verschmolzen."),
         "omitted": text("Eyes, crook, rubber ball and everything smaller.", "Augen, Griff, Gummikugel und alles Kleinere.")},
        {"essence": text("The confetti body: eighteen balls and capsules.", "Der Konfettikörper: achtzehn Kugeln und Kapseln."),
         "proportions": text("As the drawing.", "Wie die Zeichnung."),
         "simplified": text("Cane one capsule.", "Stock eine Kapsel."),
         "omitted": text("Eyes, crook, rubber ball.", "Augen, Griff, Gummikugel.")}),
}

for scale in [int(a) for a in sys.argv[1:]] or [50, 100, 200, 500]:
    build(scale).write(*DECISIONS[scale], notes=NOTES)
