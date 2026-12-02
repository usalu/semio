"""💼 The office worker carrying a laptop in aquarell at 1:50, 1:100, 1:200 and 1:500: a knee-length overcoat in pale neutral tint with a darker second wash, an alizarin scarf, ultramarine trousers, sepia shoes, blond hair and the closed laptop left as bare paper on the level forearm.

Every number is placed by hand in the frame of its bone (u along the bone, v its normal, w lateral); the kit lays each placed body into the three views and into the model.
Run: `python3 office-worker-carrying-laptop.py [50 100 200 500]`.
"""
import sys
from c_kit import *

PATH = "👤️humans/office-worker-carrying-laptop"
SKIN, HAIR, COAT, SCARF, TROUSER, SHOE, SHIRT, LAPTOP = "skin", "hair", "wool-coat", "wool-scarf", "wool-trouser", "leather-shoe", "cotton-shirt", "laptop-aluminium"
EF = (E_, F_)
NOTES = text(
    "Painted by hand for the aquarell style on the rig of the office worker; the realistic asset was only read for the bone lengths, the joint positions, the length of the coat, the size and seat of the laptop and the extents of each scale.",
    "Von Hand für den Aquarell-Stil auf dem Rig der büroangestellten Person gemalt; das realistische Asset wurde nur für die Knochenlängen, die Gelenklagen, die Länge des Mantels, Grösse und Sitz des Laptops und die Ausmasse jedes Massstabs gelesen.",
)
SIDES = (("l", 1, 1, (0.5, 6.0, 4.2)), ("r", -1, 2, (6.0, 6.0, 4.2)))
LAP = (5.9, 5.9, 4.35)


def ground(s, thick, count):
    step = {7: [0, 1, 2, 3, 4, 5, 6], 6: [0, 1, 3, 4, 5, 6], 5: [0, 1, 3, 4, 6]}[count]
    t = thick / 0.03
    strokes = {
        E_: ("toe-r", [(-0.2, 0.004 * t), (0.0, 0.01 * t), (0.22, 0.008 * t), (0.4, -0.002 * t), (0.26, -0.016 * t), (0.02, -0.02 * t), (-0.2, -0.01 * t)]),
        F_: ("toe-l", [(-0.22, 0.004 * t), (-0.02, 0.01 * t), (0.2, 0.006 * t), (0.34, -0.004 * t), (0.16, -0.018 * t), (-0.1, -0.02 * t), (-0.22, -0.01 * t)]),
        P_: ("toe-r", [(-0.02, -0.2), (0.18, -0.27), (0.36, -0.22), (0.42, -0.06), (0.35, 0.02), (0.29, -0.1), (0.14, -0.17)]),
    }
    for view, (bone, points) in strokes.items():
        s.ground(view, "ground-wash", bone, [points[i] for i in step])


def laptop(k, half, flow=1, shade=True, logo=True):
    k.soft("laptop", "laptop", [(-0.07, 0.154, 0.03, 0.12, half, 6), (0.1, 0.155, 0.03, 0.123, half, 6), (0.278, 0.154, 0.03, 0.12, half, 6)], "paper", LAPTOP, 0.95, LAP, cap=(0.004, 0.004), flow=flow)
    if shade:
        k.soft("laptop-shade", "laptop", [(0.08, 0.1, 0.03, 0.04, half), (0.18, 0.094, 0.03, 0.05, half), (0.26, 0.1, 0.03, 0.036, half)], "neutral-tint-pale", LAPTOP, 0.7, tuple(c + 0.02 for c in LAP), line=False, views=(E_,), proud=(0, -0.008), flow=flow)
    if logo:
        k.dot("laptop-logo", "laptop", (0.1, 0.165, 0.03 - half), 0.016, "shadow-blue", LAPTOP, 0.6, tuple(c + 0.04 for c in LAP), views=(E_,), squash=(1, 0.3))


