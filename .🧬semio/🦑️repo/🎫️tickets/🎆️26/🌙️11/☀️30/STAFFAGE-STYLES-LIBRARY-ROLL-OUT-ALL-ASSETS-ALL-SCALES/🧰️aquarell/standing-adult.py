"""🧍 Standing adult in aquarell at 1:100, 1:200 and 1:500: ochre hoodie, ultramarine jeans, pale sienna skin, sepia hair, paper sneakers, one soft brush-stroke body per limb segment, ever fewer and larger. Every section is placed by hand; the same sections are the 2D soft body and the 3D solid, so drawing and model are one figure."""
from board import *

PATH = "👤️humans/standing-adult"
KNIT, KNIT_DEEP, DENIM, DENIM_DEEP, SKIN, HAIR, SHOE = "yellow-ochre-pale", "yellow-ochre", "ultramarine-pale", "ultramarine", "burnt-sienna-pale", "sepia", "paper"
FLEECE, JEANS, FLESH, LOCKS, CANVAS = "fleece-sweatshirt", "denim", "skin", "hair", "canvas-sneaker"
EF = (E_, F_)
SIDES = (("l", 1, 1, 0.5), ("r", -1, 2, 6))


class Figure:
    """🧵 One figure at one scale: every soft body is laid on the sheet and, with the same sections, into the body of solids."""

    def __init__(self, scale):
        self.s, self.solids = Sheet(PATH, scale), []

    def part(self, id, bone, sections, swatch, material, tone, z, line=True, cap=None, views=ALL, solid=None):
        self.s.loft(id, bone, sections, swatch, tone, z, views=views, line=line, cap=cap)
        if solid is not False:
            self.solids.append(soft(solid or id, bone, material, swatch, sections, role="body" if line else "texture", tone=tone, flow=3, tips=True if cap is None else cap))


