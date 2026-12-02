"""🦯 The elderly person with cane in aquarell at 1:50, 1:100, 1:200 and 1:500: a stooped figure in a pale loden-green tweed jacket with a dark flat cap, grey trousers, white hair left as paper and a sienna cane as one brush line.

Every number is placed by hand in the frame of its bone (u along the bone, v its normal, w lateral); the kit lays each placed body into the three views and into the model.
Run: `python3 elderly-with-cane.py [50 100 200 500]`.
"""
import sys
from c_kit import *

PATH = "👤️humans/elderly-with-cane"
SKIN, HAIR, TWEED, TROUSER, SHOE, WOOD, RUBBER, FLANNEL, KNIT, CAP, FRAME = "skin", "hair", "tweed", "wool-trouser", "leather-shoe", "ash-wood", "rubber", "cotton-flannel", "wool-knit", "cap-tweed", "spectacle-frame"
NOTES = text(
    "Painted by hand for the aquarell style on the rig of the elderly person with cane; the realistic asset was only read for the bone lengths, the joint positions, the girth of jacket and trousers, the length of the cane and the extents of each scale.",
    "Von Hand für den Aquarell-Stil auf dem Rig der älteren Person mit Gehstock gemalt; das realistische Asset wurde nur für die Knochenlängen, die Gelenklagen, die Weite von Jacke und Hose, die Länge des Stocks und die Ausmasse jedes Massstabs gelesen.",
)
GROUND = {
    E_: ("toe-r", [(-0.12, -0.006), (0.06, 0.001), (0.26, -0.003), (0.44, -0.013), (0.3, -0.027), (0.06, -0.031), (-0.12, -0.021)]),
    F_: ("toe-l", [(-0.3, -0.006), (-0.06, 0.001), (0.14, -0.004), (0.27, -0.014), (0.1, -0.028), (-0.14, -0.031), (-0.3, -0.02)]),
    P_: ("toe-r", [(0.02, -0.25), (0.22, -0.31), (0.4, -0.25), (0.45, -0.1), (0.39, -0.03), (0.33, -0.15), (0.17, -0.22)]),
}


def ground(s, count, fat=1.0):
    step = {7: [0, 1, 2, 3, 4, 5, 6], 6: [0, 1, 3, 4, 5, 6], 5: [0, 1, 3, 4, 6]}[count]
    for view, (bone, points) in GROUND.items():
        mid = sum(p[1] for p in points) / len(points)
        s.ground(view, "ground-wash", bone, [(points[i][0], points[i][1] if view == P_ else mid + (points[i][1] - mid) * fat) for i in step])


