"""👩‍⚕️ The walking nurse in aquarell at 1:50, 1:100, 1:200 and 1:500: a pale sap-green tunic with a stronger green wash, trousers left as bare paper, bare sienna forearms, pale alizarin clogs, an auburn bun.

Every number is placed by hand in the frame of its bone (u along the bone, v its normal, w lateral); the kit lays each placed body into the three views and into the model.
Run: `python3 nurse-walking.py [50 100 200 500]`.
"""
import sys
from c_kit import *

PATH = "👤️humans/nurse-walking"
SKIN, HAIR, TUNIC, TROUSER, CLOG, SOCK = "skin", "hair", "scrub-twill", "scrub-trouser", "clog-eva", "compression-sock"
EF = (E_, F_)
NOTES = text(
    "Painted by hand for the aquarell style on the rig of the nurse; the realistic asset was only read for the bone lengths, the joint positions, the length of the tunic and its sleeves and the extents of each scale.",
    "Von Hand für den Aquarell-Stil auf dem Rig der Pflegekraft gemalt; das realistische Asset wurde nur für die Knochenlängen, die Gelenklagen, die Länge des Kasacks und seiner Ärmel und die Ausmasse jedes Massstabs gelesen.",
)
SIDES = (("l", 1, 1, (0.5, 6.0, 4.2)), ("r", -1, 2, (6.0, 6.0, 4.2)))


def ground(s, thick, count):
    step = {7: [0, 1, 2, 3, 4, 5, 6], 6: [0, 1, 3, 4, 5, 6], 5: [0, 1, 3, 4, 6]}[count]
    t = thick / 0.03
    strokes = {
        E_: ("toe-r", [(-0.12, 0.004 * t), (0.2, 0.01 * t), (0.5, 0.008 * t), (0.86, -0.002 * t), (0.6, -0.016 * t), (0.2, -0.02 * t), (-0.12, -0.01 * t)]),
        F_: ("toe-r", [(-0.14, 0.004 * t), (0.1, 0.01 * t), (0.3, 0.006 * t), (0.42, -0.004 * t), (0.25, -0.018 * t), (0.0, -0.02 * t), (-0.14, -0.01 * t)]),
        P_: ("toe-r", [(0.0, -0.1), (0.3, -0.2), (0.62, -0.19), (0.9, -0.1), (0.82, -0.02), (0.5, -0.1), (0.2, -0.08)]),
    }
    for view, (bone, points) in strokes.items():
        s.ground(view, "ground-wash", bone, [points[i] for i in step])


