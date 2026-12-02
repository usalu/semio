"""🩺 The doctor with clipboard in aquarell at 1:50, 1:100, 1:200 and 1:500: a lab coat left as bare paper inside the pencil with grey second washes, ochre chinos, sepia shoes and hair, a sienna clipboard with its paper sheet.

Every number is placed by hand in the frame of its bone (u along the bone, v its normal, w lateral); the kit lays each placed body into the three views and into the model.
Run: `python3 doctor-with-clipboard.py [50 100 200 500]`.
"""
import sys
from c_kit import *

PATH = "👤️humans/doctor-with-clipboard"
SKIN, HAIR, COAT, CHINO, SHOE, SHIRT, BOARD, SHEET, STEEL, TUBE, PEN = "skin", "hair", "lab-coat", "cotton-chino", "leather-shoe", "cotton-shirt", "hardboard", "paper", "stainless-steel", "pvc-tubing", "pen-plastic"
NOTES = text(
    "Painted by hand for the aquarell style on the rig of the doctor; the realistic asset was only read for the bone lengths, the joint positions, the length and girth of the coat, the size of the clipboard and the extents of each scale.",
    "Von Hand für den Aquarell-Stil auf dem Rig des Arztes gemalt; das realistische Asset wurde nur für die Knochenlängen, die Gelenklagen, Länge und Weite des Kittels, die Grösse des Klemmbretts und die Ausmasse jedes Massstabs gelesen.",
)
GROUND = {
    E_: ("toe-r", [(-0.1, 0.004), (0.1, 0.01), (0.3, 0.008), (0.46, -0.002), (0.32, -0.016), (0.08, -0.02), (-0.1, -0.01)]),
    F_: ("toe-l", [(-0.2, 0.004), (0.0, 0.01), (0.2, 0.006), (0.32, -0.004), (0.15, -0.018), (-0.1, -0.02), (-0.2, -0.01)]),
    P_: ("toe-r", [(0.0, -0.2), (0.2, -0.26), (0.38, -0.2), (0.42, -0.05), (0.36, 0.02), (0.3, -0.1), (0.15, -0.17)]),
}


def ground(s, count):
    step = {7: [0, 1, 2, 3, 4, 5, 6], 6: [0, 1, 3, 4, 5, 6], 5: [0, 1, 3, 4, 6]}[count]
    for view, (bone, points) in GROUND.items():
        s.ground(view, "ground-wash", bone, [points[i] for i in step])


def board(k, flow, sheet=True, clip=True, thick=0.006):
    k.soft("clipboard", "clipboard", [(-0.08, 0.004, 0.175, thick, 0.125, 6), (0.08, 0.004, 0.176, thick, 0.127, 6), (0.23, 0.004, 0.175, thick, 0.125, 6)], "burnt-sienna", BOARD, 0.45, (6.4, 6.6, 4.6), cap=(0.004, 0.004), flow=flow)
    if sheet:
        k.soft("sheet", "clipboard", [(-0.04, 0.008 + thick, 0.175, 0.004, 0.108, 6), (0.22, 0.008 + thick, 0.175, 0.004, 0.108, 6)], "paper", SHEET, 0.95, (6.45, 6.65, 4.65), cap=(0.003, 0.003), flow=0, role="detail")
    if clip:
        k.soft("clip", "clipboard", [(0.18, 0.016, 0.175, 0.008, 0.05, 4), (0.228, 0.016, 0.175, 0.008, 0.05, 4)], "neutral-tint", STEEL, 0.45, (6.5, 6.7, 4.7), cap=(0.003, 0.003), flow=0, role="detail")