def adult_100():
    f = Figure(100)
    s = f.s
    for side, m, z_leg, z_arm in SIDES:
        f.part(f"sneaker-{side}", f"toe-{side}", [(-0.19, 0.036, 0, 0.032, 0.042), (-0.1, 0.044, 0, 0.044, 0.048), (0.05, 0.026, 0, 0.024, 0.046)], SHOE, CANVAS, 0.95, z_leg - 0.1)
        f.part(f"shank-{side}", f"shank-{side}", [(0.0, -0.004, 0, 0.056, 0.05), (0.14, -0.012, 0, 0.057, 0.052), (0.39, 0, 0, 0.04, 0.038)], DENIM, JEANS, 0.78, z_leg, cap=(0.02, 0.006))
        f.part(f"thigh-{side}", f"thigh-{side}", [(0.0, -0.005, 0.005 * m, 0.088, 0.08), (0.2, 0.0, 0.003 * m, 0.075, 0.068), (0.413, -0.004, 0, 0.055, 0.05)], DENIM, JEANS, 0.78, z_leg + 0.1, cap=(0.02, 0.02))
        f.part(f"thigh-shade-{side}", f"thigh-{side}", [(0.03, 0.03, 0.02, 0.02, 0.02), (0.14, 0.034, 0.022, 0.044, 0.04), (0.4, 0.02, 0.015, 0.018, 0.016)], DENIM_DEEP, JEANS, 0.5, z_leg + 0.2, line=False, views=EF)
        f.part(f"shank-shade-{side}", f"shank-{side}", [(0.03, 0.02, 0.014, 0.014, 0.013), (0.14, 0.018, 0.014, 0.032, 0.028), (0.37, 0.012, 0.01, 0.012, 0.011)], DENIM_DEEP, JEANS, 0.5, z_leg + 0.2, line=False, views=EF)
        f.part(f"hand-{side}", f"hand-{side}", [(0.0, 0.0, 0, 0.032, 0.024), (0.07, 0.01, 0, 0.042, 0.022), (0.15, 0.014, 0, 0.024, 0.016)], SKIN, FLESH, 0.82, z_arm, cap=(0.005, 0.01))
        f.part(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.046, 0.045), (0.21, 0.003, 0, 0.04, 0.038)], KNIT, FLEECE, 0.85, z_arm + 0.1, cap=(0.015, 0.008))
        f.part(f"sleeve-{side}", f"arm-{side}", [(0.0, 0.0, 0, 0.055, 0.055), (0.15, 0.0, 0, 0.051, 0.049), (0.3135, 0.0, 0, 0.045, 0.045)], KNIT, FLEECE, 0.85, z_arm + 0.2, cap=(0.03, 0.015))
    f.part("seat", "pelvis", [(-0.09, 0.01, 0, 0.095, 0.15), (0.0, 0.012, 0, 0.108, 0.168), (0.08, 0.012, 0, 0.1, 0.16)], DENIM, JEANS, 0.78, 3, cap=(0.03, 0.02))
    f.part("hoodie", "torso", [(-0.2, 0.0, 0, 0.105, 0.16), (-0.05, -0.004, 0, 0.11, 0.158), (0.12, 0.0, 0, 0.118, 0.175), (0.24, 0.006, 0, 0.112, 0.188), (0.3, 0.012, 0, 0.078, 0.15)], KNIT, FLEECE, 0.85, 4, cap=(0.02, 0.03))
    f.part("hoodie-shade", "torso", [(-0.18, -0.042, 0.05, 0.03, 0.05), (0.0, -0.05, 0.055, 0.064, 0.1), (0.26, -0.032, 0.05, 0.025, 0.05)], KNIT_DEEP, FLEECE, 0.65, 4.1, line=False, views=EF)
    f.part("hoodie-shade", "torso", [(-0.18, -0.042, -0.05, 0.03, 0.05), (0.0, -0.05, -0.055, 0.064, 0.1), (0.26, -0.032, -0.05, 0.025, 0.05)], KNIT_DEEP, FLEECE, 0.65, 4.1, line=False, views=(P_,), solid=False)
    f.part("hood", "torso", [(0.25, 0.075, 0, 0.045, 0.11), (0.31, 0.065, 0, 0.04, 0.09)], KNIT_DEEP, FLEECE, 0.65, 4.2, cap=(0.03, 0.02))
    f.part("neck", "neck", [(0, 0, 0, 0.05, 0.05), (0.065, 0, 0, 0.045, 0.045)], SKIN, FLESH, 0.82, 4.4, cap=(0.01, 0.008))
    f.part("head", "head", [(-0.05, -0.012, 0, 0.052, 0.046), (-0.01, -0.006, 0, 0.086, 0.068), (0.06, 0.0, 0, 0.098, 0.078), (0.115, 0.005, 0, 0.088, 0.073), (0.14, 0.008, 0, 0.062, 0.054)], SKIN, FLESH, 0.82, 5, cap=(0.02, 0.012))
    f.part("hair", "head", [(0.02, 0.045, 0, 0.05, 0.074), (0.08, 0.032, 0, 0.068, 0.08), (0.135, 0.02, 0, 0.055, 0.056)], HAIR, LOCKS, 0.3, 5.5, views=(E_, P_), cap=(0.02, 0.026))
    f.part("hair", "head", [(0.105, 0.012, 0, 0.08, 0.079), (0.135, 0.01, 0, 0.06, 0.056)], HAIR, LOCKS, 0.3, 5.5, views=(F_,), cap=(0.012, 0.026), solid="hair-top")

    s.ground(E_, "ground-wash", "toe-r", [(-0.16, 0.006), (0.05, 0.014), (0.34, -0.004), (0.15, -0.026), (-0.15, -0.014)])
    s.wash(E_, "nose", "head", [(0.1, 1.61), (0.136, 1.588), (0.104, 1.572)], SKIN, 0.82, 5.1)
    s.glaze(E_, "eye", "head", ring(0.088, 1.622, [0.011, 0.01, 0.011, 0.0105, 0.011, 0.01]), HAIR, 0.3, 5.2)
    s.pencil(E_, "pocket", "torso", [(0.04, 1.12), (0.07, 1.07), (0.082, 1.02)], 4.3)
    s.pencil(E_, "side-seam", "thigh-r", [(-0.005, 0.86), (-0.012, 0.7), (-0.008, 0.52)], 2.3)

    s.ground(F_, "ground-wash", "toe-l", [(-0.2, 0.006), (0.0, 0.014), (0.3, -0.004), (0.1, -0.026), (-0.2, -0.014)])
    s.glaze(F_, "fringe", "head", [(-0.076, 1.6), (-0.074, 1.66), (0.0, 1.672), (0.074, 1.66), (0.076, 1.6), (0.05, 1.645), (0.0, 1.65), (-0.05, 1.645)], HAIR, 0.3, 5.6)
    s.glaze(F_, "eye-r", "head", ring(-0.03, 1.618, [0.011, 0.01, 0.011, 0.0105, 0.011, 0.01]), HAIR, 0.3, 5.2)
    s.glaze(F_, "eye-l", "head", ring(0.03, 1.618, [0.011, 0.0105, 0.011, 0.01, 0.011, 0.0102]), HAIR, 0.3, 5.2)
    s.pencil(F_, "pocket", "torso", [(-0.1, 1.02), (-0.082, 1.12), (0.0, 1.126), (0.08, 1.12), (0.1, 1.02)], 4.3)
    s.pencil(F_, "drawstring", "torso", [(-0.022, 1.41), (-0.028, 1.35), (-0.024, 1.3)], 4.3)

    s.ground(P_, "ground-wash", "toe-r", [(-0.1, -0.2), (0.1, -0.25), (0.28, -0.18), (0.26, 0.0), (0.2, -0.1), (0.05, -0.17)])

    f.solids += [
        blob("eye-l", "head", FLESH, HAIR, (0.062, -0.076, 0.03), (0.011, 0.008, 0.011), role="detail", tone=0.3),
        blob("eye-r", "head", FLESH, HAIR, (0.062, -0.076, -0.03), (0.011, 0.008, 0.011), role="detail", tone=0.3),
        blob("nose", "head", FLESH, SKIN, (0.03, -0.1, 0), (0.02, 0.022, 0.014), tone=0.82),
    ]
    s.body(f.solids)
    s.decisions = {
        "essence": text("The figure at half the size, 17 mm tall: one soft brush-stroke body per limb segment with three placed sections instead of five, a yellow-ochre hoodie with one spindle of full ochre and the hood on the back, ultramarine jeans with a spindle of full pigment on thigh and shank, pale sienna skin, a sepia cap of hair, paper sneakers. The face is two sepia dots and a nose. An ultramarine stroke on the ground under the toes.", "Die Figur in halber Größe, 17 mm hoch: ein weicher Pinselstrich-Körper je Gliedmassenabschnitt mit drei statt fünf gesetzten Schnitten, ein Hoodie in gelbem Ocker mit einer Spindel vollen Ockers und der Kapuze auf dem Rücken, Ultramarin-Jeans mit einer Spindel voller Farbe auf Ober- und Unterschenkel, Haut in heller Siena, eine Sepia-Haarkappe, Sneaker aus Papier. Das Gesicht sind zwei Sepia-Punkte und eine Nase. Ein Ultramarin-Strich am Boden unter den Zehen."),
        "proportions": text("Body height 1.72 m, shoulders 0.49 m with the arms, depth 0.31 m with the feet; head 0.23 m, about 1:7.5. Joints sit on the rig, so every pose bends the strokes where the body bends.", "Körperhöhe 1,72 m, Schultern 0,49 m mit den Armen, Tiefe 0,31 m mit den Füssen; Kopf 0,23 m, etwa 1:7,5. Die Gelenke sitzen auf dem Rig, jede Pose biegt die Striche dort, wo der Körper sich biegt."),
        "simplified": text("The second washes of sleeves, forearms and sneakers are gone; the eyes are painted 22 mm wide so they print; one drawstring, the pocket and one side seam are the pencil that is left.", "Die zweiten Lavierungen von Ärmeln, Unterarmen und Sneakern entfallen; die Augen sind 22 mm breit gemalt, damit sie drucken; eine Kordel, die Tasche und eine Seitennaht sind der verbleibende Bleistift."),
        "omitted": text("Mouth, knee folds, second drawstring, hair parting, fingers, ears, sole line.", "Mund, Kniefalten, zweite Kordel, Scheitel, Finger, Ohren, Sohlenlinie."),
    }
    s.volume_decisions = {
        "essence": text("Twenty-seven soft bodies, the very sections of the 1:100 drawing: one loaded-brush loft per limb segment, the spindles of full pigment proud on the front of torso, thighs and shanks, hood, hair cap and fringe cap in sepia, two eye dots and a nose.", "Siebenundzwanzig weiche Körper, genau die Schnitte der Zeichnung 1:100: ein Loft mit vollem Pinsel je Gliedmassenabschnitt, die Spindeln voller Farbe stehen vorn an Rumpf, Ober- und Unterschenkeln vor, Kapuze, Haarkappe und Stirnkappe in Sepia, zwei Augenpunkte und eine Nase."),
        "proportions": text("As the 1:100 drawing; second washes proud by 5 to 12 mm.", "Wie die Zeichnung 1:100; zweite Lavierungen stehen 5 bis 12 mm vor."),
        "simplified": text("Each solid is bound to one bone and overlaps its neighbour at the joint; the hoodie is rigid on the torso.", "Jeder Körper hängt an einem Knochen und überlappt den Nachbarn am Gelenk; der Hoodie ist starr am Rumpf."),
        "omitted": text("Pencil strokes (pocket, seam, drawstring); the ground stroke (paint on the paper).", "Bleistiftstriche (Tasche, Naht, Kordel); der Bodenstrich (Farbe auf dem Papier)."),
    }
    s.write()