def scale50():
    k = Kit(PATH, 50)
    for side, m, leg, arm in SIDES:
        z = lambda d: tuple(c + d for c in arm)
        k.soft(f"clog-heel-{side}", f"foot-{side}", [(-0.028, -0.078, 0, 0.024, 0.036), (0.03, -0.06, 0, 0.046, 0.044), (0.1, -0.012, 0, 0.042, 0.048), (0.17, 0.018, 0, 0.03, 0.05)], "alizarin-pale", CLOG, 0.8, leg - 0.2, cap=(0.01, 0.004))
        k.soft(f"clog-toe-{side}", f"toe-{side}", [(-0.03, 0.04, 0, 0.038, 0.05), (0.015, 0.038, 0, 0.036, 0.052), (0.05, 0.03, 0, 0.028, 0.044)], "alizarin-pale", CLOG, 0.8, leg - 0.15)
        k.soft(f"clog-shade-{side}", f"toe-{side}", [(-0.02, 0.03, 0.012, 0.016, 0.02), (0.03, 0.026, 0.012, 0.016, 0.022)], "alizarin", CLOG, 0.55, leg - 0.1, line=False, views=EF, proud=(0.0, 0.03))
        k.soft(f"sock-{side}", f"shank-{side}", [(0.36, 0.0, 0, 0.04, 0.038), (0.43, 0.002, 0, 0.036, 0.034)], "ultramarine-pale", SOCK, 0.7, leg - 0.05, cap=(0.004, 0.008), flow=0)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.004, 0, 0.06, 0.056), (0.11, -0.012, 0, 0.062, 0.057), (0.27, -0.006, 0, 0.054, 0.05), (0.385, 0.0, 0, 0.056, 0.052)], "paper", TROUSER, 0.95, leg, cap=(0.02, 0.006))
        k.soft(f"shank-shade-{side}", f"shank-{side}", [(0.05, 0.022, 0.014, 0.016, 0.016), (0.2, 0.018, 0.012, 0.028, 0.024), (0.36, 0.02, 0.012, 0.018, 0.016)], "neutral-tint-pale", TROUSER, 0.7, leg + 0.05, line=False, views=EF, proud=(0.012, 0.004))
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.0, 0.0, 0.004 * m, 0.092, 0.086), (0.2, 0.0, 0.002 * m, 0.082, 0.076), (0.435, -0.002, 0, 0.062, 0.058)], "paper", TROUSER, 0.95, leg + 0.1, cap=(0.03, 0.02))
        k.soft(f"thigh-shade-{side}", f"thigh-{side}", [(0.22, 0.032, 0.02, 0.016, 0.018), (0.32, 0.03, 0.018, 0.03, 0.028), (0.42, 0.024, 0.014, 0.016, 0.016)], "neutral-tint-pale", TROUSER, 0.7, leg + 0.15, line=False, views=EF, proud=(0.012, 0.004))
        k.soft(f"skirt-{side}", f"thigh-{side}", [(-0.03, -0.006, -0.018 * m, 0.116, 0.112), (0.08, -0.004, -0.014 * m, 0.118, 0.116), (0.19, -0.004, -0.012 * m, 0.116, 0.118)], "sap-green-pale", TUNIC, 0.8, 2.6 if m > 0 else 2.7, cap=(0.01, 0.004))
        k.soft(f"hand-{side}", f"hand-{side}", [(0.0, 0.0, 0, 0.026, 0.02), (0.045, 0.004, 0, 0.036, 0.02), (0.1, 0.008, 0, 0.032, 0.018), (0.148, 0.012, 0, 0.018, 0.014)] if m > 0 else [(0.0, 0.0, 0, 0.026, 0.022), (0.04, 0.006, 0, 0.038, 0.03), (0.085, 0.01, 0, 0.036, 0.03), (0.105, 0.012, 0, 0.026, 0.024)], "burnt-sienna-pale", SKIN, 0.82, z(0.5 if m < 0 else 0.9), cap=(0.005, 0.01))
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.042, 0.042), (0.09, 0.004, 0.01 * m, 0.044, 0.042), (0.2, 0.002, 0.024 * m, 0.034, 0.033), (0.26, 0.0, 0.03 * m, 0.028, 0.03)], "burnt-sienna-pale", SKIN, 0.82, z(0.1), cap=(0.02, 0.006))
        k.soft(f"forearm-shade-{side}", f"forearm-{side}", [(0.03, 0.014, 0.008 + 0.004 * m, 0.01, 0.01), (0.11, 0.014, 0.008 + 0.012 * m, 0.02, 0.018), (0.22, 0.01, 0.006 + 0.026 * m, 0.012, 0.012)], "burnt-sienna", SKIN, 0.6, z(0.15), line=False, views=EF, proud=(0.01, 0.004))
        k.soft(f"elbow-{side}", f"arm-{side}", [(0.17, 0.0, 0, 0.044, 0.044), (0.26, 0.0, 0, 0.044, 0.043), (0.33, 0.0, 0, 0.042, 0.042)], "burnt-sienna-pale", SKIN, 0.82, z(0.18), cap=(0.004, 0.02))
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.064, 0.066), (0.1, 0, 0, 0.064, 0.066), (0.215, 0.002, 0, 0.066, 0.067)], "sap-green-pale", TUNIC, 0.8, z(0.2), cap=(0.035, 0.004))
        k.soft(f"sleeve-shade-{side}", f"arm-{side}", [(0.03, 0.02, 0.016, 0.018, 0.018), (0.12, 0.022, 0.018, 0.032, 0.03), (0.2, 0.02, 0.016, 0.022, 0.022)], "sap-green", TUNIC, 0.6, z(0.25), line=False, views=EF, proud=(0.014, 0.004))
    k.soft("skirt-glaze", "thigh-l", [(0.07, 0.05, 0.03, 0.022, 0.035), (0.13, 0.054, 0.03, 0.03, 0.05), (0.18, 0.05, 0.03, 0.018, 0.034)], "shadow-blue", TUNIC, 0.6, 2.8, line=False, views=EF, proud=(0.03, 0.006))
    k.soft("tunic-waist", "lumbar", [(-0.09, 0.004, 0, 0.12, 0.18), (0.04, 0.004, 0, 0.112, 0.168), (0.2, 0.006, 0, 0.12, 0.178)], "sap-green-pale", TUNIC, 0.8, 3.4, cap=(0.01, 0.01))
    k.soft("waist-shade", "lumbar", [(-0.07, -0.044, 0.066, 0.04, 0.07), (0.05, -0.044, 0.064, 0.05, 0.088), (0.18, -0.044, 0.066, 0.038, 0.07)], "sap-green", TUNIC, 0.6, 3.45, line=False, flip_plan=True, views=EF, proud=(-0.016, 0.004))
    k.soft("tunic", "torso", [(-0.03, 0.006, 0, 0.12, 0.178), (0.08, 0.008, 0, 0.128, 0.19), (0.2, 0.008, 0, 0.13, 0.198), (0.265, 0.012, 0, 0.114, 0.194), (0.305, 0.016, 0, 0.082, 0.15)], "sap-green-pale", TUNIC, 0.8, 4, cap=(0.01, 0.02))
    k.soft("tunic-shade", "torso", [(0.0, -0.046, 0.066, 0.04, 0.066), (0.1, -0.05, 0.07, 0.056, 0.094), (0.21, -0.048, 0.074, 0.052, 0.094), (0.28, -0.036, 0.066, 0.028, 0.056)], "sap-green", TUNIC, 0.6, 4.05, line=False, flip_plan=True, proud=(-0.016, 0.004))
    k.soft("v-neck", "torso", [(0.19, -0.112, 0, 0.012, 0.012), (0.25, -0.104, 0, 0.018, 0.04), (0.305, -0.07, 0, 0.022, 0.058)], "burnt-sienna-pale", SKIN, 0.82, 4.2, views=EF, cap=(0.01, 0.006))
    k.soft("neck", "neck", [(0, 0, 0, 0.05, 0.052), (0.125, 0, 0, 0.044, 0.044)], "burnt-sienna-pale", SKIN, 0.82, 4.4, cap=(0.01, 0.008))
    k.soft("head", "head", [(-0.072, -0.006, 0, 0.048, 0.042), (-0.044, -0.002, 0, 0.07, 0.058), (-0.008, 0.002, 0, 0.083, 0.068), (0.04, 0.005, 0, 0.09, 0.072), (0.09, 0.008, 0, 0.088, 0.072), (0.125, 0.01, 0, 0.074, 0.064)], "burnt-sienna-pale", SKIN, 0.82, 5, cap=(0.015, 0.02))
    k.soft("hair", "head", [(0.02, 0.05, 0, 0.046, 0.068), (0.07, 0.03, 0, 0.074, 0.079), (0.108, 0.018, 0, 0.084, 0.079), (0.132, 0.012, 0, 0.068, 0.064)], "burnt-sienna", HAIR, 0.45, 5.5, cap=(0.02, 0.022), views=(E_, P_))
    k.soft("hair", "head", [(0.092, 0.01, 0, 0.082, 0.078), (0.132, 0.008, 0, 0.066, 0.062)], "burnt-sienna", HAIR, 0.45, 5.5, cap=(0.012, 0.022), views=(F_,), solid=False)
    k.dot("bun", "head", (0.075, 0.118, 0), 0.042, "burnt-sienna", HAIR, 0.45, (5.6, 4.9, 5.6), line=True, squash=(1, 1.1))
    k.dot("bun-shade", "head", (0.066, 0.126, 0.006), 0.02, "sepia", HAIR, 0.3, (5.65, 4.95, 5.65), views=(E_,), solid=False)
    k.soft("nose", "head", [(-0.004, -0.088, 0, 0.015, 0.011), (0.034, -0.086, 0, 0.01, 0.008)], "burnt-sienna-pale", SKIN, 0.82, 5.1, views=(E_, P_))
    for side, m in (("l", 1), ("r", -1)):
        k.dot(f"eye-{side}", "head", (0.037, -0.073, 0.029 * m), 0.007, "sepia", SKIN, 0.3, 5.2, views=EF if m < 0 else (F_,))
        k.pencil(f"neckline-{side}", "torso", [(0.305, -0.07, 0.06 * m), (0.25, -0.118, 0.036 * m), (0.185, -0.124, 0.002 * m)], 4.3, views=(F_,))
        k.pencil(f"pocket-{side}", "lumbar", [(-0.02, -0.118, 0.05 * m), (-0.014, -0.116, 0.1 * m), (-0.02, -0.108, 0.15 * m)], 3.5, views=(F_,), material=TUNIC)
    k.pencil("nose-line", "head", [(0.038, -0.086, 0.002), (0.0, -0.098, -0.007), (-0.01, -0.09, 0.006)], 5.2, views=(F_,))
    k.pencil("mouth", "head", [(-0.038, -0.074, -0.017), (-0.043, -0.078, 0.0), (-0.038, -0.074, 0.017)], 5.2, views=(F_,), material=SKIN)
    k.pencil("mouth-side", "head", [(-0.036, -0.06, -0.03), (-0.04, -0.076, -0.02)], 5.2, views=(E_,))
    k.pencil("pocket-side", "lumbar", [(-0.02, -0.05, -0.176), (-0.016, -0.08, -0.16), (-0.022, -0.1, -0.14)], 3.5, views=(E_,))
    k.pencil("hem-fold", "thigh-r", [(0.17, -0.1, -0.02), (0.1, -0.06, -0.06), (0.04, -0.07, -0.1)], 2.75, views=(E_,))
    k.pencil("drawstring", "lumbar", [(0.02, -0.114, -0.03), (-0.04, -0.12, -0.012), (0.012, -0.116, 0.02)], 3.6, views=(F_,))
    ground(k.s, 0.03, 7)
    k.write(
        {
            "essence": text(
                "A nurse in a hurry, painted wet: the short-sleeved tunic is a pale sap-green first wash inside the pencil with a stronger green second wash down the shadow side of chest, waist and sleeves and one cool glaze at the hem; the trousers are the bare paper with pale neutral-tint spindles, the forearms bare pale sienna, the clogs pale alizarin with a red touch over blue compression socks, the hair an auburn cap with a bun.",
                "Eine Pflegekraft in Eile, nass gemalt: der kurzärmelige Kasack ist eine hell saftgrüne Erstlavierung innerhalb des Bleistifts mit kräftigerer grüner Zweitlavierung auf der Schattenseite von Brust, Taille und Ärmeln und einer kühlen Lasur am Saum; die Hose ist das blanke Papier mit hellen Neutraltinte-Spindeln, die Unterarme sind nackt und hell sienafarben, die Clogs hell alizarinrot mit rotem Tupfer über blauen Kompressionsstrümpfen, das Haar eine kastanienrote Kappe mit Dutt.",
            ),
            "proportions": text(
                "1.80 m tall at rest, 0.51 m across the sleeves, tunic hem at 0.77 m, sleeves to 0.22 m below the shoulder. Head ratio about 1:7.5. The tunic skirt hangs in two halves from the thighs and each clog is two bodies (heel on the foot, cap on the toes), so the stride opens and the rear heel lifts.",
                "In Ruhe 1,80 m gross, 0,51 m über die Ärmel, Kasacksaum auf 0,77 m, Ärmel bis 0,22 m unter der Schulter. Kopfverhältnis etwa 1:7,5. Der Kasackschoss hängt in zwei Hälften an den Oberschenkeln und jeder Clog besteht aus zwei Körpern (Ferse am Fuss, Kappe an den Zehen), so dass sich der Schritt öffnet und die hintere Ferse abhebt.",
            ),
            "simplified": text(
                "Each limb segment is one soft body; the hands are mittens; the tunic is chest, waist and two skirt halves; the V-neck is a skin touch between two graphite lines; pockets, drawstring, one hem fold, nose and mouth are graphite; the bun is one round touch with a sepia core.",
                "Jedes Gliedsegment ist ein weicher Körper; die Hände sind Fäustlinge; der Kasack besteht aus Brust, Taille und zwei Schosshälften; der V-Ausschnitt ist ein Hauttupfer zwischen zwei Graphitlinien; Taschen, Kordelzug, eine Saumfalte, Nase und Mund sind Graphit; der Dutt ist ein runder Tupfer mit Sepia-Kern.",
            ),
            "omitted": text("Fingers, ears, brows, the collar band, clog soles and heel straps, fob watch and name badge.", "Finger, Ohren, Brauen, das Kragenband, Clogsohlen und Fersenriemen, Uhr und Namensschild."),
        },
        {
            "essence": text(
                "The nurse is the soft bodies of the drawing: pale green tunic bodies with smaller, stronger green bodies standing proud on the shadow side, paper trousers with pale grey spindles, bare forearms, two-part clogs, an auburn hair cap with a bun.",
                "Die Pflegekraft besteht aus den weichen Körpern der Zeichnung: hellgrüne Kasackkörper mit kleineren, kräftiger grünen Körpern, die auf der Schattenseite vorstehen, Papierhose mit hellgrauen Spindeln, nackte Unterarme, zweiteilige Clogs, kastanienrote Haarkappe mit Dutt.",
            ),
            "proportions": text("As the drawing: 1.80 m tall, 0.51 m wide, 0.39 m deep at rest; second washes proud by 4 to 30 mm.", "Wie die Zeichnung: 1,80 m gross, 0,51 m breit, 0,39 m tief in Ruhe; Zweitlavierungen stehen 4 bis 30 mm vor."),
            "simplified": text("One body per limb segment, mitten hands, two bodies per clog; tunic in four bodies; pockets and mouth as thin strokes.", "Ein Körper je Gliedsegment, Fäustlinge, zwei Körper je Clog; Kasack in vier Körpern; Taschen und Mund als dünne Striche."),
            "omitted": text("Fingers, ears, neckline lines, drawstring, hem fold; the ground stroke of the drawing (paint on the paper).", "Finger, Ohren, Ausschnittlinien, Kordelzug, Saumfalte; der Bodenstrich der Zeichnung (Farbe auf dem Papier)."),
        },
        NOTES,
    )