def scale50():
    k = Kit(PATH, 50)
    for side, m, leg, arm in SIDES:
        z = lambda d: tuple(c + d for c in arm)
        k.soft(f"shoe-heel-{side}", f"foot-{side}", [(-0.03, -0.08, 0, 0.022, 0.032), (0.03, -0.064, 0, 0.04, 0.04), (0.1, -0.02, 0, 0.036, 0.043), (0.175, 0.012, 0, 0.026, 0.044)], "sepia", SHOE, 0.3, leg - 0.2, cap=(0.01, 0.004))
        k.soft(f"shoe-toe-{side}", f"toe-{side}", [(-0.03, 0.032, 0, 0.03, 0.046), (0.03, 0.028, 0, 0.027, 0.046), (0.075, 0.02, 0, 0.018, 0.036)], "sepia", SHOE, 0.3, leg - 0.15)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.004, 0, 0.062, 0.058), (0.12, -0.012, 0, 0.064, 0.059), (0.3, -0.006, 0, 0.05, 0.047), (0.425, 0.002, 0, 0.05, 0.046)], "ultramarine-pale", TROUSER, 0.7, leg, cap=(0.02, 0.006))
        k.soft(f"shank-shade-{side}", f"shank-{side}", [(0.16, 0.018, 0.014, 0.018, 0.016), (0.28, 0.014, 0.012, 0.028, 0.024), (0.41, 0.014, 0.01, 0.016, 0.014)], "ultramarine", TROUSER, 0.5, leg + 0.05, line=False, views=EF, proud=(0.012, 0.004))
        k.pencil(f"crease-{side}", f"shank-{side}", [(0.14, 0.05, 0.004), (0.28, 0.04, -0.002), (0.42, 0.048, 0.003)], leg + 0.07, views=(F_,))
        k.soft(f"skirt-{side}", f"thigh-{side}", [(-0.03, -0.012, -0.02 * m, 0.132, 0.124), (0.14, -0.01, -0.015 * m, 0.138, 0.134), (0.3, -0.008, -0.012 * m, 0.142, 0.14), (0.413, -0.008, -0.012 * m, 0.146, 0.142)], "neutral-tint-pale", COAT, 0.7, 2.6 if m > 0 else 2.7, cap=(0.01, 0.004))
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.06, 0.06), (0.13, 0.002, 0.014 * m, 0.056, 0.056), (0.262, 0.002, 0.03 * m, 0.048, 0.048)], "neutral-tint-pale", COAT, 0.7, z(0.1), cap=(0.02, 0.006))
        k.soft(f"forearm-shade-{side}", f"forearm-{side}", [(0.02, 0.02, 0.014 + 0.004 * m, 0.014, 0.014), (0.13, 0.02, 0.014 + 0.014 * m, 0.028, 0.026), (0.24, 0.016, 0.01 + 0.028 * m, 0.016, 0.016)], "neutral-tint", COAT, 0.45, z(0.15), line=False, views=EF, proud=(0.012, 0.004))
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.068, 0.07), (0.16, 0, 0, 0.066, 0.066), (0.338, 0.002, 0, 0.06, 0.06)], "neutral-tint-pale", COAT, 0.7, z(0.2), cap=(0.035, 0.02))
        k.soft(f"sleeve-shade-{side}", f"arm-{side}", [(0.04, 0.02, 0.016, 0.018, 0.018), (0.16, 0.022, 0.018, 0.034, 0.032), (0.31, 0.018, 0.014, 0.018, 0.018)], "neutral-tint", COAT, 0.45, z(0.25), line=False, views=EF, proud=(0.014, 0.004))
        k.pencil(f"lapel-{side}", "torso", [(0.31, -0.1, 0.07 * m), (0.2, -0.148, 0.11 * m), (0.1, -0.152, 0.014 * m)], 4.3, views=(F_,))
        k.dot(f"eye-{side}", "head", (0.039, -0.076, 0.03 * m), 0.007, "sepia", SKIN, 0.3, 5.2, views=EF if m < 0 else (F_,))
    k.soft("hand-l", "hand-l", [(0.0, 0.0, 0, 0.03, 0.02), (0.05, 0.004, 0, 0.04, 0.02), (0.105, 0.008, 0, 0.034, 0.018), (0.15, 0.01, 0, 0.02, 0.014)], "burnt-sienna-pale", SKIN, 0.82, (1.4, 6.9, 5.1), cap=(0.005, 0.01))
    k.soft("hand-r", "hand-r", [(0.0, 0.0, 0, 0.03, 0.024), (0.04, 0.008, 0, 0.042, 0.032), (0.085, 0.012, 0, 0.04, 0.032), (0.108, 0.012, 0, 0.028, 0.026)], "burnt-sienna-pale", SKIN, 0.82, (6.5, 6.5, 4.7), cap=(0.005, 0.012))
    k.soft("skirt-shade", "thigh-l", [(0.0, 0.04, 0.02, 0.05, 0.06), (0.16, 0.046, 0.02, 0.07, 0.086), (0.33, 0.042, 0.02, 0.06, 0.082), (0.4, 0.042, 0.02, 0.03, 0.05)], "neutral-tint", COAT, 0.45, 2.75, line=False, views=EF, proud=(0.016, 0.004))
    k.soft("skirt-glaze", "thigh-l", [(0.27, 0.064, 0.04, 0.024, 0.04), (0.35, 0.068, 0.04, 0.034, 0.054), (0.405, 0.064, 0.04, 0.02, 0.034)], "shadow-blue", COAT, 0.6, 2.8, line=False, views=EF, proud=(0.03, 0.006))
    k.soft("coat-waist", "lumbar", [(-0.1, 0.004, 0, 0.14, 0.198), (0.05, 0.004, 0, 0.134, 0.19), (0.2, 0.006, 0, 0.14, 0.198)], "neutral-tint-pale", COAT, 0.7, 3.4, cap=(0.01, 0.01))
    k.soft("waist-shade", "lumbar", [(-0.07, -0.052, 0.07, 0.04, 0.07), (0.06, -0.054, 0.07, 0.056, 0.096), (0.18, -0.052, 0.072, 0.04, 0.076)], "neutral-tint", COAT, 0.45, 3.45, line=False, flip_plan=True, views=EF, proud=(-0.016, 0.004))
    k.soft("coat", "torso", [(-0.03, 0.006, 0, 0.138, 0.195), (0.09, 0.008, 0, 0.146, 0.208), (0.2, 0.008, 0, 0.148, 0.218), (0.275, 0.012, 0, 0.13, 0.212), (0.32, 0.016, 0, 0.094, 0.165)], "neutral-tint-pale", COAT, 0.7, 4, cap=(0.01, 0.02))
    k.soft("coat-shade", "torso", [(0.0, -0.052, 0.072, 0.04, 0.07), (0.1, -0.058, 0.078, 0.06, 0.1), (0.22, -0.056, 0.082, 0.056, 0.1), (0.29, -0.042, 0.072, 0.03, 0.06)], "neutral-tint", COAT, 0.45, 4.05, line=False, flip_plan=True, proud=(-0.016, 0.004))
    k.soft("scarf-end", "torso", [(0.05, -0.15, 0.036, 0.012, 0.04), (0.16, -0.152, 0.036, 0.016, 0.05), (0.3, -0.118, 0.03, 0.02, 0.046)], "alizarin", SCARF, 0.5, 4.25, views=EF, cap=(0.004, 0.01))
    k.soft("neck", "neck", [(0, 0, 0, 0.052, 0.054), (0.128, 0, 0, 0.046, 0.046)], "burnt-sienna-pale", SKIN, 0.82, 4.4, cap=(0.01, 0.008))
    k.soft("scarf", "neck", [(-0.03, 0.004, 0, 0.092, 0.1), (0.035, 0.006, 0, 0.095, 0.097), (0.09, 0.008, 0, 0.08, 0.08)], "alizarin", SCARF, 0.5, 4.5, cap=(0.02, 0.016))
    k.soft("scarf-shade", "neck", [(-0.01, -0.04, 0.03, 0.03, 0.04), (0.04, -0.04, 0.03, 0.034, 0.046), (0.08, -0.034, 0.028, 0.024, 0.034)], "sepia", SCARF, 0.3, 4.55, line=False, views=EF, proud=(-0.02, 0.004))
    k.soft("head", "head", [(-0.076, -0.006, 0, 0.05, 0.044), (-0.045, -0.002, 0, 0.074, 0.06), (-0.008, 0.003, 0, 0.087, 0.07), (0.045, 0.006, 0, 0.093, 0.075), (0.095, 0.008, 0, 0.09, 0.074), (0.128, 0.01, 0, 0.076, 0.066)], "burnt-sienna-pale", SKIN, 0.82, 5, cap=(0.015, 0.02))
    k.soft("hair", "head", [(0.03, 0.054, 0, 0.044, 0.07), (0.08, 0.03, 0, 0.078, 0.082), (0.115, 0.012, 0, 0.09, 0.082), (0.137, 0.006, 0, 0.07, 0.066)], "yellow-ochre", HAIR, 0.6, 5.5, cap=(0.02, 0.022), views=(E_, P_))
    k.soft("hair", "head", [(0.098, 0.01, 0, 0.084, 0.081), (0.137, 0.008, 0, 0.068, 0.064)], "yellow-ochre", HAIR, 0.6, 5.5, cap=(0.012, 0.022), views=(F_,), solid=False)
    k.soft("hair-shade", "head", [(0.05, 0.07, 0.01, 0.022, 0.03), (0.1, 0.06, 0.01, 0.03, 0.036), (0.13, 0.04, 0.01, 0.018, 0.024)], "burnt-sienna", HAIR, 0.45, 5.55, line=False, views=(E_,), proud=(0.02, 0))
    k.soft("nose", "head", [(-0.004, -0.092, 0, 0.016, 0.012), (0.036, -0.09, 0, 0.011, 0.009)], "burnt-sienna-pale", SKIN, 0.82, 5.1, views=(E_, P_))
    k.pencil("nose-line", "head", [(0.04, -0.09, 0.002), (0.0, -0.102, -0.008), (-0.01, -0.094, 0.006)], 5.2, views=(F_,))
    k.pencil("mouth", "head", [(-0.04, -0.078, -0.018), (-0.044, -0.082, 0.0), (-0.04, -0.078, 0.018)], 5.2, views=(F_,), material=SKIN)
    k.pencil("mouth-side", "head", [(-0.038, -0.064, -0.03), (-0.042, -0.08, -0.02)], 5.2, views=(E_,))
    k.pencil("front-edge", "lumbar", [(0.2, -0.138, 0.004), (0.06, -0.134, -0.004), (-0.1, -0.138, 0.003)], 3.6, views=(F_,))
    k.pencil("pocket", "lumbar", [(-0.02, -0.132, 0.07), (-0.014, -0.13, 0.12), (-0.022, -0.122, 0.17)], 3.5, views=(F_,), material=COAT)
    k.pencil("back-seam", "torso", [(0.27, 0.134, -0.1), (0.12, 0.152, -0.06), (-0.02, 0.144, -0.04)], 4.1, views=(E_,))
    k.pencil("skirt-fold", "thigh-r", [(0.1, -0.06, -0.1), (0.25, -0.04, -0.12), (0.4, -0.07, -0.13)], 2.75, views=(E_,))
    for i, (bone, u) in enumerate((("torso", 0.06), ("lumbar", 0.11), ("lumbar", -0.02))):
        k.dot(f"button-{i}", bone, (u, -0.142, 0.016), 0.009, "graphite", COAT, 0.35, 4.3, views=(F_,))
    laptop(k, 0.011, 2)
    k.pencil("lid-seam", "laptop", [(-0.066, 0.272, 0.03), (0.1, 0.275, 0.031), (0.274, 0.272, 0.03)], tuple(c + 0.05 for c in LAP), views=(F_, P_))
    ground(k.s, 0.03, 7)
    k.write(
        {
            "essence": text(
                "An office worker on the way in, painted wet: the knee-length overcoat is a pale neutral-tint first wash inside the pencil with a darker neutral-tint second wash down the shadow side of chest, waist, skirt and sleeves and one cool glaze near the hem; an alizarin scarf with a sepia touch, pale ultramarine trousers with a stronger blue spindle, sepia shoes, pale sienna skin, yellow-ochre hair. The closed laptop is the bare paper inside the pencil, standing on the level right forearm with one grey touch and a blue logo dot.",
                "Eine büroangestellte Person auf dem Weg zur Arbeit, nass gemalt: der knielange Mantel ist eine helle Neutraltinte-Erstlavierung innerhalb des Bleistifts mit dunklerer Neutraltinte-Zweitlavierung auf der Schattenseite von Brust, Taille, Schoss und Ärmeln und einer kühlen Lasur nahe dem Saum; ein alizarinroter Schal mit Sepia-Tupfer, hell ultramarine Hose mit kräftigerer blauer Spindel, Schuhe in Sepia, hell sienafarbene Haut, ockergelbes Haar. Der geschlossene Laptop ist das blanke Papier innerhalb des Bleistifts, er steht auf dem waagrechten rechten Unterarm, mit einem grauen Tupfer und einem blauen Logopunkt.",
            ),
            "proportions": text(
                "1.85 m tall, 0.53 m across the sleeves, coat hem at 0.57 m; laptop 0.36 by 0.245 m and 22 mm thick, standing on its long edge on the forearm. Head ratio about 1:7.5. The coat skirt hangs in two halves from the thighs and each shoe is two bodies, so the walk keeps the anatomy.",
                "1,85 m gross, 0,53 m über die Ärmel, Mantelsaum auf 0,57 m; Laptop 0,36 mal 0,245 m und 22 mm stark, auf der langen Kante auf dem Unterarm stehend. Kopfverhältnis etwa 1:7,5. Der Mantelschoss hängt in zwei Hälften an den Oberschenkeln und jeder Schuh besteht aus zwei Körpern, so dass der Gang die Anatomie behält.",
            ),
            "simplified": text(
                "Each limb segment is one soft body; the left hand is a mitten, the right a fist round the laptop edge; the coat is chest, waist and two skirt halves; lapels, front edge, one pocket, a back seam, a skirt fold, trouser creases and three buttons are graphite; the scarf is a roll round the neck with one hanging end.",
                "Jedes Gliedsegment ist ein weicher Körper; die linke Hand ist ein Fäustling, die rechte eine Faust um die Laptopkante; der Mantel besteht aus Brust, Taille und zwei Schosshälften; Revers, Vorderkante, eine Tasche, eine Rückennaht, eine Schossfalte, Bügelfalten und drei Knöpfe sind Graphit; der Schal ist eine Rolle um den Hals mit einem hängenden Ende.",
            ),
            "omitted": text("Fingers, ears, brows, shirt and suit under the coat, socks, soles and heels, the thighs under the skirt, the laptop's ports and feet.", "Finger, Ohren, Brauen, Hemd und Anzug unter dem Mantel, Socken, Sohlen und Absätze, die Oberschenkel unter dem Schoss, Anschlüsse und Füsse des Laptops."),
        },
        {
            "essence": text(
                "The office worker is the soft bodies of the drawing: pale grey coat bodies with smaller, darker bodies standing proud on the shadow side and a cool third body near the hem, a red scarf roll with its end, blue shanks, two-part shoes, and the laptop as a thin paper plate with soft edges on the forearm.",
                "Die büroangestellte Person besteht aus den weichen Körpern der Zeichnung: hellgraue Mantelkörper mit kleineren, dunkleren Körpern, die auf der Schattenseite vorstehen, und einem kühlen dritten Körper nahe dem Saum, eine rote Schalrolle mit ihrem Ende, blaue Unterschenkel, zweiteilige Schuhe und der Laptop als dünne Papierplatte mit weichen Kanten auf dem Unterarm.",
            ),
            "proportions": text("As the drawing: 1.85 m tall, 0.53 m wide, 0.43 m deep at rest with the laptop ahead of the hanging forearm; second washes proud by 4 to 30 mm.", "Wie die Zeichnung: 1,85 m gross, 0,53 m breit, 0,43 m tief in Ruhe mit dem Laptop vor dem hängenden Unterarm; Zweitlavierungen stehen 4 bis 30 mm vor."),
            "simplified": text("One body per limb segment, two per shoe; coat in four bodies; pocket and mouth as thin strokes; no thighs under the skirt.", "Ein Körper je Gliedsegment, zwei je Schuh; Mantel in vier Körpern; Tasche und Mund als dünne Striche; keine Oberschenkel unter dem Schoss."),
            "omitted": text("Fingers, ears, lapels and seams, creases, the lid seam; the ground stroke of the drawing (paint on the paper).", "Finger, Ohren, Revers und Nähte, Bügelfalten, die Deckelfuge; der Bodenstrich der Zeichnung (Farbe auf dem Papier)."),
        },
        NOTES,
    )


