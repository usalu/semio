"""🪜 Goofy worker carrying a ladder, handcrafted at 1:50, 1:100, 1:200 and 1:500: a cream bobble head under a cherry helmet dome with peak and ridge, a sunflower vest bell with a cream band over sky bloomers, ink hose limbs, cream gloves, cocoa boots with a toe cap on the toe bone, and a long ink ladder on edge over the right shoulder with cherry rail feet.

Every number is placed by hand in standing rest-pose metres (ahead, up, left; the floor lies at 0, the rig is lifted by 0.9408 m) or in the frame of the bone (the ladder lies along its own bone: along is ahead, normal is up, lateral is left); each part is one round body that is the solid and its drawing (`e_kit.py`).

Usage: python3 person-carrying-ladder.py [50 100 200 500]
"""
import sys

from e_kit import Carry, text

SLUG = "👤️humans/person-carrying-ladder"
SKIN, CLOTH, BOOT, GLOVE, VEST, BAND, SHELL, RAIL, FOOT = "skin", "cotton-clothing", "leather-shoe", "glove", "hi-vis-polyester", "retroreflective", "hdpe-shell", "aluminium-rail", "pvc-foot"
SIDES = (("l", 1), ("r", -1))
LOW, HIGH, OUT = -0.055, 0.345, -0.07