def scale50():
    k = Kit(PATH, 50)
    for side, m, leg, arm in (("l", 1, 1, (0.5, 6.0, 4.2)), ("r", -1, 2, (6.0, 6.0, 4.2))):
        z = lambda d: tuple(c + d for c in arm)
        k.soft(f"shoe-{side}", f"toe-{side}", [(-0.2, 0.034, 0, 0.03, 0.036), (-0.14, 0.046, 0, 0.046, 0.046), (-0.04, 0.036, 0, 0.037, 0.05), (0.03, 0.028, 0, 0.028, 0.048), (0.066, 0.022, 0, 0.021, 0.04)], "sepia", SHOE, 0.3, leg - 0.1)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.004, 0, 0.06, 0.062), (0.14, -0.012, 0, 0.061, 0.064), (0.29, -0.002, 0, 0.056, 0.061), (0.375, 0.004, 0, 0.058, 0.066)], "neutral-tint-pale", TROUSER, 0.78, leg, cap=(0.02, 0.008))
        k.soft(f"shank-shade-{side}", f"shank-{side}", [(0.12, 0.02, 0.014, 0.018, 0.018), (0.25, 0.022, 0.012, 0.028, 0.026), (0.36, 0.024, 0.01, 0.018, 0.02)], "neutral-tint", TROUSER, 0.5, leg + 0.05, line=False, views=(E_, F_), proud=(0.012, 0.004))
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.0, -0.004, 0.004 * m, 0.086, 0.09), (0.14, 0.0, 0.002 * m, 0.08, 0.084), (0.28, 0.002, 0, 0.07, 0.074), (0.4, 0.0, 0, 0.06, 0.062)], "neutral-tint-pale", TROUSER, 0.78, leg + 0.1, cap=(0.03, 0.02))
        k.soft(f"thigh-shade-{side}", f"thigh-{side}", [(0.16, 0.026, 0.016, 0.02, 0.022), (0.26, 0.028, 0.014, 0.032, 0.03), (0.37, 0.024, 0.012, 0.018, 0.018)], "neutral-tint", TROUSER, 0.5, leg + 0.15, line=False, views=(E_, F_), proud=(0.014, 0.004))
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.05, 0.052), (0.11, 0.002, 0, 0.046, 0.048), (0.215, 0.0, 0, 0.041, 0.043)], "sap-green-pale", TWEED, 0.8, z(0.1), cap=(0.02, 0.006))
        k.soft(f"cuff-{side}", f"forearm-{side}", [(0.212, 0, 0, 0.033, 0.036), (0.238, 0, 0, 0.031, 0.034)], "yellow-ochre-pale", FLANNEL, 0.85, z(0.05), cap=(0.004, 0.006), flow=0)
        k.soft(f"forearm-shade-{side}", f"forearm-{side}", [(0.02, 0.018, 0.012, 0.012, 0.012), (0.11, 0.018, 0.012, 0.024, 0.022), (0.2, 0.014, 0.01, 0.014, 0.014)], "sap-green", TWEED, 0.5, z(0.15), line=False, views=(E_, F_), proud=(0.012, 0.004))
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.06, 0.064), (0.13, 0, 0, 0.057, 0.06), (0.3, 0.002, 0, 0.05, 0.052)], "sap-green-pale", TWEED, 0.8, z(0.2), cap=(0.035, 0.02))
        k.soft(f"sleeve-shade-{side}", f"arm-{side}", [(0.04, 0.02, 0.014, 0.016, 0.016), (0.14, 0.022, 0.016, 0.03, 0.028), (0.28, 0.018, 0.012, 0.016, 0.016)], "sap-green", TWEED, 0.5, z(0.25), line=False, views=(E_, F_), proud=(0.014, 0.004))
        k.dot(f"elbow-patch-{side}", f"arm-{side}", (0.275, -0.04, 0.004 * m), 0.026, "burnt-sienna", TWEED, 0.5, z(0.3), views=(E_,), squash=(0.5, 1.0))
    k.soft("hand-l", "hand-l", [(0.0, 0.0, 0, 0.028, 0.02), (0.045, 0.004, 0, 0.04, 0.018), (0.09, 0.004, 0, 0.03, 0.014), (0.108, 0.004, 0, 0.018, 0.01)], "burnt-sienna-pale", SKIN, 0.82, (0.6, 6.5, 4.3), cap=(0.005, 0.01))
    k.soft("hand-r", "hand-r", [(0.0, 0.0, 0, 0.03, 0.024), (0.045, 0.012, 0.004, 0.04, 0.03), (0.09, 0.02, 0.01, 0.032, 0.026)], "burnt-sienna-pale", SKIN, 0.82, (6.9, 6.9, 4.9), cap=(0.006, 0.014))
    k.tube("cane", "cane", [(0.01, 0.0, 0, 0.0125, 0.0125), (0.25, 0.001, 0, 0.012, 0.012), (0.5, -0.001, 0, 0.011, 0.011), (0.725, 0.0, 0, 0.0105, 0.0105)], "burnt-sienna", WOOD, 0.5, (6.6, 6.6, 0.8))
    k.tube("cane-handle", "cane", [(0.016, -0.1, 0, 0.012, 0.012), (-0.004, -0.06, 0, 0.0145, 0.014), (-0.008, -0.01, 0, 0.0155, 0.0145), (0.002, 0.036, 0, 0.012, 0.012)], "burnt-sienna", WOOD, 0.5, (6.65, 6.65, 0.85))
    k.soft("ferrule", "cane", [(0.722, 0, 0, 0.014, 0.014), (0.75, 0, 0, 0.016, 0.016), (0.772, 0, 0, 0.015, 0.015)], "sepia", RUBBER, 0.3, (6.7, 6.7, 0.7), cap=(0.004, 0.0), flow=0)
    k.soft("seat", "pelvis", [(-0.09, 0.0, 0, 0.07, 0.11), (0.0, 0.004, 0, 0.105, 0.162), (0.09, -0.01, 0, 0.11, 0.158)], "neutral-tint-pale", TROUSER, 0.78, 2.4, cap=(0.03, 0.01))
    k.soft("jacket-skirt", "torso", [(-0.17, -0.07, 0, 0.134, 0.18), (-0.06, -0.07, 0, 0.15, 0.186), (0.07, -0.07, 0, 0.15, 0.178), (0.17, -0.068, 0, 0.145, 0.172)], "sap-green-pale", TWEED, 0.8, 3.4, cap=(0.008, 0.01))
    k.soft("skirt-shade", "torso", [(-0.15, -0.13, 0.07, 0.04, 0.07), (-0.04, -0.14, 0.072, 0.056, 0.094), (0.1, -0.136, 0.07, 0.04, 0.074)], "sap-green", TWEED, 0.5, 3.45, line=False, flip_plan=True, views=(E_, F_), proud=(-0.016, 0.004))
    k.soft("skirt-glaze", "torso", [(-0.165, -0.12, 0.05, 0.03, 0.05), (-0.13, -0.13, 0.05, 0.04, 0.07), (-0.09, -0.12, 0.05, 0.024, 0.045)], "shadow-blue", TWEED, 0.6, 3.5, line=False, views=(E_, F_), proud=(-0.05, 0.03))
    k.soft("jacket", "chest", [(0.0, -0.06, 0, 0.14, 0.172), (0.1, -0.05, 0, 0.142, 0.19), (0.2, -0.03, 0, 0.126, 0.2), (0.27, -0.016, 0, 0.1, 0.186), (0.31, -0.006, 0, 0.07, 0.12)], "sap-green-pale", TWEED, 0.8, 4, cap=(0.01, 0.02))
    k.soft("jacket-shade", "chest", [(0.02, -0.12, 0.07, 0.04, 0.07), (0.12, -0.114, 0.076, 0.058, 0.098), (0.22, -0.09, 0.08, 0.05, 0.094), (0.28, -0.06, 0.07, 0.028, 0.06)], "sap-green", TWEED, 0.5, 4.05, line=False, flip_plan=True, proud=(-0.016, 0.004))
    k.soft("waistcoat", "chest", [(0.09, -0.186, 0, 0.012, 0.022), (0.16, -0.17, 0, 0.014, 0.036), (0.23, -0.146, 0, 0.013, 0.048)], "alizarin-pale", KNIT, 0.8, 4.2, views=(E_, F_))
    k.soft("neck", "neck", [(-0.03, 0, 0, 0.054, 0.058), (0.11, 0, 0, 0.046, 0.048)], "burnt-sienna-pale", SKIN, 0.82, 4.4, cap=(0.01, 0.008))
    k.soft("shirt-collar", "neck", [(-0.02, -0.004, 0, 0.066, 0.068), (0.025, -0.004, 0, 0.064, 0.066), (0.06, -0.002, 0, 0.058, 0.06)], "yellow-ochre-pale", FLANNEL, 0.85, 4.5, cap=(0.012, 0.01))
    k.soft("head", "head", [(-0.08, -0.05, 0, 0.036, 0.036), (-0.05, -0.036, 0, 0.064, 0.054), (-0.01, -0.02, 0, 0.084, 0.068), (0.04, -0.012, 0, 0.092, 0.074), (0.09, -0.01, 0, 0.088, 0.072), (0.125, -0.01, 0, 0.07, 0.06)], "burnt-sienna-pale", SKIN, 0.82, 5, cap=(0.012, 0.02))
    k.soft("hair", "head", [(-0.03, 0.04, 0, 0.038, 0.056), (0.02, 0.046, 0, 0.052, 0.074), (0.068, 0.034, 0, 0.066, 0.078)], "paper", HAIR, 0.95, 5.3, cap=(0.02, 0.01), views=(E_, P_))
    k.soft("hair-shade", "head", [(-0.02, 0.064, 0.0, 0.014, 0.03), (0.02, 0.07, 0.0, 0.02, 0.044), (0.05, 0.066, 0.0, 0.014, 0.036)], "neutral-tint-pale", HAIR, 0.72, 5.35, line=False, views=(E_,), proud=(0.014, 0.0))
    k.soft("cap", "head", [(0.066, -0.022, 0, 0.1, 0.088), (0.1, -0.022, 0, 0.108, 0.092), (0.135, -0.016, 0, 0.09, 0.08), (0.152, -0.01, 0, 0.05, 0.046)], "sap-green", CAP, 0.5, 5.5, cap=(0.01, 0.012))
    k.tube("cap-brim", "head", [(0.072, -0.085, 0, 0.008, 0.076), (0.066, -0.125, 0, 0.008, 0.068), (0.06, -0.162, 0, 0.007, 0.036)], "sap-green", CAP, 0.5, 5.55)
    k.soft("cap-pool", "head", [(0.085, 0.03, 0.0, 0.03, 0.05), (0.115, 0.03, 0.0, 0.04, 0.056), (0.14, 0.02, 0.0, 0.024, 0.04)], "sepia", CAP, 0.3, 5.6, line=False, views=(E_, P_), proud=(0.03, 0.0))
    k.dot("nose", "head", (0.0, -0.106, 0), 0.018, "burnt-sienna-pale", SKIN, 0.82, 5.1, line=True, views=(E_, P_), squash=(0.8, 0.7))
    k.dot("moustache", "head", (-0.036, -0.098, 0), 0.012, "paper", HAIR, 0.95, 5.15, line=True, views=(E_, F_), squash=(0.9, 2.4))
    for side, m in (("l", 1), ("r", -1)):
        k.dot(f"eye-{side}", "head", (0.036, -0.092, 0.03 * m), 0.007, "sepia", SKIN, 0.3, 5.2, views=(E_, F_) if m < 0 else (F_,))
        k.pencil(f"glass-{side}", "head", [(0.05, -0.104, 0.012 * m), (0.036, -0.106, 0.008 * m), (0.016, -0.106, 0.03 * m), (0.036, -0.104, 0.052 * m), (0.052, -0.104, 0.03 * m), (0.05, -0.104, 0.012 * m)], 5.25, views=(F_,))
        k.pencil(f"lapel-{side}", "chest", [(0.3, -0.07, 0.06 * m), (0.2, -0.15, 0.1 * m), (0.1, -0.186, 0.02 * m)], 4.3, views=(F_,))
        k.pencil(f"pocket-{side}", "torso", [(-0.04, -0.2, 0.07 * m), (-0.034, -0.2, 0.12 * m), (-0.042, -0.19, 0.165 * m)], 3.6, views=(F_,), material=TWEED)
        k.pencil(f"crease-{side}", f"shank-{side}", [(0.02, 0.056, 0.0), (0.18, 0.05, 0.004 * m), (0.36, 0.06, 0.0)], 2.2, views=(F_,))
    k.pencil("temple", "head", [(0.038, -0.104, -0.052), (0.04, -0.05, -0.07), (0.036, 0.004, -0.078)], 5.25, views=(E_,), material=FRAME, radius=0.003)
    k.pencil("glass-side", "head", [(0.056, -0.104, -0.05), (0.016, -0.108, -0.05)], 5.25, views=(E_,))
    k.pencil("mouth", "head", [(-0.056, -0.082, -0.016), (-0.06, -0.086, 0.0), (-0.056, -0.082, 0.016)], 5.2, views=(F_,), material=SKIN)
    k.pencil("jaw", "head", [(-0.03, -0.03, -0.062), (-0.066, -0.05, -0.04), (-0.082, -0.07, -0.01)], 5.2, views=(E_,))
    k.pencil("front-edge", "torso", [(0.17, -0.214, 0.006), (0.0, -0.222, -0.004), (-0.17, -0.206, 0.004)], 3.6, views=(F_,))
    k.pencil("pocket-side", "torso", [(-0.03, -0.12, -0.182), (-0.026, -0.16, -0.16), (-0.034, -0.19, -0.13)], 3.6, views=(E_,))
    k.pencil("back-seam", "chest", [(0.27, 0.07, -0.1), (0.14, 0.094, -0.06), (0.0, 0.078, -0.04)], 4.1, views=(E_,))
    k.pencil("knee-fold", "shank-r", [(-0.01, 0.05, -0.05), (0.02, 0.02, -0.062), (0.01, -0.03, -0.056)], 2.2, views=(E_,))
    for i, u in enumerate((0.11, 0.0)):
        k.dot(f"button-{i}", "torso", (u, -0.224, 0.018), 0.009, "graphite", TWEED, 0.35, 4.3, views=(F_,))
    ground(k.s, 7)
    k.write(
        {
            "essence": text(
                "An old man leaning on his cane: a rounded back in a pale sap-green tweed jacket with a full green second wash down the front, a cool glaze under the hem and sienna elbow patches; a dark green flat cap with a pooled sepia crown over white hair left as bare paper, a white moustache, graphite spectacles; pale neutral-tint trousers with a darker spindle per segment, sepia shoes, a pale ochre shirt collar, a red touch of waistcoat and the cane as one burnt-sienna brush line with a crook and a sepia ferrule.",
                "Ein alter Mann, auf seinen Stock gestützt: ein runder Rücken in einer hell saftgrünen Tweedjacke mit kräftiger grüner Zweitlavierung an der Vorderseite, kühler Lasur unter dem Saum und Ellbogenflicken in Siena; eine dunkelgrüne Schiebermütze mit zusammengelaufenem Sepia-Kopf über weissem, als blankes Papier belassenem Haar, ein weisser Schnurrbart, Brille in Graphit; hell neutralgraue Hose mit dunklerer Spindel je Segment, Schuhe in Sepia, ein hell ockerfarbener Hemdkragen, ein roter Tupfer Weste und der Stock als ein Pinselstrich in gebrannter Siena mit Krücke und Sepia-Zwinge.",
            ),
            "proportions": text(
                "1.63 m tall in the stoop, 0.49 m across the sleeves with the cane, 0.42 m deep; cane 0.77 m, 24 mm thick. Head ratio about 1:7. Chest and neck lean forward on their own bones, hips and knees are slightly bent, so the gait and the rest on the cane keep the anatomy.",
                "1,63 m gross in der gebeugten Haltung, 0,49 m über die Ärmel mit Stock, 0,42 m tief; Stock 0,77 m, 24 mm stark. Kopfverhältnis etwa 1:7. Brust und Hals neigen sich auf ihren eigenen Knochen nach vorn, Hüften und Knie sind leicht gebeugt, so dass der Gang und das Abstützen auf dem Stock die Anatomie behalten.",
            ),
            "simplified": text(
                "Each limb segment is one soft body; the hands are mittens, the shoe is one body; the jacket is chest and skirt; lapels, pockets, the front edge, a back seam, trouser creases, a knee fold, two buttons, the jaw and the spectacles are graphite.",
                "Jedes Gliedsegment ist ein weicher Körper; die Hände sind Fäustlinge, der Schuh ist ein Körper; die Jacke besteht aus Brust und Schoss; Revers, Taschen, die Vorderkante, eine Rückennaht, Bügelfalten, eine Kniefalte, zwei Knöpfe, der Kiefer und die Brille sind Graphit.",
            ),
            "omitted": text(
                "Fingers, ears, brows, wrinkles, socks, long johns, soles and heels, the tweed pattern, the cane collar.",
                "Finger, Ohren, Brauen, Falten, Socken, lange Unterhose, Sohlen und Absätze, das Tweedmuster, der Stockring.",
            ),
        },
        {
            "essence": text(
                "The old man is the soft bodies of the drawing in pale washes; the full green and grey second washes are smaller bodies that stand proud on the shadow side, the cool glaze a third under the hem, the sepia pool a cap on the cap. The cane is one round stroke with a bent handle and a ferrule.",
                "Der alte Mann besteht aus den weichen Körpern der Zeichnung in hellen Lavierungen; die kräftigen grünen und grauen Zweitlavierungen sind kleinere Körper, die auf der Schattenseite vorstehen, die kühle Lasur ein dritter unter dem Saum, der Sepia-Fleck eine Kappe auf der Mütze. Der Stock ist ein runder Strich mit gebogenem Griff und Zwinge.",
            ),
            "proportions": text("As the drawing: 1.63 m tall, 0.49 m wide, 0.42 m deep at rest; cane 0.77 m.", "Wie die Zeichnung: 1,63 m gross, 0,49 m breit, 0,42 m tief in Ruhe; Stock 0,77 m."),
            "simplified": text("One body per limb segment, mitten hands, one body per shoe; jacket in two bodies; pockets, mouth and one spectacle temple as thin strokes.", "Ein Körper je Gliedsegment, Fäustlinge, ein Körper je Schuh; Jacke in zwei Körpern; Taschen, Mund und ein Brillenbügel als dünne Striche."),
            "omitted": text("Fingers, ears, lapels and seams, buttons, spectacle rims; the ground stroke of the drawing (paint on the paper).", "Finger, Ohren, Revers und Nähte, Knöpfe, Brillenränder; der Bodenstrich der Zeichnung (Farbe auf dem Papier)."),
        },
        NOTES,
    )