def scale100():
    k = Kit(PATH, 100)
    for side, m, leg, arm in SIDES:
        z = lambda d: tuple(c + d for c in arm)
        k.soft(f"clog-heel-{side}", f"foot-{side}", [(-0.028, -0.078, 0, 0.024, 0.036), (0.06, -0.04, 0, 0.046, 0.046), (0.17, 0.018, 0, 0.03, 0.05)], "alizarin-pale", CLOG, 0.8, leg - 0.2, cap=(0.01, 0.004), flow=2)
        k.soft(f"clog-toe-{side}", f"toe-{side}", [(-0.03, 0.04, 0, 0.038, 0.05), (0.05, 0.03, 0, 0.028, 0.046)], "alizarin-pale", CLOG, 0.8, leg - 0.15, flow=2)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.004, 0, 0.06, 0.056), (0.13, -0.012, 0, 0.062, 0.057), (0.41, 0.0, 0, 0.052, 0.048)], "paper", TROUSER, 0.95, leg, cap=(0.02, 0.008), flow=2)
        k.soft(f"shank-shade-{side}", f"shank-{side}", [(0.06, 0.016, 0.014, 0.018, 0.018), (0.22, 0.012, 0.012, 0.03, 0.026), (0.38, 0.014, 0.012, 0.018, 0.016)], "neutral-tint-pale", TROUSER, 0.7, leg + 0.05, line=False, views=EF, proud=(0.02, 0.004), flow=2)
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.0, 0.0, 0.004 * m, 0.092, 0.086), (0.2, 0.0, 0.002 * m, 0.082, 0.076), (0.435, -0.002, 0, 0.062, 0.058)], "paper", TROUSER, 0.95, leg + 0.1, cap=(0.03, 0.02), flow=2)
        k.soft(f"skirt-{side}", f"thigh-{side}", [(-0.03, -0.006, -0.018 * m, 0.116, 0.112), (0.19, -0.004, -0.012 * m, 0.117, 0.118)], "sap-green-pale", TUNIC, 0.8, 2.6 if m > 0 else 2.7, cap=(0.01, 0.004), flow=2)
        k.soft(f"hand-{side}", f"hand-{side}", [(0.0, 0.0, 0, 0.028, 0.022), (0.06, 0.006, 0, 0.038, 0.022), (0.145, 0.012, 0, 0.02, 0.016)] if m > 0 else [(0.0, 0.0, 0, 0.028, 0.024), (0.06, 0.008, 0, 0.04, 0.03), (0.105, 0.012, 0, 0.028, 0.026)], "burnt-sienna-pale", SKIN, 0.82, z(0.5 if m < 0 else 0.9), cap=(0.005, 0.01), flow=2)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.043, 0.042), (0.1, 0.004, 0.012 * m, 0.043, 0.041), (0.26, 0.0, 0.03 * m, 0.03, 0.03)], "burnt-sienna-pale", SKIN, 0.82, z(0.1), cap=(0.02, 0.006), flow=2)
        k.soft(f"elbow-{side}", f"arm-{side}", [(0.17, 0.0, 0, 0.044, 0.044), (0.33, 0.0, 0, 0.042, 0.042)], "burnt-sienna-pale", SKIN, 0.82, z(0.18), cap=(0.004, 0.02), flow=1)
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.064, 0.066), (0.215, 0.002, 0, 0.066, 0.067)], "sap-green-pale", TUNIC, 0.8, z(0.2), cap=(0.035, 0.004), flow=2)
        k.pencil(f"neckline-{side}", "torso", [(0.305, -0.07, 0.06 * m), (0.25, -0.118, 0.036 * m), (0.185, -0.124, 0.002 * m)], 4.3, views=(F_,))
    k.soft("forearm-shade", "forearm-r", [(0.03, 0.01, -0.004, 0.012, 0.012), (0.12, 0.01, -0.01, 0.022, 0.02), (0.23, 0.008, -0.02, 0.014, 0.014)], "burnt-sienna", SKIN, 0.6, (6.15, 6.15, 4.35), line=False, views=EF, proud=(0.018, 0.004), flow=2)
    k.soft("skirt-glaze", "thigh-l", [(0.07, 0.04, 0.03, 0.024, 0.036), (0.13, 0.044, 0.03, 0.032, 0.05), (0.18, 0.04, 0.03, 0.02, 0.034)], "shadow-blue", TUNIC, 0.6, 2.8, line=False, views=EF, proud=(0.046, 0.006), flow=2)
    k.soft("tunic-waist", "lumbar", [(-0.09, 0.004, 0, 0.12, 0.18), (0.04, 0.004, 0, 0.112, 0.168), (0.2, 0.006, 0, 0.12, 0.178)], "sap-green-pale", TUNIC, 0.8, 3.4, cap=(0.01, 0.01), flow=2)
    k.soft("tunic", "torso", [(-0.03, 0.006, 0, 0.12, 0.178), (0.12, 0.008, 0, 0.129, 0.194), (0.265, 0.012, 0, 0.114, 0.194), (0.305, 0.016, 0, 0.082, 0.15)], "sap-green-pale", TUNIC, 0.8, 4, cap=(0.01, 0.02), flow=2)
    k.soft("tunic-shade", "torso", [(-0.19, -0.036, 0.064, 0.036, 0.064), (-0.04, -0.034, 0.064, 0.05, 0.086), (0.13, -0.04, 0.072, 0.056, 0.096), (0.28, -0.03, 0.066, 0.03, 0.06)], "sap-green", TUNIC, 0.6, 4.05, line=False, flip_plan=True, proud=(-0.03, 0.006), flow=2)
    k.soft("v-neck", "torso", [(0.19, -0.112, 0, 0.012, 0.014), (0.305, -0.07, 0, 0.022, 0.058)], "burnt-sienna-pale", SKIN, 0.82, 4.2, views=EF, cap=(0.01, 0.006), flow=2)
    k.soft("neck", "neck", [(0, 0, 0, 0.05, 0.052), (0.125, 0, 0, 0.044, 0.044)], "burnt-sienna-pale", SKIN, 0.82, 4.4, cap=(0.01, 0.008), flow=0)
    k.soft("head", "head", [(-0.072, -0.006, 0, 0.048, 0.042), (-0.02, 0.0, 0, 0.08, 0.065), (0.06, 0.006, 0, 0.09, 0.072), (0.125, 0.01, 0, 0.074, 0.064)], "burnt-sienna-pale", SKIN, 0.82, 5, cap=(0.015, 0.02), flow=2)
    k.soft("hair", "head", [(0.02, 0.05, 0, 0.046, 0.068), (0.09, 0.024, 0, 0.08, 0.079), (0.132, 0.012, 0, 0.068, 0.064)], "burnt-sienna", HAIR, 0.45, 5.5, cap=(0.02, 0.022), views=(E_, P_), flow=2)
    k.soft("hair", "head", [(0.092, 0.01, 0, 0.082, 0.078), (0.132, 0.008, 0, 0.066, 0.062)], "burnt-sienna", HAIR, 0.45, 5.5, cap=(0.012, 0.022), views=(F_,), solid=False, flow=1)
    k.dot("bun", "head", (0.075, 0.118, 0), 0.044, "burnt-sienna", HAIR, 0.45, (5.6, 4.9, 5.6), line=True, squash=(1, 1.1))
    for side, m in (("l", 1), ("r", -1)):
        k.dot(f"eye-{side}", "head", (0.037, -0.071, 0.029 * m), 0.01, "sepia", SKIN, 0.3, 5.2, views=EF if m < 0 else (F_,))
    k.pencil("pocket-side", "lumbar", [(-0.02, -0.05, -0.176), (-0.016, -0.08, -0.16), (-0.022, -0.1, -0.14)], 3.5, views=(E_,))
    k.pencil("hem-fold", "thigh-r", [(0.17, -0.1, -0.02), (0.1, -0.06, -0.06), (0.04, -0.07, -0.1)], 2.75, views=(E_,))
    ground(k.s, 0.05, 6)
    k.write(
        {
            "essence": text("The same nurse with a bigger brush: pale green tunic with one stronger green wash that runs from the chest to the waist and one cool touch at the hem, paper trousers with a grey spindle on each shank, bare sienna forearms with one darker touch on the near one, pale alizarin clogs, auburn hair with its bun.", "Dieselbe Pflegekraft mit grösserem Pinsel: hellgrüner Kasack mit einer kräftigeren grünen Lavierung von der Brust bis zur Taille und einem kühlen Tupfer am Saum, Papierhose mit grauer Spindel an jedem Unterschenkel, nackte Siena-Unterarme mit einem dunkleren Tupfer am nahen, hell alizarinrote Clogs, kastanienrotes Haar mit Dutt."),
            "proportions": text("Unchanged: 1.80 m tall at rest, 0.51 m across the sleeves, hem at 0.77 m; eyes 20 mm so they stay dots.", "Unverändert: in Ruhe 1,80 m gross, 0,51 m über die Ärmel, Saum auf 0,77 m; Augen 20 mm, damit sie Punkte bleiben."),
            "simplified": text("Soft bodies of two or three placed sections; the sock is part of the shank, the clog still two bodies; the face is two sepia dots; neckline, one pocket edge and one hem fold are the only graphite.", "Weiche Körper aus zwei oder drei gesetzten Schnitten; der Strumpf gehört zum Unterschenkel, der Clog bleibt zweiteilig; das Gesicht besteht aus zwei Sepia-Punkten; Ausschnitt, eine Taschenkante und eine Saumfalte sind der einzige Graphit."),
            "omitted": text("Second washes on sleeves, thighs and clogs, the waist wash of its own, socks, nose, mouth, drawstring, front pockets, the bun core and everything already left out at 1:50.", "Zweitlavierungen an Ärmeln, Oberschenkeln und Clogs, die eigene Taillenlavierung, Strümpfe, Nase, Mund, Kordelzug, vordere Taschen, der Duttkern und alles, was schon bei 1:50 fehlt."),
        },
        {
            "essence": text("The soft bodies of the 1:100 drawing: green tunic in four bodies with one proud stronger wash and a cool third body at the hem, paper legs with grey spindles, bare arms, two-part clogs, hair cap and bun.", "Die weichen Körper der Zeichnung 1:100: grüner Kasack in vier Körpern mit einer vorstehenden kräftigeren Lavierung und einem kühlen dritten Körper am Saum, Papierbeine mit grauen Spindeln, nackte Arme, zweiteilige Clogs, Haarkappe und Dutt."),
            "proportions": text("As the drawing of this scale; second washes proud by 18 to 46 mm.", "Wie die Zeichnung dieses Massstabs; Zweitlavierungen stehen 18 bis 46 mm vor."),
            "simplified": text("Mitten hands, the right one a fist; sock merged into the shank.", "Fäustlinge, die rechte Hand eine Faust; Strumpf im Unterschenkel aufgegangen."),
            "omitted": text("Nose, mouth, pockets, neckline lines, hem fold, the ground stroke.", "Nase, Mund, Taschen, Ausschnittlinien, Saumfalte, der Bodenstrich."),
        },
        NOTES,
    )


