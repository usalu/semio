"""🧶 Goofy knitting grandmother on her bench, handcrafted at 1:50, 1:100, 1:200 and 1:500: a cream bobble head with a white hair bowl and bun, round sky glasses, a grass cardigan pear with sunflower buttons, a sky trouser ball, ink hose limbs, cream mittens with two sky needles and a cherry piece of knitting, cocoa bump shoes, on a cocoa plank bench with a cherry ball of wool.

Every number is placed by hand in the frame of its bone or in rest-pose metres (ahead, up, left); each part is one round body that is the solid and its drawing (`c_kit.py`), so knitting, reaching for the yarn and standing up move drawing and model alike.

Usage: python3 elderly-person-knitting.py [50 100 200 500]
"""
import sys

from c_kit import Kit, text

SLUG = "👤️humans/elderly-person-knitting"
SKIN, HAIR, CARDIGAN, TROUSER, SHOE, YARN, WOOD, NEEDLE, GLASSES = "skin", "hair", "wool-cardigan", "wool-trousers", "leather-shoe", "wool-yarn", "wood-bench", "aluminium-needle", "glasses"
SIDES = (("l", 1), ("r", -1))


def build(scale):
    k = Kit(SLUG, scale, pen=0.04 if scale == 500 else None)
    s = {50: 0, 100: 1, 200: 2, 500: 3}[scale]
    pick = lambda *values: values[s]
    arm, leg = pick(0.026, 0.028, 0.032, 0.04), pick(0.029, 0.031, 0.035, 0.044)
    under, behind, lap = {"e": -0.3}, {"e": -0.4}, {"p": 0.3}
    # bench
    post = pick(0.035, 0.038, 0.044, 0.055)
    for side, bone in (("l", "frame-l"), ("r", "frame-r")):
        if s <= 1:
            k.own_bend("post-" + side, bone, "shade", WOOD, [(post, -0.01, 0.0, post), (0.2, -0.018, 0.0, post), (0.4025, -0.02, 0.0, post), (0.62, 0.008, 0.0, post), (0.815, 0.043, 0.0, post)])
        else:
            k.own_rope("post-" + side, bone, "shade", WOOD, (post, -0.012, 0.0), (0.81, 0.03, 0.0), post)
        k.own_rope("leg-" + side, bone, "shade", WOOD, (post, -0.43, 0.0), (0.37, -0.43, 0.0), post)
        if s == 0:
            k.own_rope("stretcher-" + side, bone, "shade", WOOD, (0.17, -0.03, 0.0), (0.17, -0.42, 0.0), 0.028)
    k.own("seat", "seat", "shade", WOOD, pick([(-0.012, -0.02, 0.018, 0.5), (0.0, -0.02, 0.026, 0.572), (0.035, -0.02, 0.03, 0.6), (0.395, -0.02, 0.03, 0.6), (0.43, -0.02, 0.026, 0.572), (0.442, -0.02, 0.018, 0.5)], [(-0.012, -0.02, 0.02, 0.5), (0.002, -0.02, 0.03, 0.574), (0.04, -0.02, 0.034, 0.6), (0.39, -0.02, 0.034, 0.6), (0.428, -0.02, 0.03, 0.574), (0.442, -0.02, 0.02, 0.5)], [(-0.01, -0.02, 0.03, 0.56), (0.04, -0.02, 0.044, 0.6), (0.39, -0.02, 0.044, 0.6), (0.44, -0.02, 0.03, 0.56)], [(-0.01, -0.02, 0.04, 0.56), (0.05, -0.02, 0.06, 0.6), (0.38, -0.02, 0.06, 0.6), (0.44, -0.02, 0.04, 0.56)]), w=-0.16, exponent=3, near=behind)
    if s <= 1:
        for i, c in enumerate((0.04, 0.145, 0.25)):
            k.own("back-slat-%d" % (i + 1), "backrest", "shade", WOOD, [(c - 0.046, -0.015, pick(0.014, 0.018), 0.56), (c - 0.03, -0.015, pick(0.022, 0.028), 0.6), (c + 0.03, -0.015, pick(0.022, 0.028), 0.6), (c + 0.046, -0.015, pick(0.014, 0.018), 0.56)], w=-0.16, exponent=3, near=behind)
    else:
        k.own("back-slat-1", "backrest", "shade", WOOD, [(-0.01, -0.015, pick(0, 0, 0.03, 0.04), 0.56), (0.04, -0.015, pick(0, 0, 0.044, 0.06), 0.6), (0.25, -0.015, pick(0, 0, 0.044, 0.06), 0.6), (0.3, -0.015, pick(0, 0, 0.03, 0.04), 0.56)], w=-0.16, exponent=3, near=behind)
    k.own_bead("yarn-ball", "yarn-ball", "cherry", YARN, (pick(0.06, 0.066, 0.08, 0.1), 0.0, 0.0), pick((0.06, 0.06, 0.06), (0.066, 0.066, 0.066), (0.08, 0.08, 0.08), (0.1, 0.1, 0.1)))
    # grandmother
    for side, m in SIDES:
        k.noodle("thigh-" + side, "thigh-" + side, "ink", TROUSER, 0.02, 0.3935, leg)
        k.noodle("shank-" + side, "shank-" + side, "ink", TROUSER, 0.0, 0.4103, leg)
        z = m * 0.084
        if s == 0:
            k.egg("shoe-" + side, "foot-" + side, "shade", SHOE, "x", [(0.31, 0.045, 0.03, 0.04), (0.332, 0.056, 0.056, 0.064), (0.392, 0.064, 0.064, 0.072), (0.47, 0.06, 0.06, 0.076), (0.545, 0.052, 0.052, 0.072), (0.597, 0.042, 0.042, 0.056), (0.62, 0.033, 0.028, 0.036)], cz=z)
        elif s == 1:
            k.egg("shoe-" + side, "foot-" + side, "shade", SHOE, "x", [(0.312, 0.048, 0.036, 0.046), (0.35, 0.064, 0.064, 0.072), (0.46, 0.064, 0.064, 0.078), (0.57, 0.05, 0.05, 0.068), (0.62, 0.035, 0.03, 0.04)], cz=z)
        elif s == 2:
            k.bead("shoe-" + side, "foot-" + side, "shade", SHOE, (0.465, 0.078, m * 0.092), (0.16, 0.078, 0.086), along="x")
        else:
            k.bead("shoe-" + side, "foot-" + side, "shade", SHOE, (0.455, 0.1, m * 0.104), (0.165, 0.1, 0.1), along="x")
    if s == 0:
        k.own("trousers", "pelvis", "sky", TROUSER, [(-0.13, 0.0, 0.06, 0.08), (-0.11, -0.01, 0.11, 0.14), (-0.07, -0.02, 0.15, 0.18), (0.0, -0.02, 0.165, 0.195), (0.07, -0.01, 0.15, 0.18), (0.12, 0.0, 0.11, 0.13), (0.14, 0.0, 0.06, 0.07)])
        k.own("cardigan", "torso", "grass", CARDIGAN, [(-0.22, 0.0, 0.05, 0.06), (-0.2, 0.0, 0.1, 0.12), (-0.16, 0.0, 0.135, 0.16), (-0.08, 0.0, 0.15, 0.178), (0.0, 0.0, 0.148, 0.174), (0.08, 0.0, 0.134, 0.156), (0.15, 0.0, 0.11, 0.124), (0.2, 0.0, 0.075, 0.085), (0.23, 0.0, 0.04, 0.045)])
        k.own_bead("button-top", "torso", "sunflower", CARDIGAN, (0.02, -0.146, 0.0), (0.028, 0.015, 0.028), role="detail")
        k.own_bead("button-low", "torso", "sunflower", CARDIGAN, (-0.08, -0.148, 0.0), (0.028, 0.015, 0.028), role="detail")
    elif s == 1:
        k.own("trousers", "pelvis", "sky", TROUSER, [(-0.13, 0.0, 0.07, 0.09), (-0.09, -0.015, 0.135, 0.165), (0.0, -0.02, 0.165, 0.195), (0.08, -0.01, 0.142, 0.17), (0.14, 0.0, 0.06, 0.07)])
        k.own("cardigan", "torso", "grass", CARDIGAN, [(-0.22, 0.0, 0.055, 0.066), (-0.17, 0.0, 0.13, 0.154), (-0.06, 0.0, 0.15, 0.178), (0.07, 0.0, 0.136, 0.158), (0.17, 0.0, 0.096, 0.108), (0.23, 0.0, 0.04, 0.045)])
    else:
        k.own_bead("trousers", "pelvis", "sky", TROUSER, (0.005, -0.015, 0.0), pick(0, 0, (0.14, 0.168, 0.198), (0.155, 0.18, 0.21)))
        k.own_bead("cardigan", "torso", "grass", CARDIGAN, (-0.02, 0.0, 0.0), pick(0, 0, (0.21, 0.152, 0.18), (0.22, 0.165, 0.2)))
    for side, m in SIDES:
        k.noodle("arm-" + side, "arm-" + side, "ink", CARDIGAN, 0.0, 0.2985, arm, w0=0.0, w1=m * 0.015, near=under)
        k.noodle("forearm-" + side, "forearm-" + side, "ink", CARDIGAN, 0.0, 0.2352, arm, w0=m * 0.015, w1=m * 0.03, near=lap)
    if s == 0:
        k.own("head", "head", "cream", SKIN, [(-0.29, 0.0, 0.05, 0.06), (-0.278, 0.0, 0.09, 0.108), (-0.255, 0.0, 0.125, 0.15), (-0.215, 0.0, 0.152, 0.182), (-0.155, 0.0, 0.17, 0.208), (-0.085, 0.0, 0.175, 0.216), (-0.015, 0.0, 0.17, 0.21), (0.045, 0.0, 0.152, 0.186), (0.09, 0.0, 0.122, 0.148), (0.118, 0.0, 0.085, 0.102), (0.135, 0.0, 0.045, 0.054)])
    elif s == 1:
        k.own("head", "head", "cream", SKIN, [(-0.29, 0.0, 0.06, 0.072), (-0.262, 0.0, 0.116, 0.14), (-0.2, 0.0, 0.158, 0.19), (-0.09, 0.0, 0.175, 0.216), (0.02, 0.0, 0.162, 0.2), (0.09, 0.0, 0.122, 0.148), (0.135, 0.0, 0.045, 0.054)])
    else:
        k.own_bead("head", "head", "cream", SKIN, (-0.078, 0.0, 0.0), (0.215, 0.175, 0.216))
    top = {"e": 0.02, "f": 0.25, "p": 0.3}
    k.own_bead("hair", "head", "cream", HAIR, (pick(0.075, 0.075, 0.075, 0.07), 0.025, 0.0), pick((0.072, 0.146, 0.184), (0.074, 0.148, 0.186), (0.078, 0.15, 0.188), (0.095, 0.155, 0.195)), near=top)
    if s <= 2:
        k.own_bead("bun", "head", "cream", HAIR, (pick(0.16, 0.162, 0.168), 0.05, 0.0), pick((0.05, 0.055, 0.06), (0.056, 0.06, 0.066), (0.07, 0.072, 0.078)), near=top)
    if s <= 1:
        lens = pick((0.055, 0.012, 0.055), (0.06, 0.014, 0.06))
        for side, m in SIDES:
            k.own_bead("lens-" + side, "head", "sky", GLASSES, (-0.07, -0.166, m * pick(0.075, 0.078)), lens, role="glazing")
    if s <= 2:
        eye = pick((0.034, 0.012, 0.02), (0.036, 0.016, 0.026), (0.045, 0.02, 0.04))
        for side, m in SIDES:
            k.own_bead("eye-" + side, "head", "ink", SKIN, (-0.07, pick(-0.176, -0.178, -0.158), m * pick(0.075, 0.078, 0.086)), eye, role="detail")
    k.own_bead("nose", "head", "cherry", SKIN, (-0.145, pick(-0.176, -0.176, -0.176, -0.172), 0.0), pick((0.032, 0.034, 0.038), (0.042, 0.044, 0.046), (0.056, 0.058, 0.06), (0.068, 0.07, 0.074)))
    if s == 0:
        k.own_bend("smile", "head", "ink", SKIN, [(-0.188, -0.142, -0.095, 0.008), (-0.21, -0.154, -0.06, 0.014), (-0.224, -0.166, 0.0, 0.018), (-0.21, -0.154, 0.06, 0.014), (-0.188, -0.142, 0.095, 0.008)], role="detail")
    for side, m in SIDES:
        hand, w = "hand-" + side, m * 0.03
        if s == 0:
            k.noodle("cuff-" + side, hand, "cream", SKIN, -0.012, 0.01, 0.042, w0=w, w1=w, near=lap)
            k.own("palm-" + side, hand, "cream", SKIN, [(0.0, 0.0, 0.03, 0.027), (0.027, 0.0, 0.052, 0.043), (0.068, 0.0, 0.06, 0.049), (0.104, 0.0, 0.05, 0.041), (0.122, 0.0, 0.03, 0.027)], w=w, near=lap)
            k.own_rope("thumb-" + side, hand, "cream", SKIN, (0.036, 0.045, w), (0.07, 0.097, w), 0.023, near=lap)
            for name, v in (("index", 0.041), ("middle", 0.0), ("little", -0.041)):
                k.own_rope(name + "-" + side, hand, "cream", SKIN, (0.102, v, w), (0.152, v * 1.06, w), 0.024, near=lap)
        elif s == 1:
            k.own("palm-" + side, hand, "cream", SKIN, [(-0.01, 0.0, 0.033, 0.031), (0.027, 0.0, 0.056, 0.047), (0.08, 0.0, 0.065, 0.052), (0.134, 0.0, 0.056, 0.045), (0.166, 0.0, 0.03, 0.027)], w=w, near=lap)
            k.own_rope("thumb-" + side, hand, "cream", SKIN, (0.036, 0.045, w), (0.066, 0.09, w), 0.032, near=lap)
        else:
            k.own_bead("palm-" + side, hand, "cream", SKIN, (pick(0, 0, 0.072, 0.068), 0.0, w), pick(0, 0, (0.092, 0.076, 0.066), (0.108, 0.096, 0.086)), near=lap)
        if s <= 1:
            k.own_rope("needle-" + side, "needle-" + side, "sky", NEEDLE, (-0.1, 0.0, 0.0), (0.125, 0.0, 0.0), pick(0.022, 0.03), near=lap)
        if s == 0:
            k.own_bead("needle-knob-" + side, "needle-" + side, "cherry", NEEDLE, (-0.125, 0.0, 0.0), (0.032, 0.032, 0.032), role="detail", near=lap)
    if s <= 1:
        k.own("work", "work", "cherry", YARN, pick([(0.0, 0.0, 0.04, 0.016), (0.02, 0.0, 0.06, 0.022), (0.13, 0.0, 0.06, 0.022), (0.15, 0.0, 0.04, 0.016)], [(0.0, 0.0, 0.045, 0.02), (0.025, 0.0, 0.064, 0.03), (0.13, 0.0, 0.064, 0.03), (0.155, 0.0, 0.045, 0.02)]), exponent=3, near=lap)
    else:
        k.own_bead("work", "work", "cherry", YARN, (0.075, 0.0, 0.0), pick(0, 0, (0.09, 0.075, 0.045), (0.105, 0.095, 0.07)), near=lap)
    k.finish()
    essence = pick(
        text("A twinkling bobble-headed grandmother with a white bun and round sky glasses who knits a cherry scarf on a cocoa plank bench, the ball of wool beside her.", "Eine verschmitzte Großmutter mit Wackelkopf, weißem Dutt und runder blauer Brille, die auf einer kakaobraunen Bohlenbank einen kirschroten Schal strickt, das Wollknäuel neben sich."),
        text("The toy grandmother: bobble head, bun, glasses, cardigan, mittens with two fat needles and the knitting, on a bench of rounded planks.", "Die Spielzeug-Großmutter: Wackelkopf, Dutt, Brille, Strickjacke, Fäustlinge mit zwei dicken Nadeln und dem Strickzeug, auf einer Bank aus runden Bohlen."),
        text("The pictogram grandmother: a big head with a bun on a grass ball and a sky ball, a cherry blob in her ball hands, a cherry ball on the plank beside her.", "Die Piktogramm-Großmutter: ein großer Kopf mit Dutt auf grüner und blauer Kugel, ein kirschroter Klecks in den Kugelhänden, eine kirschrote Kugel auf der Bohle neben ihr."),
        text("Confetti: a cream head with a cherry nose on a grass and a sky ball, ink hoses, two cherry dots, on two fat cocoa planks.", "Konfetti: ein cremefarbener Kopf mit Kirschnase auf grüner und blauer Kugel, Tuscheschläuche, zwei kirschrote Punkte, auf zwei dicken Kakaobohlen."))
    proportions = pick(
        text("Head 0.43 m of 1.29 m sitting height (one third), 0.43 m wide and 0.35 m deep, with the bun 1.36 m high; cardigan 0.36 m, trousers 0.39 m wide. Hip, knee, ankle, shoulder and hand pivots are those of the rig; the bench keeps its 1.2 m length, 0.43 m seat at 0.44 m and 0.85 m posts, its planks are 0.06 m and 0.044 m thick, the needles are 0.044 m hoses 0.27 m long, the ball of wool is 0.12 m.", "Kopf 0,43 m von 1,29 m Sitzhöhe (ein Drittel), 0,43 m breit und 0,35 m tief, mit Dutt 1,36 m hoch; Strickjacke 0,36 m, Hose 0,39 m breit. Hüft-, Knie-, Knöchel-, Schulter- und Handdrehpunkte sind die des Rigs; die Bank behält 1,2 m Länge, die 0,43-m-Sitzfläche auf 0,44 m und die 0,85-m-Pfosten, ihre Bohlen sind 0,06 m und 0,044 m dick, die Nadeln sind 0,044-m-Schläuche von 0,27 m Länge, das Wollknäuel misst 0,12 m."),
        text("Head as at 1:50; lenses 0.12 m, eyes 0.05 m wide, nose 0.09 m, bun 0.12 m, needles 0.06 m thick, knitting 0.06 m thick, wool 0.13 m, posts 0.076 m, hoses 0.06 m.", "Kopf wie bei 1:50; Gläser 0,12 m, Augen 0,05 m breit, Nase 0,09 m, Dutt 0,12 m, Nadeln 0,06 m dick, Strickzeug 0,06 m dick, Wolle 0,13 m, Pfosten 0,076 m, Schläuche 0,06 m."),
        text("Head as at 1:50; nose swollen to 0.12 m, eye dots 0.08 m, bun 0.15 m, hoses 1.2 times, hands 0.14 m balls, shoes 0.32 m, the knitting a 0.18 m blob, wool 0.16 m, planks 0.09 m thick.", "Kopf wie bei 1:50; Nase auf 0,12 m geschwollen, Augenpunkte 0,08 m, Dutt 0,15 m, Schläuche 1,2-fach, Hände 0,14-m-Kugeln, Schuhe 0,32 m, das Strickzeug ein 0,18-m-Klecks, Wolle 0,16 m, Bohlen 0,09 m dick."),
        text("Head as at 1:50; nose swollen to 0.14 m (twice), hoses 1.5 times, hands and shoes 0.2 m balls, knitting and wool 0.2 m balls, planks 0.12 m thick, posts 0.11 m.", "Kopf wie bei 1:50; Nase auf 0,14 m geschwollen (doppelt), Schläuche 1,5-fach, Hände und Schuhe 0,2-m-Kugeln, Strickzeug und Wolle 0,2-m-Kugeln, Bohlen 0,12 m dick, Pfosten 0,11 m."))
    simplified = pick(
        text("Cardigan and trousers are a grass pear on the torso and a sky ball on the pelvis with two sunflower buttons; legs and sleeves are ink hoses; the hand is cuff, palm, thumb and three finger bumps; the glasses are two sky discs with the pie eyes on them; white hair is a cream bowl and bun. The bench is a rounded seat plank, three rounded back slats, two bent posts, two front legs and two stretchers, all hoses and planks with round sections; needles are sky hoses with cherry knobs, the knitting a rounded cherry pad on its own bone.", "Strickjacke und Hose sind eine grüne Birne am Rumpf und eine blaue Kugel am Becken mit zwei gelben Knöpfen; Beine und Ärmel sind Tuscheschläuche; die Hand ist Manschette, Handfläche, Daumen und drei Fingerhöcker; die Brille sind zwei blaue Scheiben mit den Pie-Augen darauf; weißes Haar ist cremefarbene Schale und Dutt. Die Bank ist eine runde Sitzbohle, drei runde Lehnenlatten, zwei gebogene Pfosten, zwei Vorderbeine und zwei Streben, alles Schläuche und Bohlen mit runden Querschnitten; Nadeln sind blaue Schläuche mit Kirschknöpfen, das Strickzeug ein rundes kirschrotes Polster am eigenen Knochen."),
        text("Fingers and cuff merged into a mitten with a thumb; needle knobs merged into the needles; fewer sections on head, cardigan, trousers and shoes.", "Finger und Manschette sind zum Fäustling mit Daumen verschmolzen; die Nadelknöpfe zu den Nadeln; weniger Schnitte an Kopf, Strickjacke, Hose und Schuhen."),
        text("Mitten and thumb merged into one ball per hand; head, cardigan and trousers are balls; the three back slats merged into one plank, the posts are straight; the needles merged into the knitting blob.", "Fäustling und Daumen sind zu einer Kugel je Hand verschmolzen; Kopf, Strickjacke und Hose sind Kugeln; die drei Lehnenlatten wurden eine Bohle, die Pfosten sind gerade; die Nadeln sind im Strickklecks aufgegangen."),
        text("The bun merged into the hair cap.", "Der Dutt ist in der Haarkappe aufgegangen."))
    omitted = pick(
        text("Neck, ears, wrinkles, collar, the temples and bridge of the glasses, the yarn thread, stitches, bench bolts, the tie rail and side rails, and every hatch.", "Hals, Ohren, Falten, Kragen, Bügel und Steg der Brille, der Wollfaden, Maschen, Bankschrauben, Längs- und Seitenriegel und jede Schraffur."),
        text("As at 1:50, and the smile, the buttons, the cuffs, the fingers and the stretchers.", "Wie bei 1:50, dazu Lächeln, Knöpfe, Manschetten, Finger und Streben."),
        text("As at 1:100, and the thumbs and the lenses.", "Wie bei 1:100, dazu Daumen und Brillengläser."),
        text("As at 1:200, and the eyes.", "Wie bei 1:200, dazu die Augen."))
    notes = text("Drawn by hand as a rubber-hose character on the knitter's own rig, one figure for drawing and body at each of the four scales: every part is one round body in space whose projections are the three views, so the needles click, the knitting hangs from them and the grandmother rises from the bench in drawing and model alike.", "Von Hand als Gummischlauch-Figur auf dem Rig der Strickerin gezeichnet, je Maßstab eine Figur für Zeichnung und Körper: jedes Teil ist ein runder Körper im Raum, dessen Projektionen die drei Ansichten sind, sodass in Zeichnung und Modell gleich die Nadeln klappern, das Strickzeug an ihnen hängt und die Großmutter von der Bank aufsteht.")
    decisions = {"essence": essence, "proportions": proportions, "simplified": simplified, "omitted": omitted}
    k.write(decisions, decisions, notes)


for value in sys.argv[1:] or ("50", "100", "200", "500"):
    build(int(value))