def scale100():
    k = Kit(PATH, 100)
    for side, m, leg, arm in (("l", 1, 1, (0.5, 6.0, 4.2)), ("r", -1, 2, (6.0, 6.0, 4.2))):
        z = lambda d: tuple(c + d for c in arm)
        k.soft(f"shoe-{side}", f"toe-{side}", [(-0.2, 0.036, 0, 0.032, 0.038), (-0.11, 0.046, 0, 0.046, 0.05), (0.066, 0.024, 0, 0.022, 0.042)], "sepia", SHOE, 0.3, leg - 0.1, flow=2)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.004, 0, 0.06, 0.062), (0.16, -0.012, 0, 0.061, 0.064), (0.375, 0.004, 0, 0.058, 0.066)], "neutral-tint-pale", TROUSER, 0.78, leg, cap=(0.02, 0.008), flow=2)
        k.soft(f"shank-shade-{side}", f"shank-{side}", [(0.12, 0.014, 0.014, 0.02, 0.02), (0.25, 0.016, 0.012, 0.03, 0.028), (0.36, 0.018, 0.01, 0.02, 0.022)], "neutral-tint", TROUSER, 0.5, leg + 0.05, line=False, views=(E_, F_), proud=(0.02, 0.004), flow=2)
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.0, -0.004, 0.004 * m, 0.086, 0.09), (0.2, 0.001, 0.001 * m, 0.076, 0.08), (0.4, 0.0, 0, 0.06, 0.062)], "neutral-tint-pale", TROUSER, 0.78, leg + 0.1, cap=(0.03, 0.02), flow=2)
        k.soft(f"hand-{side}", f"hand-{side}", [(0.0, 0.0, 0, 0.03, 0.022), (0.05, 0.006, 0, 0.04, 0.024), (0.1, 0.01, 0, 0.026, 0.018)], "burnt-sienna-pale", SKIN, 0.82, z(0.9), cap=(0.005, 0.01), flow=2)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.05, 0.052), (0.225, 0.0, 0, 0.041, 0.043)], "sap-green-pale", TWEED, 0.8, z(0.1), cap=(0.02, 0.008), flow=2)
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.06, 0.064), (0.3, 0.002, 0, 0.05, 0.052)], "sap-green-pale", TWEED, 0.8, z(0.2), cap=(0.035, 0.02), flow=2)
        k.pencil(f"lapel-{side}", "chest", [(0.3, -0.07, 0.06 * m), (0.2, -0.15, 0.1 * m), (0.1, -0.186, 0.02 * m)], 4.3, views=(F_,))
    k.soft("sleeve-shade-r", "arm-r", [(0.04, 0.014, 0.014, 0.018, 0.018), (0.16, 0.016, 0.016, 0.03, 0.028), (0.28, 0.012, 0.012, 0.018, 0.018)], "sap-green", TWEED, 0.5, (6.25, 6.25, 4.45), line=False, views=(E_, F_), proud=(0.022, 0.004), flow=2)
    k.tube("cane", "cane", [(0.01, 0.0, 0, 0.015, 0.015), (0.36, 0.001, 0, 0.015, 0.015), (0.735, 0.0, 0, 0.015, 0.015)], "burnt-sienna", WOOD, 0.5, (6.6, 6.6, 0.8))
    k.tube("cane-handle", "cane", [(0.016, -0.1, 0, 0.015, 0.015), (-0.006, -0.04, 0, 0.016, 0.016), (0.002, 0.036, 0, 0.015, 0.015)], "burnt-sienna", WOOD, 0.5, (6.65, 6.65, 0.85))
    k.soft("ferrule", "cane", [(0.728, 0, 0, 0.017, 0.017), (0.772, 0, 0, 0.018, 0.018)], "sepia", RUBBER, 0.3, (6.7, 6.7, 0.7), cap=(0.004, 0.0), flow=0)
    k.soft("jacket-skirt", "torso", [(-0.17, -0.07, 0, 0.134, 0.18), (-0.04, -0.07, 0, 0.15, 0.186), (0.17, -0.068, 0, 0.145, 0.172)], "sap-green-pale", TWEED, 0.8, 3.4, cap=(0.008, 0.01), flow=2)
    k.soft("skirt-shade", "torso", [(-0.15, -0.12, 0.07, 0.04, 0.07), (-0.03, -0.13, 0.072, 0.058, 0.096), (0.11, -0.126, 0.07, 0.04, 0.074)], "sap-green", TWEED, 0.5, 3.45, line=False, flip_plan=True, views=(E_, F_), proud=(-0.03, 0.006), flow=2)
    k.soft("skirt-glaze", "torso", [(-0.165, -0.12, 0.05, 0.03, 0.05), (-0.125, -0.13, 0.05, 0.042, 0.072), (-0.085, -0.12, 0.05, 0.026, 0.046)], "shadow-blue", TWEED, 0.6, 3.5, line=False, views=(E_, F_), proud=(-0.06, 0.03), flow=2)
    k.soft("jacket", "chest", [(0.0, -0.06, 0, 0.14, 0.172), (0.14, -0.044, 0, 0.138, 0.196), (0.27, -0.016, 0, 0.1, 0.186), (0.31, -0.006, 0, 0.07, 0.12)], "sap-green-pale", TWEED, 0.8, 4, cap=(0.01, 0.02), flow=2)
    k.soft("jacket-shade", "chest", [(0.02, -0.11, 0.07, 0.04, 0.07), (0.14, -0.1, 0.078, 0.06, 0.1), (0.27, -0.06, 0.07, 0.03, 0.064)], "sap-green", TWEED, 0.5, 4.05, line=False, flip_plan=True, proud=(-0.03, 0.006), flow=2)
    k.soft("waistcoat", "chest", [(0.1, -0.186, 0, 0.016, 0.03), (0.17, -0.17, 0, 0.018, 0.042), (0.23, -0.148, 0, 0.016, 0.05)], "alizarin-pale", KNIT, 0.8, 4.2, views=(E_, F_), flow=1)
    k.soft("neck", "neck", [(-0.03, 0, 0, 0.054, 0.058), (0.11, 0, 0, 0.046, 0.048)], "burnt-sienna-pale", SKIN, 0.82, 4.4, cap=(0.01, 0.008), flow=0)
    k.soft("shirt-collar", "neck", [(-0.02, -0.004, 0, 0.066, 0.068), (0.06, -0.002, 0, 0.058, 0.06)], "yellow-ochre-pale", FLANNEL, 0.85, 4.5, cap=(0.012, 0.01), flow=1)
    k.soft("head", "head", [(-0.078, -0.048, 0, 0.04, 0.04), (-0.03, -0.028, 0, 0.076, 0.062), (0.05, -0.012, 0, 0.092, 0.074), (0.125, -0.01, 0, 0.07, 0.06)], "burnt-sienna-pale", SKIN, 0.82, 5, cap=(0.012, 0.02), flow=2)
    k.soft("hair", "head", [(-0.03, 0.04, 0, 0.038, 0.056), (0.02, 0.046, 0, 0.052, 0.074), (0.068, 0.034, 0, 0.066, 0.078)], "paper", HAIR, 0.95, 5.3, cap=(0.02, 0.01), views=(E_, P_), flow=1)
    k.soft("cap", "head", [(0.066, -0.022, 0, 0.1, 0.088), (0.105, -0.022, 0, 0.108, 0.092), (0.152, -0.01, 0, 0.056, 0.05)], "sap-green", CAP, 0.5, 5.5, cap=(0.01, 0.012), flow=2)
    k.tube("cap-brim", "head", [(0.072, -0.085, 0, 0.015, 0.076), (0.066, -0.125, 0, 0.015, 0.066), (0.06, -0.162, 0, 0.014, 0.04)], "sap-green", CAP, 0.5, 5.55)
    k.soft("cap-pool", "head", [(0.085, 0.03, 0.0, 0.03, 0.05), (0.115, 0.03, 0.0, 0.04, 0.056), (0.14, 0.02, 0.0, 0.024, 0.04)], "sepia", CAP, 0.3, 5.6, line=False, views=(E_, P_), proud=(0.04, 0.0), flow=1)
    k.dot("moustache", "head", (-0.036, -0.098, 0), 0.015, "paper", HAIR, 0.95, 5.15, line=True, views=(E_, F_), squash=(0.9, 2.2))
    for side, m in (("l", 1), ("r", -1)):
        k.dot(f"eye-{side}", "head", (0.036, -0.09, 0.03 * m), 0.01, "sepia", SKIN, 0.3, 5.2, views=(E_, F_) if m < 0 else (F_,))
    k.pencil("front-edge", "torso", [(0.17, -0.214, 0.006), (0.0, -0.222, -0.004), (-0.17, -0.206, 0.004)], 3.6, views=(F_,))
    k.pencil("back-seam", "chest", [(0.27, 0.07, -0.1), (0.14, 0.094, -0.06), (0.0, 0.078, -0.04)], 4.1, views=(E_,))
    k.pencil("knee-fold", "shank-r", [(-0.01, 0.05, -0.05), (0.02, 0.02, -0.062), (0.01, -0.03, -0.056)], 2.2, views=(E_,))
    ground(k.s, 6, 1.7)
    k.write(
        {
            "essence": text("The same old man with a bigger brush: a pale green jacket on a rounded back with one full green wash down chest and skirt, a cool touch under the hem and one on the near sleeve; dark cap with its sepia pool, white hair and moustache as paper, grey legs with a spindle on the shanks, sepia shoes, an ochre collar, a red waistcoat touch and the sienna cane.", "Derselbe alte Mann mit grösserem Pinsel: eine hellgrüne Jacke auf rundem Rücken mit einer kräftigen grünen Lavierung an Brust und Schoss, einem kühlen Tupfer unter dem Saum und einem am nahen Ärmel; dunkle Mütze mit ihrem Sepia-Fleck, weisses Haar und Schnurrbart als Papier, graue Beine mit Spindel an den Unterschenkeln, Schuhe in Sepia, ein Ockerkragen, ein roter Westentupfer und der Stock in Siena."),
            "proportions": text("Unchanged: 1.63 m tall, 0.49 m wide with the cane; the cane is 30 mm thick and the cap brim 30 mm so both stay a wash.", "Unverändert: 1,63 m gross, 0,49 m breit mit Stock; der Stock ist 30 mm und der Mützenschirm 30 mm stark, damit beide eine Lavierung bleiben."),
            "simplified": text("Soft bodies of two or three placed sections; the seat is under the skirt, the cuffs are part of the forearms, the face is two sepia dots; lapels, front edge, one back seam and one knee fold are the only graphite.", "Weiche Körper aus zwei oder drei gesetzten Schnitten; das Gesäss steckt unter dem Schoss, die Manschetten sind Teil der Unterarme, das Gesicht besteht aus zwei Sepia-Punkten; Revers, Vorderkante, eine Rückennaht und eine Kniefalte sind der einzige Graphit."),
            "omitted": text("Second washes on thighs, forearms and the far sleeve, nose, mouth, spectacles, elbow patches, pockets, buttons, creases and everything already left out at 1:50.", "Zweitlavierungen an Oberschenkeln, Unterarmen und dem fernen Ärmel, Nase, Mund, Brille, Ellbogenflicken, Taschen, Knöpfe, Bügelfalten und alles, was schon bei 1:50 fehlt."),
        },
        {
            "essence": text("The soft bodies of the 1:100 drawing: jacket in two bodies with a proud green wash on chest and skirt and a cool third body under the hem, grey legs with proud shank spindles, cap with brim and pool, cane with handle and ferrule.", "Die weichen Körper der Zeichnung 1:100: Jacke in zwei Körpern mit vorstehender grüner Lavierung an Brust und Schoss und einem kühlen dritten Körper unter dem Saum, graue Beine mit vorstehenden Unterschenkelspindeln, Mütze mit Schirm und Fleck, Stock mit Griff und Zwinge."),
            "proportions": text("As the drawing of this scale; second washes proud by 20 to 40 mm.", "Wie die Zeichnung dieses Massstabs; Zweitlavierungen stehen 20 bis 40 mm vor."),
            "simplified": text("No seat under the skirt; mitten hands; the cane a 30 mm stroke.", "Kein Gesäss unter dem Schoss; Fäustlinge; der Stock ein 30-mm-Strich."),
            "omitted": text("Nose, mouth, spectacles, pockets, buttons, cuffs, lapels and seams, the ground stroke.", "Nase, Mund, Brille, Taschen, Knöpfe, Manschetten, Revers und Nähte, der Bodenstrich."),
        },
        NOTES,
    )


