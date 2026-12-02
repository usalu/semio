"""🧍 Goofy standing adult at 1:100, 1:200 and 1:500: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 standing-adult.py [100 200 500]
"""
import sys

from board import Figure, Y, text

SLUG = "👤️humans/standing-adult"
SKIN, KNIT, DENIM, CANVAS = "skin", "fleece-sweatshirt", "denim", "canvas-sneaker"
SIDES = (("l", 1), ("r", -1))


def hoses(f, leg, arm, wrist):
    """One ink hose per limb bone; the arms bow outwards to `wrist` so that the hands hang beside the shorts."""
    for s, m in SIDES:
        f.limb("thigh-" + s, "thigh-" + s, "ink", DENIM, 0.02, 0.41325, leg)
        f.limb("shank-" + s, "shank-" + s, "ink", DENIM, 0.0, 0.39, leg)
        f.limb("arm-" + s, "arm-" + s, "ink", KNIT, 0.0, 0.3135, arm, 0.0, m * wrist * 0.58)
        f.limb("forearm-" + s, "forearm-" + s, "ink", KNIT, 0.0, 0.247, arm, m * wrist * 0.58, m * wrist)


def paint(f, hand, face, top):
    """Far to near per view: `hand` the ids of one hand without the side, `face` the marks on the head per view, `top` what sits on the head."""
    h = lambda s: [id + "-" + s for id in hand]
    f.paint("e", "arm-l", "forearm-l", *h("l"), "thigh-l", "shank-l", "shoe-l", "thigh-r", "shank-r", "shoe-r", "shorts", "jumper", "arm-r", "head", *face["e"], *top, "forearm-r", *h("r"))
    f.paint("f", "thigh-l", "shank-l", "thigh-r", "shank-r", "shoe-l", "shoe-r", "shorts", "jumper", "arm-l", "arm-r", "head", *face["f"], *top, "forearm-l", *h("l"), "forearm-r", *h("r"))
    f.paint("p", "shoe-l", "shoe-r", "shank-l", "thigh-l", "shank-r", "thigh-r", "shorts", "jumper", *reversed(h("l")), "forearm-l", "arm-l", *reversed(h("r")), "forearm-r", "arm-r", *face["p"], "head", *top)


