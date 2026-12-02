"""🧶 The elderly person knitting in aquarell at 1:50, 1:100, 1:200 and 1:500: an alizarin cardigan and grey trousers under a grey bun of hair on a bench of sienna strokes and pale pillow boards, with an ochre ball of yarn beside them.

Every number is placed by hand in the frame of its bone (u along the bone, v its normal, w lateral); the kit lays each placed body into the three views and into the model.
Run: `python3 elderly-person-knitting.py [50 100 200 500]`.
"""
import sys
from c_kit import *

PATH = "👤️humans/elderly-person-knitting"
SKIN, HAIR, CARDI, TROUSER, SHOE, YARN, WOOD, NEEDLE = "skin", "hair", "wool-cardigan", "wool-trousers", "leather-shoe", "wool-yarn", "wood-bench", "aluminium-needle"
NOTES = text(
    "Painted by hand for the aquarell style on the rig of the knitting person; the realistic asset was only read for the size of the bench, the seat height, the bone lengths, the joint positions and the extents of each scale.",
    "Von Hand für den Aquarell-Stil auf dem Rig der strickenden Person gemalt; das realistische Asset wurde nur für die Grösse der Bank, die Sitzhöhe, die Knochenlängen, die Gelenklagen und die Ausmasse jedes Massstabs gelesen.",
)
ZL, ZR = (0.4, 0.6, 0.3), (6.6, 0.6, 0.3)


def ground(s, e, f, p):
    s.ground(E_, "ground-wash", "ground", e)
    s.ground(F_, "ground-wash", "ground", f)
    s.ground(P_, "ground-wash", "ground", p)


def frames(k, thick, rail=True, stretcher=True, leg=True):
    for side, z in (("l", ZL), ("r", ZR)):
        bone = f"frame-{side}"
        k.tube(f"post-{side}", bone, [(0.56 * thick, 0.016, 0, 0.055, thick), (0.4, 0.02, 0, 0.055, thick), (0.84, 0.03, 0, 0.045, thick)], "burnt-sienna", WOOD, 0.45, z)
        if leg:
            k.tube(f"leg-{side}", bone, [(0.56 * thick, -0.43, 0, 0.035, thick), (0.39, -0.425, 0, 0.035, thick)], "burnt-sienna", WOOD, 0.45, (z[0], 1.6, 0.3))
        if rail:
            k.tube(f"rail-{side}", bone, [(0.34, 0.0, 0, 0.055, thick * 0.9), (0.345, -0.22, 0, 0.055, thick * 0.9), (0.34, -0.44, 0, 0.055, thick * 0.9)], "burnt-sienna", WOOD, 0.45, (z[0] + 0.02, 1.55, 0.32))
        if stretcher:
            k.tube(f"stretcher-{side}", bone, [(0.17, 0.0, 0, 0.03, 0.018), (0.17, -0.43, 0, 0.03, 0.018)], "burnt-sienna", WOOD, 0.45, (z[0] + 0.01, 0.55, 0.28))