def scale200():
    k = Kit(PATH, 200)
    for side, m, leg, arm in (("l", 1, 1, (0.5, 6.0, 4.2)), ("r", -1, 2, (6.0, 6.0, 4.2))):
        z = lambda d: tuple(c + d for c in arm)
        k.soft(f"shoe-{side}", f"toe-{side}", [(-0.195, 0.04, 0, 0.038, 0.044), (0.06, 0.028, 0, 0.027, 0.046)], "sepia", SHOE, 0.3, leg - 0.1, flow=1)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.006, 0, 0.06, 0.062), (0.375, 0.004, 0, 0.058, 0.066)], "neutral-tint-pale", TROUSER, 0.78, leg, cap=(0.02, 0.008), flow=1)
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.0, -0.004, 0.004 * m, 0.086, 0.09), (0.4, 0.0, 0, 0.062, 0.064)], "neutral-tint-pale", TROUSER, 0.78, leg + 0.1, cap=(0.03, 0.02), flow=1)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.05, 0.052), (0.225, 0.0, 0, 0.042, 0.044), (0.33, 0.006, 0, 0.032, 0.032)], "sap-green-pale", TWEED, 0.8, z(0.1), cap=(0.02, 0.012), flow=1)
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.06, 0.064), (0.3, 0.002, 0, 0.05, 0.052)], "sap-green-pale", TWEED, 0.8, z(0.2), cap=(0.035, 0.02), flow=1)
    k.soft("leg-shade", "shank-r", [(0.1, 0.008, 0.01, 0.03, 0.03), (0.34, 0.012, 0.008, 0.03, 0.032)], "neutral-tint", TROUSER, 0.5, 2.05, line=False, views=(E_, F_), proud=(0.028, 0.006), flow=0)
    k.tube("cane", "cane", [(-0.01, 0.0, 0, 0.03, 0.03), (0.37, 0.001, 0, 0.03, 0.03), (0.755, 0.0, 0, 0.03, 0.03)], "burnt-sienna", WOOD, 0.5, (6.6, 6.6, 0.8))
    k.tube("cane-handle", "cane", [(0.0, -0.1, 0, 0.028, 0.028), (0.0, 0.03, 0, 0.028, 0.028)], "burnt-sienna", WOOD, 0.5, (6.65, 6.65, 0.85))
    k.soft("jacket", "chest", [(-0.3, -0.14, 0, 0.134, 0.178), (-0.17, -0.105, 0, 0.148, 0.186), (0.0, -0.06, 0, 0.142, 0.174), (0.14, -0.044, 0, 0.138, 0.196), (0.27, -0.016, 0, 0.1, 0.186), (0.32, -0.006, 0, 0.066, 0.11)], "sap-green-pale", TWEED, 0.8, 4, cap=(0.008, 0.03), flow=1)
    k.soft("jacket-shade", "chest", [(-0.27, -0.19, 0.07, 0.04, 0.07), (-0.05, -0.125, 0.076, 0.06, 0.1), (0.24, -0.07, 0.07, 0.036, 0.07)], "sap-green", TWEED, 0.5, 4.05, line=False, flip_plan=True, proud=(-0.04, 0.01), flow=1)
    k.soft("neck", "neck", [(-0.03, 0, 0, 0.056, 0.06), (0.11, 0, 0, 0.048, 0.05)], "burnt-sienna-pale", SKIN, 0.82, 4.4, cap=(0.01, 0.008), flow=0)
    k.soft("head", "head", [(-0.074, -0.044, 0, 0.046, 0.046), (0.0, -0.02, 0, 0.088, 0.07), (0.125, -0.01, 0, 0.072, 0.062)], "burnt-sienna-pale", SKIN, 0.82, 5, cap=(0.012, 0.02), flow=1)
    k.soft("hair", "head", [(-0.03, 0.04, 0, 0.04, 0.058), (0.068, 0.034, 0, 0.066, 0.078)], "paper", HAIR, 0.95, 5.3, cap=(0.02, 0.01), views=(E_, P_), flow=1)
    k.soft("cap", "head", [(0.07, -0.03, 0, 0.11, 0.09), (0.11, -0.026, 0, 0.112, 0.092), (0.152, -0.012, 0, 0.06, 0.054)], "sap-green", CAP, 0.5, 5.5, cap=(0.012, 0.012), flow=1)
    k.tube("cap-brim", "head", [(0.076, -0.1, 0, 0.03, 0.07), (0.068, -0.16, 0, 0.028, 0.045)], "sap-green", CAP, 0.5, 5.55)
    k.dot("waistcoat", "chest", (0.19, -0.166, 0), 0.032, "alizarin-pale", KNIT, 0.8, 4.2, line=True, views=(E_, F_), squash=(0.6, 1.5))
    k.pencil("back-seam", "chest", [(0.27, 0.07, -0.1), (0.06, 0.082, -0.05), (-0.2, 0.018, -0.04)], 4.1, views=(E_,))
    ground(k.s, 6, 3.4)
    k.write(
        {
            "essence": text("An old man in a few wet touches: one pale green jacket from the rounded shoulders to the hem with a single full green wash down its front, a dark cap with its brim over a paper-white touch of hair, grey legs with one darker touch on the near shank, sepia shoes, one red touch at the chest and the cane as one sienna stroke.", "Ein alter Mann in wenigen nassen Tupfern: eine hellgrüne Jacke von den runden Schultern bis zum Saum mit einer einzigen kräftigen grünen Lavierung an der Vorderseite, eine dunkle Mütze mit Schirm über einem papierweissen Haartupfer, graue Beine mit einem dunkleren Tupfer am nahen Unterschenkel, Schuhe in Sepia, ein roter Tupfer an der Brust und der Stock als ein Siena-Strich."),
            "proportions": text("1.63 m tall, 0.49 m wide with the cane; the cane is drawn 60 mm thick and the brim 60 mm so both stay a wash.", "1,63 m gross, 0,49 m breit mit Stock; der Stock ist 60 mm und der Schirm 60 mm stark gezeichnet, damit beide eine Lavierung bleiben."),
            "simplified": text("Chest and skirt are one body on the chest bone, the hand is the end of the forearm, the ferrule is part of the cane stroke, the handle one short cross stroke; soft bodies of two placed sections; one graphite seam down the back.", "Brust und Schoss sind ein Körper auf dem Brustknochen, die Hand ist das Ende des Unterarms, die Zwinge ist Teil des Stockstrichs, der Griff ein kurzer Querstrich; weiche Körper aus zwei gesetzten Schnitten; eine Graphitnaht am Rücken."),
            "omitted": text("Face, moustache, collar, hands, the sepia pool, the cool glaze, lapels and front edge.", "Gesicht, Schnurrbart, Kragen, Hände, der Sepia-Fleck, die kühle Lasur, Revers und Vorderkante."),
        },
        {
            "essence": text("One soft body per mass: jacket, two parts per arm and leg, shoes, head, hair touch, cap with brim; one proud green wash down the jacket, one grey touch on a shank; the cane one stroke with a cross stroke as handle.", "Ein weicher Körper je Masse: Jacke, zwei Teile je Arm und Bein, Schuhe, Kopf, Haartupfer, Mütze mit Schirm; eine vorstehende grüne Lavierung an der Jacke, ein grauer Tupfer an einem Unterschenkel; der Stock ein Strich mit einem Querstrich als Griff."),
            "proportions": text("As the drawing of this scale; second washes proud by 30 to 40 mm.", "Wie die Zeichnung dieses Massstabs; Zweitlavierungen stehen 30 bis 40 mm vor."),
            "simplified": text("Hands merged into the forearms, collar into the jacket, the ferrule into the cane.", "Hände in den Unterarmen, Kragen in der Jacke, die Zwinge im Stock aufgegangen."),
            "omitted": text("Face, moustache, the back seam, the ground stroke.", "Gesicht, Schnurrbart, die Rückennaht, der Bodenstrich."),
        },
        NOTES,
    )