def scale50():
    k = Kit(PATH, 50)
    for side, m, leg, arm in (("l", 1, 1, (0.5, 6.0, 4.2)), ("r", -1, 2, (6.0, 6.0, 4.2))):
        z = lambda d: tuple(c + d for c in arm)
        k.soft(f"shoe-{side}", f"toe-{side}", [(-0.215, 0.04, 0, 0.036, 0.04), (-0.15, 0.05, 0, 0.048, 0.05), (-0.05, 0.04, 0, 0.04, 0.053), (0.02, 0.03, 0, 0.03, 0.052), (0.055, 0.024, 0, 0.024, 0.046)], "sepia", SHOE, 0.3, leg - 0.1)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.004, 0, 0.058, 0.054), (0.12, -0.012, 0, 0.06, 0.055), (0.3, -0.006, 0, 0.05, 0.046), (0.41, 0.0, 0, 0.046, 0.042)], "yellow-ochre-pale", CHINO, 0.85, leg, cap=(0.02, 0.012))
        k.soft(f"shank-shade-{side}", f"shank-{side}", [(0.2, 0.016, 0.014, 0.02, 0.018), (0.3, 0.014, 0.012, 0.028, 0.024), (0.39, 0.012, 0.01, 0.014, 0.012)], "yellow-ochre", CHINO, 0.65, leg + 0.05, line=False, views=(E_, F_), proud=(0.012, 0.004))
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.0, 0.0, 0.004 * m, 0.09, 0.082), (0.2, 0.0, 0.002 * m, 0.08, 0.072), (0.435, -0.002, 0, 0.06, 0.056)], "yellow-ochre-pale", CHINO, 0.85, leg + 0.1, cap=(0.03, 0.02), views=())
        k.soft(f"skirt-{side}", f"thigh-{side}", [(-0.03, -0.012, -0.02 * m, 0.128, 0.12), (0.12, -0.01, -0.015 * m, 0.134, 0.13), (0.3, -0.008, -0.012 * m, 0.138, 0.136), (0.4, -0.008, -0.012 * m, 0.14, 0.138)], "paper", COAT, 0.95, 2.6 if m > 0 else 2.7, cap=(0.01, 0.004))
        k.soft(f"hand-{side}", f"hand-{side}", [(0.0, 0.0, 0, 0.03, 0.02), (0.05, 0.004, 0, 0.042, 0.02), (0.1, 0.006, 0, 0.036, 0.018), (0.14, 0.006, 0, 0.022, 0.014)], "burnt-sienna-pale", SKIN, 0.82, z(0.5 if m < 0 else 0.9), cap=(0.005, 0.01))
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.058, 0.058), (0.12, 0.002, 0.012 * m, 0.054, 0.054), (0.25, 0.002, 0.028 * m, 0.046, 0.046)], "paper", COAT, 0.95, z(0.1), cap=(0.02, 0.006))
        k.soft(f"forearm-shade-{side}", f"forearm-{side}", [(0.02, 0.02, 0.014 + 0.004 * m, 0.014, 0.014), (0.12, 0.02, 0.014 + 0.012 * m, 0.028, 0.026), (0.23, 0.016, 0.01 + 0.026 * m, 0.016, 0.016)], "neutral-tint-pale", COAT, 0.7, z(0.15), line=False, views=(E_, F_), proud=(0.012, 0.004))
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.066, 0.068), (0.15, 0, 0, 0.064, 0.064), (0.33, 0.002, 0, 0.058, 0.058)], "paper", COAT, 0.95, z(0.2), cap=(0.035, 0.02))
        k.soft(f"sleeve-shade-{side}", f"arm-{side}", [(0.04, 0.02, 0.016, 0.018, 0.018), (0.15, 0.022, 0.018, 0.034, 0.032), (0.3, 0.018, 0.014, 0.018, 0.018)], "neutral-tint-pale", COAT, 0.7, z(0.25), line=False, views=(E_, F_), proud=(0.014, 0.004))
    k.soft("skirt-shade", "thigh-l", [(0.0, 0.04, 0.02, 0.05, 0.06), (0.15, 0.045, 0.02, 0.07, 0.085), (0.32, 0.04, 0.02, 0.06, 0.08), (0.39, 0.04, 0.02, 0.03, 0.05)], "neutral-tint-pale", COAT, 0.7, 2.75, line=False, views=(E_, F_), proud=(0.016, 0.004))
    k.soft("skirt-glaze", "thigh-l", [(0.25, 0.06, 0.04, 0.025, 0.04), (0.33, 0.065, 0.04, 0.035, 0.055), (0.39, 0.06, 0.04, 0.02, 0.035)], "shadow-blue", COAT, 0.6, 2.8, line=False, views=(E_, F_), proud=(0.03, 0.006))
    k.soft("coat-waist", "lumbar", [(-0.08, 0.004, 0, 0.132, 0.19), (0.05, 0.004, 0, 0.128, 0.182), (0.2, 0.006, 0, 0.134, 0.192)], "paper", COAT, 0.95, 3.4, cap=(0.01, 0.01))
    k.soft("waist-shade", "lumbar", [(-0.06, -0.05, 0.07, 0.04, 0.07), (0.06, -0.052, 0.07, 0.056, 0.095), (0.18, -0.05, 0.072, 0.04, 0.075)], "neutral-tint-pale", COAT, 0.7, 3.45, line=False, flip_plan=True, views=(E_, F_), proud=(-0.016, 0.004))
    k.soft("coat", "torso", [(-0.03, 0.006, 0, 0.134, 0.192), (0.08, 0.008, 0, 0.14, 0.204), (0.2, 0.008, 0, 0.142, 0.213), (0.27, 0.012, 0, 0.125, 0.208), (0.31, 0.016, 0, 0.09, 0.16)], "paper", COAT, 0.95, 4, cap=(0.01, 0.02))
    k.soft("coat-shade", "torso", [(0.0, -0.05, 0.07, 0.04, 0.07), (0.1, -0.056, 0.075, 0.06, 0.1), (0.22, -0.054, 0.08, 0.056, 0.1), (0.29, -0.04, 0.07, 0.03, 0.06)], "neutral-tint-pale", COAT, 0.7, 4.05, line=False, flip_plan=True, proud=(-0.016, 0.004))
    k.soft("shirt-front", "torso", [(0.14, -0.122, 0, 0.02, 0.05), (0.22, -0.116, 0, 0.022, 0.066), (0.3, -0.086, 0, 0.02, 0.06)], "ultramarine-pale", SHIRT, 0.8, 4.2, views=(E_, F_))
    k.tube("stethoscope", "torso", [(0.2, -0.146, 0.075, 0.008, 0.008), (0.3, -0.112, 0.09, 0.008, 0.008), (0.336, -0.03, 0.078, 0.008, 0.008), (0.332, 0.075, 0.0, 0.008, 0.008), (0.336, -0.03, -0.078, 0.008, 0.008), (0.3, -0.112, -0.09, 0.008, 0.008), (0.17, -0.15, -0.07, 0.008, 0.008)], "neutral-tint", TUBE, 0.45, (4.7, 4.7, 4.7), role="detail")
    k.dot("chest-piece", "torso", (0.18, -0.156, 0.075), 0.022, "neutral-tint-pale", STEEL, 0.7, (4.75, 4.75, 4.3), line=True, views=(E_, F_))
    k.soft("neck", "neck", [(0, 0, 0, 0.052, 0.054), (0.125, 0, 0, 0.046, 0.046)], "burnt-sienna-pale", SKIN, 0.82, 4.4, cap=(0.01, 0.008))
    k.soft("collar", "neck", [(-0.06, 0.0, 0, 0.09, 0.11), (0.0, 0.0, 0, 0.085, 0.1), (0.05, 0.002, 0, 0.07, 0.08)], "paper", COAT, 0.95, 4.5, cap=(0.02, 0.012))
    k.soft("head", "head", [(-0.075, -0.004, 0, 0.05, 0.044), (-0.045, 0.0, 0, 0.074, 0.06), (-0.01, 0.004, 0, 0.086, 0.07), (0.04, 0.006, 0, 0.092, 0.074), (0.09, 0.008, 0, 0.09, 0.074), (0.125, 0.01, 0, 0.076, 0.066)], "burnt-sienna-pale", SKIN, 0.82, 5, cap=(0.015, 0.02))
    k.soft("hair", "head", [(0.0, 0.05, 0, 0.05, 0.07), (0.06, 0.034, 0, 0.072, 0.08), (0.105, 0.02, 0, 0.084, 0.08), (0.132, 0.012, 0, 0.068, 0.064)], "sepia", HAIR, 0.3, 5.5, cap=(0.02, 0.022), views=(E_, P_))
    k.soft("hair", "head", [(0.095, 0.01, 0, 0.082, 0.079), (0.132, 0.008, 0, 0.066, 0.062)], "sepia", HAIR, 0.3, 5.5, cap=(0.012, 0.022), views=(F_,), solid=False)
    k.soft("nose", "head", [(-0.005, -0.09, 0, 0.016, 0.012), (0.035, -0.088, 0, 0.011, 0.009)], "burnt-sienna-pale", SKIN, 0.82, 5.1, views=(E_, P_))
    for side, m in (("l", 1), ("r", -1)):
        k.dot(f"eye-{side}", "head", (0.037, -0.075, 0.03 * m), 0.007, "sepia", SKIN, 0.3, 5.2, views=(E_, F_) if m < 0 else (F_,))
        k.pencil(f"lapel-{side}", "torso", [(0.3, -0.1, 0.06 * m), (0.2, -0.142, 0.1 * m), (0.13, -0.146, 0.012 * m)], 4.3, views=(F_,))
        k.pencil(f"pocket-{side}", "lumbar", [(-0.01, -0.13, 0.065 * m), (-0.006, -0.128, 0.115 * m), (-0.012, -0.12, 0.165 * m)], 3.5, views=(F_,), material=COAT)
    k.pencil("nose-line", "head", [(0.04, -0.088, 0.002), (0.0, -0.1, -0.008), (-0.01, -0.092, 0.006)], 5.2, views=(F_,))
    k.pencil("mouth", "head", [(-0.038, -0.076, -0.018), (-0.042, -0.08, 0.0), (-0.038, -0.076, 0.018)], 5.2, views=(F_,), material=SKIN)
    k.pencil("mouth-side", "head", [(-0.037, -0.062, -0.03), (-0.04, -0.078, -0.02)], 5.2, views=(E_,))
    k.pencil("front-edge", "lumbar", [(0.2, -0.13, 0.004), (0.06, -0.126, -0.004), (-0.08, -0.13, 0.003)], 3.6, views=(F_,))
    k.pencil("pocket-side", "lumbar", [(-0.01, -0.06, -0.186), (-0.008, -0.09, -0.17), (-0.012, -0.11, -0.15)], 3.5, views=(E_,))
    k.pencil("back-seam", "torso", [(0.26, 0.13, -0.1), (0.12, 0.146, -0.06), (-0.02, 0.138, -0.04)], 4.1, views=(E_,))
    for i, (bone, u) in enumerate((("torso", 0.09), ("lumbar", 0.13), ("lumbar", 0.0))):
        k.dot(f"button-{i}", bone, (u, -0.134, 0.014), 0.009, "graphite", COAT, 0.35, 4.3, views=(F_,))
    board(k, 2)
    k.pencil("pen", "hand-l", [(0.08, 0.01, -0.01), (0.082, 0.012, -0.08), (0.08, 0.012, -0.16)], (0.6, 6.95, 4.95), material=PEN)
    ground(k.s, 7)
    k.write(
        {
            "essence": text(
                "A doctor whose long lab coat is the bare paper inside the pencil: pale neutral-tint second washes down the shadow side of chest, waist, skirt and sleeves and one cool glaze near the hem make it white. Pale ochre chinos with a stronger ochre spindle below the hem, sepia shoes and hair, pale sienna skin, a pale ultramarine shirt in the opening, a neutral-tint stethoscope round the collar and a burnt-sienna clipboard with its sheet reserved as paper.",
                "Ein Arzt, dessen langer Kittel das blanke Papier innerhalb des Bleistifts ist: helle Neutraltinte-Zweitlavierungen auf der Schattenseite von Brust, Taille, Schoss und Ärmeln und eine kühle Lasur nahe dem Saum machen ihn weiss. Hell ockerfarbene Chinos mit kräftigerer Ockerspindel unter dem Saum, Schuhe und Haar in Sepia, hell sienafarbene Haut, ein hell ultramarines Hemd im Ausschnitt, ein Neutraltinte-Stethoskop um den Kragen und ein Klemmbrett in gebrannter Siena, dessen Blatt als Papier ausgespart ist.",
            ),
            "proportions": text(
                "1.80 m tall, 0.53 m across the sleeves, coat hem at 0.56 m; clipboard 0.25 by 0.32 m. Head ratio about 1:7.5. The coat skirt hangs in two halves from the thighs, sleeves and hands sit on their bones, so reading, writing and talking keep the anatomy.",
                "1,80 m gross, 0,53 m über die Ärmel, Kittelsaum auf 0,56 m; Klemmbrett 0,25 mal 0,32 m. Kopfverhältnis etwa 1:7,5. Der Kittelschoss hängt in zwei Hälften an den Oberschenkeln, Ärmel und Hände sitzen auf ihren Knochen, so dass Lesen, Schreiben und Sprechen die Anatomie behalten.",
            ),
            "simplified": text(
                "Each limb segment is one soft body; the hands are mittens, the shoe is one body; the coat is chest, waist and two skirt halves; lapels, pockets, the front edge, a back seam and three buttons are graphite; the stethoscope is one brush line with a round chest piece, the pen one graphite stroke.",
                "Jedes Gliedsegment ist ein weicher Körper; die Hände sind Fäustlinge, der Schuh ist ein Körper; der Kittel besteht aus Brust, Taille und zwei Schosshälften; Revers, Taschen, die Vorderkante, eine Rückennaht und drei Knöpfe sind Graphit; das Stethoskop ist ein Pinselstrich mit rundem Bruststück, der Stift ein Graphitstrich.",
            ),
            "omitted": text(
                "Fingers, ears, brows, eyelids, shirt cuffs, socks, soles and heels, the ear pieces of the stethoscope, writing on the sheet.",
                "Finger, Ohren, Brauen, Lider, Hemdmanschetten, Socken, Sohlen und Absätze, die Ohrbügel des Stethoskops, Schrift auf dem Blatt.",
            ),
        },
        {
            "essence": text(
                "The doctor is the soft bodies of the drawing in bare paper and pale washes; the grey second washes of the coat are smaller bodies that stand proud on the shadow side, the cool glaze a third near the hem. The clipboard is a thin soft-edged board with a paper sheet and a clip, the stethoscope one round stroke.",
                "Der Arzt besteht aus den weichen Körpern der Zeichnung in blankem Papier und hellen Lavierungen; die grauen Zweitlavierungen des Kittels sind kleinere Körper, die auf der Schattenseite vorstehen, die kühle Lasur ein dritter nahe dem Saum. Das Klemmbrett ist ein dünnes Brett mit weichen Kanten, Blatt und Klemme, das Stethoskop ein runder Strich.",
            ),
            "proportions": text("As the drawing: 1.80 m tall, 0.53 m wide, 0.39 m deep at rest; coat to 0.56 m above the ground.", "Wie die Zeichnung: 1,80 m gross, 0,53 m breit, 0,39 m tief in Ruhe; Kittel bis 0,56 m über dem Boden."),
            "simplified": text("One body per limb segment, mitten hands, one body per shoe; coat in four bodies; pockets, mouth and pen as thin strokes.", "Ein Körper je Gliedsegment, Fäustlinge, ein Körper je Schuh; Kittel in vier Körpern; Taschen, Mund und Stift als dünne Striche."),
            "omitted": text("Fingers, ears, cuffs, socks, lapels and seams, buttons; the ground stroke of the drawing (paint on the paper).", "Finger, Ohren, Manschetten, Socken, Revers und Nähte, Knöpfe; der Bodenstrich der Zeichnung (Farbe auf dem Papier)."),
        },
        NOTES,
    )