def scale50():
    k = Kit(PATH, 50)
    frames(k, 0.022)
    k.tube("tie", "frame-l", [(0.17, -0.2, -0.92, 0.03, 0.018), (0.172, -0.2, -0.46, 0.03, 0.018), (0.17, -0.2, 0, 0.03, 0.018)], "burnt-sienna", WOOD, 0.45, (0.5, 0.5, 0.25))
    for i, u in enumerate((0.05, 0.16, 0.27, 0.38)):
        k.disc(f"seat-slat-{i}", "seat", (u, -0.016), -0.76, 0.44, (0.047, 0.024), "burnt-sienna-pale", WOOD, 0.8, (1.5, 1.0, 0.5))
    for i, u in enumerate((0.045, 0.15, 0.255)):
        k.disc(f"back-slat-{i}", "backrest", (u, 0.0), -0.76, 0.44, (0.041, 0.016), "burnt-sienna-pale", WOOD, 0.8, (1.4, 0.5, 0.8))
    k.disc("seat-shade", "seat", (0.39, -0.028), -0.74, 0.3, (0.03, 0.012), "burnt-sienna", WOOD, 0.5, (1.55, 1.05, 0.55), line=False, views=(E_, F_))
    k.disc("seat-glaze", "seat", (0.38, -0.034), -0.74, -0.3, (0.026, 0.01), "shadow-blue", WOOD, 0.6, (1.56, 1.06, 0.56), line=False, views=(E_, F_))
    k.flat("seat-shade", "seat", [(0.0, 0.0, -0.745), (0.2, 0.0, -0.75), (0.42, 0.0, -0.745), (0.42, 0.0, -0.68), (0.2, 0.0, -0.69), (0.01, 0.0, -0.675)], "burnt-sienna", 0.5, 0.55, role="texture", filled=True, closed=True, views=(P_,))
    for i, (u0, u1) in enumerate(((0.045, 0.047), (0.255, 0.253))):
        k.pencil(f"back-grain-{i}", "backrest", [(u0, -0.017, -0.6), (u1, -0.017, -0.1), (u0, -0.017, 0.3)], 0.55, views=(F_,))
    for side, m, leg, arm in (("l", 1, (1.0, 3.0, 1.2), (0.9, 4.0, 3.4)), ("r", -1, (2.0, 3.0, 1.2), (6.0, 4.0, 3.4))):
        k.soft(f"shoe-{side}", f"toe-{side}", [(-0.185, 0.04, 0, 0.036, 0.038), (-0.13, 0.048, 0, 0.046, 0.045), (-0.04, 0.036, 0, 0.036, 0.047), (0.02, 0.028, 0, 0.028, 0.047), (0.05, 0.022, 0, 0.022, 0.042)], "sepia", SHOE, 0.3, (leg[0] - 0.1, leg[1] + 0.6, leg[2] - 0.2))
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, 0.0, 0, 0.062, 0.056), (0.1, -0.006, 0, 0.064, 0.056), (0.28, -0.004, 0, 0.05, 0.046), (0.4, 0.0, 0, 0.044, 0.04)], "neutral-tint-pale", TROUSER, 0.75, (leg[0], leg[1] + 0.4, leg[2]), cap=(0.03, 0.012))
        k.soft(f"shank-shade-{side}", f"shank-{side}", [(0.04, 0.018, 0.014, 0.016, 0.014), (0.12, 0.016, 0.014, 0.034, 0.028), (0.27, 0.014, 0.012, 0.024, 0.022), (0.38, 0.012, 0.01, 0.012, 0.011)], "neutral-tint", TROUSER, 0.45, (leg[0] + 0.05, leg[1] + 0.45, leg[2] + 0.05), line=False, views=(E_, F_), proud=(0.014, 0.004))
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.0, 0.006, 0.008 * m, 0.082, 0.092), (0.15, 0.006, 0.008 * m, 0.078, 0.088), (0.3, 0.002, 0.004 * m, 0.07, 0.074), (0.393, 0.0, 0, 0.062, 0.062)], "neutral-tint-pale", TROUSER, 0.75, (leg[0] + 0.1, leg[1], leg[2] + 0.8), cap=(0.03, 0.03))
        k.soft(f"thigh-shade-{side}", f"thigh-{side}", [(0.05, -0.03, 0.03, 0.02, 0.024), (0.16, -0.032, 0.032, 0.034, 0.04), (0.3, -0.03, 0.026, 0.028, 0.032), (0.38, -0.026, 0.02, 0.014, 0.016)], "neutral-tint", TROUSER, 0.45, (leg[0] + 0.15, leg[1] + 0.05, leg[2] + 0.85), line=False, views=(E_, F_), proud=(-0.012, 0.012))
        k.soft(f"hand-{side}", f"hand-{side}", [(0.0, 0.0, 0, 0.02, 0.03), (0.05, 0.004, 0, 0.022, 0.04), (0.1, 0.006, 0, 0.02, 0.036), (0.15, 0.008, 0, 0.014, 0.026)], "burnt-sienna-pale", SKIN, 0.82, (arm[0], arm[1] + 0.5, arm[2] + 0.2), cap=(0.006, 0.01))
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.043, 0.042), (0.11, 0.002, 0, 0.04, 0.039), (0.225, 0.002, 0, 0.034, 0.035)], "alizarin-pale", CARDI, 0.8, (arm[0] + 0.1, arm[1] + 0.1, arm[2] + 0.1), cap=(0.015, 0.008))
        k.soft(f"forearm-shade-{side}", f"forearm-{side}", [(0.01, 0.012, 0.01, 0.011, 0.011), (0.1, 0.012, 0.01, 0.021, 0.02), (0.2, 0.01, 0.008, 0.011, 0.011)], "alizarin", CARDI, 0.5, (arm[0] + 0.15, arm[1] + 0.15, arm[2] + 0.15), line=False, views=(E_, F_), proud=(0.01, 0.003))
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.052, 0.052), (0.12, 0.002, 0, 0.05, 0.048), (0.299, 0, 0, 0.043, 0.043)], "alizarin-pale", CARDI, 0.8, (arm[0] + 0.2, arm[1], arm[2]), cap=(0.03, 0.015))
        k.soft(f"sleeve-shade-{side}", f"arm-{side}", [(0.03, 0.014, 0.012, 0.013, 0.013), (0.12, 0.014, 0.014, 0.028, 0.026), (0.28, 0.012, 0.01, 0.015, 0.015)], "alizarin", CARDI, 0.5, (arm[0] + 0.25, arm[1] + 0.05, arm[2] + 0.05), line=False, views=(E_, F_), proud=(0.012, 0.004))
        k.pencil(f"needle-{side}", f"needle-{side}", [(-0.15, 0.0, 0), (0.0, 0.002, 0), (0.14, 0.0, 0)], (arm[0] + 0.6, 4.7, 3.7), material=NEEDLE)
    k.soft("trousers-seat", "pelvis", [(-0.07, 0.01, 0, 0.1, 0.17), (0.0, 0.012, 0, 0.115, 0.19), (0.1, 0.02, 0, 0.1, 0.18)], "neutral-tint-pale", TROUSER, 0.75, (3.0, 2.0, 2.2), cap=(0.014, 0.02))
    k.soft("cardigan-waist", "lumbar", [(-0.05, 0.0, 0, 0.12, 0.186), (0.06, 0.0, 0, 0.118, 0.18), (0.18, 0.004, 0, 0.12, 0.182)], "alizarin-pale", CARDI, 0.8, (3.4, 2.4, 2.6), cap=(0.012, 0.01))
    k.soft("waist-glaze", "lumbar", [(-0.03, -0.05, 0.07, 0.02, 0.04), (0.05, -0.054, 0.075, 0.032, 0.06), (0.14, -0.05, 0.07, 0.02, 0.04)], "shadow-blue", CARDI, 0.6, (3.45, 2.45, 2.65), line=False, flip_plan=True, proud=(-0.03, 0.01))
    k.soft("cardigan", "torso", [(-0.03, 0.004, 0, 0.118, 0.18), (0.08, 0.006, 0, 0.122, 0.184), (0.19, 0.008, 0, 0.118, 0.184), (0.25, 0.012, 0, 0.1, 0.172), (0.29, 0.016, 0, 0.072, 0.13)], "alizarin-pale", CARDI, 0.8, (4.0, 2.6, 3.0), cap=(0.01, 0.02))
    k.soft("cardigan-shade", "torso", [(-0.01, -0.04, 0.06, 0.036, 0.06), (0.08, -0.046, 0.066, 0.054, 0.09), (0.19, -0.044, 0.068, 0.05, 0.088), (0.26, -0.03, 0.06, 0.028, 0.055)], "alizarin", CARDI, 0.5, (4.05, 2.65, 3.05), line=False, flip_plan=True, proud=(-0.016, 0.004))
    k.soft("neck", "neck", [(0, 0, 0, 0.046, 0.05), (0.11, 0, 0, 0.042, 0.044)], "burnt-sienna-pale", SKIN, 0.82, (4.4, 2.8, 4.4), cap=(0.01, 0.008))
    k.soft("collar", "neck", [(-0.05, 0.0, 0, 0.075, 0.096), (0.02, 0.0, 0, 0.066, 0.08)], "alizarin", CARDI, 0.5, (4.5, 2.9, 4.5), cap=(0.02, 0.012))
    k.soft("head", "head", [(-0.075, -0.006, 0, 0.046, 0.042), (-0.045, -0.003, 0, 0.068, 0.056), (-0.01, 0.0, 0, 0.08, 0.065), (0.035, 0.002, 0, 0.086, 0.069), (0.075, 0.004, 0, 0.082, 0.068), (0.1, 0.006, 0, 0.066, 0.058)], "burnt-sienna-pale", SKIN, 0.82, 5, cap=(0.015, 0.018))
    k.soft("hair", "head", [(-0.03, 0.05, 0, 0.04, 0.062), (0.03, 0.036, 0, 0.062, 0.072), (0.08, 0.02, 0, 0.078, 0.074), (0.108, 0.012, 0, 0.06, 0.058)], "neutral-tint-pale", HAIR, 0.75, 5.5, cap=(0.02, 0.018), views=(E_, P_))
    k.soft("hair", "head", [(0.075, 0.006, 0, 0.076, 0.071), (0.108, 0.006, 0, 0.058, 0.054)], "neutral-tint-pale", HAIR, 0.75, 5.5, cap=(0.012, 0.018), views=(F_,), solid=False)
    k.dot("hair-bun", "head", (0.107, 0.06, 0), 0.036, "neutral-tint-pale", HAIR, 0.75, (5.6, 4.9, 5.6), line=True)
    k.dot("bun-shade", "head", (0.1, 0.07, 0.008), 0.018, "neutral-tint", HAIR, 0.45, (5.65, 4.95, 5.65), views=(E_, P_), solid=False)
    k.soft("nose", "head", [(-0.03, -0.086, 0, 0.015, 0.011), (0.01, -0.084, 0, 0.011, 0.009)], "burnt-sienna-pale", SKIN, 0.82, 5.1, views=(E_, P_))
    for side, m in (("l", 1), ("r", -1)):
        k.dot(f"eye-{side}", "head", (0.016, -0.072, 0.028 * m), 0.006, "sepia", SKIN, 0.3, 5.2, views=(E_, F_) if m < 0 else (F_,))
        k.flat(f"glass-{side}", "head", [(0.016 + 0.019 * math.cos(a), -0.086, 0.03 * m + q * math.sin(a)) for a, q in ((0.0, 0.019), (1.05, 0.02), (2.1, 0.018), (3.14, 0.02), (4.2, 0.019), (5.25, 0.02))], "graphite", 0.35, 5.3, closed=True, views=(F_,))
    k.pencil("glass-temple", "head", [(0.02, -0.08, -0.05), (0.022, -0.03, -0.068), (0.016, 0.0, -0.069)], 5.3, views=(E_,))
    k.pencil("nose-line", "head", [(0.01, -0.086, 0.002), (-0.03, -0.096, -0.007), (-0.04, -0.088, 0.005)], 5.2, views=(F_,))
    k.pencil("mouth", "head", [(-0.058, -0.072, -0.016), (-0.061, -0.076, 0.0), (-0.058, -0.072, 0.016)], 5.2, views=(F_,), material=SKIN)
    k.pencil("mouth-side", "head", [(-0.057, -0.058, -0.028), (-0.06, -0.074, -0.018)], 5.2, views=(E_,))
    k.pencil("button-line", "torso", [(0.25, -0.1, 0.004), (0.1, -0.116, -0.004), (-0.03, -0.112, 0.003)], 2.7, views=(F_,), material=CARDI)
    k.soft("work", "work", [(0.005, -0.01, 0, 0.058, 0.018), (0.075, -0.012, 0, 0.06, 0.02), (0.145, -0.01, 0, 0.058, 0.018)], "yellow-ochre-pale", YARN, 0.85, (6.5, 4.6, 3.5), cap=(0.006, 0.006))
    k.soft("work-shade", "work", [(0.02, 0.012, 0, 0.022, 0.012), (0.13, 0.014, 0, 0.024, 0.012)], "yellow-ochre", YARN, 0.65, (6.55, 4.65, 3.55), line=False, cap=(0.006, 0.006), flow=0, proud=(0, 0.01))
    k.dot("yarn-ball", "yarn-ball", (0.047, 0, 0), 0.05, "yellow-ochre", YARN, 0.65, (6.2, 2.2, 1.5), line=True)
    k.pencil("yarn-swirl", "yarn-ball", [(0.02, -0.03, -0.045), (0.05, -0.01, -0.052), (0.075, 0.02, -0.04)], (6.25, 2.25, 1.55), views=(E_,))
    k.pencil("yarn-turn", "yarn-ball", [(0.02, -0.05, -0.02), (0.05, -0.052, 0.005), (0.075, -0.046, 0.03)], 2.25, views=(F_,))
    ground(k.s, [(-0.3, 0.004), (0.0, 0.012), (0.4, 0.01), (0.74, 0.0), (0.5, -0.014), (0.0, -0.022), (-0.32, -0.01)], [(-0.8, 0.004), (-0.2, 0.012), (0.4, 0.008), (0.62, -0.002), (0.2, -0.018), (-0.4, -0.022), (-0.82, -0.01)], [(-0.15, -0.74), (0.25, -0.92), (0.62, -0.86), (0.74, -0.62), (0.66, -0.5), (0.5, -0.72), (0.2, -0.78)])
    k.write(
        {
            "essence": text(
                "An old knitter on a park bench: a pale alizarin cardigan with a stronger second wash on the shadow side and a cool glaze in the lap, grey trousers with a darker spindle on every segment, sepia shoes, pale sienna skin, grey hair in a bun and round graphite glasses. The bench is pale sienna pillow boards on frames of single burnt-sienna brush lines, its front edge deeper and cool at the far end; an ochre ball of yarn lies beside the knitter, the work hangs from two graphite needles.",
                "Eine alte strickende Person auf einer Parkbank: helle Alizarin-Strickjacke mit kräftigerer Zweitlavierung auf der Schattenseite und kühler Lasur im Schoss, graue Hose mit einer dunkleren Spindel auf jedem Segment, Sepia-Schuhe, hell sienafarbene Haut, graues Haar im Dutt und runde Graphitbrille. Die Bank besteht aus hell sienafarbenen Kissenbrettern auf Gestellen aus einzelnen Pinselstrichen gebrannter Siena, ihre Vorderkante tiefer und am fernen Ende kühl; ein ockerfarbenes Wollknäuel liegt neben der Person, das Strickstück hängt an zwei Graphitnadeln.",
            ),
            "proportions": text(
                "Bench 1.20 m long, seat at 0.44 m, back to 0.85 m; the knitter sits 1.29 m tall with the bone lengths of the rig (thigh 0.39 m, shank 0.41 m), head ratio about 1:7. Every body sits on its bone, so reaching for the yarn, leaning forward and standing up keep the anatomy.",
                "Bank 1,20 m lang, Sitz auf 0,44 m, Lehne bis 0,85 m; die Person sitzt 1,29 m hoch mit den Knochenlängen des Rigs (Oberschenkel 0,39 m, Unterschenkel 0,41 m), Kopfverhältnis etwa 1:7. Jeder Körper sitzt auf seinem Knochen, so dass der Griff zum Knäuel, das Vorbeugen und das Aufstehen die Anatomie behalten.",
            ),
            "simplified": text(
                "Each limb segment is one soft body; the hands are mittens, the shoe is one body; every slat is one pillow board, post, leg, rail and stretcher one stroke each; the needles are graphite strokes, the work one soft patch, the yarn a round touch with one swirl.",
                "Jedes Gliedsegment ist ein weicher Körper; die Hände sind Fäustlinge, der Schuh ist ein Körper; jede Latte ist ein Kissenbrett, Pfosten, Bein, Zarge und Steg je ein Strich; die Nadeln sind Graphitstriche, das Strickstück ein weicher Fleck, das Knäuel ein runder Tupfer mit einem Schwung.",
            ),
            "omitted": text(
                "Fingers and thumbs, ears, brows, cuffs, laces and soles, the hem rib, bench bolts, the yarn thread between ball and work.",
                "Finger und Daumen, Ohren, Brauen, Bündchen, Schnürsenkel und Sohlen, das Saumbündchen, Bankschrauben, der Faden zwischen Knäuel und Strickstück.",
            ),
        },
        {
            "essence": text(
                "The knitter is the soft bodies of the drawing, one loaded brush stroke per limb segment in the pale first wash with proud second washes on the shadow side; the bench is seven pillow boards on frames of round strokes, the yarn a soft ball.",
                "Die Person besteht aus den weichen Körpern der Zeichnung, ein Strich mit vollem Pinsel je Gliedsegment in der hellen Erstlavierung mit vorstehenden Zweitlavierungen auf der Schattenseite; die Bank besteht aus sieben Kissenbrettern auf Gestellen aus runden Strichen, das Knäuel ist ein weicher Ball.",
            ),
            "proportions": text("As the drawing: 1.20 m wide, 0.87 m deep, 1.29 m tall at rest.", "Wie die Zeichnung: 1,20 m breit, 0,87 m tief, 1,29 m hoch in Ruhe."),
            "simplified": text("One body per limb segment, mitten hands, one body per shoe; slats as pillow boards, frame members as strokes, needles as thin strokes.", "Ein Körper je Gliedsegment, Fäustlinge, ein Körper je Schuh; Latten als Kissenbretter, Gestellglieder als Striche, Nadeln als dünne Striche."),
            "omitted": text("Fingers, ears, glasses, bolts, the yarn thread; the ground stroke of the drawing (paint on the paper).", "Finger, Ohren, Brille, Schrauben, der Faden; der Bodenstrich der Zeichnung (Farbe auf dem Papier)."),
        },
        NOTES,
    )


