"""🏀 Goofy basketball player at 1:50, 1:100, 1:200 and 1:500: every number below is placed by hand in standing rest-pose metres (ahead, up, left; the rig rests with its hips at the origin and is lifted by the leg length) or in the frame of a bone.

Usage: python3 basketball-player.py [scale…]
See ./b_more.py, ./board.py and ../🎚️goofy-scale-rules.md
"""
import math
import sys

from b_more import Y, Fig, text

SLUG = "👤️humans/basketball-player"
LIFT = 1.0466
SKIN, HAIR, NYLON, COTTON, SHOE, BALL = "skin", "hair", "nylon-clothing", "cotton-clothing", "leather-shoe", "ball-composite"
ARM = {50: 0.03, 100: 0.03, 200: 0.036, 500: 0.045}
LEG = {50: 0.034, 100: 0.034, 200: 0.041, 500: 0.051}
C = (0.35, 1.166, -0.4)


def ring(plane, radius, r, steps):
    points = []
    for i in range(steps + 1):
        a = math.radians(i * 360 / steps)
        c, s = radius * math.cos(a), radius * math.sin(a)
        points.append((C[0] + c, C[1], C[2] + s, r, r) if plane == "level" else (C[0], C[1] + c, C[2] + s, r, r))
    return points


def build(d):
    f = Fig(SLUG, d, lift=LIFT, pen=0.04 if d == 500 else None)
    for s, m in (("l", 1), ("r", -1)):
        f.limb("thigh-" + s, "thigh-" + s, "ink", SKIN, 0.02, 0.4838, LEG[d])
        f.limb("shank-" + s, "shank-" + s, "ink", SKIN, 0.0, 0.455, LEG[d])
        f.limb("arm-" + s, "upper-arm-" + s, "ink", SKIN, 0.0, 0.3503, ARM[d])
        f.limb("forearm-" + s, "forearm-" + s, "ink", SKIN, 0.0, 0.2916, ARM[d])
        if d == 50:
            f.lump("shoe-" + s, "foot-" + s, "grass", SHOE, "x", [(-0.1, 0.055, 0.033, 0.04), (-0.08, 0.064, 0.06, 0.062), (-0.03, 0.074, 0.074, 0.07), (0.05, 0.08, 0.08, 0.076), (0.14, 0.076, 0.076, 0.088), (0.22, 0.064, 0.064, 0.086), (0.265, 0.046, 0.044, 0.06), (0.278, 0.032, 0.024, 0.032)], cz=m * 0.1)
            f.own_orb("cuff-" + s, "hand-" + s, "cream", SKIN, [0.0, 0, 0], [0.024, 0.05, 0.05])
            f.own_orb("palm-" + s, "hand-" + s, "cream", SKIN, [0.078, 0, 0], [0.07, 0.07, 0.054])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", SKIN, [0.044, 0.054, 0], [0.084, 0.115, 0], 0.027)
            for name, v in (("index", 0.05), ("middle", 0.0), ("little", -0.05)):
                f.own_pill(name + "-" + s, "hand-" + s, "cream", SKIN, [0.12, v, 0], [0.18, v * 1.08, 0], 0.028)
        elif d == 100:
            f.lump("shoe-" + s, "foot-" + s, "grass", SHOE, "x", [(-0.1, 0.055, 0.033, 0.04), (-0.076, 0.066, 0.062, 0.064), (0.0, 0.078, 0.078, 0.072), (0.13, 0.077, 0.077, 0.088), (0.225, 0.063, 0.063, 0.084), (0.276, 0.036, 0.03, 0.04)], cz=m * 0.1)
            f.own_lump("palm-" + s, "hand-" + s, "cream", SKIN, [(-0.015, 0, 0.028, 0.026), (0.0, 0, 0.05, 0.042), (0.034, 0, 0.066, 0.054), (0.092, 0, 0.074, 0.058), (0.145, 0, 0.068, 0.054), (0.174, 0, 0.05, 0.042), (0.188, 0, 0.028, 0.026)])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", SKIN, [0.05, 0.058, 0], [0.086, 0.118, 0], 0.03)
        elif d == 200:
            f.worb("shoe-" + s, "foot-" + s, "grass", SHOE, (0.085, 0.08, m * 0.1), (0.18, 0.08, 0.085))
            f.own_orb("palm-" + s, "hand-" + s, "cream", SKIN, [0.08, 0, 0], [0.09, 0.082, 0.074])
        else:
            f.worb("shoe-" + s, "foot-" + s, "grass", SHOE, (0.075, 0.1, m * 0.105), (0.175, 0.1, 0.1))
            f.own_orb("palm-" + s, "hand-" + s, "cream", SKIN, [0.075, 0, 0], [0.105, 0.1, 0.1])
    if d == 50:
        f.lump("shorts", "pelvis", "sky", NYLON, "y", [(0.68, -0.005, 0.06, 0.08), (0.693, -0.005, 0.105, 0.14), (0.725, -0.005, 0.14, 0.18), (0.79, -0.006, 0.158, 0.2), (0.88, -0.008, 0.162, 0.206), (0.98, -0.01, 0.156, 0.198), (1.08, -0.014, 0.14, 0.176), (1.15, -0.018, 0.11, 0.136), (1.185, -0.02, 0.06, 0.074)], exponent=2.3)
        f.lump("jersey", "chest", "cherry", NYLON, "y", [(1.13, -0.035, 0.05, 0.062), (1.143, -0.035, 0.09, 0.112), (1.17, -0.035, 0.122, 0.15), (1.22, -0.035, 0.138, 0.172), (1.29, -0.035, 0.148, 0.186), (1.37, -0.035, 0.152, 0.194), (1.45, -0.035, 0.148, 0.19), (1.53, -0.035, 0.132, 0.168), (1.585, -0.035, 0.1, 0.124), (1.612, -0.035, 0.058, 0.07)])
        f.worb("number", "chest", "cream", NYLON, (0.106, 1.4, 0), (0.02, 0.07, 0.06), role="detail", views="f")
        f.lump("head", "head", "cream", SKIN, "y", [(1.47, -0.05, 0.066, 0.078), (1.483, -0.05, 0.114, 0.136), (1.509, -0.049, 0.15, 0.18), (1.549, -0.048, 0.176, 0.21), (1.609, -0.045, 0.192, 0.236), (1.679, -0.044, 0.2, 0.247), (1.749, -0.044, 0.197, 0.245), (1.814, -0.044, 0.186, 0.228), (1.869, -0.046, 0.166, 0.198), (1.909, -0.045, 0.134, 0.16), (1.935, -0.045, 0.098, 0.116), (1.949, -0.045, 0.055, 0.064)])
        f.lump("band", "head", "sunflower", COTTON, "y", [(1.812, -0.044, 0.16, 0.196), (1.824, -0.044, 0.196, 0.24), (1.85, -0.045, 0.198, 0.24), (1.876, -0.046, 0.186, 0.224), (1.888, -0.046, 0.15, 0.18)])
        f.lump("hair", "head", "shade", HAIR, "y", [(1.88, -0.047, 0.165, 0.2), (1.91, -0.047, 0.16, 0.19), (1.945, -0.047, 0.14, 0.165), (1.972, -0.047, 0.105, 0.122), (1.99, -0.047, 0.05, 0.06)])
        for s, m in (("l", 1), ("r", -1)):
            f.worb("eye-" + s, "head", "ink", SKIN, (0.14, 1.734, m * 0.082), (0.014, 0.05, 0.025), role="detail", turn=(Y, m * -22), views="f")
        f.ell("e", "eye-r", "head", "ink", 0.088, 1.734, 0.021, 0.048, role="detail")
        f.worb("nose", "head", "cherry", SKIN, (0.156, 1.655, 0), (0.04, 0.038, 0.044))
        f.rope("smile", "head", "ink", SKIN, [(0.114, 1.615, -0.124, 0.007, 0.006), (0.118, 1.597, -0.105, 0.015, 0.011), (0.122, 1.566, -0.062, 0.022, 0.014), (0.126, 1.552, 0.0, 0.026, 0.015), (0.122, 1.566, 0.062, 0.022, 0.014), (0.118, 1.597, 0.105, 0.015, 0.011), (0.114, 1.615, 0.124, 0.007, 0.006)], role="detail", views="f")
        f.blob("e", "smile", "head", "ink", [(0.006, 1.606), (0.064, 1.58), (0.122, 1.602), (0.09, 1.545), (0.038, 1.552)], role="detail")
        f.worb("ball", "ball", "sunflower", BALL, C, (0.13, 0.13, 0.13))
        f.rope("seam-level", "ball", "ink", BALL, ring("level", 0.126, 0.012, 16), role="detail", views="ef")
        f.rope("seam-cross", "ball", "ink", BALL, ring("cross", 0.126, 0.012, 16), role="detail", views="ep")
    elif d == 100:
        f.lump("shorts", "pelvis", "sky", NYLON, "y", [(0.681, -0.005, 0.066, 0.086), (0.705, -0.005, 0.124, 0.16), (0.77, -0.006, 0.154, 0.196), (0.88, -0.008, 0.162, 0.206), (1.02, -0.012, 0.15, 0.19), (1.13, -0.017, 0.122, 0.152), (1.184, -0.02, 0.062, 0.076)], exponent=2.3)
        f.lump("jersey", "chest", "cherry", NYLON, "y", [(1.131, -0.035, 0.056, 0.07), (1.155, -0.035, 0.108, 0.134), (1.21, -0.035, 0.136, 0.17), (1.31, -0.035, 0.15, 0.19), (1.43, -0.035, 0.15, 0.192), (1.54, -0.035, 0.128, 0.162), (1.611, -0.035, 0.06, 0.072)])
        f.lump("head", "head", "cream", SKIN, "y", [(1.471, -0.05, 0.07, 0.084), (1.492, -0.05, 0.13, 0.156), (1.54, -0.048, 0.172, 0.206), (1.62, -0.045, 0.194, 0.239), (1.71, -0.044, 0.2, 0.247), (1.81, -0.044, 0.187, 0.229), (1.885, -0.045, 0.154, 0.184), (1.948, -0.045, 0.064, 0.074)])
        f.lump("band", "head", "sunflower", COTTON, "y", [(1.806, -0.044, 0.16, 0.196), (1.822, -0.044, 0.198, 0.242), (1.852, -0.045, 0.2, 0.242), (1.882, -0.046, 0.186, 0.224), (1.896, -0.046, 0.15, 0.18)])
        f.lump("hair", "head", "shade", HAIR, "y", [(1.884, -0.047, 0.165, 0.2), (1.925, -0.047, 0.154, 0.182), (1.966, -0.047, 0.114, 0.134), (1.99, -0.047, 0.05, 0.06)])
        for s, m in (("l", 1), ("r", -1)):
            f.worb("eye-" + s, "head", "ink", SKIN, (0.138, 1.734, m * 0.084), (0.02, 0.052, 0.028), role="detail", turn=(Y, m * -22), views="f")
        f.ell("e", "eye-r", "head", "ink", 0.088, 1.734, 0.025, 0.052, role="detail")
        f.worb("nose", "head", "cherry", SKIN, (0.157, 1.653, 0), (0.044, 0.044, 0.048))
        f.rope("smile", "head", "ink", SKIN, [(0.114, 1.606, -0.112, 0.012, 0.01), (0.122, 1.568, -0.06, 0.027, 0.018), (0.127, 1.552, 0.0, 0.031, 0.02), (0.122, 1.568, 0.06, 0.027, 0.018), (0.114, 1.606, 0.112, 0.012, 0.01)], role="detail", views="f")
        f.blob("e", "smile", "head", "ink", [(0.004, 1.61), (0.064, 1.582), (0.124, 1.606), (0.092, 1.54), (0.036, 1.548)], role="detail")
        f.worb("ball", "ball", "sunflower", BALL, C, (0.13, 0.13, 0.13))
        f.rope("seam-level", "ball", "ink", BALL, ring("level", 0.118, 0.021, 12), role="detail", views="ef")
    else:
        f.worb("shorts", "pelvis", "sky", NYLON, (-0.008, 0.93, 0), (0.162, 0.255, 0.206))
        f.worb("jersey", "chest", "cherry", NYLON, (-0.035, 1.37, 0), (0.152, 0.245, 0.194))
        f.worb("head", "head", "cream", SKIN, (-0.045, 1.71, 0), (0.2, 0.245, 0.247))
        if d == 200:
            f.worb("band", "head", "sunflower", COTTON, (-0.045, 1.855, 0), (0.194, 0.06, 0.238))
            f.worb("hair", "head", "shade", HAIR, (-0.047, 1.925, 0), (0.156, 0.068, 0.186))
            for s, m in (("l", 1), ("r", -1)):
                f.worb("eye-" + s, "head", "ink", SKIN, (0.136, 1.734, m * 0.086), (0.022, 0.042, 0.032), role="detail", turn=(Y, m * -22), views="f")
            f.ell("e", "eye-r", "head", "ink", 0.088, 1.734, 0.032, 0.042, role="detail")
            f.worb("nose", "head", "cherry", SKIN, (0.152, 1.65, 0), (0.06, 0.06, 0.06))
            f.worb("ball", "ball", "sunflower", BALL, C, (0.13, 0.13, 0.13))
        else:
            f.worb("hair", "head", "shade", HAIR, (-0.047, 1.895, 0), (0.172, 0.1, 0.21))
            f.worb("nose", "head", "cherry", SKIN, (0.15, 1.65, 0), (0.07, 0.07, 0.07))
            f.worb("ball", "ball", "sunflower", BALL, C, (0.14, 0.14, 0.14))
    hand = lambda s: ["cuff-" + s, "index-" + s, "middle-" + s, "little-" + s, "thumb-" + s, "palm-" + s]
    leg = lambda s: ["thigh-" + s, "shank-" + s, "shoe-" + s]
    ball = ["ball", "seam-level", "seam-cross"]
    f.order("e", "arm-l", "forearm-l", *hand("l"), *leg("l"), *leg("r"), "shorts", "jersey", "arm-r", "head", "eye-r", "smile", "nose", "hair", "band", "forearm-r", *hand("r"), *ball)
    f.order("f", "thigh-l", "shank-l", "thigh-r", "shank-r", "shoe-l", "shoe-r", "shorts", "jersey", "number", "arm-l", "arm-r", "head", "eye-l", "eye-r", "smile", "nose", "hair", "band", "forearm-l", *hand("l"), "forearm-r", *hand("r"), *ball)
    f.order("p", "shoe-l", "shoe-r", "shank-l", "thigh-l", "shank-r", "thigh-r", *hand("l"), *hand("r"), "forearm-l", "forearm-r", "shorts", *ball, "jersey", "arm-l", "arm-r", "nose", "head", "band", "hair")
    return f