def scale100():
    k = Kit(PATH, 100)
    for side, m, leg, arm in SIDES:
        z = lambda d: tuple(c + d for c in arm)
        k.soft(f"shoe-heel-{side}", f"foot-{side}", [(-0.03, -0.08, 0, 0.022, 0.034), (0.06, -0.044, 0, 0.04, 0.042), (0.175, 0.012, 0, 0.026, 0.044)], "sepia", SHOE, 0.3, leg - 0.2, cap=(0.01, 0.004), flow=2)
        k.soft(f"shoe-toe-{side}", f"toe-{side}", [(-0.03, 0.032, 0, 0.03, 0.046), (0.075, 0.022, 0, 0.02, 0.038)], "sepia", SHOE, 0.3, leg - 0.15, flow=2)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.004, 0, 0.062, 0.058), (0.14, -0.012, 0, 0.064, 0.059), (0.425, 0.002, 0, 0.05, 0.046)], "ultramarine-pale", TROUSER, 0.7, leg, cap=(0.02, 0.006), flow=2)
        k.soft(f"shank-shade-{side}", f"shank-{side}", [(0.16, 0.012, 0.014, 0.02, 0.018), (0.29, 0.01, 0.012, 0.03, 0.026), (0.41, 0.01, 0.01, 0.018, 0.016)], "ultramarine", TROUSER, 0.5, leg + 0.05, line=False, views=EF, proud=(0.02, 0.004), flow=2)
        k.soft(f"skirt-{side}", f"thigh-{side}", [(-0.03, -0.012, -0.02 * m, 0.132, 0.124), (0.2, -0.008, -0.014 * m, 0.14, 0.137), (0.413, -0.008, -0.012 * m, 0.146, 0.142)], "neutral-tint-pale", COAT, 0.7, 2.6 if m > 0 else 2.7, cap=(0.01, 0.004), flow=2)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.06, 0.06), (0.262, 0.002, 0.03 * m, 0.048, 0.048)], "neutral-tint-pale", COAT, 0.7, z(0.1), cap=(0.02, 0.006), flow=2)
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.068, 0.07), (0.338, 0.002, 0, 0.06, 0.06)], "neutral-tint-pale", COAT, 0.7, z(0.2), cap=(0.035, 0.02), flow=2)
        k.pencil(f"lapel-{side}", "torso", [(0.31, -0.1, 0.07 * m), (0.2, -0.148, 0.11 * m), (0.1, -0.152, 0.014 * m)], 4.3, views=(F_,))
        k.dot(f"eye-{side}", "head", (0.039, -0.074, 0.03 * m), 0.01, "sepia", SKIN, 0.3, 5.2, views=EF if m < 0 else (F_,))
    k.soft("hand-l", "hand-l", [(0.0, 0.0, 0, 0.03, 0.022), (0.06, 0.006, 0, 0.04, 0.022), (0.148, 0.01, 0, 0.022, 0.016)], "burnt-sienna-pale", SKIN, 0.82, (1.4, 6.9, 5.1), cap=(0.005, 0.01), flow=2)
    k.soft("hand-r", "hand-r", [(0.0, 0.0, 0, 0.03, 0.026), (0.06, 0.01, 0, 0.042, 0.032), (0.108, 0.012, 0, 0.03, 0.028)], "burnt-sienna-pale", SKIN, 0.82, (6.5, 6.5, 4.7), cap=(0.005, 0.012), flow=2)
    k.soft("sleeve-shade", "arm-r", [(0.04, 0.014, -0.012, 0.02, 0.02), (0.17, 0.016, -0.014, 0.034, 0.032), (0.31, 0.012, -0.01, 0.02, 0.02)], "neutral-tint", COAT, 0.45, (6.25, 6.25, 4.45), line=False, views=EF, proud=(0.024, 0.004), flow=2)
    k.soft("skirt-shade", "thigh-l", [(0.0, 0.03, 0.02, 0.05, 0.06), (0.19, 0.036, 0.02, 0.07, 0.086), (0.4, 0.032, 0.02, 0.04, 0.06)], "neutral-tint", COAT, 0.45, 2.75, line=False, views=EF, proud=(0.03, 0.004), flow=2)
    k.soft("skirt-glaze", "thigh-l", [(0.27, 0.052, 0.04, 0.026, 0.04), (0.35, 0.056, 0.04, 0.036, 0.054), (0.405, 0.052, 0.04, 0.022, 0.034)], "shadow-blue", COAT, 0.6, 2.8, line=False, views=EF, proud=(0.046, 0.006), flow=2)
    k.soft("coat-waist", "lumbar", [(-0.1, 0.004, 0, 0.14, 0.198), (0.05, 0.004, 0, 0.134, 0.19), (0.2, 0.006, 0, 0.14, 0.198)], "neutral-tint-pale", COAT, 0.7, 3.4, cap=(0.01, 0.01), flow=2)
    k.soft("coat", "torso", [(-0.03, 0.006, 0, 0.138, 0.195), (0.13, 0.008, 0, 0.147, 0.212), (0.275, 0.012, 0, 0.13, 0.212), (0.32, 0.016, 0, 0.094, 0.165)], "neutral-tint-pale", COAT, 0.7, 4, cap=(0.01, 0.02), flow=2)
    k.soft("coat-shade", "torso", [(-0.02, -0.042, 0.072, 0.04, 0.07), (0.12, -0.048, 0.08, 0.06, 0.1), (0.29, -0.036, 0.072, 0.034, 0.066)], "neutral-tint", COAT, 0.45, 4.05, line=False, flip_plan=True, proud=(-0.03, 0.006), flow=2)
    k.soft("scarf-end", "torso", [(0.05, -0.148, 0.036, 0.016, 0.042), (0.16, -0.15, 0.036, 0.018, 0.05), (0.3, -0.118, 0.03, 0.02, 0.046)], "alizarin", SCARF, 0.5, 4.25, views=EF, cap=(0.004, 0.01), flow=2)
    k.soft("neck", "neck", [(0, 0, 0, 0.052, 0.054), (0.128, 0, 0, 0.046, 0.046)], "burnt-sienna-pale", SKIN, 0.82, 4.4, cap=(0.01, 0.008), flow=0)
    k.soft("scarf", "neck", [(-0.03, 0.004, 0, 0.092, 0.1), (0.09, 0.008, 0, 0.082, 0.082)], "alizarin", SCARF, 0.5, 4.5, cap=(0.02, 0.016), flow=2)
    k.soft("head", "head", [(-0.076, -0.006, 0, 0.05, 0.044), (-0.02, 0.002, 0, 0.083, 0.067), (0.065, 0.007, 0, 0.093, 0.075), (0.128, 0.01, 0, 0.076, 0.066)], "burnt-sienna-pale", SKIN, 0.82, 5, cap=(0.015, 0.02), flow=2)
    k.soft("hair", "head", [(0.03, 0.054, 0, 0.044, 0.07), (0.095, 0.024, 0, 0.086, 0.082), (0.137, 0.006, 0, 0.07, 0.066)], "yellow-ochre", HAIR, 0.6, 5.5, cap=(0.02, 0.022), views=(E_, P_), flow=2)
    k.soft("hair", "head", [(0.098, 0.01, 0, 0.084, 0.081), (0.137, 0.008, 0, 0.068, 0.064)], "yellow-ochre", HAIR, 0.6, 5.5, cap=(0.012, 0.022), views=(F_,), solid=False, flow=1)
    k.pencil("front-edge", "lumbar", [(0.2, -0.138, 0.004), (0.06, -0.134, -0.004), (-0.1, -0.138, 0.003)], 3.6, views=(F_,))
    k.pencil("back-seam", "torso", [(0.27, 0.134, -0.1), (0.12, 0.152, -0.06), (-0.02, 0.144, -0.04)], 4.1, views=(E_,))
    laptop(k, 0.015, 1, logo=False)
    ground(k.s, 0.05, 6)
    k.write(
        {
            "essence": text("The same office worker with a bigger brush: pale grey coat with one darker wash on the chest, one down the skirt, one on the near sleeve and a cool touch at the hem; red scarf roll with its end, blue shanks with one stronger spindle, sepia shoes, blond hair; the laptop a bare-paper plate on the forearm with one grey touch.", "Dieselbe büroangestellte Person mit grösserem Pinsel: hellgrauer Mantel mit einer dunkleren Lavierung an der Brust, einer am Schoss, einer am nahen Ärmel und einem kühlen Tupfer am Saum; rote Schalrolle mit ihrem Ende, blaue Unterschenkel mit einer kräftigeren Spindel, Schuhe in Sepia, blondes Haar; der Laptop eine blanke Papierplatte auf dem Unterarm mit einem grauen Tupfer."),
            "proportions": text("Unchanged: 1.85 m tall, 0.53 m across the sleeves, hem at 0.57 m, laptop 0.36 by 0.245 m; its edge is painted 30 mm thick so it stays a wash in the front view and the plan.", "Unverändert: 1,85 m gross, 0,53 m über die Ärmel, Saum auf 0,57 m, Laptop 0,36 mal 0,245 m; seine Kante ist 30 mm stark gemalt, damit sie in Vorderansicht und Grundriss eine Lavierung bleibt."),
            "simplified": text("Soft bodies of two or three placed sections; the face is two sepia dots; lapels, the front edge and one back seam are the only graphite.", "Weiche Körper aus zwei oder drei gesetzten Schnitten; das Gesicht besteht aus zwei Sepia-Punkten; Revers, Vorderkante und eine Rückennaht sind der einzige Graphit."),
            "omitted": text("Second washes on waist, forearms, far sleeve, scarf and hair, nose, mouth, pocket, buttons, creases, skirt fold, logo and lid seam, and everything already left out at 1:50.", "Zweitlavierungen an Taille, Unterarmen, fernem Ärmel, Schal und Haar, Nase, Mund, Tasche, Knöpfe, Bügelfalten, Schossfalte, Logo und Deckelfuge sowie alles, was schon bei 1:50 fehlt."),
        },
        {
            "essence": text("The soft bodies of the 1:100 drawing: grey coat in four bodies with proud darker washes on chest, skirt and near sleeve and a cool third body at the hem, scarf roll and end, blue shanks, two-part shoes, the paper laptop plate.", "Die weichen Körper der Zeichnung 1:100: grauer Mantel in vier Körpern mit vorstehenden dunkleren Lavierungen an Brust, Schoss und nahem Ärmel und einem kühlen dritten Körper am Saum, Schalrolle und Ende, blaue Unterschenkel, zweiteilige Schuhe, die Papierplatte des Laptops."),
            "proportions": text("As the drawing of this scale; second washes proud by 20 to 46 mm; laptop 30 mm thick.", "Wie die Zeichnung dieses Massstabs; Zweitlavierungen stehen 20 bis 46 mm vor; Laptop 30 mm stark."),
            "simplified": text("No thighs under the skirt; a mitten and a fist.", "Keine Oberschenkel unter dem Schoss; ein Fäustling und eine Faust."),
            "omitted": text("Nose, mouth, pocket, buttons, lapels and seams, the ground stroke.", "Nase, Mund, Tasche, Knöpfe, Revers und Nähte, der Bodenstrich."),
        },
        NOTES,
    )