def scale200():
    k = Kit(PATH, 200)
    for side, m, leg, arm in SIDES:
        z = lambda d: tuple(c + d for c in arm)
        k.soft(f"clog-heel-{side}", f"foot-{side}", [(-0.02, -0.074, 0, 0.03, 0.04), (0.17, 0.016, 0, 0.032, 0.05)], "alizarin-pale", CLOG, 0.8, leg - 0.2, cap=(0.012, 0.004), flow=1)
        k.soft(f"clog-toe-{side}", f"toe-{side}", [(-0.03, 0.04, 0, 0.038, 0.05), (0.05, 0.032, 0, 0.03, 0.048)], "alizarin-pale", CLOG, 0.8, leg - 0.15, flow=0)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.006, 0, 0.06, 0.056), (0.41, 0.0, 0, 0.052, 0.048)], "paper", TROUSER, 0.95, leg, cap=(0.02, 0.008), flow=1)
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.0, 0.0, 0.004 * m, 0.092, 0.086), (0.435, -0.002, 0, 0.062, 0.058)], "paper", TROUSER, 0.95, leg + 0.1, cap=(0.03, 0.02), flow=1)
        k.soft(f"skirt-{side}", f"thigh-{side}", [(-0.03, -0.006, -0.018 * m, 0.116, 0.112), (0.19, -0.004, -0.012 * m, 0.117, 0.118)], "sap-green-pale", TUNIC, 0.8, 2.6 if m > 0 else 2.7, cap=(0.01, 0.004), flow=1)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.043, 0.042), (0.25, 0.002, 0.028 * m, 0.034, 0.034), (0.38 if m > 0 else 0.35, 0.008, 0.03 * m, 0.03, 0.03)], "burnt-sienna-pale", SKIN, 0.82, z(0.1), cap=(0.02, 0.012), flow=1)
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.064, 0.066), (0.3, 0.002, 0, 0.058, 0.06)], "sap-green-pale", TUNIC, 0.8, z(0.2), cap=(0.035, 0.012), flow=1)
    k.soft("shank-shade", "shank-l", [(0.08, 0.008, 0.01, 0.03, 0.028), (0.38, 0.008, 0.008, 0.03, 0.028)], "neutral-tint-pale", TROUSER, 0.7, 1.05, line=False, views=EF, proud=(0.026, 0.006), flow=0)
    k.soft("tunic", "torso", [(-0.27, 0.004, 0, 0.12, 0.18), (-0.13, 0.004, 0, 0.112, 0.17), (0.12, 0.008, 0, 0.129, 0.194), (0.265, 0.012, 0, 0.114, 0.194), (0.325, 0.016, 0, 0.072, 0.11)], "sap-green-pale", TUNIC, 0.8, 4, cap=(0.01, 0.03), flow=1)
    k.soft("tunic-shade", "torso", [(-0.24, -0.034, 0.066, 0.04, 0.07), (0.0, -0.036, 0.07, 0.056, 0.094), (0.26, -0.03, 0.066, 0.034, 0.066)], "sap-green", TUNIC, 0.6, 4.05, line=False, flip_plan=True, proud=(-0.04, 0.01), flow=1)
    k.soft("neck", "neck", [(0, 0, 0, 0.05, 0.052), (0.125, 0, 0, 0.044, 0.044)], "burnt-sienna-pale", SKIN, 0.82, 4.4, cap=(0.01, 0.008), flow=0)
    k.soft("head", "head", [(-0.068, -0.005, 0, 0.052, 0.046), (0.02, 0.004, 0, 0.088, 0.07), (0.125, 0.01, 0, 0.074, 0.064)], "burnt-sienna-pale", SKIN, 0.82, 5, cap=(0.015, 0.02), flow=1)
    k.soft("hair", "head", [(0.03, 0.05, 0, 0.052, 0.07), (0.132, 0.012, 0, 0.07, 0.066)], "burnt-sienna", HAIR, 0.45, 5.5, cap=(0.02, 0.022), views=(E_, P_), flow=1)
    k.soft("hair", "head", [(0.09, 0.01, 0, 0.082, 0.078), (0.132, 0.008, 0, 0.066, 0.062)], "burnt-sienna", HAIR, 0.45, 5.5, cap=(0.012, 0.022), views=(F_,), solid=False, flow=0)
    k.dot("bun", "head", (0.075, 0.116, 0), 0.05, "burnt-sienna", HAIR, 0.45, (5.6, 4.9, 5.6), line=True)
    ground(k.s, 0.1, 6)
    k.write(
        {
            "essence": text("A nurse in a few wet touches: the tunic one pale green form from collar to hem with a single stronger green wash down its front, paper legs in open stride with one grey touch on a shank, one sienna stroke per bare forearm, pale alizarin clogs, a pale head with an auburn touch and its bun.", "Eine Pflegekraft in wenigen nassen Tupfern: der Kasack eine hellgrüne Form vom Kragen bis zum Saum mit einer einzigen kräftigeren grünen Lavierung an der Vorderseite, Papierbeine im offenen Schritt mit einem grauen Tupfer an einem Unterschenkel, ein Siena-Strich je nacktem Unterarm, hell alizarinrote Clogs, ein heller Kopf mit kastanienrotem Tupfer und Dutt."),
            "proportions": text("1.80 m tall at rest, 0.51 m wide, hem at 0.77 m; the bun is painted 100 mm across so it stays a touch.", "In Ruhe 1,80 m gross, 0,51 m breit, Saum auf 0,77 m; der Dutt ist 100 mm breit gemalt, damit er ein Tupfer bleibt."),
            "simplified": text("Chest and waist are one body, the skirt two halves on the thighs, the hand the end of the forearm, the sleeve reaches the elbow; soft bodies of two placed sections; the clog stays two touches so the rear heel still lifts.", "Brust und Taille sind ein Körper, der Schoss zwei Hälften an den Oberschenkeln, die Hand das Ende des Unterarms, der Ärmel reicht bis zum Ellbogen; weiche Körper aus zwei gesetzten Schnitten; der Clog bleibt zweiteilig, damit die hintere Ferse weiter abhebt."),
            "omitted": text("Face, V-neck, hands, the cool glaze, every graphite stroke.", "Gesicht, V-Ausschnitt, Hände, die kühle Lasur, jeder Graphitstrich."),
        },
        {
            "essence": text("One soft body per mass: tunic, two skirt halves, two parts per arm and leg, two-part clogs, head, hair cap and bun; one proud green wash on the tunic, one grey touch on a shank.", "Ein weicher Körper je Masse: Kasack, zwei Schosshälften, zwei Teile je Arm und Bein, zweiteilige Clogs, Kopf, Haarkappe und Dutt; eine vorstehende grüne Lavierung am Kasack, ein grauer Tupfer an einem Unterschenkel."),
            "proportions": text("As the drawing of this scale; second washes proud by 26 to 40 mm.", "Wie die Zeichnung dieses Massstabs; Zweitlavierungen stehen 26 bis 40 mm vor."),
            "simplified": text("Hands merged into the forearms, bare upper arm into the sleeve.", "Hände in den Unterarmen, nackter Oberarm im Ärmel aufgegangen."),
            "omitted": text("Face, V-neck, the ground stroke.", "Gesicht, V-Ausschnitt, der Bodenstrich."),
        },
        NOTES,
    )