NOTES = text(
    "Drawn by hand as a rubber-hose character on the player's own rig: a cream bobble head under a sunflower sweatband and a cocoa flat-top, a cherry barrel jersey with a cream number patch, sky baggy shorts, ink hose limbs, cream mitten gloves, grass high-top bump shoes and a sunflower ball with two ink seams on the ball bone. Every part is one round body that stands in the drawing and in the model alike, so the three views agree in every pose.",
    "Von Hand als Gummischlauch-Figur auf dem Rig des Spielers gezeichnet: ein cremefarbener Wackelkopf unter gelbem Schweißband und kakaobraunem Bürstenschnitt, ein kirschrotes Tonnentrikot mit cremefarbenem Nummernfleck, himmelblaue Schlabbershorts, Tuscheschlauch-Glieder, cremefarbene Fäustlinge, grasgrüne Knubbel-Basketballschuhe und ein gelber Ball mit zwei Tuschenähten am Ballknochen. Jedes Teil ist ein runder Körper, der in Zeichnung und Modell gleich steht, die drei Ansichten stimmen daher in jeder Pose überein.")
DECISIONS = {
    50: (
        {"essence": text("A lanky bobble-headed dribbler: long ink hoses, a huge head with a sweatband, and a ball as big as his jersey number is proud.", "Ein schlaksiger Dribbler mit Wackelkopf: lange Tuscheschläuche, ein riesiger Kopf mit Schweißband und ein Ball, so groß wie die Nummer stolz ist."),
         "proportions": text("Head 0.48 m of the 1.99 m he measures at rest (1.85 m in the dribble), 0.40 m deep and 0.49 m wide, sweatband and flat-top to 1.99 m; jersey 0.39 m and shorts 0.41 m wide, the shorts reach down to 0.68 m; shoes 0.38 m long; ball 0.26 m instead of 0.24 m. Shoulder, hip, hand and foot positions are those of the realistic player.", "Kopf 0,48 m der 1,99 m, die er in Ruhe misst (1,85 m im Dribbling), 0,40 m tief und 0,49 m breit, Schweißband und Bürstenschnitt bis 1,99 m; Trikot 0,39 m und Shorts 0,41 m breit, die Shorts reichen bis 0,68 m hinab; Schuhe 0,38 m lang; Ball 0,26 m statt 0,24 m. Schulter-, Hüft-, Hand- und Fußlage sind die des realistischen Spielers."),
         "simplified": text("Limbs are uniform ink hoses, one per bone; each hand is a cuff, a palm, a thumb and three finger bumps on the hand bone; the face is two pie eyes, a ball nose and a wide grin; the ball has a level and a cross seam as ink rings.", "Glieder sind gleichmäßige Tuscheschläuche, einer je Knochen; jede Hand ist Bündchen, Handballen, Daumen und drei Fingerhöcker am Handknochen; das Gesicht sind zwei Pie-Augen, eine Kugelnase und ein breites Grinsen; der Ball hat eine waagerechte und eine Quernaht als Tuscheringe."),
         "omitted": text("Neck, ears, muscles, knee and elbow joints, the finger bone's own motion, jersey trim, laces, socks, the curved seams of the ball and every hatch.", "Hals, Ohren, Muskeln, Knie- und Ellbogengelenke, die Eigenbewegung des Fingerknochens, Trikotsäume, Schnürsenkel, Socken, die gebogenen Ballnähte und jede Schraffur.")},
        {"essence": text("A bobble head on a barrel on long hoses, with a ball: every solid is a ball, a hose, a ring or a stack of round sections.", "Ein Wackelkopf auf einer Tonne auf langen Schläuchen, mit Ball: jeder Körper ist eine Kugel, ein Schlauch, ein Ring oder ein Stapel runder Schnitte."),
         "proportions": text("Head a stack of twelve sections, the sweatband a roll of five sections 0.01 m proud of it, the flat-top a dome of five; jersey and shorts stacks of ten and nine.", "Kopf ein Stapel aus zwölf Schnitten, das Schweißband eine Rolle aus fünf Schnitten 0,01 m davor, der Bürstenschnitt eine Kuppel aus fünf; Trikot und Shorts Stapel aus zehn und neun."),
         "simplified": text("One ink capsule per limb bone; glove of cuff ball, palm ball, thumb and three finger capsules; shoe one stack of eight sections on the foot bone; the seams are two closed lofts round the ball.", "Eine Tuschekapsel je Gliedknochen; Handschuh aus Bündchenkugel, Ballenkugel, Daumen und drei Fingerkapseln; Schuh ein Stapel aus acht Schnitten am Fußknochen; die Nähte sind zwei geschlossene Lofts um den Ball."),
         "omitted": text("Neck, ears, joints, trim, laces and socks.", "Hals, Ohren, Gelenke, Säume, Schnürsenkel und Socken.")}),
    100: (
        {"essence": text("The toy dribbler: bobble head with sweatband, barrel jersey, mittens and a ball with one seam.", "Der Spielzeug-Dribbler: Wackelkopf mit Schweißband, Tonnentrikot, Fäustlinge und ein Ball mit einer Naht."),
         "proportions": text("Head, band and flat-top keep their 1:50 size; nose swollen to 0.09 m, eyes to 0.055 m across, the grin is 0.06 m thick, the seam 0.04 m; hoses keep their radius.", "Kopf, Band und Bürstenschnitt behalten ihre 1:50-Größe; Nase auf 0,09 m, Augen auf 0,055 m Breite geschwollen, das Grinsen ist 0,06 m dick, die Naht 0,04 m; Schläuche behalten ihren Radius."),
         "simplified": text("Cuff and fingers merged into one mitten with a thumb; blobs with six to eight sections; one seam instead of two.", "Bündchen und Finger zu einem Fäustling mit Daumen verschmolzen; Kleckse mit sechs bis acht Schnitten; eine Naht statt zwei."),
         "omitted": text("Number patch and the cross seam.", "Nummernfleck und die Quernaht.")},
        {"essence": text("The toy body: stacks of four to eight sections, mittens, blob shoes, a ball with one ring.", "Der Spielzeugkörper: Stapel aus vier bis acht Schnitten, Fäustlinge, Klecksschuhe, ein Ball mit einem Ring."),
         "proportions": text("As the drawing: big top unchanged, face marks swollen to the 0.4 mm contour.", "Wie die Zeichnung: großer Kopf unverändert, Gesichtsmarken auf die 0,4-mm-Kontur geschwollen."),
         "simplified": text("Mitten as one stack and a thumb capsule; shoe a stack of six sections.", "Fäustling als ein Stapel und eine Daumenkapsel; Schuh ein Stapel aus sechs Schnitten."),
         "omitted": text("Number patch, cross seam.", "Nummernfleck, Quernaht.")}),
    200: (
        {"essence": text("The pictogram dribbler: balls on long hoses, a yellow band on the head, a yellow ball at the hand.", "Der Piktogramm-Dribbler: Kugeln auf langen Schläuchen, gelbes Band am Kopf, gelber Ball an der Hand."),
         "proportions": text("Hoses 1.2 times thicker; nose swollen to 0.12 m, eye dots to 0.06 m, the band to 0.12 m high; hands 0.16 m balls, shoes 0.16 m high.", "Schläuche 1,2-mal dicker; Nase auf 0,12 m, Augenpunkte auf 0,06 m, das Band auf 0,12 m Höhe geschwollen; Hände 0,16-m-Kugeln, Schuhe 0,16 m hoch."),
         "simplified": text("Every blob is one ball; hand one ball; shoe one ball.", "Jeder Klecks ist eine Kugel; Hand eine Kugel; Schuh eine Kugel."),
         "omitted": text("Grin, thumbs and the seams.", "Grinsen, Daumen und die Nähte.")},
        {"essence": text("The pictogram body: ellipsoids and capsules only.", "Der Piktogrammkörper: nur Ellipsoide und Kapseln."),
         "proportions": text("As the drawing; every ball is typed once and stands in body and views.", "Wie die Zeichnung; jede Kugel ist einmal gesetzt und steht in Körper und Ansichten."),
         "simplified": text("Head, band, hair, jersey and shorts one ellipsoid each.", "Kopf, Band, Haar, Trikot und Shorts je ein Ellipsoid."),
         "omitted": text("Grin, thumbs, seams.", "Grinsen, Daumen, Nähte.")}),
    500: (
        {"essence": text("The confetti dribbler: a big cream head over a red and a blue ball on fat ink hoses, and a yellow ball beside him.", "Der Konfetti-Dribbler: ein großer cremefarbener Kopf über einer roten und einer blauen Kugel auf dicken Tuscheschläuchen, daneben ein gelber Ball."),
         "proportions": text("Hoses 1.5 times thicker; hands and shoes swollen to 0.2 m, nose to 0.14 m, the flat-top to 0.2 m high, the ball to 0.28 m.", "Schläuche 1,5-mal dicker; Hände und Schuhe auf 0,2 m, Nase auf 0,14 m, der Bürstenschnitt auf 0,2 m Höhe, der Ball auf 0,28 m geschwollen."),
         "simplified": text("The sweatband is dropped under the swollen hair cap.", "Das Schweißband entfällt unter der geschwollenen Haarkappe."),
         "omitted": text("Eyes, band and everything smaller.", "Augen, Band und alles Kleinere.")},
        {"essence": text("The confetti body: seventeen balls and capsules.", "Der Konfettikörper: siebzehn Kugeln und Kapseln."),
         "proportions": text("As the drawing.", "Wie die Zeichnung."),
         "simplified": text("Hair cap one ball, no band.", "Haarkappe eine Kugel, kein Band."),
         "omitted": text("Eyes, band.", "Augen, Band.")}),
}

for scale in [int(a) for a in sys.argv[1:]] or [50, 100, 200, 500]:
    build(scale).write(*DECISIONS[scale], notes=NOTES)