def scale100():
    k = Kit(PATH, 100)
    for side, m, leg, arm in (("l", 1, 1, (0.5, 6.0, 4.2)), ("r", -1, 2, (6.0, 6.0, 4.2))):
        z = lambda d: tuple(c + d for c in arm)
        k.soft(f"shoe-{side}", f"toe-{side}", [(-0.215, 0.04, 0, 0.036, 0.04), (-0.12, 0.05, 0, 0.048, 0.052), (0.055, 0.024, 0, 0.024, 0.046)], "sepia", SHOE, 0.3, leg - 0.1, flow=2)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.004, 0, 0.058, 0.054), (0.15, -0.012, 0, 0.06, 0.055), (0.41, 0.0, 0, 0.046, 0.042)], "yellow-ochre-pale", CHINO, 0.85, leg, cap=(0.02, 0.012), flow=2)
        k.soft(f"shank-shade-{side}", f"shank-{side}", [(0.2, 0.01, 0.014, 0.02, 0.018), (0.3, 0.008, 0.012, 0.03, 0.026), (0.39, 0.008, 0.01, 0.016, 0.015)], "yellow-ochre", CHINO, 0.65, leg + 0.05, line=False, views=(E_, F_), proud=(0.02, 0.004), flow=2)
        k.soft(f"skirt-{side}", f"thigh-{side}", [(-0.03, -0.012, -0.02 * m, 0.128, 0.12), (0.2, -0.008, -0.014 * m, 0.136, 0.134), (0.4, -0.008, -0.012 * m, 0.14, 0.138)], "paper", COAT, 0.95, 2.6 if m > 0 else 2.7, cap=(0.01, 0.004), flow=2)
        k.soft(f"hand-{side}", f"hand-{side}", [(0.0, 0.0, 0, 0.03, 0.02), (0.06, 0.005, 0, 0.042, 0.02), (0.14, 0.006, 0, 0.022, 0.015)], "burnt-sienna-pale", SKIN, 0.82, z(0.5 if m < 0 else 0.9), cap=(0.005, 0.01), flow=2)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.058, 0.058), (0.25, 0.002, 0.028 * m, 0.046, 0.046)], "paper", COAT, 0.95, z(0.1), cap=(0.02, 0.006), flow=2)
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.066, 0.068), (0.33, 0.002, 0, 0.058, 0.058)], "paper", COAT, 0.95, z(0.2), cap=(0.035, 0.02), flow=2)
        k.pencil(f"lapel-{side}", "torso", [(0.3, -0.1, 0.06 * m), (0.2, -0.142, 0.1 * m), (0.13, -0.146, 0.012 * m)], 4.3, views=(F_,))
    k.soft("skirt-shade", "thigh-l", [(0.0, 0.03, 0.02, 0.05, 0.06), (0.18, 0.034, 0.02, 0.07, 0.085), (0.38, 0.03, 0.02, 0.04, 0.06)], "neutral-tint-pale", COAT, 0.7, 2.75, line=False, views=(E_, F_), proud=(0.03, 0.004), flow=2)
    k.soft("skirt-glaze", "thigh-l", [(0.25, 0.05, 0.04, 0.025, 0.04), (0.33, 0.054, 0.04, 0.035, 0.055), (0.39, 0.05, 0.04, 0.02, 0.035)], "shadow-blue", COAT, 0.6, 2.8, line=False, views=(E_, F_), proud=(0.046, 0.006), flow=2)
    k.soft("coat-waist", "lumbar", [(-0.08, 0.004, 0, 0.132, 0.19), (0.05, 0.004, 0, 0.128, 0.182), (0.2, 0.006, 0, 0.134, 0.192)], "paper", COAT, 0.95, 3.4, cap=(0.01, 0.01), flow=2)
    k.soft("coat", "torso", [(-0.03, 0.006, 0, 0.134, 0.192), (0.12, 0.008, 0, 0.141, 0.208), (0.27, 0.012, 0, 0.125, 0.208), (0.31, 0.016, 0, 0.09, 0.16)], "paper", COAT, 0.95, 4, cap=(0.01, 0.02), flow=2)
    k.soft("coat-shade", "torso", [(-0.02, -0.04, 0.07, 0.04, 0.07), (0.12, -0.046, 0.076, 0.06, 0.1), (0.28, -0.036, 0.07, 0.034, 0.066)], "neutral-tint-pale", COAT, 0.7, 4.05, line=False, flip_plan=True, proud=(-0.03, 0.006), flow=2)
    k.soft("shirt-front", "torso", [(0.14, -0.122, 0, 0.02, 0.05), (0.22, -0.116, 0, 0.022, 0.066), (0.3, -0.086, 0, 0.02, 0.06)], "ultramarine-pale", SHIRT, 0.8, 4.2, views=(E_, F_), flow=2)
    k.tube("stethoscope", "torso", [(0.2, -0.146, 0.075, 0.015, 0.015), (0.3, -0.112, 0.09, 0.015, 0.015), (0.34, -0.03, 0.078, 0.015, 0.015), (0.336, 0.075, 0.0, 0.015, 0.015), (0.34, -0.03, -0.078, 0.015, 0.015), (0.3, -0.112, -0.09, 0.015, 0.015), (0.2, -0.146, -0.075, 0.015, 0.015)], "neutral-tint", TUBE, 0.45, (4.7, 4.7, 4.7), role="detail")
    k.soft("neck", "neck", [(0, 0, 0, 0.052, 0.054), (0.125, 0, 0, 0.046, 0.046)], "burnt-sienna-pale", SKIN, 0.82, 4.4, cap=(0.01, 0.008), flow=0)
    k.soft("collar", "neck", [(-0.06, 0.0, 0, 0.09, 0.11), (0.05, 0.002, 0, 0.07, 0.08)], "paper", COAT, 0.95, 4.5, cap=(0.02, 0.012), flow=2)
    k.soft("head", "head", [(-0.075, -0.004, 0, 0.05, 0.044), (-0.02, 0.003, 0, 0.082, 0.067), (0.06, 0.007, 0, 0.092, 0.074), (0.125, 0.01, 0, 0.076, 0.066)], "burnt-sienna-pale", SKIN, 0.82, 5, cap=(0.015, 0.02), flow=2)
    k.soft("hair", "head", [(0.0, 0.05, 0, 0.05, 0.07), (0.08, 0.028, 0, 0.08, 0.08), (0.132, 0.012, 0, 0.068, 0.064)], "sepia", HAIR, 0.3, 5.5, cap=(0.02, 0.022), views=(E_, P_), flow=2)
    k.soft("hair", "head", [(0.095, 0.01, 0, 0.082, 0.079), (0.132, 0.008, 0, 0.066, 0.062)], "sepia", HAIR, 0.3, 5.5, cap=(0.012, 0.022), views=(F_,), solid=False, flow=1)
    for side, m in (("l", 1), ("r", -1)):
        k.dot(f"eye-{side}", "head", (0.037, -0.073, 0.03 * m), 0.01, "sepia", SKIN, 0.3, 5.2, views=(E_, F_) if m < 0 else (F_,))
    k.pencil("front-edge", "lumbar", [(0.2, -0.13, 0.004), (0.06, -0.126, -0.004), (-0.08, -0.13, 0.003)], 3.6, views=(F_,))
    k.pencil("back-seam", "torso", [(0.26, 0.13, -0.1), (0.12, 0.146, -0.06), (-0.02, 0.138, -0.04)], 4.1, views=(E_,))
    board(k, 1, clip=False, thick=0.008)
    k.pencil("pen", "hand-l", [(0.08, 0.01, -0.01), (0.082, 0.012, -0.08), (0.08, 0.012, -0.16)], (0.6, 6.95, 4.95), material=PEN, radius=0.006)
    ground(k.s, 6)
    k.write(
        {
            "essence": text("The same doctor with a bigger brush: the coat stays bare paper inside the pencil with one grey wash on the chest, one down the skirt and one cool touch at the hem; ochre legs with one stronger spindle, sepia shoes and hair, a pale blue shirt touch, a neutral-tint stethoscope and the sienna clipboard with its paper sheet.", "Derselbe Arzt mit grösserem Pinsel: der Kittel bleibt blankes Papier innerhalb des Bleistifts mit einer grauen Lavierung an der Brust, einer am Schoss und einem kühlen Tupfer am Saum; ockerfarbene Beine mit einer kräftigeren Spindel, Schuhe und Haar in Sepia, ein hellblauer Hemdtupfer, ein Neutraltinte-Stethoskop und das Siena-Klemmbrett mit seinem Papierblatt."),
            "proportions": text("Unchanged: 1.80 m tall, 0.53 m across the sleeves, hem at 0.56 m, clipboard 0.25 by 0.32 m; the stethoscope is 30 mm thick so it stays a wash.", "Unverändert: 1,80 m gross, 0,53 m über die Ärmel, Saum auf 0,56 m, Klemmbrett 0,25 mal 0,32 m; das Stethoskop ist 30 mm stark, damit es eine Lavierung bleibt."),
            "simplified": text("Soft bodies of two or three placed sections; the thighs are inside the skirt, the face is two sepia dots; lapels, front edge, one back seam and the pen are the only graphite.", "Weiche Körper aus zwei oder drei gesetzten Schnitten; die Oberschenkel stecken im Schoss, das Gesicht besteht aus zwei Sepia-Punkten; Revers, Vorderkante, eine Rückennaht und der Stift sind der einzige Graphit."),
            "omitted": text("Second washes on waist and sleeves, nose, mouth, pockets, buttons, chest piece, clip and everything already left out at 1:50.", "Zweitlavierungen an Taille und Ärmeln, Nase, Mund, Taschen, Knöpfe, Bruststück, Klemme und alles, was schon bei 1:50 fehlt."),
        },
        {
            "essence": text("The soft bodies of the 1:100 drawing: paper coat in four bodies with a proud grey wash on chest and skirt and a cool third body at the hem, ochre shanks, sepia shoes, clipboard with sheet, stethoscope stroke.", "Die weichen Körper der Zeichnung 1:100: Papierkittel in vier Körpern mit vorstehender grauer Lavierung an Brust und Schoss und einem kühlen dritten Körper am Saum, ockerfarbene Unterschenkel, Sepia-Schuhe, Klemmbrett mit Blatt, Stethoskopstrich."),
            "proportions": text("As the drawing of this scale; second washes proud by 20 to 45 mm.", "Wie die Zeichnung dieses Massstabs; Zweitlavierungen stehen 20 bis 45 mm vor."),
            "simplified": text("No thighs under the skirt; mitten hands; the pen a thin stroke.", "Keine Oberschenkel unter dem Schoss; Fäustlinge; der Stift ein dünner Strich."),
            "omitted": text("Nose, mouth, pockets, buttons, clip, lapels and seams, the ground stroke.", "Nase, Mund, Taschen, Knöpfe, Klemme, Revers und Nähte, der Bodenstrich."),
        },
        NOTES,
    )