def scale100():
    k = Kit(PATH, 100)
    frames(k, 0.022, stretcher=False)
    for i, u in enumerate((0.105, 0.325)):
        k.disc(f"seat-board-{i}", "seat", (u, -0.016), -0.76, 0.44, (0.1, 0.024), "burnt-sienna-pale", WOOD, 0.8, (1.5, 1.0, 0.5))
    for i, u in enumerate((0.07, 0.23)):
        k.disc(f"back-board-{i}", "backrest", (u, 0.0), -0.76, 0.44, (0.066, 0.016), "burnt-sienna-pale", WOOD, 0.8, (1.4, 0.5, 0.8))
    k.disc("seat-shade", "seat", (0.39, -0.03), -0.74, 0.3, (0.03, 0.015), "burnt-sienna", WOOD, 0.5, (1.55, 1.05, 0.55), line=False, views=(E_, F_))
    k.flat("seat-shade", "seat", [(0.0, 0.0, -0.745), (0.2, 0.0, -0.75), (0.42, 0.0, -0.745), (0.42, 0.0, -0.68), (0.2, 0.0, -0.69), (0.01, 0.0, -0.675)], "burnt-sienna", 0.5, 0.55, role="texture", filled=True, closed=True, views=(P_,))
    for side, m, leg, arm in (("l", 1, (1.0, 3.0, 1.2), (0.9, 4.0, 3.4)), ("r", -1, (2.0, 3.0, 1.2), (6.0, 4.0, 3.4))):
        k.soft(f"shoe-{side}", f"toe-{side}", [(-0.185, 0.04, 0, 0.036, 0.04), (-0.1, 0.046, 0, 0.044, 0.046), (0.05, 0.022, 0, 0.022, 0.042)], "sepia", SHOE, 0.3, (leg[0] - 0.1, leg[1] + 0.6, leg[2] - 0.2), flow=2)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, 0.0, 0, 0.062, 0.056), (0.12, -0.006, 0, 0.063, 0.055), (0.4, 0.0, 0, 0.044, 0.04)], "neutral-tint-pale", TROUSER, 0.75, (leg[0], leg[1] + 0.4, leg[2]), cap=(0.03, 0.012), flow=2)
        k.soft(f"shank-shade-{side}", f"shank-{side}", [(0.04, 0.01, 0.014, 0.016, 0.015), (0.13, 0.008, 0.014, 0.034, 0.028), (0.37, 0.008, 0.01, 0.015, 0.015)], "neutral-tint", TROUSER, 0.45, (leg[0] + 0.05, leg[1] + 0.45, leg[2] + 0.05), line=False, views=(E_, F_), proud=(0.022, 0.004), flow=2)
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.0, 0.006, 0.008 * m, 0.082, 0.092), (0.2, 0.004, 0.006 * m, 0.076, 0.084), (0.393, 0.0, 0, 0.062, 0.062)], "neutral-tint-pale", TROUSER, 0.75, (leg[0] + 0.1, leg[1], leg[2] + 0.8), cap=(0.03, 0.03), flow=2)
        k.soft(f"hand-{side}", f"hand-{side}", [(0.0, 0.0, 0, 0.02, 0.032), (0.06, 0.005, 0, 0.022, 0.04), (0.15, 0.008, 0, 0.015, 0.027)], "burnt-sienna-pale", SKIN, 0.82, (arm[0], arm[1] + 0.5, arm[2] + 0.2), cap=(0.006, 0.01), flow=2)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.043, 0.042), (0.225, 0.002, 0, 0.034, 0.035)], "alizarin-pale", CARDI, 0.8, (arm[0] + 0.1, arm[1] + 0.1, arm[2] + 0.1), cap=(0.015, 0.008), flow=2)
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.052, 0.052), (0.299, 0, 0, 0.043, 0.043)], "alizarin-pale", CARDI, 0.8, (arm[0] + 0.2, arm[1], arm[2]), cap=(0.03, 0.015), flow=2)
        k.pencil(f"needle-{side}", f"needle-{side}", [(-0.15, 0.0, 0), (0.0, 0.002, 0), (0.14, 0.0, 0)], (arm[0] + 0.6, 4.7, 3.7), material=NEEDLE, radius=0.006)
    k.soft("trousers-seat", "pelvis", [(-0.07, 0.01, 0, 0.1, 0.17), (0.0, 0.012, 0, 0.115, 0.19), (0.1, 0.02, 0, 0.1, 0.18)], "neutral-tint-pale", TROUSER, 0.75, (3.0, 2.0, 2.2), cap=(0.014, 0.02), flow=2)
    k.soft("cardigan-waist", "lumbar", [(-0.05, 0.0, 0, 0.12, 0.186), (0.06, 0.0, 0, 0.118, 0.18), (0.18, 0.004, 0, 0.12, 0.182)], "alizarin-pale", CARDI, 0.8, (3.4, 2.4, 2.6), cap=(0.012, 0.01), flow=2)
    k.soft("waist-glaze", "lumbar", [(-0.03, -0.044, 0.07, 0.02, 0.04), (0.05, -0.048, 0.075, 0.032, 0.06), (0.14, -0.044, 0.07, 0.02, 0.04)], "shadow-blue", CARDI, 0.6, (3.45, 2.45, 2.65), line=False, flip_plan=True, proud=(-0.04, 0.01), flow=2)
    k.soft("cardigan", "torso", [(-0.03, 0.004, 0, 0.118, 0.18), (0.11, 0.007, 0, 0.122, 0.185), (0.25, 0.012, 0, 0.1, 0.172), (0.29, 0.016, 0, 0.072, 0.13)], "alizarin-pale", CARDI, 0.8, (4.0, 2.6, 3.0), cap=(0.01, 0.02), flow=2)
    k.soft("cardigan-shade", "torso", [(-0.01, -0.032, 0.06, 0.036, 0.06), (0.11, -0.036, 0.068, 0.054, 0.09), (0.25, -0.026, 0.06, 0.03, 0.058)], "alizarin", CARDI, 0.5, (4.05, 2.65, 3.05), line=False, flip_plan=True, proud=(-0.028, 0.006), flow=2)
    k.soft("neck", "neck", [(0, 0, 0, 0.046, 0.05), (0.11, 0, 0, 0.042, 0.044)], "burnt-sienna-pale", SKIN, 0.82, (4.4, 2.8, 4.4), cap=(0.01, 0.008), flow=0)
    k.soft("head", "head", [(-0.075, -0.006, 0, 0.046, 0.042), (-0.02, -0.001, 0, 0.076, 0.062), (0.05, 0.003, 0, 0.086, 0.069), (0.1, 0.006, 0, 0.066, 0.058)], "burnt-sienna-pale", SKIN, 0.82, 5, cap=(0.015, 0.018), flow=2)
    k.soft("hair", "head", [(-0.03, 0.05, 0, 0.04, 0.062), (0.05, 0.03, 0, 0.07, 0.074), (0.108, 0.012, 0, 0.06, 0.058)], "neutral-tint-pale", HAIR, 0.75, 5.5, cap=(0.02, 0.018), views=(E_, P_), flow=2)
    k.soft("hair", "head", [(0.075, 0.006, 0, 0.076, 0.071), (0.108, 0.006, 0, 0.058, 0.054)], "neutral-tint-pale", HAIR, 0.75, 5.5, cap=(0.012, 0.018), views=(F_,), solid=False, flow=1)
    k.dot("hair-bun", "head", (0.107, 0.06, 0), 0.036, "neutral-tint-pale", HAIR, 0.75, (5.6, 4.9, 5.6), line=True)
    for side, m in (("l", 1), ("r", -1)):
        k.dot(f"eye-{side}", "head", (0.016, -0.068, 0.028 * m), 0.01, "sepia", SKIN, 0.3, 5.2, views=(E_, F_) if m < 0 else (F_,))
    k.pencil("button-line", "torso", [(0.25, -0.1, 0.004), (0.1, -0.116, -0.004), (-0.03, -0.112, 0.003)], 2.7, views=(F_,))
    k.soft("work", "work", [(0.005, -0.01, 0, 0.058, 0.02), (0.145, -0.01, 0, 0.058, 0.02)], "yellow-ochre-pale", YARN, 0.85, (6.5, 4.6, 3.5), cap=(0.006, 0.006), flow=1)
    k.dot("yarn-ball", "yarn-ball", (0.047, 0, 0), 0.05, "yellow-ochre", YARN, 0.65, (6.2, 2.2, 1.5), line=True)
    ground(k.s, [(-0.3, 0.004), (0.2, 0.012), (0.74, 0.0), (0.5, -0.016), (0.0, -0.022), (-0.32, -0.01)], [(-0.8, 0.004), (-0.1, 0.012), (0.62, -0.002), (0.2, -0.02), (-0.4, -0.022), (-0.82, -0.01)], [(-0.15, -0.74), (0.25, -0.92), (0.62, -0.86), (0.74, -0.6), (0.5, -0.7), (0.2, -0.78)])
    k.write(
        {
            "essence": text("The same knitter with a bigger brush: pale alizarin cardigan with one stronger wash and one cool touch in the lap, grey legs with a dark spindle down each shank, sepia shoes, a grey bun; the bench is two seat boards and two back boards in pale sienna on sienna frame strokes, with a deeper front edge; ochre yarn ball, pale ochre work and two graphite needles.", "Dieselbe Person mit grösserem Pinsel: helle Alizarin-Strickjacke mit einer kräftigeren Lavierung und einem kühlen Tupfer im Schoss, graue Beine mit dunkler Spindel an jedem Unterschenkel, Sepia-Schuhe, grauer Dutt; die Bank besteht aus zwei Sitzbrettern und zwei Lehnenbrettern in heller Siena auf Siena-Gestellstrichen, mit tieferer Vorderkante; ockerfarbenes Knäuel, hell ockerfarbenes Strickstück und zwei Graphitnadeln."),
            "proportions": text("Unchanged: bench 1.20 m long, seat at 0.44 m, back to 0.85 m, knitter 1.29 m tall; the slats are drawn as boards 0.20 m and 0.13 m wide.", "Unverändert: Bank 1,20 m lang, Sitz auf 0,44 m, Lehne bis 0,85 m, Person 1,29 m hoch; die Latten sind als Bretter von 0,20 m und 0,13 m Breite gezeichnet."),
            "simplified": text("Soft bodies of two or three placed sections; four seat slats became two boards, three back slats two; the face is two sepia dots; the cardigan's button line and the needles are the only graphite.", "Weiche Körper aus zwei oder drei gesetzten Schnitten; aus vier Sitzlatten wurden zwei Bretter, aus drei Lehnenlatten zwei; das Gesicht besteht aus zwei Sepia-Punkten; die Knopfleiste und die Nadeln sind der einzige Graphit."),
            "omitted": text("Second washes on arms and thighs, collar, nose, mouth, glasses, stretchers and tie of the bench, the cool glaze on the seat, the yarn swirl and everything already left out at 1:50.", "Zweitlavierungen an Armen und Oberschenkeln, Kragen, Nase, Mund, Brille, Stege und Querriegel der Bank, die kühle Lasur am Sitz, der Knäuelschwung und alles, was schon bei 1:50 fehlt."),
        },
        {
            "essence": text("The soft bodies of the 1:100 drawing: one stroke per limb segment, proud spindles on chest and shanks, a cool third body in the lap; four pillow boards on stroke frames, yarn ball, work and needles.", "Die weichen Körper der Zeichnung 1:100: ein Strich je Gliedsegment, vorstehende Spindeln an Brust und Unterschenkeln, ein kühler dritter Körper im Schoss; vier Kissenbretter auf Strichgestellen, Knäuel, Strickstück und Nadeln."),
            "proportions": text("As the drawing of this scale; second washes proud by 20 to 40 mm.", "Wie die Zeichnung dieses Massstabs; Zweitlavierungen stehen 20 bis 40 mm vor."),
            "simplified": text("Slats merged into four boards; mitten hands; needles as thin strokes.", "Latten zu vier Brettern zusammengefasst; Fäustlinge; Nadeln als dünne Striche."),
            "omitted": text("Collar, nose, mouth, stretchers, tie, the graphite strokes, the ground stroke.", "Kragen, Nase, Mund, Stege, Querriegel, die Graphitstriche, der Bodenstrich."),
        },
        NOTES,
    )