def adult_200():
    f = Figure(200)
    s = f.s
    for side, m, z_leg, z_arm in SIDES:
        f.part(f"shoe-{side}", f"toe-{side}", [(-0.19, 0.036, 0, 0.036, 0.045), (0.05, 0.028, 0, 0.028, 0.046)], SHOE, CANVAS, 0.95, z_leg - 0.1)
        f.part(f"shank-{side}", f"shank-{side}", [(0.0, -0.006, 0, 0.057, 0.052), (0.39, 0, 0, 0.042, 0.04)], DENIM, JEANS, 0.78, z_leg, cap=(0.02, 0.006))
        f.part(f"thigh-{side}", f"thigh-{side}", [(0.0, -0.004, 0.004 * m, 0.086, 0.078), (0.413, -0.004, 0, 0.056, 0.052)], DENIM, JEANS, 0.78, z_leg + 0.1, cap=(0.02, 0.02))
        f.part(f"hand-{side}", f"hand-{side}", [(0.0, 0.004, 0, 0.034, 0.026), (0.13, 0.012, 0, 0.03, 0.022)], SKIN, FLESH, 0.82, z_arm, cap=(0.005, 0.012))
        f.part(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.046, 0.045), (0.22, 0.003, 0, 0.04, 0.04)], KNIT, FLEECE, 0.85, z_arm + 0.1, cap=(0.015, 0.01))
        f.part(f"sleeve-{side}", f"arm-{side}", [(0.0, 0.0, 0, 0.056, 0.055), (0.3135, 0.0, 0, 0.046, 0.046)], KNIT, FLEECE, 0.85, z_arm + 0.2, cap=(0.03, 0.015))
    f.part("thigh-shade", "thigh-r", [(0.03, 0.03, 0.02, 0.022, 0.022), (0.16, 0.036, 0.022, 0.046, 0.042), (0.4, 0.02, 0.015, 0.018, 0.018)], DENIM_DEEP, JEANS, 0.5, 2.3, line=False, views=EF)
    f.part("seat", "pelvis", [(-0.09, 0.01, 0, 0.097, 0.152), (0.08, 0.012, 0, 0.102, 0.162)], DENIM, JEANS, 0.78, 3, cap=(0.03, 0.02))
    f.part("hoodie", "torso", [(-0.2, 0.0, 0, 0.106, 0.16), (0.1, 0.0, 0, 0.117, 0.172), (0.27, 0.008, 0, 0.1, 0.18)], KNIT, FLEECE, 0.85, 4, cap=(0.02, 0.05))
    f.part("hoodie-shade", "torso", [(-0.16, -0.046, 0.05, 0.035, 0.06), (0.05, -0.054, 0.055, 0.066, 0.1), (0.25, -0.034, 0.05, 0.028, 0.05)], KNIT_DEEP, FLEECE, 0.65, 4.1, line=False, views=EF)
    f.part("hoodie-shade", "torso", [(-0.16, -0.046, -0.05, 0.035, 0.06), (0.05, -0.054, -0.055, 0.066, 0.1), (0.25, -0.034, -0.05, 0.028, 0.05)], KNIT_DEEP, FLEECE, 0.65, 4.1, line=False, views=(P_,), solid=False)
    f.part("head", "head", [(-0.11, 0.03, 0, 0.045, 0.045), (-0.03, -0.004, 0, 0.075, 0.062), (0.06, 0.0, 0, 0.098, 0.078), (0.14, 0.008, 0, 0.062, 0.054)], SKIN, FLESH, 0.82, 5, cap=(0.01, 0.012))
    f.part("hair", "head", [(0.03, 0.042, 0, 0.052, 0.076), (0.135, 0.02, 0, 0.056, 0.058)], HAIR, LOCKS, 0.3, 5.5, views=(E_, P_), cap=(0.02, 0.026))
    f.part("hair", "head", [(0.105, 0.012, 0, 0.08, 0.079), (0.135, 0.01, 0, 0.06, 0.056)], HAIR, LOCKS, 0.3, 5.5, views=(F_,), cap=(0.012, 0.026), solid="hair-top")

    s.ground(E_, "ground-wash", "toe-r", [(-0.16, 0.01), (0.05, 0.02), (0.36, -0.004), (0.15, -0.04), (-0.15, -0.02)])
    s.ground(F_, "ground-wash", "toe-l", [(-0.2, 0.01), (0.0, 0.02), (0.32, -0.004), (0.1, -0.04), (-0.2, -0.02)])
    s.ground(P_, "ground-wash", "toe-r", [(-0.08, -0.2), (0.12, -0.26), (0.3, -0.16), (0.26, 0.0), (0.18, -0.12)])
    s.body(f.solids)
    s.decisions = {
        "essence": text("A quarter of the size, 8.6 mm tall: head and neck are one pale sienna stroke under a sepia touch of hair, the hoodie one ochre body with a single spindle of full ochre, each arm two strokes ending in a skin dot, each leg two ultramarine strokes so the knee still bends, one spindle of full ultramarine on the near thigh, a paper touch for each shoe. No face and no pencil. The ground stroke stays.", "Ein Viertel der Größe, 8,6 mm hoch: Kopf und Hals sind ein Strich in heller Siena unter einem Sepia-Haartupfer, der Hoodie ein Ockerkörper mit einer einzigen Spindel vollen Ockers, jeder Arm zwei Striche, die in einem Hautpunkt enden, jedes Bein zwei Ultramarinstriche, damit das Knie noch beugt, eine Spindel volles Ultramarin auf dem nahen Oberschenkel, ein Papiertupfer je Schuh. Kein Gesicht und kein Bleistift. Der Bodenstrich bleibt."),
        "proportions": text("Body height 1.72 m, 0.49 m wide, 0.31 m deep; every soft body has two or three placed sections.", "Körperhöhe 1,72 m, 0,49 m breit, 0,31 m tief; jeder weiche Körper hat zwei oder drei gesetzte Schnitte."),
        "simplified": text("Neck and head are one body on the head bone; the hood merges into the hoodie; one second wash on the torso and one on the legs.", "Hals und Kopf sind ein Körper am Kopfknochen; die Kapuze geht im Hoodie auf; eine zweite Lavierung am Rumpf und eine an den Beinen."),
        "omitted": text("Face, nose, hood, fringe glaze, pocket, drawstrings, seams, shank spindles, far-leg spindle.", "Gesicht, Nase, Kapuze, Stirnlasur, Tasche, Kordeln, Nähte, Unterschenkelspindeln, Spindel des fernen Beins."),
    }
    s.volume_decisions = {
        "essence": text("Nineteen soft bodies, the sections of the 1:200 drawing: twelve limb strokes, seat, hoodie with its ochre spindle proud at the front, the ultramarine spindle on the right thigh, head with neck, hair cap and fringe cap.", "Neunzehn weiche Körper, die Schnitte der Zeichnung 1:200: zwölf Gliedmassenstriche, Gesäss, Hoodie mit seiner Ockerspindel, die vorn vorsteht, die Ultramarinspindel am rechten Oberschenkel, Kopf mit Hals, Haarkappe und Stirnkappe."),
        "proportions": text("As the 1:200 drawing; spindles proud by 8 to 15 mm.", "Wie die Zeichnung 1:200; Spindeln stehen 8 bis 15 mm vor."),
        "simplified": text("Two or three placed sections per body.", "Zwei oder drei gesetzte Schnitte je Körper."),
        "omitted": text("Face, hood; the ground stroke (paint on the paper).", "Gesicht, Kapuze; der Bodenstrich (Farbe auf dem Papier)."),
    }
    s.write()