def build(scale):
    k = Carry(SLUG, scale, lift=0.9408, pen=0.04 if scale == 500 else None)
    s = {50: 0, 100: 1, 200: 2, 500: 3}[scale]
    pick = lambda *values: values[s]
    arm, leg = pick(0.028, 0.03, 0.034, 0.042), pick(0.033, 0.035, 0.04, 0.05)
    under = {"e": -0.3}
    for side, m in SIDES:
        k.noodle("thigh-" + side, "thigh-" + side, "ink", CLOTH, 0.02, 0.42, leg, near=under)
        k.noodle("shank-" + side, "shank-" + side, "ink", CLOTH, 0.0, 0.42, leg, near=under)
        z, foot, toe = m * 0.094, "foot-" + side, "toe-" + side
        if s == 0:
            k.egg("boot-" + side, foot, "shade", BOOT, "x", [(-0.094, 0.056, 0.036, 0.042), (-0.074, 0.07, 0.064, 0.066), (-0.03, 0.084, 0.084, 0.076), (0.03, 0.09, 0.09, 0.08), (0.09, 0.08, 0.08, 0.084), (0.135, 0.066, 0.066, 0.078), (0.158, 0.046, 0.044, 0.054)], cz=z)
            k.egg("cap-" + side, toe, "shade", BOOT, "x", [(0.1, 0.05, 0.046, 0.06), (0.124, 0.064, 0.064, 0.08), (0.17, 0.07, 0.07, 0.09), (0.226, 0.064, 0.064, 0.084), (0.262, 0.05, 0.048, 0.062), (0.276, 0.036, 0.028, 0.036)], cz=z)
        elif s == 1:
            k.egg("boot-" + side, foot, "shade", BOOT, "x", [(-0.092, 0.058, 0.042, 0.05), (-0.05, 0.082, 0.082, 0.076), (0.04, 0.088, 0.088, 0.082), (0.12, 0.07, 0.07, 0.08), (0.158, 0.046, 0.044, 0.054)], cz=z)
            k.egg("cap-" + side, toe, "shade", BOOT, "x", [(0.1, 0.05, 0.046, 0.06), (0.15, 0.07, 0.07, 0.09), (0.23, 0.062, 0.062, 0.082), (0.276, 0.04, 0.034, 0.044)], cz=z)
        elif s == 2:
            k.bead("boot-" + side, foot, "shade", BOOT, (0.02, 0.084, m * 0.1), (0.12, 0.084, 0.086), along="x")
            k.bead("cap-" + side, toe, "shade", BOOT, (0.18, 0.07, m * 0.1), (0.095, 0.07, 0.09), along="x")
        else:
            k.bead("boot-" + side, foot, "shade", BOOT, (0.01, 0.1, m * 0.11), (0.115, 0.1, 0.1), along="x")
            k.bead("cap-" + side, toe, "shade", BOOT, (0.17, 0.085, m * 0.11), (0.1, 0.085, 0.1), along="x")
    if s == 0:
        k.egg("bloomers", "pelvis", "sky", CLOTH, "y", [(0.775, 0.0, 0.058, 0.07), (0.788, 0.0, 0.106, 0.128), (0.822, 0.0, 0.14, 0.168), (0.88, 0.0, 0.154, 0.184), (0.95, 0.0, 0.152, 0.18), (1.01, -0.004, 0.136, 0.158), (1.052, -0.008, 0.104, 0.12), (1.074, -0.01, 0.056, 0.064)], exponent=2.3)
        k.egg("vest", "torso", "sunflower", VEST, "y", [(0.99, -0.01, 0.07, 0.086), (1.004, -0.01, 0.122, 0.146), (1.04, -0.012, 0.152, 0.18), (1.1, -0.014, 0.158, 0.186), (1.18, -0.014, 0.146, 0.17), (1.26, -0.012, 0.124, 0.144), (1.326, -0.01, 0.096, 0.11), (1.36, -0.008, 0.056, 0.064)])
        k.egg("band", "torso", "cream", BAND, "y", [(1.092, -0.014, 0.146, 0.172), (1.104, -0.014, 0.164, 0.192), (1.13, -0.014, 0.164, 0.192), (1.156, -0.014, 0.16, 0.188), (1.168, -0.014, 0.142, 0.166)], near={"e": 0.02, "f": 0.02, "p": 0.02})
    elif s == 1:
        k.egg("bloomers", "pelvis", "sky", CLOTH, "y", [(0.775, 0.0, 0.066, 0.08), (0.806, 0.0, 0.13, 0.156), (0.89, 0.0, 0.154, 0.184), (0.99, -0.002, 0.142, 0.166), (1.052, -0.008, 0.104, 0.12), (1.074, -0.01, 0.056, 0.064)], exponent=2.3)
        k.egg("vest", "torso", "sunflower", VEST, "y", [(0.99, -0.01, 0.074, 0.09), (1.02, -0.012, 0.142, 0.168), (1.1, -0.014, 0.158, 0.186), (1.23, -0.012, 0.132, 0.154), (1.326, -0.01, 0.096, 0.11), (1.36, -0.008, 0.056, 0.064)])
        k.egg("band", "torso", "cream", BAND, "y", [(1.086, -0.014, 0.146, 0.172), (1.102, -0.014, 0.166, 0.194), (1.13, -0.014, 0.166, 0.194), (1.16, -0.014, 0.162, 0.19), (1.176, -0.014, 0.142, 0.166)], near={"e": 0.02, "f": 0.02, "p": 0.02})
    elif s == 2:
        k.bead("bloomers", "pelvis", "sky", CLOTH, (0.0, 0.92, 0.0), (0.156, 0.15, 0.186))
        k.bead("vest", "torso", "sunflower", VEST, (-0.012, 1.17, 0.0), (0.156, 0.2, 0.184))
    else:
        k.bead("bloomers", "pelvis", "sky", CLOTH, (0.0, 0.91, 0.0), (0.166, 0.17, 0.2))
        k.bead("vest", "torso", "sunflower", VEST, (-0.012, 1.17, 0.0), (0.166, 0.2, 0.2))
    for side, m in SIDES:
        k.noodle("arm-" + side, "upper-arm-" + side, "ink", CLOTH, 0.0, 0.31, arm, near=under)
        k.noodle("forearm-" + side, "forearm-" + side, "ink", CLOTH, 0.0, 0.27, arm)
    if s == 0:
        k.egg("head", "head", "cream", SKIN, "y", [(1.272, 0.0, 0.056, 0.064), (1.286, 0.0, 0.108, 0.118), (1.318, 0.002, 0.15, 0.16), (1.37, 0.004, 0.18, 0.19), (1.44, 0.006, 0.196, 0.208), (1.52, 0.006, 0.2, 0.212), (1.6, 0.006, 0.196, 0.208), (1.67, 0.004, 0.18, 0.192), (1.726, 0.002, 0.152, 0.164), (1.768, 0.0, 0.114, 0.124), (1.792, 0.0, 0.072, 0.08), (1.804, 0.0, 0.038, 0.042)])
    elif s == 1:
        k.egg("head", "head", "cream", SKIN, "y", [(1.272, 0.0, 0.066, 0.074), (1.302, 0.0, 0.136, 0.146), (1.38, 0.004, 0.184, 0.196), (1.51, 0.006, 0.2, 0.212), (1.63, 0.006, 0.19, 0.202), (1.726, 0.002, 0.152, 0.164), (1.782, 0.0, 0.092, 0.1), (1.804, 0.0, 0.044, 0.048)])
    else:
        k.bead("head", "head", "cream", SKIN, (0.006, 1.538, 0.0), (0.2, 0.266, 0.212))
    top = {"f": 0.1}
    k.bead("helmet", "head", "cherry", SHELL, (-0.004, pick(1.742, 1.742, 1.74, 1.724), 0.0), pick((0.206, 0.124, 0.22), (0.206, 0.126, 0.22), (0.208, 0.13, 0.222), (0.212, 0.146, 0.226)), near=top)
    if s <= 2:
        k.bead("peak", "head", "cherry", SHELL, (pick(0.196, 0.194, 0.186), 1.678, 0.0), pick((0.092, 0.026, 0.13), (0.094, 0.04, 0.132), (0.1, 0.06, 0.14)), near={"f": 0.12, "p": -0.5})
    if s <= 1:
        k.bead("ridge", "head", "cherry", SHELL, (-0.01, pick(1.858, 1.858), 0.0), pick((0.13, 0.026, 0.034), (0.132, 0.04, 0.046)), along="x", near=top)
    if s <= 2:
        eye = pick((0.014, 0.046, 0.026), (0.016, 0.05, 0.03), (0.02, 0.046, 0.04))
        for side, m in SIDES:
            k.bead("eye-" + side, "head", "ink", SKIN, (pick(0.187, 0.187, 0.181), 1.562, m * pick(0.074, 0.078, 0.086)), eye, role="detail")
    k.bead("nose", "head", "cherry", SKIN, (pick(0.2, 0.198, 0.196, 0.186), 1.482, 0.0), pick((0.038, 0.036, 0.042), (0.046, 0.045, 0.048), (0.06, 0.058, 0.062), (0.072, 0.07, 0.076)))
    if s == 0:
        k.bend("smile", "head", "ink", SKIN, [(0.156, 1.434, -0.094, 0.008), (0.172, 1.406, -0.06, 0.016), (0.186, 1.39, 0.0, 0.02), (0.172, 1.406, 0.06, 0.016), (0.156, 1.434, 0.094, 0.008)], role="detail", sagittal=False)
    for side, m in SIDES:
        hand = "hand-" + side
        grip = -0.03 if side == "r" else 0.0
        if s == 0:
            k.noodle("cuff-" + side, hand, "cream", GLOVE, -0.012, 0.014, 0.046)
            k.own("palm-" + side, hand, "cream", GLOVE, [(0.004, 0.0, 0.034, 0.03), (0.034, 0.0, 0.058, 0.048), (0.078, 0.0, 0.066, 0.054), (0.12, 0.0, 0.056, 0.046), (0.14, 0.0, 0.034, 0.03)], w=grip)
            k.own_rope("thumb-" + side, hand, "cream", GLOVE, (0.044, 0.05, grip), (0.08, 0.108, grip), 0.026)
            for name, v in (("index", 0.046), ("middle", 0.0), ("little", -0.046)):
                k.own_rope(name + "-" + side, hand, "cream", GLOVE, (0.12, v, grip), (0.172, v, grip), 0.027)
        elif s == 1:
            k.own("palm-" + side, hand, "cream", GLOVE, [(-0.01, 0.0, 0.038, 0.034), (0.03, 0.0, 0.064, 0.054), (0.092, 0.0, 0.074, 0.06), (0.15, 0.0, 0.064, 0.052), (0.186, 0.0, 0.036, 0.032)], w=grip)
            k.own_rope("thumb-" + side, hand, "cream", GLOVE, (0.044, 0.052, grip), (0.078, 0.102, grip), 0.034)
        else:
            k.own_bead("palm-" + side, hand, "cream", GLOVE, (pick(0, 0, 0.08, 0.07), 0.0, grip), pick(0, 0, (0.1, 0.082, 0.072), (0.11, 0.1, 0.092)))
    rail, rung = pick(0.022, 0.022, 0.03, 0.034), pick(0.016, 0.02, 0.03, 0.03)
    k.own_rope("rail-lower", "ladder", "ink", RAIL, (-1.42, LOW, OUT), (1.42, LOW, OUT), rail, near={"e": 0.3, "p": -0.3})
    k.own_rope("rail-upper", "ladder", "ink", RAIL, (-1.42, HIGH, OUT), (1.42, HIGH, OUT), rail, near={"e": 0.3, "p": 0.6})
    for i, x in enumerate(pick((-1.2, -0.9, -0.6, -0.3, 0.0, 0.3, 0.6, 0.9, 1.2), (-1.2, -0.8, -0.4, 0.0, 0.4, 0.8, 1.2), (-1.2, -0.6, 0.0, 0.6, 1.2), (-1.2, -0.6, 0.0, 0.6, 1.2))):
        k.own_rope("rung-%d" % i, "ladder", "ink", RAIL, (x, LOW, OUT), (x, HIGH, OUT), rung, near={"e": 0.3, "p": 0.3})
    if s <= 1:
        for name, x, v in (("foot-a", -1.42, LOW), ("foot-b", -1.42, HIGH), ("foot-c", 1.42, LOW), ("foot-d", 1.42, HIGH)):
            k.own_bead(name, "ladder", "cherry", FOOT, (x, v, OUT), pick((0.04, 0.04, 0.04), (0.05, 0.05, 0.05)), near={"e": 0.35, "p": 0.7})
    k.finish()
    essence = pick(
        text("A bobble-headed worker marching with a far too long ladder on the shoulder: cherry helmet with peak, sunflower vest bell with a cream band, sky bloomers, cocoa boots, and an ink ladder on edge whose rungs frame the face.", "Ein Arbeiter mit Wackelkopf, der mit einer viel zu langen Leiter auf der Schulter marschiert: kirschroter Helm mit Schirm, gelbe Westenglocke mit cremefarbenem Band, himmelblaue Pluderhose, kakaobraune Stiefel und eine hochkant getragene Tuscheleiter, deren Sprossen das Gesicht rahmen."),
        text("The toy worker: bobble head with helmet, peak and ridge, vest with band, bloomers, hoses, mittens, boots and the ladder with seven rungs and four cherry feet.", "Der Spielzeug-Arbeiter: Wackelkopf mit Helm, Schirm und Kamm, Weste mit Band, Pluderhose, Schläuche, Fäustlinge, Stiefel und die Leiter mit sieben Sprossen und vier kirschroten Füßen."),
        text("The pictogram worker: a big head under a cherry dome on a sunflower and a sky ball, hoses with ball hands and cocoa boots, and a fat ink ladder with five rungs.", "Das Piktogramm des Arbeiters: ein großer Kopf unter kirschroter Kuppel auf einer gelben und einer himmelblauen Kugel, Schläuche mit Kugelhänden und kakaobraunen Stiefeln sowie eine dicke Tuscheleiter mit fünf Sprossen."),
        text("Confetti: a cream head ball with a cherry dome and nose on a sunflower and a sky ball, fat ink hoses, and two long ink rails with five rungs.", "Konfetti: eine cremefarbene Kopfkugel mit kirschroter Kuppel und Nase auf einer gelben und einer himmelblauen Kugel, dicke Tuscheschläuche und zwei lange Tuscheholme mit fünf Sprossen."))
    proportions = pick(
        text("Head 0.53 m of 1.86 m with the helmet, 0.42 m wide (narrower than the other goofy people, so the ladder passes beside it) and 0.40 m deep; helmet 0.44 m wide with a 0.09 m peak; ladder 2.88 m long and 0.40 m on edge, rails 0.044 m, nine rungs 0.032 m, set 0.07 m outwards and 0.055 m lower than the bone so it rests on the shoulder and clears the helmet; boots 0.37 m long.", "Kopf 0,53 m von 1,86 m mit Helm, 0,42 m breit (schmaler als bei den anderen Goofy-Menschen, damit die Leiter daneben vorbeipasst) und 0,40 m tief; Helm 0,44 m breit mit 0,09-m-Schirm; Leiter 2,88 m lang und 0,40 m hochkant, Holme 0,044 m, neun Sprossen 0,032 m, 0,07 m nach außen und 0,055 m tiefer als der Knochen gesetzt, damit sie auf der Schulter liegt und am Helm vorbeigeht; Stiefel 0,37 m lang."),
        text("Head as at 1:50; eyes 0.06 m wide, nose 0.09 m, peak 0.08 m thick, rungs 0.04 m, rail feet 0.1 m balls, hoses 0.06 m.", "Kopf wie bei 1:50; Augen 0,06 m breit, Nase 0,09 m, Schirm 0,08 m dick, Sprossen 0,04 m, Holmfüße 0,1-m-Kugeln, Schläuche 0,06 m."),
        text("Head as at 1:50; nose swollen to 0.12 m, eye dots 0.08 m, peak 0.12 m thick, hoses 1.2 times, hands 0.15 m balls, rails and rungs 0.06 m.", "Kopf wie bei 1:50; Nase auf 0,12 m geschwollen, Augenpunkte 0,08 m, Schirm 0,12 m dick, Schläuche 1,2-fach, Hände 0,15-m-Kugeln, Holme und Sprossen 0,06 m."),
        text("Head as at 1:50; nose swollen to 0.15 m (twice), hoses 1.5 times, hands and boot halves 0.2 m balls, rails 0.07 m, rungs 0.06 m; the person is a small figure, so everything is drawn with the 0.04 mm pen of small figures although the ladder makes the box 2.9 m long (the full pen turns the person into an ink smudge).", "Kopf wie bei 1:50; Nase auf 0,15 m geschwollen (doppelt), Schläuche 1,5-fach, Hände und Stiefelhälften 0,2-m-Kugeln, Holme 0,07 m, Sprossen 0,06 m; die Person ist eine kleine Figur, daher ist alles mit dem 0,04-mm-Stift kleiner Figuren gezeichnet, obwohl die Leiter die Box 2,9 m lang macht (der volle Stift macht aus der Person einen Tuschefleck)."))
    simplified = pick(
        text("The helmet is a dome with a peak blob and a ridge; the vest is a bell with one cream band, the trousers bloomers; sleeves and trouser legs are ink hoses; the glove is cuff, palm, thumb and three finger bumps; the ladder is two ink rails and nine ink rungs with four cherry feet.", "Der Helm ist eine Kuppel mit Schirmklecks und Kamm; die Weste ist eine Glocke mit einem cremefarbenen Band, die Hose eine Pluderhose; Ärmel und Hosenbeine sind Tuscheschläuche; der Handschuh ist Stulpe, Handfläche, Daumen und drei Fingerhöcker; die Leiter besteht aus zwei Tuscheholmen und neun Tuschesprossen mit vier kirschroten Füßen."),
        text("Fingers and cuff merged into a mitten with a thumb; nine rungs typified as seven; fewer sections on head, vest, bloomers and boots.", "Finger und Stulpe sind zum Fäustling mit Daumen verschmolzen; neun Sprossen zu sieben typisiert; weniger Schnitte an Kopf, Weste, Pluderhose und Stiefeln."),
        text("Mitten and thumb merged into one ball per hand; head, vest and bloomers are balls, each boot a heel ball and a toe ball; the band merged into the vest, the ridge into the dome, the rail feet into the rails; five rungs.", "Fäustling und Daumen sind zu einer Kugel je Hand verschmolzen; Kopf, Weste und Pluderhose sind Kugeln, jeder Stiefel eine Fersen- und eine Zehenkugel; das Band ist in der Weste, der Kamm in der Kuppel, die Holmfüße sind in den Holmen aufgegangen; fünf Sprossen."),
        text("The peak merged into the dome.", "Der Schirm ist in der Kuppel aufgegangen."))
    omitted = pick(
        text("Neck, ears, hair, the vest braces and zip, the shirt collar, laces, finger joints and every hatch.", "Hals, Ohren, Haar, Westenträger und Reißverschluss, der Hemdkragen, Schnürsenkel, Fingergelenke und jede Schraffur."),
        text("As at 1:50, and the smile, the cuffs and the fingers.", "Wie bei 1:50, dazu Lächeln, Stulpen und Finger."),
        text("As at 1:100, and the thumbs.", "Wie bei 1:100, dazu die Daumen."),
        text("As at 1:200, and the eyes.", "Wie bei 1:200, dazu die Augen."))
    notes = text("Drawn by hand as a rubber-hose character on the ladder carrier's own rig, one figure for drawing and body at each of the four scales: every part is one round body in space whose projections are the three views, so the carry-walk and the tipping of the ladder move drawing and model alike.", "Von Hand als Gummischlauch-Figur auf dem Rig des Leiterträgers gezeichnet, je Maßstab eine Figur für Zeichnung und Körper: jedes Teil ist ein runder Körper im Raum, dessen Projektionen die drei Ansichten sind, sodass der Tragegang und das Kippen der Leiter Zeichnung und Modell gleich bewegen.")
    decisions = {"essence": essence, "proportions": proportions, "simplified": simplified, "omitted": omitted}
    k.write(decisions, decisions, notes)


for value in sys.argv[1:] or ("50", "100", "200", "500"):
    build(int(value))