def scale200():
    k = Kit(PATH, 200)
    frames(k, 0.03, rail=False, stretcher=False)
    k.disc("seat-board", "seat", (0.215, -0.016), -0.76, 0.44, (0.2, 0.03), "burnt-sienna-pale", WOOD, 0.8, (1.5, 1.0, 0.5))
    k.disc("back-board", "backrest", (0.15, 0.0), -0.76, 0.44, (0.145, 0.03), "burnt-sienna-pale", WOOD, 0.8, (1.4, 0.5, 0.8))
    k.disc("seat-shade", "seat", (0.37, -0.03), -0.74, 0.2, (0.04, 0.03), "burnt-sienna", WOOD, 0.5, (1.55, 1.05, 0.55), line=False, views=(E_, F_))
    for side, m, leg, arm in (("l", 1, (1.0, 3.0, 1.2), (0.9, 4.0, 3.4)), ("r", -1, (2.0, 3.0, 1.2), (6.0, 4.0, 3.4))):
        k.soft(f"shoe-{side}", f"toe-{side}", [(-0.18, 0.042, 0, 0.04, 0.042), (0.045, 0.026, 0, 0.026, 0.044)], "sepia", SHOE, 0.3, (leg[0] - 0.1, leg[1] + 0.6, leg[2] - 0.2), flow=1)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, 0.0, 0, 0.062, 0.056), (0.4, 0.0, 0, 0.046, 0.042)], "neutral-tint-pale", TROUSER, 0.75, (leg[0], leg[1] + 0.4, leg[2]), cap=(0.03, 0.012), flow=1)
        k.soft(f"thigh-{side}", f"thigh-{side}", [(-0.06, 0.01, 0.01 * m, 0.09, 0.098), (0.393, 0.0, 0, 0.062, 0.062)], "neutral-tint-pale", TROUSER, 0.75, (leg[0] + 0.1, leg[1], leg[2] + 0.8), cap=(0.04, 0.03), flow=1)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.043, 0.042), (0.225, 0.002, 0, 0.036, 0.038), (0.35, 0.008, 0, 0.03, 0.034)], "alizarin-pale", CARDI, 0.8, (arm[0] + 0.1, arm[1] + 0.1, arm[2] + 0.1), cap=(0.015, 0.012), flow=1)
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.052, 0.052), (0.299, 0, 0, 0.044, 0.044)], "alizarin-pale", CARDI, 0.8, (arm[0] + 0.2, arm[1], arm[2]), cap=(0.03, 0.015), flow=1)
    k.soft("shank-shade-l", "shank-l", [(0.05, 0.008, 0.01, 0.03, 0.028), (0.35, 0.008, 0.006, 0.03, 0.028)], "neutral-tint", TROUSER, 0.45, (1.05, 3.45, 1.25), line=False, views=(E_, F_), proud=(0.028, 0.006), flow=0)
    k.soft("cardigan", "torso", [(-0.25, 0.0, 0, 0.118, 0.186), (-0.1, 0.0, 0, 0.118, 0.18), (0.11, 0.007, 0, 0.122, 0.185), (0.25, 0.012, 0, 0.1, 0.172), (0.31, 0.016, 0, 0.06, 0.09)], "alizarin-pale", CARDI, 0.8, (4.0, 2.6, 3.0), cap=(0.01, 0.03), flow=1)
    k.soft("cardigan-shade", "torso", [(-0.18, -0.03, 0.06, 0.04, 0.06), (0.05, -0.034, 0.068, 0.054, 0.09), (0.24, -0.026, 0.06, 0.034, 0.064)], "alizarin", CARDI, 0.5, (4.05, 2.65, 3.05), line=False, flip_plan=True, proud=(-0.04, 0.01), flow=1)
    k.soft("neck", "neck", [(0, 0, 0, 0.046, 0.05), (0.11, 0, 0, 0.042, 0.044)], "burnt-sienna-pale", SKIN, 0.82, (4.4, 2.8, 4.4), cap=(0.01, 0.008), flow=0)
    k.soft("head", "head", [(-0.07, -0.006, 0, 0.05, 0.046), (0.01, 0.001, 0, 0.084, 0.068), (0.1, 0.006, 0, 0.066, 0.058)], "burnt-sienna-pale", SKIN, 0.82, 5, cap=(0.015, 0.018), flow=1)
    k.soft("hair", "head", [(-0.02, 0.048, 0, 0.044, 0.064), (0.108, 0.014, 0, 0.062, 0.06)], "neutral-tint-pale", HAIR, 0.75, 5.5, cap=(0.02, 0.018), views=(E_, P_), flow=1)
    k.soft("hair", "head", [(0.07, 0.006, 0, 0.076, 0.071), (0.108, 0.006, 0, 0.058, 0.054)], "neutral-tint-pale", HAIR, 0.75, 5.5, cap=(0.012, 0.018), views=(F_,), solid=False, flow=0)
    k.dot("hair-bun", "head", (0.107, 0.06, 0), 0.036, "neutral-tint-pale", HAIR, 0.75, (5.6, 4.9, 5.6), line=True)
    k.dot("yarn-ball", "yarn-ball", (0.047, 0, 0), 0.05, "yellow-ochre", YARN, 0.65, (6.2, 2.2, 1.5), line=True)
    ground(k.s, [(-0.3, 0.004), (0.2, 0.014), (0.74, 0.0), (0.3, -0.026), (-0.32, -0.01)], [(-0.8, 0.004), (-0.1, 0.014), (0.62, -0.002), (0.0, -0.026), (-0.82, -0.01)], [(-0.15, -0.74), (0.3, -0.94), (0.72, -0.82), (0.62, -0.58), (0.2, -0.78)])
    k.write(
        {
            "essence": text("A knitter in a few wet touches: an alizarin trunk with one stronger wash down its front, an arm stroke in two parts, grey legs with one dark touch on a shank, sepia shoe touches, a pale head with a grey touch of hair and its bun; the bench is one seat board and one back board in pale sienna on four sienna strokes with one deeper touch at the front edge; one ochre dot for the yarn.", "Eine strickende Person in wenigen nassen Tupfern: ein Alizarin-Rumpf mit einer kräftigeren Lavierung an der Vorderseite, ein Armstrich in zwei Teilen, graue Beine mit einem dunklen Tupfer an einem Unterschenkel, Sepia-Schuhtupfer, ein heller Kopf mit grauem Haartupfer und Dutt; die Bank besteht aus einem Sitzbrett und einem Lehnenbrett in heller Siena auf vier Siena-Strichen mit einem tieferen Tupfer an der Vorderkante; ein Ockerpunkt für das Knäuel."),
            "proportions": text("Bench 1.20 m long, seat at 0.44 m, back to 0.85 m; boards and frame strokes are 60 mm thick (0.3 mm on paper), the knitter keeps the bone lengths of the rig.", "Bank 1,20 m lang, Sitz auf 0,44 m, Lehne bis 0,85 m; Bretter und Gestellstriche sind 60 mm stark (0,3 mm auf dem Papier), die Person behält die Knochenlängen des Rigs."),
            "simplified": text("Seat and back are one board each, each frame a post and a leg; the cardigan is one body from collar to lap, the hand part of the forearm, the seat of the trousers part of the thighs.", "Sitz und Lehne sind je ein Brett, jedes Gestell ein Pfosten und ein Bein; die Strickjacke ist ein Körper vom Kragen bis zum Schoss, die Hand Teil des Unterarms, der Hosenboden Teil der Oberschenkel."),
            "omitted": text("Face, hands, needles, work, the cool glaze, rails, every graphite stroke.", "Gesicht, Hände, Nadeln, Strickstück, die kühle Lasur, Zargen, jeder Graphitstrich."),
        },
        {
            "essence": text("One soft body per mass: cardigan, two parts per arm and leg, shoes, head, hair and bun; one proud wash on the chest and one on a shank; two boards on four strokes and a yarn ball.", "Ein weicher Körper je Masse: Strickjacke, zwei Teile je Arm und Bein, Schuhe, Kopf, Haar und Dutt; eine vorstehende Lavierung an der Brust und eine an einem Unterschenkel; zwei Bretter auf vier Strichen und ein Knäuel."),
            "proportions": text("As the drawing of this scale; boards and strokes 60 mm, second washes proud by 25 to 40 mm.", "Wie die Zeichnung dieses Massstabs; Bretter und Striche 60 mm, Zweitlavierungen stehen 25 bis 40 mm vor."),
            "simplified": text("Hands merged into the forearms, pelvis into thighs and cardigan.", "Hände in den Unterarmen, Becken in Oberschenkeln und Strickjacke aufgegangen."),
            "omitted": text("Face, needles, work, rails, the ground stroke.", "Gesicht, Nadeln, Strickstück, Zargen, der Bodenstrich."),
        },
        NOTES,
    )