def scale500():
    k = Kit(PATH, 500)
    for side, m, leg, arm in SIDES:
        k.soft(f"clog-{side}", f"foot-{side}", [(-0.01, -0.07, 0, 0.04, 0.055), (0.2, 0.03, 0, 0.04, 0.055)], "alizarin-pale", CLOG, 0.8, leg - 0.2, cap=(0.02, 0.03), flow=0)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.004, 0, 0.066, 0.064), (0.4, 0.0, 0, 0.062, 0.06)], "paper", TROUSER, 0.95, leg, cap=(0.02, 0.02), flow=0)
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.16, 0.0, 0.002 * m, 0.074, 0.07), (0.435, -0.002, 0, 0.066, 0.064)], "paper", TROUSER, 0.95, leg + 0.1, cap=(0.02, 0.02), flow=0)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.05, 0.05), (0.33, 0.004, 0.03 * m, 0.046, 0.044)], "burnt-sienna-pale", SKIN, 0.82, tuple(c + 0.1 for c in arm), cap=(0.02, 0.03), flow=0)
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.064, 0.066), (0.31, 0.002, 0, 0.058, 0.06)], "sap-green-pale", TUNIC, 0.8, tuple(c + 0.2 for c in arm), cap=(0.035, 0.02), flow=0)
    k.soft("tunic", "torso", [(-0.46, 0.0, 0, 0.125, 0.19), (-0.2, 0.002, 0, 0.118, 0.178), (0.08, 0.008, 0, 0.128, 0.194), (0.31, 0.014, 0, 0.094, 0.18)], "sap-green-pale", TUNIC, 0.8, 4, cap=(0.004, 0.03), flow=1)
    k.soft("drop", "torso", [(-0.38, -0.034, 0.06, 0.066, 0.1), (-0.1, -0.034, 0.07, 0.07, 0.11)], "sap-green", TUNIC, 0.6, 4.1, line=False, flip_plan=True, proud=(-0.07, 0.02), flow=0)
    k.soft("head", "head", [(-0.06, 0.0, 0, 0.074, 0.074), (0.11, 0.008, 0, 0.086, 0.076)], "burnt-sienna-pale", SKIN, 0.82, 5, flow=0)
    k.soft("hair", "head", [(0.05, 0.044, 0, 0.084, 0.078), (0.125, 0.02, 0, 0.076, 0.07)], "burnt-sienna", HAIR, 0.45, 5.5, cap=(0.03, 0.024), flow=0)
    ground(k.s, 0.2, 5)
    k.write(
        {
            "essence": text("A green blot striding on two white strokes: the tunic is one pale sap-green wash from collar to hem with one drop of stronger green low on its front; each leg two bare-paper strokes inside the pencil on a pale alizarin clog touch, each arm a green sleeve stroke and a sienna forearm stroke swinging against the legs, a pale head dot with an auburn touch, on a blue dash.", "Ein grüner Klecks, der auf zwei weissen Strichen schreitet: der Kasack ist eine hell saftgrüne Lavierung vom Kragen bis zum Saum mit einem Tropfen kräftigeren Grüns tief an der Vorderseite; jedes Bein zwei blanke Papierstriche innerhalb des Bleistifts auf einem hell alizarinroten Clogtupfer, jeder Arm ein grüner Ärmelstrich und ein Siena-Unterarmstrich, die gegen die Beine schwingen, ein heller Kopfpunkt mit kastanienrotem Tupfer, auf einem blauen Strich."),
            "proportions": text("1.80 m tall at rest, 0.51 m wide; legs 130 mm, arms 100 mm thick so they still print without closing the stride.", "In Ruhe 1,80 m gross, 0,51 m breit; Beine 130 mm, Arme 100 mm stark, damit sie noch drucken, ohne den Schritt zu schliessen."),
            "simplified": text("Tunic, skirt and seat are one wash on the trunk; each leg stays two strokes because the walk is told by the bent rear knee, each arm two strokes for the swinging elbow; the clog is one touch on the foot; the bun is part of the hair touch.", "Kasack, Schoss und Gesäss sind eine Lavierung am Rumpf; jedes Bein bleibt zwei Striche, weil das hintere gebeugte Knie den Gang erzählt, jeder Arm zwei Striche für den schwingenden Ellbogen; der Clog ist ein Tupfer am Fuss; der Dutt gehört zum Haartupfer."),
            "omitted": text("Neck, face, hands, V-neck, the toe joint, every graphite stroke.", "Hals, Gesicht, Hände, V-Ausschnitt, das Zehengelenk, jeder Graphitstrich."),
        },
        {
            "essence": text("The blot as bodies: one long soft tunic with a proud drop, two strokes per leg on clog touches, two strokes per arm, head and hair cap.", "Der Klecks als Körper: ein langer weicher Kasack mit vorstehendem Tropfen, zwei Striche je Bein auf Clogtupfern, zwei Striche je Arm, Kopf und Haarkappe."),
            "proportions": text("As the drawing of this scale; the drop proud by 70 mm.", "Wie die Zeichnung dieses Massstabs; der Tropfen steht 70 mm vor."),
            "simplified": text("Hands are the ends of the forearms, the clogs ride on the foot bones.", "Die Hände sind die Enden der Unterarme, die Clogs sitzen auf den Fussknochen."),
            "omitted": text("Neck, hands, the ground stroke.", "Hals, Hände, der Bodenstrich."),
        },
        NOTES,
    )


SCALES = {"50": scale50, "100": scale100, "200": scale200, "500": scale500}
for name in sys.argv[1:] or SCALES:
    SCALES[name]()