def scale500():
    k = Kit(PATH, 500)
    for side, m, leg, arm in (("l", 1, 1, (0.5, 6.0, 4.2)), ("r", -1, 2, (6.0, 6.0, 4.2))):
        k.soft(f"shoe-{side}", f"toe-{side}", [(-0.18, 0.046, 0, 0.045, 0.052), (0.05, 0.04, 0, 0.04, 0.052)], "sepia", SHOE, 0.3, leg - 0.1, flow=0)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.004, 0, 0.062, 0.062), (0.37, 0.002, 0, 0.06, 0.062)], "neutral-tint-pale", TROUSER, 0.78, leg, cap=(0.03, 0.02), flow=0)
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.02, -0.004, 0, 0.072, 0.072), (0.4, 0.0, 0, 0.062, 0.062)], "neutral-tint-pale", TROUSER, 0.78, leg + 0.1, cap=(0.03, 0.03), flow=0)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.054, 0.054), (0.31, 0.004, 0, 0.048, 0.046)], "sap-green-pale", TWEED, 0.8, tuple(c + 0.1 for c in arm), cap=(0.02, 0.03), flow=0)
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.06, 0.062), (0.3, 0.002, 0, 0.054, 0.054)], "sap-green-pale", TWEED, 0.8, tuple(c + 0.2 for c in arm), cap=(0.035, 0.02), flow=0)
    k.tube("cane", "cane", [(-0.03, 0.0, 0, 0.05, 0.05), (0.36, 0.0, 0, 0.05, 0.05), (0.74, 0.0, 0, 0.05, 0.05)], "burnt-sienna", WOOD, 0.5, (6.6, 6.6, 0.8))
    k.soft("jacket", "chest", [(-0.31, -0.142, 0, 0.14, 0.18), (-0.1, -0.086, 0, 0.148, 0.184), (0.16, -0.04, 0, 0.136, 0.196), (0.3, -0.012, 0, 0.09, 0.17)], "sap-green-pale", TWEED, 0.8, 4, cap=(0.008, 0.03), flow=1)
    k.soft("drop", "chest", [(-0.27, -0.19, 0.06, 0.07, 0.1), (-0.02, -0.125, 0.07, 0.075, 0.11)], "sap-green", TWEED, 0.5, 4.1, line=False, flip_plan=True, proud=(-0.07, 0.02), flow=0)
    k.soft("head", "head", [(-0.06, -0.034, 0, 0.07, 0.07), (0.07, -0.014, 0, 0.09, 0.076)], "burnt-sienna-pale", SKIN, 0.82, 5, flow=0)
    k.soft("cap", "head", [(0.075, -0.06, 0, 0.13, 0.09), (0.15, -0.03, 0, 0.1, 0.08)], "sap-green", CAP, 0.5, 5.5, cap=(0.03, 0.014), flow=0)
    ground(k.s, 5, 7.0)
    k.write(
        {
            "essence": text("A stooped green blot with a dark cap: the jacket is one pale green wash that leans forward and reaches over the seat, with two strokes per arm and one drop of full green low on its front; two grey strokes per leg on sepia shoe touches, a pale head dot under the dark cap touch and the cane as one sienna stroke, on a blue dash.", "Ein gebeugter grüner Klecks mit dunkler Mütze: die Jacke ist eine hellgrüne Lavierung, die sich nach vorn neigt und über das Gesäss reicht, mit zwei Strichen je Arm und einem Tropfen kräftigem Grün tief an der Vorderseite; zwei graue Striche je Bein auf Sepia-Schuhtupfern, ein heller Kopfpunkt unter dem dunklen Mützentupfer und der Stock als ein Siena-Strich, auf einem blauen Strich."),
            "proportions": text("1.63 m tall, 0.5 m wide with the cane; legs 125 mm and the cane 100 mm thick, so both still print without closing the figure into a block.", "1,63 m gross, 0,5 m breit mit Stock; Beine 125 mm und der Stock 100 mm stark, damit beide noch drucken, ohne die Figur zu einem Block zu schliessen."),
            "simplified": text("Jacket, skirt and collar are one wash on the chest bone, each arm two strokes so the elbow still bends to the cane and the hand is the end of the forearm; each leg is two strokes so the knees still bend in the gait; the cap carries its brim.", "Jacke, Schoss und Kragen sind eine Lavierung auf dem Brustknochen, jeder Arm zwei Striche, damit der Ellbogen sich weiter zum Stock beugt und die Hand das Ende des Unterarms ist; jedes Bein besteht aus zwei Strichen, damit die Knie im Gang weiter beugen; die Mütze trägt ihren Schirm."),
            "omitted": text("Neck, face, hair, hands, waistcoat, the cane handle as a part of its own, every graphite stroke.", "Hals, Gesicht, Haar, Hände, Weste, der Stockgriff als eigenes Teil, jeder Graphitstrich."),
        },
        {
            "essence": text("The blot as bodies: one long soft jacket with two strokes per arm and a proud green drop near the hem, two strokes per leg on shoe touches, head, cap and the cane stroke.", "Der Klecks als Körper: eine lange weiche Jacke mit zwei Strichen je Arm und vorstehendem grünem Tropfen nahe dem Saum, zwei Striche je Bein auf Schuhtupfern, Kopf, Mütze und der Stockstrich."),
            "proportions": text("As the drawing of this scale; the drop proud by 70 mm.", "Wie die Zeichnung dieses Massstabs; der Tropfen steht 70 mm vor."),
            "simplified": text("Hands are the ends of the forearms; the cane stays on its own bone in the right hand.", "Die Hände sind die Enden der Unterarme; der Stock bleibt auf seinem eigenen Knochen in der rechten Hand."),
            "omitted": text("Neck, hair, hands, waistcoat, the ground stroke.", "Hals, Haar, Hände, Weste, der Bodenstrich."),
        },
        NOTES,
    )


SCALES = {"50": scale50, "100": scale100, "200": scale200, "500": scale500}
for name in sys.argv[1:] or SCALES:
    SCALES[name]()