def scale200():
    k = Kit(PATH, 200)
    for side, m, leg, arm in SIDES:
        z = lambda d: tuple(c + d for c in arm)
        k.soft(f"shoe-heel-{side}", f"foot-{side}", [(-0.02, -0.076, 0, 0.03, 0.04), (0.175, 0.014, 0, 0.03, 0.046)], "sepia", SHOE, 0.3, leg - 0.2, cap=(0.012, 0.004), flow=1)
        k.soft(f"shoe-toe-{side}", f"toe-{side}", [(-0.03, 0.034, 0, 0.032, 0.046), (0.07, 0.028, 0, 0.026, 0.042)], "sepia", SHOE, 0.3, leg - 0.15, flow=0)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.006, 0, 0.062, 0.058), (0.425, 0.002, 0, 0.05, 0.046)], "ultramarine-pale", TROUSER, 0.7, leg, cap=(0.02, 0.006), flow=1)
        k.soft(f"skirt-{side}", f"thigh-{side}", [(-0.03, -0.012, -0.02 * m, 0.132, 0.124), (0.413, -0.008, -0.012 * m, 0.146, 0.142)], "neutral-tint-pale", COAT, 0.7, 2.6 if m > 0 else 2.7, cap=(0.01, 0.004), flow=1)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.06, 0.06), (0.262, 0.002, 0.03 * m, 0.048, 0.048), (0.39 if m > 0 else 0.36, 0.008, 0.032 * m, 0.032, 0.03)], "neutral-tint-pale", COAT, 0.7, z(0.1), cap=(0.02, 0.012), flow=1)
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.068, 0.07), (0.338, 0.002, 0, 0.06, 0.06)], "neutral-tint-pale", COAT, 0.7, z(0.2), cap=(0.035, 0.02), flow=1)
    k.soft("shank-shade", "shank-l", [(0.2, 0.006, 0.01, 0.03, 0.028), (0.4, 0.006, 0.008, 0.03, 0.028)], "ultramarine", TROUSER, 0.5, 1.05, line=False, views=EF, proud=(0.026, 0.006), flow=0)
    k.soft("skirt-shade", "thigh-l", [(0.0, 0.03, 0.02, 0.05, 0.06), (0.2, 0.036, 0.02, 0.07, 0.086), (0.4, 0.032, 0.02, 0.04, 0.06)], "neutral-tint", COAT, 0.45, 2.75, line=False, views=EF, proud=(0.04, 0.008), flow=1)
    k.soft("coat", "torso", [(-0.28, 0.004, 0, 0.14, 0.198), (-0.13, 0.004, 0, 0.134, 0.19), (0.13, 0.008, 0, 0.147, 0.212), (0.275, 0.012, 0, 0.13, 0.212), (0.33, 0.016, 0, 0.08, 0.12)], "neutral-tint-pale", COAT, 0.7, 4, cap=(0.01, 0.03), flow=1)
    k.soft("coat-shade", "torso", [(-0.2, -0.042, 0.072, 0.04, 0.07), (0.05, -0.046, 0.078, 0.06, 0.1), (0.25, -0.036, 0.072, 0.036, 0.07)], "neutral-tint", COAT, 0.45, 4.05, line=False, flip_plan=True, proud=(-0.04, 0.01), flow=1)
    k.soft("scarf", "neck", [(-0.04, -0.004, 0, 0.1, 0.102), (0.09, 0.008, 0, 0.084, 0.084)], "alizarin", SCARF, 0.5, 4.5, cap=(0.03, 0.016), flow=1)
    k.soft("head", "head", [(-0.07, -0.004, 0, 0.054, 0.048), (0.02, 0.005, 0, 0.091, 0.073), (0.128, 0.01, 0, 0.076, 0.066)], "burnt-sienna-pale", SKIN, 0.82, 5, cap=(0.015, 0.02), flow=1)
    k.soft("hair", "head", [(0.03, 0.052, 0, 0.05, 0.072), (0.137, 0.008, 0, 0.072, 0.068)], "yellow-ochre", HAIR, 0.6, 5.5, cap=(0.02, 0.022), views=(E_, P_), flow=1)
    k.soft("hair", "head", [(0.095, 0.01, 0, 0.084, 0.081), (0.137, 0.008, 0, 0.068, 0.064)], "yellow-ochre", HAIR, 0.6, 5.5, cap=(0.012, 0.022), views=(F_,), solid=False, flow=0)
    laptop(k, 0.03, 0, shade=False, logo=False)
    ground(k.s, 0.1, 6)
    k.write(
        {
            "essence": text("An office worker in a few wet touches: the coat one pale grey form with a single darker wash from the chest down the skirt, a red touch for the scarf, blue shanks with one stronger touch, sepia shoes, a pale head with a blond touch, and the laptop as the one reserved light: a bare-paper plate on the level forearm.", "Eine büroangestellte Person in wenigen nassen Tupfern: der Mantel eine hellgraue Form mit einer einzigen dunkleren Lavierung von der Brust den Schoss hinab, ein roter Tupfer für den Schal, blaue Unterschenkel mit einem kräftigeren Tupfer, Schuhe in Sepia, ein heller Kopf mit blondem Tupfer und der Laptop als das eine ausgesparte Licht: eine blanke Papierplatte auf dem waagrechten Unterarm."),
            "proportions": text("1.85 m tall, 0.53 m wide, hem at 0.57 m; the laptop is painted 60 mm thick so its edge stays a wash.", "1,85 m gross, 0,53 m breit, Saum auf 0,57 m; der Laptop ist 60 mm stark gemalt, damit seine Kante eine Lavierung bleibt."),
            "simplified": text("Chest and waist are one body, the skirt two halves on the thighs, the hand the end of the forearm, the scarf one roll that hides the neck; soft bodies of two placed sections.", "Brust und Taille sind ein Körper, der Schoss zwei Hälften an den Oberschenkeln, die Hand das Ende des Unterarms, der Schal eine Rolle, die den Hals verdeckt; weiche Körper aus zwei gesetzten Schnitten."),
            "omitted": text("Face, neck, hands, the scarf end, the cool glaze, the laptop's grey touch, every graphite stroke.", "Gesicht, Hals, Hände, das Schalende, die kühle Lasur, der graue Tupfer des Laptops, jeder Graphitstrich."),
        },
        {
            "essence": text("One soft body per mass: coat, two skirt halves, two parts per arm, shanks, two-part shoes, scarf roll, head and hair cap; one proud darker wash on chest and skirt, one blue touch on a shank; the laptop plate.", "Ein weicher Körper je Masse: Mantel, zwei Schosshälften, zwei Teile je Arm, Unterschenkel, zweiteilige Schuhe, Schalrolle, Kopf und Haarkappe; eine vorstehende dunklere Lavierung an Brust und Schoss, ein blauer Tupfer an einem Unterschenkel; die Laptopplatte."),
            "proportions": text("As the drawing of this scale; second washes proud by 26 to 40 mm.", "Wie die Zeichnung dieses Massstabs; Zweitlavierungen stehen 26 bis 40 mm vor."),
            "simplified": text("Hands merged into the forearms, neck into the scarf.", "Hände in den Unterarmen, Hals im Schal aufgegangen."),
            "omitted": text("Face, scarf end, the ground stroke.", "Gesicht, Schalende, der Bodenstrich."),
        },
        NOTES,
    )