def scale500():
    k = Kit(PATH, 500)
    k.disc("seat-board", "seat", (0.2, -0.03), -0.76, 0.44, (0.21, 0.06), "burnt-sienna-pale", WOOD, 0.8, (1.5, 1.0, 0.5))
    k.disc("back-board", "backrest", (0.12, 0.02), -0.76, 0.44, (0.15, 0.05), "burnt-sienna-pale", WOOD, 0.8, (1.4, 0.5, 0.8))
    for side, z in (("l", ZL), ("r", ZR)):
        k.tube(f"post-{side}", f"frame-{side}", [(0.03, -0.2, 0, 0.2, 0.05), (0.36, -0.21, 0, 0.2, 0.05)], "burnt-sienna", WOOD, 0.45, z)
    for side, m, leg in (("l", 1, (1.0, 3.0, 1.2)), ("r", -1, (2.0, 3.0, 1.2))):
        k.soft(f"shoe-{side}", f"toe-{side}", [(-0.17, 0.046, 0, 0.045, 0.05), (0.02, 0.04, 0, 0.04, 0.05)], "sepia", SHOE, 0.3, (leg[0] - 0.1, leg[1] + 0.6, leg[2] - 0.2), flow=0)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, 0.0, 0, 0.066, 0.064), (0.37, 0.0, 0, 0.06, 0.06)], "neutral-tint-pale", TROUSER, 0.75, (leg[0], leg[1] + 0.4, leg[2]), cap=(0.03, 0.02), flow=0)
        k.soft(f"thigh-{side}", f"thigh-{side}", [(-0.06, 0.01, 0.01 * m, 0.09, 0.098), (0.393, 0.0, 0, 0.07, 0.07)], "neutral-tint-pale", TROUSER, 0.75, (leg[0] + 0.1, leg[1], leg[2] + 0.8), cap=(0.04, 0.03), flow=0)
    k.soft("cardigan", "torso", [(-0.25, 0.0, 0, 0.118, 0.19), (0.0, 0.004, 0, 0.122, 0.2), (0.24, 0.012, 0, 0.11, 0.2), (0.33, 0.01, 0, 0.055, 0.075)], "alizarin-pale", CARDI, 0.8, (4.0, 2.6, 3.0), cap=(0.01, 0.02), flow=1)
    for side, layer in (("l", .9), ("r", 6.0)):
        k.soft(f"sleeve-{side}", f"arm-{side}", [(-.002, 0, 0, .058, .056), (.297, .006, 0, .047, .045)], "alizarin-pale", CARDI, .8, (layer, 4.0, 3.4), cap=(.021, .014), flow=1)
        k.soft(f"cuff-{side}", f"forearm-{side}", [(0, 0, 0, .047, .045), (.232, .005, 0, .035, .039)], "alizarin-pale", CARDI, .8, (layer+.1, 4.1, 3.45), cap=(.014, .009), flow=1)
        k.soft(f"hand-{side}", f"hand-{side}", [(-.003, .001, 0, .027, .031), (.076, .006, 0, .03, .041), (.148, .009, 0, .019, .026)], "burnt-sienna-pale", SKIN, .82, (layer+.2, 4.5, 3.6), cap=(.007, .01), flow=1)
    k.soft("drop", "torso", [(-0.2, -0.03, 0.06, 0.06, 0.09), (0.06, -0.03, 0.07, 0.07, 0.1)], "alizarin", CARDI, 0.5, (4.3, 4.1, 3.5), line=False, flip_plan=True, proud=(-0.07, 0.02), flow=0)
    k.soft("head", "head", [(-0.06, -0.004, 0, 0.074, 0.072), (0.08, 0.004, 0, 0.08, 0.072)], "burnt-sienna-pale", SKIN, 0.82, 5, flow=0)
    k.soft("hair", "head", [(0.03, 0.03, 0, 0.07, 0.072), (0.11, 0.04, 0, 0.066, 0.06)], "neutral-tint-pale", HAIR, 0.75, 5.5, cap=(0.03, 0.03), flow=0)
    ground(k.s, [(-0.3, 0.006), (0.2, 0.018), (0.74, 0.0), (0.3, -0.034), (-0.32, -0.012)], [(-0.8, 0.006), (-0.1, 0.018), (0.62, -0.004), (0.0, -0.034), (-0.82, -0.012)], [(-0.15, -0.74), (0.3, -0.96), (0.72, -0.84), (0.62, -0.58), (0.2, -0.78)])
    k.write(
        {
            "essence": text("A blot on a bench: a pale alizarin trunk wash that runs out into the arms in the lap, one drop of full alizarin low on its front, grey leg strokes on sepia shoe dabs, a pale head dot with a grey touch of hair; the bench is one pale sienna seat wash and one back wash between two sienna end touches, on a blue dash.", "Ein Klecks auf einer Bank: eine helle Alizarin-Rumpflavierung, die im Schoss in die Arme ausläuft, ein Tropfen volles Alizarin tief an der Vorderseite, graue Beinstriche auf Sepia-Schuhtupfern, ein heller Kopfpunkt mit grauem Haartupfer; die Bank ist eine hell sienafarbene Sitzlavierung und eine Lehnenlavierung zwischen zwei Siena-Endtupfern, auf einem blauen Strich."),
            "proportions": text("Bench 1.20 m long and 0.85 m high, knitter 1.28 m tall; no touch is thinner than 100 to 130 mm (0.2 to 0.25 mm on paper), so boards and legs are far heavier than built.", "Bank 1,20 m lang und 0,85 m hoch, Person 1,28 m hoch; kein Tupfer ist dünner als 100 bis 130 mm (0,2 bis 0,25 mm auf dem Papier), Bretter und Beine sind daher viel kräftiger als gebaut."),
            "simplified": text("Sleeves, forearms and hands follow each joint into the lap; thigh and shank stay two strokes a side so standing up still reads; each bench frame is one broad touch under the seat.", "Ärmel, Unterarme und Hände folgen ihren Gelenken bis in den Schoss; Ober- und Unterschenkel bleiben zwei Striche je Seite, damit das Aufstehen lesbar bleibt; jedes Bankgestell ist ein breiter Tupfer unter dem Sitz."),
            "omitted": text("Neck, bun, face, fingers, yarn, work, needles, the posts above the seat, every graphite stroke and paper light.", "Hals, Dutt, Gesicht, Finger, Knäuel, Strickstück, Nadeln, die Pfosten über dem Sitz, jeder Graphitstrich und jedes Papierlicht."),
        },
        {
            "essence": text("The blot as bodies: a soft trunk with a jointed sleeves and hands in the lap and a proud drop, two strokes per leg on shoe dabs, a head and a hair cap; two thick boards on two end blocks.", "Der Klecks als Körper: ein weicher Rumpf mit beweglichen Ärmeln und Händen im Schoss und vorstehendem Tropfen, zwei Striche je Bein auf Schuhtupfern, Kopf und Haarkappe; zwei dicke Bretter auf zwei Endblöcken."),
            "proportions": text("As the drawing of this scale; boards 120 mm thick, the drop proud by 70 mm.", "Wie die Zeichnung dieses Massstabs; Bretter 120 mm stark, der Tropfen steht 70 mm vor."),
            "simplified": text("Three brushstrokes per side follow shoulder, elbow and wrist; each frame is one block.", "Drei Pinselstriche je Seite folgen Schulter, Ellbogen und Handgelenk; jedes Gestell ist ein Block."),
            "omitted": text("Neck, bun, fingers, yarn, work, needles, the ground stroke.", "Hals, Dutt, Finger, Knäuel, Strickstück, Nadeln, der Bodenstrich."),
        },
        NOTES,
    )


SCALES = {"50": scale50, "100": scale100, "200": scale200, "500": scale500}
for name in sys.argv[1:] or SCALES:
    SCALES[name]()