def toy():
    f = Figure(SLUG, 100)
    hoses(f, 0.031, 0.028, 0.062)
    for s, m in SIDES:
        f.orb("shoe-" + s, "foot-" + s, "sunflower", CANVAS, (0.085, 0.07, m * 0.09), (0.165, 0.07, 0.082))
        w = m * 0.062
        f.pad("palm-" + s, "hand-" + s, "cream", SKIN, [(-0.012, 0.0, 0.03, 0.028), (0.03, 0.0, 0.058, 0.048), (0.09, 0.0, 0.068, 0.054), (0.15, 0.0, 0.058, 0.046), (0.18, 0.0, 0.03, 0.026)], w=w)
        f.pad("thumb-" + s, "hand-" + s, "cream", SKIN, [(0.03, 0.058, 0.02, 0.02), (0.05, 0.075, 0.036, 0.034), (0.078, 0.094, 0.036, 0.034), (0.1, 0.106, 0.02, 0.02)], w=w)
    f.skin("shorts", "pelvis", "cherry", DENIM, "y", [(0.618, 0.0, 0.06, 0.075), (0.65, 0.0, 0.118, 0.142), (0.72, 0.0, 0.146, 0.172), (0.8, 0.0, 0.149, 0.175), (0.9, 0.0, 0.138, 0.161), (0.98, 0.0, 0.115, 0.132), (1.017, 0.0, 0.06, 0.07)], exponent=2.3)
    f.skin("jumper", "torso", "sky", KNIT, "y", [(0.958, 0.0, 0.055, 0.066), (0.99, 0.0, 0.112, 0.133), (1.06, 0.0, 0.138, 0.163), (1.13, 0.0, 0.141, 0.167), (1.25, 0.0, 0.124, 0.143), (1.35, 0.0, 0.095, 0.106), (1.4, 0.0, 0.055, 0.065)])
    f.skin("head", "head", "cream", SKIN, "y", [(1.212, -0.02, 0.07, 0.085), (1.24, -0.019, 0.135, 0.162), (1.3, -0.017, 0.176, 0.212), (1.38, -0.014, 0.196, 0.242), (1.47, -0.014, 0.199, 0.247), (1.56, -0.014, 0.185, 0.226), (1.63, -0.015, 0.15, 0.18), (1.675, -0.015, 0.1, 0.118), (1.69, -0.015, 0.055, 0.064)])
    f.orb("cap", "head", "sunflower", KNIT, (-0.018, 1.585, 0), (0.2, 0.135, 0.246), views="p")
    f.blob("e", "cap", "head", "sunflower", [(-0.215, 1.58), (-0.14, 1.69), (-0.02, 1.72), (0.11, 1.68), (0.18, 1.595), (-0.02, 1.572)])
    f.blob("f", "cap", "head", "sunflower", [(-0.243, 1.58), (-0.16, 1.69), (0.0, 1.72), (0.16, 1.69), (0.243, 1.58), (0.0, 1.598)])
    f.orb("pompom", "head", "cherry", KNIT, (-0.035, 1.73, 0), (0.045, 0.045, 0.045))
    for s, m in SIDES:
        f.ball("eye-" + s, "head", "ink", SKIN, (0.171, 1.475, m * 0.08), (0.015, 0.05, 0.026), role="detail", turn=(Y, m * -22))
        f.ell("f", "eye-" + s, "head", "ink", m * 0.08, 1.475, 0.026, 0.05, role="detail")
    f.ell("e", "eye", "head", "ink", 0.14, 1.475, 0.022, 0.05, role="detail")
    f.orb("nose", "head", "cherry", SKIN, (0.176, 1.398, 0), (0.042, 0.042, 0.045))
    f.rope("smile", "head", "ink", SKIN, [(0.146, 1.35, -0.112, 0.012, 0.01), (0.151, 1.318, -0.066, 0.026, 0.016), (0.156, 1.3, 0.0, 0.03, 0.018), (0.151, 1.318, 0.066, 0.026, 0.016), (0.146, 1.35, 0.112, 0.012, 0.01)], role="detail", sagittal=False)
    paint(f, ["thumb", "palm"], {"e": ["eye", "smile", "nose"], "f": ["eye-l", "eye-r", "smile", "nose"], "p": ["nose"]}, ["cap", "pompom"])
    f.write({
        "essence": text("The toy person: a cream bobble head under a yellow cap on a blue pear and red shorts, ink hoses, mittens and bump shoes.", "Der Spielzeugmensch: ein cremefarbener Wackelkopf unter gelber Mütze auf blauer Birne und roten Shorts, Tuscheschläuche, Fäustlinge und Knubbelschuhe."),
        "proportions": text("Head 0.48 m of 1.72 m as at 1:50; pompom swollen from 0.07 to 0.09 m and nose from 0.07 to 0.085 m, thumb 0.07 m thick, smile 0.06 m thick, so every colour is at least twice the 0.4 mm contour on paper.", "Kopf 0,48 m von 1,72 m wie bei 1:50; Bommel von 0,07 auf 0,09 m und Nase von 0,07 auf 0,085 m geschwollen, Daumen 0,07 m dick, Lächeln 0,06 m dick, damit jede Farbe auf dem Papier mindestens das Doppelte der 0,4-mm-Kontur misst."),
        "simplified": text("The glove is a mitten (palm with the fingers in it, and a thumb); the shoe is one ellipse; head, jumper and shorts are one loft each, the same in the three views; the cap brim is merged into the cap.", "Der Handschuh ist ein Fäustling (Handfläche samt Fingern und ein Daumen); der Schuh ist eine Ellipse; Kopf, Pulli und Shorts sind je ein Loft, derselbe in den drei Ansichten; die Mützenkrempe ist in der Mütze aufgegangen."),
        "omitted": text("Buttons, cuffs, single fingers, cap brim, neck, ears and hair.", "Knöpfe, Bündchen, einzelne Finger, Mützenkrempe, Hals, Ohren und Haare.")}, {
        "essence": text("A bobble head on a pear: three soft stacks on ink hoses with mittens and bump shoes.", "Ein Wackelkopf auf einer Birne: drei weiche Stapel auf Tuscheschläuchen mit Fäustlingen und Knubbelschuhen."),
        "proportions": text("Head 0.48 m high, 0.40 m deep and 0.49 m wide; jumper 0.33 m and shorts 0.35 m wide; mittens 0.19 m long, shoes 0.33 m ellipsoids, pompom 0.09 m, nose 0.085 m.", "Kopf 0,48 m hoch, 0,40 m tief und 0,49 m breit; Pulli 0,33 m und Shorts 0,35 m breit; Fäustlinge 0,19 m lang, Schuhe 0,33-m-Ellipsoide, Bommel 0,09 m, Nase 0,085 m."),
        "simplified": text("Head of nine, jumper and shorts of seven sections; a mitten is two lofts on the hand bone, a shoe one ellipsoid on the foot bone, the cap one ellipsoid; one capsule per limb bone.", "Kopf aus neun, Pulli und Shorts aus sieben Schnitten; ein Fäustling sind zwei Lofts am Handknochen, ein Schuh ein Ellipsoid am Fußknochen, die Mütze ein Ellipsoid; eine Kapsel je Gliedknochen."),
        "omitted": text("Buttons, cuffs, single fingers, cap brim, neck, ears and hair.", "Knöpfe, Bündchen, einzelne Finger, Mützenkrempe, Hals, Ohren und Haare.")})