def scale500():
    k = Kit(PATH, 500)
    for side, m, leg, arm in SIDES:
        k.soft(f"shoe-{side}", f"toe-{side}", [(-0.21, 0.046, 0, 0.045, 0.055), (0.05, 0.04, 0, 0.04, 0.055)], "sepia", SHOE, 0.3, leg - 0.1, flow=0)
        k.soft(f"leg-{side}", f"shank-{side}", [(0.0, -0.004, 0, 0.068, 0.066), (0.41, 0.0, 0, 0.064, 0.062)], "ultramarine-pale", TROUSER, 0.7, leg, cap=(0.02, 0.02), flow=0)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.062, 0.062), (0.34, 0.004, 0.03 * m, 0.055, 0.05)], "neutral-tint-pale", COAT, 0.7, tuple(c + 0.1 for c in arm), cap=(0.02, 0.03), flow=0)
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.07, 0.072), (0.338, 0.002, 0, 0.064, 0.064)], "neutral-tint-pale", COAT, 0.7, tuple(c + 0.2 for c in arm), cap=(0.035, 0.02), flow=0)
    k.soft("coat", "torso", [(-0.69, -0.004, 0, 0.146, 0.205), (-0.3, 0.0, 0, 0.136, 0.195), (0.06, 0.006, 0, 0.146, 0.21), (0.32, 0.014, 0, 0.104, 0.195)], "neutral-tint-pale", COAT, 0.7, 4, cap=(0.004, 0.03), flow=1)
    k.soft("drop", "torso", [(-0.52, -0.04, 0.06, 0.07, 0.1), (-0.16, -0.04, 0.07, 0.076, 0.11)], "neutral-tint", COAT, 0.45, 4.1, line=False, flip_plan=True, proud=(-0.07, 0.02), flow=0)
    k.soft("head", "head", [(-0.09, 0.0, 0, 0.078, 0.078), (0.113, 0.008, 0, 0.088, 0.078)], "burnt-sienna-pale", SKIN, 0.82, 5, flow=0)
    k.soft("hair", "head", [(0.055, 0.03, 0, 0.078, 0.08), (0.13, 0.012, 0, 0.076, 0.072)], "yellow-ochre", HAIR, 0.6, 5.5, cap=(0.03, 0.024), flow=0)
    k.soft("laptop", "laptop", [(-0.07, 0.154, 0.03, 0.12, 0.04, 4), (0.278, 0.154, 0.03, 0.12, 0.04, 4)], "paper", LAPTOP, 0.95, LAP, cap=(0.01, 0.01), flow=0)
    ground(k.s, 0.2, 5)
    k.write(
        {
            "essence": text("A grey blot with a white plate at its side: the coat is one pale neutral-tint wash from collar to knee with one darker drop low on its front, two strokes per arm, the near forearm level under the laptop, which is left as bare paper inside the pencil; two blue leg strokes on sepia touches, a pale head dot with a blond touch, on a blue dash.", "Ein grauer Klecks mit weisser Platte an der Seite: der Mantel ist eine helle Neutraltinte-Lavierung vom Kragen bis zum Knie mit einem dunkleren Tropfen tief an der Vorderseite, zwei Striche je Arm, der nahe Unterarm waagrecht unter dem Laptop, der als blankes Papier innerhalb des Bleistifts stehen bleibt; zwei blaue Beinstriche auf Sepia-Tupfern, ein heller Kopfpunkt mit blondem Tupfer, auf einem blauen Strich."),
            "proportions": text("1.85 m tall, 0.53 m wide, coat to 0.57 m above the ground; legs 130 mm and the laptop 80 mm thick so both still print.", "1,85 m gross, 0,53 m breit, Mantel bis 0,57 m über dem Boden; Beine 130 mm und der Laptop 80 mm stark, damit beide noch drucken."),
            "simplified": text("Coat, skirt, scarf and collar are one wash on the trunk; each arm two strokes so the elbow still holds the laptop level; each leg one stroke on a shoe touch, the knee under the coat.", "Mantel, Schoss, Schal und Kragen sind eine Lavierung am Rumpf; jeder Arm zwei Striche, damit der Ellbogen den Laptop weiter waagrecht hält; jedes Bein ein Strich auf einem Schuhtupfer, das Knie unter dem Mantel."),
            "omitted": text("Neck, scarf, face, hands, every graphite stroke.", "Hals, Schal, Gesicht, Hände, jeder Graphitstrich."),
        },
        {
            "essence": text("The blot as bodies: one long soft coat with a proud drop near the hem, two strokes per arm, two leg strokes on shoe touches, head, hair cap and the laptop plate.", "Der Klecks als Körper: ein langer weicher Mantel mit vorstehendem Tropfen nahe dem Saum, zwei Striche je Arm, zwei Beinstriche auf Schuhtupfern, Kopf, Haarkappe und die Laptopplatte."),
            "proportions": text("As the drawing of this scale; the drop proud by 70 mm.", "Wie die Zeichnung dieses Massstabs; der Tropfen steht 70 mm vor."),
            "simplified": text("Hands are the ends of the forearms; the laptop stays on its own bone on the right forearm.", "Die Hände sind die Enden der Unterarme; der Laptop bleibt auf seinem eigenen Knochen am rechten Unterarm."),
            "omitted": text("Neck, scarf, hands, the ground stroke.", "Hals, Schal, Hände, der Bodenstrich."),
        },
        NOTES,
    )


SCALES = {"50": scale50, "100": scale100, "200": scale200, "500": scale500}
for name in sys.argv[1:] or SCALES:
    SCALES[name]()