def adult_500():
    f = Figure(500)
    s = f.s
    for side, m, z_leg, z_arm in SIDES:
        f.part(f"shoe-{side}", f"toe-{side}", [(-0.19, 0.038, 0, 0.038, 0.048), (0.045, 0.03, 0, 0.03, 0.046)], SHOE, CANVAS, 0.95, z_leg - 0.1)
        f.part(f"leg-{side}", f"thigh-{side}", [(0.0, 0.0, 0.0, 0.085, 0.076), (0.45, -0.004, 0.008 * m, 0.06, 0.056), (0.8, 0.0, 0.01 * m, 0.045, 0.042)], DENIM, JEANS, 0.78, z_leg, cap=(0.02, 0.01))
        f.part(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.046, 0.045), (0.245, 0.006, 0, 0.032, 0.03)], KNIT, FLEECE, 0.85, z_arm, cap=(0.015, 0.009))
        f.part(f"hand-{side}", f"hand-{side}", [(-0.002, 0.001, 0, 0.028, 0.025), (0.081, 0.008, 0.006 * m, 0.036, 0.023), (0.159, 0.012, 0.012 * m, 0.023, 0.017)], SKIN, FLESH, 0.82, z_arm + 0.03, cap=(0.008, 0.014))
        f.part(f"sleeve-{side}", f"arm-{side}", [(0.0, 0.0, 0, 0.056, 0.055), (0.3135, 0.0, 0, 0.046, 0.046)], KNIT, FLEECE, 0.85, z_arm + 0.1, cap=(0.03, 0.015))
    f.part("drop", "thigh-r", [(0.05, 0.03, 0.02, 0.025, 0.025), (0.3, 0.034, 0.02, 0.045, 0.04), (0.7, 0.02, 0.015, 0.02, 0.02)], DENIM_DEEP, JEANS, 0.5, 2.3, line=False, views=EF)
    f.part("torso", "torso", [(-0.24, 0.0, 0, 0.1, 0.155), (0.1, 0.0, 0, 0.116, 0.172), (0.27, 0.008, 0, 0.1, 0.18)], KNIT, FLEECE, 0.85, 4, cap=(0.02, 0.05))
    f.part("head", "head", [(-0.1, 0.028, 0, 0.046, 0.046), (0.04, 0.0, 0, 0.096, 0.077), (0.14, 0.008, 0, 0.062, 0.054)], SKIN, FLESH, 0.82, 5, cap=(0.01, 0.012))
    f.part("hair", "head", [(0.04, 0.04, 0, 0.055, 0.078), (0.135, 0.02, 0, 0.056, 0.058)], HAIR, LOCKS, 0.3, 5.5, views=(E_, P_), cap=(0.02, 0.026))
    f.part("hair", "head", [(0.105, 0.012, 0, 0.08, 0.079), (0.135, 0.01, 0, 0.06, 0.056)], HAIR, LOCKS, 0.3, 5.5, views=(F_,), cap=(0.012, 0.026), solid="hair-top")

    s.ground(E_, "ground-wash", "toe-r", [(-0.18, 0.02), (0.1, 0.04), (0.42, -0.01), (0.15, -0.08), (-0.16, -0.04)])
    s.ground(F_, "ground-wash", "toe-l", [(-0.22, 0.02), (0.0, 0.04), (0.36, -0.01), (0.1, -0.08), (-0.2, -0.04)])
    s.ground(P_, "ground-wash", "toe-r", [(-0.06, -0.2), (0.14, -0.28), (0.34, -0.14), (0.28, 0.02), (0.18, -0.12)])
    s.body(f.solids)
    s.decisions = {
        "essence": text("The figure as a sign, 3.4 mm tall: a pale sienna head dot under a touch of sepia, one ochre wash for the hoodie, one ultramarine stroke per leg from hip to ankle with a paper touch of shoe, two thin ochre strokes and a sienna hand per arm so a raised or bent arm still reads, and a single drop of full ultramarine on the near leg. The ultramarine dash on the ground stays.", "Die Figur als Zeichen, 3,4 mm hoch: ein Kopfpunkt in heller Siena unter einem Sepiatupfer, eine Ockerlavierung für den Hoodie, ein Ultramarinstrich je Bein von der Hüfte bis zum Knöchel mit einem Papiertupfer als Schuh, zwei dünne Ockerstriche und eine Sienahand je Arm, damit ein gehobener oder gebeugter Arm noch lesbar ist, und ein einziger Tropfen volles Ultramarin am nahen Bein. Der Ultramarin-Strich am Boden bleibt."),
        "proportions": text("Body height 1.72 m, 0.49 m wide, 0.31 m deep. Arms and legs are painted at their true width (0.09 to 0.17 m, under 0.35 mm on paper): a wider stroke would close the figure into a block.", "Körperhöhe 1,72 m, 0,49 m breit, 0,31 m tief. Arme und Beine sind in wahrer Breite gemalt (0,09 bis 0,17 m, unter 0,35 mm auf dem Papier): ein breiterer Strich würde die Figur zum Block schliessen."),
        "simplified": text("Thigh and shank are one stroke on the thigh bone (the hip still moves, the knee does not), the ochre forearm ends at the wrist and the sienna hand turns on its own bone; the hoodie reaches over the seat; neck and head are one body.", "Ober- und Unterschenkel sind ein Strich am Oberschenkelknochen (die Hüfte bewegt sich noch, das Knie nicht), der ockerfarbene Unterarm endet am Handgelenk und die sienafarbene Hand dreht sich am eigenen Knochen; der Hoodie reicht über das Gesäss; Hals und Kopf sind ein Körper."),
        "omitted": text("Fingers, seat, face, hood, every pencil line, the spindle of the hoodie.", "Finger, Gesäss, Gesicht, Kapuze, jede Bleistiftlinie, die Spindel des Hoodies."),
    }
    s.volume_decisions = {
        "essence": text("Fifteen soft bodies, the sections of the 1:500 drawing: two leg strokes with shoe touches, four sleeve strokes and two sienna hands, the hoodie body, head, hair cap and fringe cap, and the ultramarine drop proud on the front of the right leg.", "Fünfzehn weiche Körper, die Schnitte der Zeichnung 1:500: zwei Beinstriche mit Schuhtupfern, vier Ärmelstriche und zwei sienafarbene Hände, der Hoodie-Körper, Kopf, Haarkappe und Stirnkappe und der Ultramarintropfen, der vorn am rechten Bein vorsteht."),
        "proportions": text("As the 1:500 drawing; the drop stands 10 mm proud.", "Wie die Zeichnung 1:500; der Tropfen steht 10 mm vor."),
        "simplified": text("One body per leg on the thigh bone, two sleeve strokes and one hand per arm.", "Ein Körper je Bein am Oberschenkelknochen, zwei Ärmelstriche und eine Hand je Arm."),
        "omitted": text("Fingers, seat, face; the ground dash (paint on the paper).", "Finger, Gesäss, Gesicht; der Bodenstrich (Farbe auf dem Papier)."),
    }
    s.write()


if __name__ == "__main__":
    adult_100()
    adult_200()
    adult_500()