def ball_hand(f, r, wrist):
    for s, m in SIDES:
        f.pad("hand-" + s, "hand-" + s, "cream", SKIN, [(0.005, 0.0, 0.3 * r, 0.3 * r), (0.03, 0.0, 0.85 * r, 0.85 * r), (0.07, 0.0, r, r), (0.11, 0.0, 0.85 * r, 0.85 * r), (0.135, 0.0, 0.3 * r, 0.3 * r)], w=m * wrist)


def pictogram():
    f = Figure(SLUG, 200)
    hoses(f, 0.037, 0.034, 0.062)
    ball_hand(f, 0.06, 0.062)
    for s, m in SIDES:
        f.orb("shoe-" + s, "foot-" + s, "sunflower", CANVAS, (0.075, 0.075, m * 0.09), (0.158, 0.075, 0.085))
    f.orb("shorts", "pelvis", "cherry", DENIM, (0.0, 0.82, 0), (0.15, 0.205, 0.176))
    f.orb("jumper", "torso", "sky", KNIT, (0.0, 1.17, 0), (0.142, 0.225, 0.168))
    f.orb("head", "head", "cream", SKIN, (-0.012, 1.45, 0), (0.194, 0.24, 0.248))
    f.orb("cap", "head", "sunflower", KNIT, (-0.014, 1.585, 0), (0.194, 0.135, 0.246), views="p")
    f.blob("e", "cap", "head", "sunflower", [(-0.2, 1.585), (-0.135, 1.69), (-0.015, 1.72), (0.11, 1.68), (0.178, 1.595), (-0.015, 1.572)])
    f.blob("f", "cap", "head", "sunflower", [(-0.243, 1.58), (-0.16, 1.69), (0.0, 1.72), (0.16, 1.69), (0.243, 1.58), (0.0, 1.598)])
    f.orb("pompom", "head", "cherry", KNIT, (-0.03, 1.735, 0), (0.06, 0.06, 0.06))
    for s, m in SIDES:
        f.ball("eye-" + s, "head", "ink", SKIN, (0.162, 1.475, m * 0.085), (0.016, 0.052, 0.03), role="detail", turn=(Y, m * -22))
        f.ell("f", "eye-" + s, "head", "ink", m * 0.085, 1.475, 0.03, 0.052, role="detail")
    f.ell("e", "eye", "head", "ink", 0.128, 1.475, 0.03, 0.052, role="detail")
    f.orb("nose", "head", "cherry", SKIN, (0.153, 1.385, 0), (0.052, 0.052, 0.052))
    paint(f, ["hand"], {"e": ["eye", "nose"], "f": ["eye-l", "eye-r", "nose"], "p": ["nose"]}, ["cap", "pompom"])
    f.write({
        "essence": text("The person pictogram: a big cream ball with a yellow cap and a red nose on a blue ball and a red ball, ink limbs with cream and yellow dots.", "Das Menschen-Piktogramm: eine große cremefarbene Kugel mit gelber Mütze und roter Nase auf einer blauen und einer roten Kugel, Tuscheglieder mit cremefarbenen und gelben Punkten."),
        "proportions": text("Head 0.48 m of 1.72 m; hoses 1.2 times as fat (0.074 and 0.068 m); hands 0.12 m balls, nose 0.1 m, pompom 0.12 m and eye dots 0.06 m by 0.1 m, each swollen to stand beside the 0.3 mm contour.", "Kopf 0,48 m von 1,72 m; Schläuche 1,2-mal so dick (0,074 und 0,068 m); Hände 0,12-m-Kugeln, Nase 0,1 m, Bommel 0,12 m und Augenpunkte 0,06 m mal 0,1 m, alle geschwollen, um neben der 0,3-mm-Kontur zu bestehen."),
        "simplified": text("Head, jumper and shorts are ellipses; a hand is one ball, a shoe one ellipse; the cap is a crescent outline in the two elevations.", "Kopf, Pulli und Shorts sind Ellipsen; eine Hand ist eine Kugel, ein Schuh eine Ellipse; die Mütze ist in den beiden Aufrissen ein Sichelumriss."),
        "omitted": text("Smile, thumbs, buttons, cuffs, fingers, neck, ears and hair.", "Lächeln, Daumen, Knöpfe, Bündchen, Finger, Hals, Ohren und Haare.")}, {
        "essence": text("Three ellipsoids on ink capsules with ball hands and ellipsoid shoes.", "Drei Ellipsoide auf Tuschekapseln mit Kugelhänden und Ellipsoidschuhen."),
        "proportions": text("Head 0.39 m by 0.48 m by 0.50 m, jumper 0.45 m and shorts 0.41 m high, leg hoses 0.074 m, arm hoses 0.068 m, hands 0.12 m, nose 0.1 m, pompom 0.12 m.", "Kopf 0,40 m mal 0,48 m mal 0,50 m, Pulli 0,45 m und Shorts 0,41 m hoch, Beinschläuche 0,074 m, Armschläuche 0,068 m, Hände 0,12 m, Nase 0,1 m, Bommel 0,12 m."),
        "simplified": text("Head, jumper and shorts are ellipsoids instead of stacks; a hand is one loft ball on the hand bone; one capsule per limb bone.", "Kopf, Pulli und Shorts sind Ellipsoide statt Stapel; eine Hand ist eine Loftkugel am Handknochen; eine Kapsel je Gliedknochen."),
        "omitted": text("Smile, thumbs, buttons, cuffs, fingers, neck, ears and hair.", "Lächeln, Daumen, Knöpfe, Bündchen, Finger, Hals, Ohren und Haare.")})