def scale200():
    k = Kit(PATH, 200)
    for side, m, leg, arm in (("l", 1, 1, (0.5, 6.0, 4.2)), ("r", -1, 2, (6.0, 6.0, 4.2))):
        z = lambda d: tuple(c + d for c in arm)
        k.soft(f"shoe-{side}", f"toe-{side}", [(-0.21, 0.042, 0, 0.04, 0.044), (0.05, 0.028, 0, 0.028, 0.048)], "sepia", SHOE, 0.3, leg - 0.1, flow=1)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.006, 0, 0.058, 0.054), (0.41, 0.0, 0, 0.046, 0.042)], "yellow-ochre-pale", CHINO, 0.85, leg, cap=(0.02, 0.012), flow=1)
        k.soft(f"skirt-{side}", f"thigh-{side}", [(-0.03, -0.012, -0.02 * m, 0.128, 0.12), (0.4, -0.008, -0.012 * m, 0.14, 0.138)], "paper", COAT, 0.95, 2.6 if m > 0 else 2.7, cap=(0.01, 0.004), flow=1)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.058, 0.058), (0.25, 0.002, 0.028 * m, 0.046, 0.046), (0.38, 0.006, 0.03 * m, 0.032, 0.03)], "paper", COAT, 0.95, z(0.1), cap=(0.02, 0.012), flow=1)
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.066, 0.068), (0.33, 0.002, 0, 0.058, 0.058)], "paper", COAT, 0.95, z(0.2), cap=(0.035, 0.02), flow=1)
    k.soft("shank-shade-l", "shank-l", [(0.2, 0.006, 0.01, 0.03, 0.028), (0.38, 0.006, 0.008, 0.03, 0.028)], "yellow-ochre", CHINO, 0.65, 1.05, line=False, views=(E_, F_), proud=(0.026, 0.006), flow=0)
    k.soft("skirt-shade", "thigh-l", [(0.0, 0.03, 0.02, 0.05, 0.06), (0.2, 0.034, 0.02, 0.07, 0.085), (0.38, 0.03, 0.02, 0.04, 0.06)], "neutral-tint-pale", COAT, 0.7, 2.75, line=False, views=(E_, F_), proud=(0.04, 0.008), flow=1)
    k.soft("coat", "torso", [(-0.27, 0.004, 0, 0.132, 0.19), (-0.12, 0.004, 0, 0.128, 0.184), (0.12, 0.008, 0, 0.141, 0.208), (0.27, 0.012, 0, 0.125, 0.208), (0.33, 0.016, 0, 0.08, 0.12)], "paper", COAT, 0.95, 4, cap=(0.01, 0.03), flow=1)
    k.soft("coat-shade", "torso", [(-0.2, -0.04, 0.07, 0.04, 0.07), (0.05, -0.044, 0.076, 0.06, 0.1), (0.27, -0.034, 0.07, 0.036, 0.07)], "neutral-tint-pale", COAT, 0.7, 4.05, line=False, flip_plan=True, proud=(-0.04, 0.01), flow=1)
    k.dot("shirt-front", "torso", (0.25, -0.1, 0), 0.032, "ultramarine-pale", SHIRT, 0.8, 4.2, line=True, views=(E_, F_), squash=(0.8, 1.6))
    k.soft("neck", "neck", [(0, 0, 0, 0.052, 0.054), (0.125, 0, 0, 0.046, 0.046)], "burnt-sienna-pale", SKIN, 0.82, 4.4, cap=(0.01, 0.008), flow=0)
    k.soft("head", "head", [(-0.07, -0.004, 0, 0.054, 0.048), (0.02, 0.005, 0, 0.09, 0.072), (0.125, 0.01, 0, 0.076, 0.066)], "burnt-sienna-pale", SKIN, 0.82, 5, cap=(0.015, 0.02), flow=1)
    k.soft("hair", "head", [(0.01, 0.048, 0, 0.054, 0.072), (0.132, 0.012, 0, 0.07, 0.066)], "sepia", HAIR, 0.3, 5.5, cap=(0.02, 0.022), views=(E_, P_), flow=1)
    k.soft("hair", "head", [(0.09, 0.01, 0, 0.082, 0.079), (0.132, 0.008, 0, 0.066, 0.062)], "sepia", HAIR, 0.3, 5.5, cap=(0.012, 0.022), views=(F_,), solid=False, flow=0)
    board(k, 0, clip=False, thick=0.015)
    ground(k.s, 6)
    k.write(
        {
            "essence": text("A doctor in a few wet touches: the coat one bare-paper form inside the pencil with a single grey wash that runs from the chest down the skirt, ochre shanks with one stronger touch, sepia shoes and hair, a pale head, one pale blue touch for the shirt and the sienna clipboard with its paper sheet as the one reserved light.", "Ein Arzt in wenigen nassen Tupfern: der Kittel eine blanke Papierform innerhalb des Bleistifts mit einer einzigen grauen Lavierung, die von der Brust den Schoss hinabläuft, ockerfarbene Unterschenkel mit einem kräftigeren Tupfer, Schuhe und Haar in Sepia, ein heller Kopf, ein hellblauer Tupfer für das Hemd und das Siena-Klemmbrett mit seinem Papierblatt als einzigem ausgesparten Licht."),
            "proportions": text("1.80 m tall, 0.53 m wide, hem at 0.56 m; the clipboard is drawn 30 mm thick so it stays a wash seen edge-on.", "1,80 m gross, 0,53 m breit, Saum auf 0,56 m; das Klemmbrett ist 30 mm stark gezeichnet, damit es von der Kante gesehen eine Lavierung bleibt."),
            "simplified": text("Chest and waist are one body, the skirt two halves on the thighs, the hand part of the forearm; soft bodies of two placed sections.", "Brust und Taille sind ein Körper, der Schoss zwei Hälften an den Oberschenkeln, die Hand Teil des Unterarms; weiche Körper aus zwei gesetzten Schnitten."),
            "omitted": text("Face, collar, hands, stethoscope, pen, the cool glaze, every graphite stroke.", "Gesicht, Kragen, Hände, Stethoskop, Stift, die kühle Lasur, jeder Graphitstrich."),
        },
        {
            "essence": text("One soft body per mass: coat, two skirt halves, two parts per arm, shanks, shoes, head and hair cap; one proud grey wash on chest and skirt, one ochre touch on a shank; the clipboard with its sheet.", "Ein weicher Körper je Masse: Kittel, zwei Schosshälften, zwei Teile je Arm, Unterschenkel, Schuhe, Kopf und Haarkappe; eine vorstehende graue Lavierung an Brust und Schoss, ein Ockertupfer an einem Unterschenkel; das Klemmbrett mit seinem Blatt."),
            "proportions": text("As the drawing of this scale; second washes proud by 25 to 40 mm.", "Wie die Zeichnung dieses Massstabs; Zweitlavierungen stehen 25 bis 40 mm vor."),
            "simplified": text("Hands merged into the forearms, collar into the coat.", "Hände in den Unterarmen, Kragen im Kittel aufgegangen."),
            "omitted": text("Face, stethoscope, pen, the ground stroke.", "Gesicht, Stethoskop, Stift, der Bodenstrich."),
        },
        NOTES,
    )