def confetti():
    f = Figure(SLUG, 500, pen=0.04)
    hoses(f, 0.046, 0.042, 0.062)
    ball_hand(f, 0.06, 0.062)
    for s, m in SIDES:
        f.orb("shoe-" + s, "foot-" + s, "sunflower", CANVAS, (0.085, 0.078, m * 0.092), (0.168, 0.078, 0.088))
    f.orb("shorts", "pelvis", "cherry", DENIM, (0.0, 0.82, 0), (0.15, 0.205, 0.176))
    f.orb("jumper", "torso", "sky", KNIT, (0.0, 1.17, 0), (0.142, 0.225, 0.168))
    f.orb("head", "head", "cream", SKIN, (-0.015, 1.45, 0), (0.2, 0.24, 0.248))
    f.orb("cap", "head", "sunflower", KNIT, (-0.018, 1.64, 0), (0.17, 0.085, 0.21))
    f.orb("pompom", "head", "cherry", KNIT, (-0.03, 1.74, 0), (0.05, 0.05, 0.05))
    f.orb("nose", "head", "cherry", SKIN, (0.168, 1.4, 0), (0.05, 0.05, 0.05))
    paint(f, ["hand"], {"e": ["nose"], "f": ["nose"], "p": ["nose"]}, ["cap", "pompom"])
    f.write({
        "essence": text("A stack of four dots, yellow, cream, blue, red, on ink legs: a person the size of a comma who still has a nose.", "Ein Stapel aus vier Tupfern, gelb, creme, blau, rot, auf Tuschebeinen: ein Mensch in der Größe eines Kommas, der noch eine Nase hat."),
        "proportions": text("Head 0.48 m of 1.72 m (1 mm of 3.4 mm on paper); a person is a small figure here and is drawn with the 0.1 mm contour (pen 0.04); hoses 1.5 times as fat (0.092 and 0.084 m), hands 0.12 m, nose and pompom 0.1 m, the cap a 0.17 m lens on top.", "Kopf 0,48 m von 1,72 m (1 mm von 3,4 mm auf dem Papier); ein Mensch ist hier eine kleine Figur und wird mit der 0,1-mm-Kontur gezeichnet (Stift 0,04); Schläuche 1,5-mal so dick (0,092 und 0,084 m), Hände 0,12 m, Nase und Bommel 0,1 m, die Mütze eine 0,17-m-Linse obenauf."),
        "simplified": text("Every part is an ellipse or a hose; the cap is a lens on the head instead of a crescent.", "Jedes Teil ist eine Ellipse oder ein Schlauch; die Mütze ist eine Linse auf dem Kopf statt einer Sichel."),
        "omitted": text("Eyes, smile, thumbs, buttons and everything below 0.1 m.", "Augen, Lächeln, Daumen, Knöpfe und alles unter 0,1 m.")}, {
        "essence": text("Four ellipsoids stacked on fat ink capsules, ball hands, ellipsoid shoes, a ball nose.", "Vier gestapelte Ellipsoide auf dicken Tuschekapseln, Kugelhände, Ellipsoidschuhe, eine Kugelnase."),
        "proportions": text("Leg hoses 0.092 m, arm hoses 0.084 m, hands 0.12 m, shoes 0.34 m by 0.16 m, cap lens 0.34 m by 0.42 m and 0.17 m high, nose and pompom 0.1 m balls.", "Beinschläuche 0,092 m, Armschläuche 0,084 m, Hände 0,12 m, Schuhe 0,34 m mal 0,16 m, Mützenlinse 0,34 m mal 0,42 m und 0,17 m hoch, Nase und Bommel 0,1-m-Kugeln."),
        "simplified": text("The cap is a lens that swells out of the top of the head; no eyes; one capsule per limb bone.", "Die Mütze ist eine Linse, die oben aus dem Kopf quillt; keine Augen; eine Kapsel je Gliedknochen."),
        "omitted": text("Eyes, smile, thumbs and buttons.", "Augen, Lächeln, Daumen und Knöpfe.")})


SCALES = {"100": toy, "200": pictogram, "500": confetti}
for scale in sys.argv[1:] or SCALES:
    SCALES[scale]()