def scale500():
    k = Kit(PATH, 500)
    for side, m, leg in (("l", 1, 1), ("r", -1, 2)):
        k.soft(f"shoe-{side}", f"toe-{side}", [(-0.2, 0.046, 0, 0.045, 0.055), (0.04, 0.04, 0, 0.04, 0.055)], "sepia", SHOE, 0.3, leg - 0.1, flow=0)
        k.soft(f"leg-{side}", f"shank-{side}", [(0.0, -0.004, 0, 0.068, 0.066), (0.4, 0.0, 0, 0.064, 0.062)], "yellow-ochre-pale", CHINO, 0.85, leg, cap=(0.02, 0.02), flow=0)
    k.soft("coat", "torso", [(-0.68, -0.004, 0, 0.14, 0.2), (-0.3, 0.0, 0, 0.13, 0.19), (0.05, 0.006, 0, 0.14, 0.205), (0.31, 0.014, 0, 0.1, 0.19)], "paper", COAT, 0.95, 4, cap=(0.004, 0.03), flow=1)
    for side, m, arm in (("l", 1, (0.5, 6.0, 4.2)), ("r", -1, (6.0, 6.0, 4.2))):
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.062, 0.062), (0.34, 0.004, 0.03 * m, 0.055, 0.05)], "paper", COAT, 0.95, tuple(c + 0.1 for c in arm), cap=(0.02, 0.03), flow=0)
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.068, 0.07), (0.33, 0.002, 0, 0.062, 0.062)], "paper", COAT, 0.95, tuple(c + 0.2 for c in arm), cap=(0.035, 0.02), flow=0)
    k.soft("drop", "torso", [(-0.5, -0.04, 0.06, 0.07, 0.1), (-0.15, -0.04, 0.07, 0.075, 0.11)], "neutral-tint-pale", COAT, 0.7, 4.1, line=False, flip_plan=True, proud=(-0.07, 0.02), flow=0)
    k.soft("head", "head", [(-0.06, 0.0, 0, 0.075, 0.075), (0.11, 0.008, 0, 0.086, 0.076)], "burnt-sienna-pale", SKIN, 0.82, 5, flow=0)
    k.soft("hair", "head", [(0.05, 0.03, 0, 0.076, 0.078), (0.125, 0.014, 0, 0.074, 0.07)], "sepia", HAIR, 0.3, 5.5, cap=(0.03, 0.024), flow=0)
    k.soft("clipboard", "clipboard", [(-0.08, 0.004, 0.175, 0.03, 0.125, 4), (0.23, 0.004, 0.175, 0.03, 0.125, 4)], "burnt-sienna", BOARD, 0.45, (6.4, 6.6, 4.6), cap=(0.01, 0.01), flow=0)
    ground(k.s, 5)
    k.write(
        {
            "essence": text("A white blot with a head: the coat is one bare-paper form inside the pencil with two strokes per arm and one drop of pale neutral tint low on its front; two ochre leg strokes below, a pale head dot with a sepia touch above and one sienna touch for the clipboard, on a blue dash.", "Ein weisser Klecks mit Kopf: der Kittel ist eine blanke Papierform innerhalb des Bleistifts, mit zwei Strichen je Arm und einem Tropfen heller Neutraltinte tief an der Vorderseite; darunter zwei ockerfarbene Beinstriche, darüber ein heller Kopfpunkt mit Sepia-Tupfer und ein Siena-Tupfer für das Klemmbrett, auf einem blauen Strich."),
            "proportions": text("1.80 m tall, 0.52 m wide, coat to 0.56 m above the ground; legs 130 mm thick and the clipboard 60 mm, so both still print.", "1,80 m gross, 0,52 m breit, Kittel bis 0,56 m über dem Boden; Beine 130 mm und das Klemmbrett 60 mm stark, damit beide noch drucken."),
            "simplified": text("Coat, skirt and collar are one wash on the trunk, each arm two strokes so the elbows still bend to the clipboard and the hand is the end of the forearm; each leg is one stroke on a sepia shoe touch.", "Kittel, Schoss und Kragen sind eine Lavierung am Rumpf, jeder Arm zwei Striche, damit die Ellbogen sich weiter zum Klemmbrett beugen und die Hand das Ende des Unterarms ist; jedes Bein ist ein Strich auf einem Sepia-Schuhtupfer."),
            "omitted": text("Neck, face, hands, shirt, stethoscope, pen, the sheet, every graphite stroke.", "Hals, Gesicht, Hände, Hemd, Stethoskop, Stift, das Blatt, jeder Graphitstrich."),
        },
        {
            "essence": text("The blot as bodies: one long soft coat with two strokes per arm and a proud drop near the hem, two leg strokes on shoe touches, head, hair cap and the clipboard.", "Der Klecks als Körper: ein langer weicher Kittel mit zwei Strichen je Arm und vorstehendem Tropfen nahe dem Saum, zwei Beinstriche auf Schuhtupfern, Kopf, Haarkappe und das Klemmbrett."),
            "proportions": text("As the drawing of this scale; the drop proud by 70 mm.", "Wie die Zeichnung dieses Massstabs; der Tropfen steht 70 mm vor."),
            "simplified": text("Hands are the ends of the forearms; the clipboard stays on its own bone in the right hand.", "Die Hände sind die Enden der Unterarme; das Klemmbrett bleibt auf seinem eigenen Knochen in der rechten Hand."),
            "omitted": text("Neck, hands, shirt, stethoscope, the ground stroke.", "Hals, Hände, Hemd, Stethoskop, der Bodenstrich."),
        },
        NOTES,
    )


SCALES = {"50": scale50, "100": scale100, "200": scale200, "500": scale500}
for name in sys.argv[1:] or SCALES:
    SCALES[name]()
