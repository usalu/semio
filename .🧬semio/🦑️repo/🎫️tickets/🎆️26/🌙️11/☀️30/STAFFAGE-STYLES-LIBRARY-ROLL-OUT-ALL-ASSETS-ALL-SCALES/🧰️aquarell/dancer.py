"""🩰 The dancer in aquarell at 1:50, 1:100, 1:200 and 1:500: bare limbs in pale burnt sienna, a pale ultramarine shirt, neutral-tint shorts, an alizarin headband and armband, sienna shoes over paper socks.

Every number is placed by hand in the frame of its bone (u along the bone, v its normal, w lateral); the kit lays each placed body into the three views and into the model.
Run: `python3 dancer.py [50 100 200 500]`.
"""
import sys
from c_kit import *

PATH = "👤️humans/dancer"
SKIN, COTTON, SHOE, HAIR, NYLON = "skin", "cotton-clothing", "leather-shoe", "hair", "nylon-clothing"
NOTES = text(
    "Painted by hand for the aquarell style on the rig of the dancer; the realistic asset was only read for the bone lengths, the joint positions, the girths of trunk and limbs and the extents of each scale.",
    "Von Hand für den Aquarell-Stil auf dem Rig des Tänzers gemalt; das realistische Asset wurde nur für die Knochenlängen, die Gelenklagen, die Umfänge von Rumpf und Gliedern und die Ausmasse jedes Massstabs gelesen.",
)
GROUND = {
    E_: [(-0.1, -0.958), (0.12, -0.95), (0.32, -0.956), (0.46, -0.966), (0.3, -0.98), (0.05, -0.984), (-0.12, -0.972)],
    P_: ring(0.15, 0.09, [0.2, 0.17, 0.19, 0.16, 0.2, 0.18, 0.17]),
}


def ground(s, count):
    step = {7: [0, 1, 2, 3, 4, 5, 6], 6: [0, 1, 3, 4, 5, 6], 5: [0, 1, 3, 4, 6]}[count]
    for view in (E_, P_):
        s.ground(view, "ground-wash", "toe-l", [GROUND[view][i] for i in step])


def scale50():
    k = Kit(PATH, 50)
    for side, m, leg, arm in (("l", 1, 1, 0.5), ("r", -1, 2, 6)):
        k.soft(f"shoe-toe-{side}", f"toe-{side}", [(0.0, 0.026, 0, 0.026, 0.052), (0.05, 0.022, 0, 0.022, 0.05), (0.08, 0.018, 0, 0.018, 0.042)], "burnt-sienna", SHOE, 0.45, leg - 0.12, cap=(0.01, 0.012))
        k.soft(f"shoe-{side}", f"foot-{side}", [(-0.06, -0.03, 0, 0.04, 0.04), (0.0, -0.036, 0, 0.047, 0.048), (0.08, -0.046, 0, 0.036, 0.052), (0.14, -0.056, 0, 0.026, 0.052)], "burnt-sienna", SHOE, 0.45, leg - 0.1, cap=(0.018, 0.01))
        k.soft(f"shoe-shade-{side}", f"foot-{side}", [(-0.03, -0.062, 0.004, 0.014, 0.032), (0.06, -0.066, 0.004, 0.013, 0.038), (0.13, -0.068, 0.004, 0.011, 0.036)], "sepia", SHOE, 0.25, leg - 0.08, line=False, proud=(-0.006, 0.002))
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.004, 0, 0.056, 0.054), (0.12, -0.016, 0, 0.062, 0.058), (0.3, -0.01, 0, 0.046, 0.044), (0.42, -0.004, 0, 0.038, 0.038)], "burnt-sienna-pale", SKIN, 0.82, leg, cap=(0.02, 0.01))
        k.soft(f"sock-{side}", f"shank-{side}", [(0.385, -0.004, 0, 0.043, 0.043), (0.44, -0.004, 0, 0.042, 0.042)], "paper", COTTON, 0.95, leg + 0.02, cap=(0.006, 0.006), flow=0)
        k.soft(f"shank-shade-{side}", f"shank-{side}", [(0.03, 0.006, 0.014, 0.014, 0.013), (0.13, 0.002, 0.014, 0.034, 0.03), (0.27, 0.004, 0.012, 0.024, 0.022), (0.36, 0.008, 0.01, 0.012, 0.011)], "burnt-sienna", SKIN, 0.55, leg + 0.05, line=False, views=(E_, F_), proud=(0.012, 0.004))
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.1, 0.0, 0.004 * m, 0.09, 0.084), (0.25, 0.0, 0.002 * m, 0.08, 0.074), (0.38, -0.002, 0, 0.064, 0.06), (0.46, -0.002, 0, 0.056, 0.054)], "burnt-sienna-pale", SKIN, 0.82, leg + 0.1, cap=(0.01, 0.02))
        k.soft(f"thigh-shade-{side}", f"thigh-{side}", [(0.19, 0.024, 0.02, 0.022, 0.022), (0.27, 0.026, 0.02, 0.04, 0.036), (0.37, 0.022, 0.016, 0.03, 0.028), (0.44, 0.018, 0.012, 0.014, 0.014)], "burnt-sienna", SKIN, 0.55, leg + 0.15, line=False, views=(E_, F_), proud=(0.014, 0.004))
        k.soft(f"shorts-leg-{side}", f"thigh-{side}", [(-0.02, 0.0, 0.004 * m, 0.1, 0.09), (0.08, 0.0, 0.004 * m, 0.098, 0.09), (0.16, 0.0, 0.002 * m, 0.093, 0.087)], "neutral-tint", NYLON, 0.4, leg + 0.2, cap=(0.02, 0.008))
        k.soft(f"hand-{side}", f"hand-{side}", [(0.0, 0.0, 0, 0.03, 0.02), (0.05, 0.004, 0, 0.042, 0.02), (0.1, 0.006, 0, 0.036, 0.018), (0.13, 0.006, 0, 0.022, 0.014)], "burnt-sienna-pale", SKIN, 0.82, arm, cap=(0.005, 0.01))
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.043, 0.042), (0.1, 0.002, 0, 0.042, 0.04), (0.268, 0, 0, 0.03, 0.032)], "burnt-sienna-pale", SKIN, 0.82, arm + 0.1, cap=(0.015, 0.006))
        k.soft(f"forearm-shade-{side}", f"forearm-{side}", [(0.02, 0.014, 0.01, 0.011, 0.011), (0.1, 0.014, 0.01, 0.022, 0.02), (0.23, 0.01, 0.008, 0.011, 0.011)], "burnt-sienna", SKIN, 0.55, arm + 0.15, line=False, views=(E_, F_), proud=(0.01, 0.003))
        k.soft(f"upper-arm-{side}", f"upper-arm-{side}", [(0.13, 0, 0, 0.047, 0.046), (0.22, 0.002, 0, 0.045, 0.044), (0.322, 0, 0, 0.04, 0.04)], "burnt-sienna-pale", SKIN, 0.82, arm + 0.2, cap=(0.005, 0.015))
        k.soft(f"sleeve-{side}", f"upper-arm-{side}", [(0, 0, 0, 0.056, 0.058), (0.08, 0, 0, 0.055, 0.056), (0.145, 0, 0, 0.052, 0.054)], "ultramarine-pale", NYLON, 0.8, arm + 0.3, cap=(0.03, 0.006))
        k.soft(f"sleeve-shade-{side}", f"upper-arm-{side}", [(0.01, 0.018, 0.014, 0.014, 0.014), (0.07, 0.018, 0.014, 0.028, 0.028), (0.135, 0.016, 0.012, 0.014, 0.016)], "ultramarine", NYLON, 0.5, arm + 0.35, line=False, views=(E_, F_), proud=(0.014, 0.004))
    k.soft("armband", "upper-arm-l", [(0.19, 0.002, 0, 0.051, 0.052), (0.245, 0.002, 0, 0.049, 0.05)], "alizarin", NYLON, 0.5, 0.75, cap=(0.004, 0.004), flow=0)
    k.soft("shorts", "pelvis", [(-0.1, 0.02, 0, 0.1, 0.15), (0.0, 0.02, 0, 0.115, 0.168), (0.1, 0.022, 0, 0.105, 0.16)], "neutral-tint", NYLON, 0.4, 3, cap=(0.02, 0.02))
    k.soft("shorts-shade", "pelvis", [(-0.09, -0.03, 0.05, 0.03, 0.05), (-0.01, -0.034, 0.055, 0.05, 0.085), (0.07, -0.03, 0.05, 0.03, 0.055)], "sepia", NYLON, 0.25, 3.1, line=False, flip_plan=True, views=(E_, F_), proud=(-0.016, 0.004))
    k.soft("shirt-hem", "pelvis", [(0.06, -0.016, 0, 0.11, 0.164), (0.17, -0.03, 0, 0.11, 0.162)], "ultramarine-pale", NYLON, 0.8, 3.4, cap=(0.012, 0.01))
    k.soft("shirt-waist", "torso", [(0.0, -0.035, 0, 0.11, 0.16), (0.1, -0.036, 0, 0.108, 0.156), (0.2, -0.04, 0, 0.114, 0.162)], "ultramarine-pale", NYLON, 0.8, 3.7, cap=(0.01, 0.01))
    k.soft("waist-glaze", "torso", [(0.0, -0.085, 0.07, 0.02, 0.04), (0.08, -0.09, 0.075, 0.03, 0.06), (0.17, -0.088, 0.07, 0.02, 0.04)], "shadow-blue", NYLON, 0.6, 3.8, line=False, flip_plan=True, proud=(-0.03, 0.01))
    k.soft("shirt", "chest", [(0.0, -0.04, 0, 0.115, 0.162), (0.1, -0.045, 0, 0.126, 0.172), (0.2, -0.047, 0, 0.132, 0.186), (0.27, -0.04, 0, 0.118, 0.184), (0.305, -0.03, 0, 0.085, 0.14)], "ultramarine-pale", NYLON, 0.8, 4, cap=(0.01, 0.02))
    k.soft("shirt-shade", "chest", [(0.02, -0.08, 0.055, 0.03, 0.05), (0.1, -0.09, 0.06, 0.06, 0.095), (0.2, -0.094, 0.064, 0.062, 0.1), (0.27, -0.08, 0.06, 0.04, 0.08)], "ultramarine", NYLON, 0.5, 4.1, line=False, flip_plan=True, proud=(-0.016, 0.004))
    k.soft("neck", "neck", [(-0.03, 0, 0, 0.058, 0.062), (0.03, 0, 0, 0.05, 0.052), (0.1, 0, 0, 0.046, 0.046)], "burnt-sienna-pale", SKIN, 0.82, 4.4, cap=(0.01, 0.008))
    k.soft("head", "head", [(-0.075, -0.03, 0, 0.05, 0.045), (-0.045, -0.026, 0, 0.076, 0.062), (-0.01, -0.022, 0, 0.09, 0.072), (0.04, -0.02, 0, 0.098, 0.078), (0.09, -0.018, 0, 0.096, 0.078), (0.13, -0.016, 0, 0.08, 0.07)], "burnt-sienna-pale", SKIN, 0.82, 5, cap=(0.015, 0.02))
    k.soft("hair", "head", [(0.06, 0.012, 0, 0.08, 0.078), (0.1, 0.0, 0, 0.094, 0.082), (0.14, -0.008, 0, 0.08, 0.07)], "sepia", HAIR, 0.3, 5.4, cap=(0.02, 0.022))
    k.soft("headband", "head", [(0.082, -0.008, 0, 0.106, 0.085), (0.108, -0.008, 0, 0.106, 0.085)], "alizarin", NYLON, 0.5, (5.5, 5.5, 5.3), cap=(0.004, 0.004), flow=0)
    k.soft("nose", "head", [(-0.01, -0.116, 0, 0.014, 0.011), (0.03, -0.114, 0, 0.01, 0.009)], "burnt-sienna-pale", SKIN, 0.82, 5.1, views=(E_, P_))
    for side, m in (("l", 1), ("r", -1)):
        k.dot(f"eye-{side}", "head", (0.042, -0.106, 0.03 * m), 0.007, "sepia", SKIN, 0.3, 5.2, views=(E_, F_) if m < 0 else (F_,))
    k.pencil("nose-line", "head", [(0.045, -0.116, 0.002), (0.0, -0.126, -0.008), (-0.012, -0.118, 0.006)], 5.2, views=(F_,))
    k.pencil("mouth", "head", [(-0.045, -0.1, -0.018), (-0.049, -0.104, 0.0), (-0.045, -0.1, 0.018)], 5.2, views=(F_,), material=SKIN)
    k.pencil("mouth-side", "head", [(-0.044, -0.086, -0.03), (-0.047, -0.102, -0.02)], 5.2, views=(E_,))
    k.pencil("collar", "chest", [(0.305, -0.1, -0.07), (0.275, -0.128, 0.0), (0.305, -0.1, 0.07)], 4.3, views=(F_,), material=NYLON)
    k.pencil("fold", "torso", [(0.16, -0.1, -0.157), (0.09, -0.05, -0.155), (0.04, 0.01, -0.153)], 3.9, views=(E_,))
    k.pencil("shorts-seam", "pelvis", [(0.08, -0.02, -0.165), (0.0, -0.01, -0.168), (-0.09, -0.02, -0.15)], 3.2, views=(E_,))
    for side, m in (("l", 1), ("r", -1)):
        k.pencil(f"knee-{side}", f"shank-{side}", [(0.03, 0.05, -0.03), (0.018, 0.058, 0.0), (0.03, 0.05, 0.03)], 2.3, views=(F_,), material=SKIN)
    k.pencil("knee-side", "shank-r", [(-0.01, 0.03, -0.054), (0.03, 0.05, -0.05), (0.06, 0.03, -0.054)], 2.3, views=(E_,))
    ground(k.s, 7)
    k.write(
        {
            "essence": text(
                "A dancer washed in pale burnt sienna: every bare limb segment a soft body with a spindle of stronger sienna on the shadow side, a pale ultramarine shirt with a deeper wash and a cool glaze under the chest, shorts in neutral tint with a sepia pool, an alizarin headband under a sepia cap of hair and an alizarin armband, sienna shoes over paper socks.",
                "Ein Tänzer, in heller gebrannter Siena laviert: jedes nackte Gliedsegment ein weicher Körper mit einer Spindel kräftigerer Siena auf der Schattenseite, ein hell ultramarines Shirt mit tieferer Lavierung und kühler Lasur unter der Brust, Shorts in Neutraltinte mit Sepia-Lache, ein Alizarin-Stirnband unter einer Sepia-Haarkappe und eine Alizarin-Armbinde, Siena-Schuhe über papierweissen Socken.",
            ),
            "proportions": text(
                "1.83 m from sole to crown at rest, shoulders 0.46 m, legs 0.96 m (thigh 0.45 m, shank 0.43 m), head ratio about 1:7.5. Every body sits on its bone, so the arabesque, the relevés and the pirouette keep the anatomy.",
                "1,83 m von der Sohle zum Scheitel in Ruhe, Schultern 0,46 m, Beine 0,96 m (Oberschenkel 0,45 m, Unterschenkel 0,43 m), Kopfverhältnis etwa 1:7,5. Jeder Körper sitzt auf seinem Knochen, so dass Arabesque, Relevés und Pirouette die Anatomie behalten.",
            ),
            "simplified": text(
                "Each limb segment is one soft body, the same in the three views; the hand is a mitten, the shoe two bodies so the toes still bend on demi-pointe; shirt, waist and hem are three bodies so the spine bends; the face is two sepia dots, a nose and a mouth line; collar, one fold, the shorts seam and the knees are single graphite strokes.",
                "Jedes Gliedsegment ist ein weicher Körper, derselbe in den drei Ansichten; die Hand ist ein Fäustling, der Schuh zwei Körper, damit die Zehen auf halber Spitze weiter abknicken; Shirt, Taille und Saum sind drei Körper, damit die Wirbelsäule sich biegt; das Gesicht besteht aus zwei Sepia-Punkten, Nase und Mundlinie; Kragen, eine Falte, die Shortsnaht und die Knie sind einzelne Graphitstriche.",
            ),
            "omitted": text(
                "Fingers and thumbs, ears, brows, kneecaps as bodies, the armband pouch, the shirt ribbing, soles, laces.",
                "Finger und Daumen, Ohren, Brauen, Kniescheiben als Körper, die Tasche der Armbinde, die Shirt-Rippung, Sohlen, Schnürsenkel.",
            ),
        },
        {
            "essence": text(
                "The dancer is the soft bodies of the drawing, one loaded brush stroke per limb segment in the pale first wash; the stronger second washes swell out of the first on the shadow side, the cool glaze sits proud under the chest; headband and armband are thin rings of full alizarin.",
                "Der Tänzer besteht aus den weichen Körpern der Zeichnung, ein Strich mit vollem Pinsel je Gliedsegment in der hellen Erstlavierung; die kräftigeren Zweitlavierungen quellen auf der Schattenseite aus der ersten, die kühle Lasur steht unter der Brust vor; Stirnband und Armbinde sind dünne Ringe aus vollem Alizarin.",
            ),
            "proportions": text("As the drawing: 1.83 m tall at rest, 0.46 m across the shoulders, 0.37 m deep from heel to toe.", "Wie die Zeichnung: 1,83 m gross in Ruhe, 0,46 m über die Schultern, 0,37 m tief von der Ferse zur Zehe."),
            "simplified": text("One body per limb segment, mitten hands, the shoe in two bodies with a dark sole touch, socks as paper cuffs.", "Ein Körper je Gliedsegment, Fäustlinge, der Schuh in zwei Körpern mit dunklem Sohlentupfer, Socken als Papiermanschetten."),
            "omitted": text("Fingers, ears, kneecaps, the pouch, most graphite strokes; the ground stroke of the drawing (paint on the paper).", "Finger, Ohren, Kniescheiben, die Tasche, die meisten Graphitstriche; der Bodenstrich der Zeichnung (Farbe auf dem Papier)."),
        },
        NOTES,
    )


def scale100():
    k = Kit(PATH, 100)
    for side, m, leg, arm in (("l", 1, 1, 0.5), ("r", -1, 2, 6)):
        k.soft(f"shoe-toe-{side}", f"toe-{side}", [(0.0, 0.026, 0, 0.026, 0.052), (0.08, 0.018, 0, 0.018, 0.042)], "burnt-sienna", SHOE, 0.45, leg - 0.12, cap=(0.01, 0.012), flow=2)
        k.soft(f"shoe-{side}", f"foot-{side}", [(-0.06, -0.03, 0, 0.04, 0.042), (0.02, -0.038, 0, 0.046, 0.05), (0.14, -0.056, 0, 0.026, 0.052)], "burnt-sienna", SHOE, 0.45, leg - 0.1, cap=(0.018, 0.01), flow=2)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.006, 0, 0.057, 0.055), (0.13, -0.016, 0, 0.061, 0.057), (0.44, -0.004, 0, 0.04, 0.04)], "burnt-sienna-pale", SKIN, 0.82, leg, cap=(0.02, 0.012), flow=2)
        k.soft(f"shank-shade-{side}", f"shank-{side}", [(0.04, 0.0, 0.014, 0.016, 0.015), (0.14, -0.004, 0.014, 0.034, 0.03), (0.36, 0.004, 0.01, 0.015, 0.015)], "burnt-sienna", SKIN, 0.55, leg + 0.05, line=False, views=(E_, F_), proud=(0.022, 0.004), flow=2)
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.1, 0.0, 0.004 * m, 0.09, 0.084), (0.28, 0.0, 0.002 * m, 0.076, 0.07), (0.46, -0.002, 0, 0.056, 0.054)], "burnt-sienna-pale", SKIN, 0.82, leg + 0.1, cap=(0.01, 0.02), flow=2)
        k.soft(f"thigh-shade-{side}", f"thigh-{side}", [(0.2, 0.016, 0.02, 0.022, 0.022), (0.29, 0.016, 0.02, 0.038, 0.034), (0.43, 0.012, 0.012, 0.016, 0.016)], "burnt-sienna", SKIN, 0.55, leg + 0.15, line=False, views=(E_, F_), proud=(0.024, 0.004), flow=2)
        k.soft(f"shorts-leg-{side}", f"thigh-{side}", [(-0.02, 0.0, 0.004 * m, 0.1, 0.09), (0.16, 0.0, 0.002 * m, 0.093, 0.087)], "neutral-tint", NYLON, 0.4, leg + 0.2, cap=(0.02, 0.008), flow=2)
        k.soft(f"hand-{side}", f"hand-{side}", [(0.0, 0.0, 0, 0.03, 0.02), (0.06, 0.005, 0, 0.042, 0.02), (0.13, 0.006, 0, 0.022, 0.015)], "burnt-sienna-pale", SKIN, 0.82, arm, cap=(0.005, 0.01), flow=2)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.043, 0.042), (0.268, 0, 0, 0.03, 0.032)], "burnt-sienna-pale", SKIN, 0.82, arm + 0.1, cap=(0.015, 0.006), flow=2)
        k.soft(f"upper-arm-{side}", f"upper-arm-{side}", [(0.13, 0, 0, 0.047, 0.046), (0.322, 0, 0, 0.04, 0.04)], "burnt-sienna-pale", SKIN, 0.82, arm + 0.2, cap=(0.005, 0.015), flow=2)
        k.soft(f"sleeve-{side}", f"upper-arm-{side}", [(0, 0, 0, 0.056, 0.058), (0.145, 0, 0, 0.052, 0.054)], "ultramarine-pale", NYLON, 0.8, arm + 0.3, cap=(0.03, 0.006), flow=2)
    k.soft("armband", "upper-arm-l", [(0.185, 0.002, 0, 0.051, 0.052), (0.25, 0.002, 0, 0.049, 0.05)], "alizarin", NYLON, 0.5, 0.75, cap=(0.004, 0.004), flow=0)
    k.soft("shorts", "pelvis", [(-0.1, 0.02, 0, 0.1, 0.15), (0.0, 0.02, 0, 0.115, 0.168), (0.1, 0.022, 0, 0.105, 0.16)], "neutral-tint", NYLON, 0.4, 3, cap=(0.02, 0.02), flow=2)
    k.soft("shirt-waist", "torso", [(-0.09, -0.03, 0, 0.11, 0.164), (0.05, -0.036, 0, 0.108, 0.158), (0.2, -0.04, 0, 0.114, 0.162)], "ultramarine-pale", NYLON, 0.8, 3.7, cap=(0.012, 0.01), flow=2)
    k.soft("waist-glaze", "torso", [(0.0, -0.075, 0.07, 0.02, 0.04), (0.09, -0.08, 0.075, 0.03, 0.06), (0.17, -0.078, 0.07, 0.02, 0.04)], "shadow-blue", NYLON, 0.6, 3.8, line=False, flip_plan=True, proud=(-0.044, 0.01), flow=2)
    k.soft("shirt", "chest", [(0.0, -0.04, 0, 0.115, 0.162), (0.12, -0.046, 0, 0.128, 0.176), (0.25, -0.043, 0, 0.124, 0.186), (0.305, -0.03, 0, 0.085, 0.14)], "ultramarine-pale", NYLON, 0.8, 4, cap=(0.01, 0.02), flow=2)
    k.soft("shirt-shade", "chest", [(0.03, -0.07, 0.055, 0.034, 0.055), (0.13, -0.078, 0.062, 0.058, 0.095), (0.26, -0.07, 0.06, 0.04, 0.08)], "ultramarine", NYLON, 0.5, 4.1, line=False, flip_plan=True, proud=(-0.034, 0.006), flow=2)
    k.soft("neck", "neck", [(-0.03, 0, 0, 0.058, 0.062), (0.1, 0, 0, 0.046, 0.046)], "burnt-sienna-pale", SKIN, 0.82, 4.4, cap=(0.01, 0.008), flow=2)
    k.soft("head", "head", [(-0.075, -0.03, 0, 0.05, 0.045), (-0.02, -0.024, 0, 0.086, 0.068), (0.06, -0.02, 0, 0.098, 0.078), (0.13, -0.016, 0, 0.08, 0.07)], "burnt-sienna-pale", SKIN, 0.82, 5, cap=(0.015, 0.02), flow=2)
    k.soft("hair", "head", [(0.06, 0.012, 0, 0.08, 0.078), (0.1, 0.0, 0, 0.094, 0.082), (0.14, -0.008, 0, 0.08, 0.07)], "sepia", HAIR, 0.3, 5.4, cap=(0.02, 0.022), flow=2)
    k.soft("headband", "head", [(0.076, -0.008, 0, 0.106, 0.085), (0.112, -0.008, 0, 0.106, 0.085)], "alizarin", NYLON, 0.5, (5.5, 5.5, 5.3), cap=(0.004, 0.004), flow=0)
    for side, m in (("l", 1), ("r", -1)):
        k.dot(f"eye-{side}", "head", (0.042, -0.1, 0.03 * m), 0.013, "sepia", SKIN, 0.3, 5.2, views=(E_, F_) if m < 0 else (F_,))
    k.pencil("collar", "chest", [(0.305, -0.1, -0.07), (0.275, -0.128, 0.0), (0.305, -0.1, 0.07)], 4.3, views=(F_,))
    k.pencil("fold", "torso", [(0.16, -0.1, -0.157), (0.09, -0.05, -0.155), (0.04, 0.01, -0.153)], 3.9, views=(E_,))
    ground(k.s, 6)
    k.write(
        {
            "essence": text("The same dancer with a bigger brush: pale sienna limbs with one spindle of stronger sienna on thigh and shank, a pale ultramarine shirt with one deeper wash and one cool touch at the waist, neutral-tint shorts, alizarin headband and armband, sienna shoes.", "Derselbe Tänzer mit grösserem Pinsel: hell sienafarbene Glieder mit je einer Spindel kräftigerer Siena an Ober- und Unterschenkel, ein hell ultramarines Shirt mit einer tieferen Lavierung und einem kühlen Tupfer an der Taille, Shorts in Neutraltinte, Stirnband und Armbinde in Alizarin, Siena-Schuhe."),
            "proportions": text("Unchanged: 1.83 m at rest, shoulders 0.46 m, legs 0.96 m; headband and armband are drawn a little taller so they stay a wash of 0.4 mm on paper.", "Unverändert: 1,83 m in Ruhe, Schultern 0,46 m, Beine 0,96 m; Stirnband und Armbinde sind etwas höher gezeichnet, damit sie eine Lavierung von 0,4 mm auf dem Papier bleiben."),
            "simplified": text("Soft bodies of two or three placed sections; the sock is part of the shank, the hem part of the waist; the face is two sepia dots; collar and one fold are the only graphite.", "Weiche Körper aus zwei oder drei gesetzten Schnitten; die Socke ist Teil des Unterschenkels, der Saum Teil der Taille; das Gesicht besteht aus zwei Sepia-Punkten; Kragen und eine Falte sind der einzige Graphit."),
            "omitted": text("Second washes on arms, sleeves, shorts and shoes, nose, mouth, socks, knee and seam lines and everything already left out at 1:50.", "Zweitlavierungen an Armen, Ärmeln, Shorts und Schuhen, Nase, Mund, Socken, Knie- und Nahtlinien und alles, was schon bei 1:50 fehlt."),
        },
        {
            "essence": text("The soft bodies of the 1:100 drawing: one stroke per limb segment, proud spindles on thighs, shanks and chest, a cool third body at the waist, two alizarin rings.", "Die weichen Körper der Zeichnung 1:100: ein Strich je Gliedsegment, vorstehende Spindeln an Oberschenkeln, Unterschenkeln und Brust, ein kühler dritter Körper an der Taille, zwei Alizarin-Ringe."),
            "proportions": text("As the drawing of this scale; second washes proud by 20 to 45 mm.", "Wie die Zeichnung dieses Massstabs; Zweitlavierungen stehen 20 bis 45 mm vor."),
            "simplified": text("Sock merged into the shank, hem into the waist; mitten hands; the shoe stays two bodies for demi-pointe.", "Socke im Unterschenkel, Saum in der Taille aufgegangen; Fäustlinge; der Schuh bleibt zwei Körper für die halbe Spitze."),
            "omitted": text("Nose, mouth, the graphite strokes, the ground stroke.", "Nase, Mund, die Graphitstriche, der Bodenstrich."),
        },
        NOTES,
    )


def scale200():
    k = Kit(PATH, 200)
    for side, m, leg, arm in (("l", 1, 1, 0.5), ("r", -1, 2, 6)):
        k.soft(f"shoe-{side}", f"foot-{side}", [(-0.06, -0.03, 0, 0.042, 0.045), (0.06, -0.044, 0, 0.04, 0.052), (0.21, -0.058, 0, 0.026, 0.045)], "burnt-sienna", SHOE, 0.45, leg - 0.1, cap=(0.018, 0.012), flow=1)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.008, 0, 0.058, 0.055), (0.44, -0.004, 0, 0.04, 0.04)], "burnt-sienna-pale", SKIN, 0.82, leg, cap=(0.02, 0.012), flow=1)
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.12, 0.0, 0.004 * m, 0.088, 0.082), (0.46, -0.002, 0, 0.056, 0.054)], "burnt-sienna-pale", SKIN, 0.82, leg + 0.1, cap=(0.01, 0.02), flow=1)
        k.soft(f"shorts-leg-{side}", f"thigh-{side}", [(-0.02, 0.0, 0.004 * m, 0.1, 0.09), (0.16, 0.0, 0.002 * m, 0.093, 0.087)], "neutral-tint", NYLON, 0.4, leg + 0.2, cap=(0.02, 0.008), flow=0)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.043, 0.042), (0.268, 0, 0, 0.032, 0.034), (0.39, 0.006, 0, 0.03, 0.03)], "burnt-sienna-pale", SKIN, 0.82, arm + 0.1, cap=(0.015, 0.012), flow=1)
        k.soft(f"upper-arm-{side}", f"upper-arm-{side}", [(0, 0, 0, 0.054, 0.056), (0.322, 0, 0, 0.04, 0.04)], "burnt-sienna-pale", SKIN, 0.82, arm + 0.2, cap=(0.03, 0.015), flow=1)
    k.soft("thigh-shade-l", "thigh-l", [(0.2, 0.01, 0.014, 0.03, 0.03), (0.42, 0.008, 0.01, 0.03, 0.03)], "burnt-sienna", SKIN, 0.55, 1.15, line=False, views=(E_, F_), proud=(0.03, 0.006), flow=1)
    k.soft("shank-shade-l", "shank-l", [(0.05, -0.004, 0.01, 0.03, 0.03), (0.36, 0.0, 0.006, 0.03, 0.03)], "burnt-sienna", SKIN, 0.55, 1.05, line=False, views=(E_, F_), proud=(0.028, 0.006), flow=1)
    k.soft("armband", "upper-arm-l", [(0.18, 0.002, 0, 0.055, 0.056), (0.25, 0.002, 0, 0.052, 0.054)], "alizarin", NYLON, 0.5, 0.75, cap=(0.004, 0.004), flow=0)
    k.soft("shorts", "pelvis", [(-0.1, 0.02, 0, 0.1, 0.15), (0.0, 0.02, 0, 0.115, 0.168), (0.1, 0.022, 0, 0.105, 0.16)], "neutral-tint", NYLON, 0.4, 3, cap=(0.02, 0.02), flow=1)
    k.soft("shirt", "chest", [(-0.2, -0.02, 0, 0.11, 0.16), (0.0, -0.04, 0, 0.115, 0.162), (0.2, -0.047, 0, 0.132, 0.186), (0.305, -0.03, 0, 0.085, 0.14)], "ultramarine-pale", NYLON, 0.8, 4, cap=(0.02, 0.02), flow=1)
    k.soft("shirt-shade", "chest", [(-0.05, -0.06, 0.055, 0.04, 0.06), (0.14, -0.07, 0.06, 0.058, 0.095), (0.26, -0.06, 0.06, 0.04, 0.075)], "ultramarine", NYLON, 0.5, 4.1, line=False, flip_plan=True, proud=(-0.05, 0.01), flow=1)
    k.soft("neck", "neck", [(-0.03, 0, 0, 0.056, 0.06), (0.1, 0, 0, 0.046, 0.046)], "burnt-sienna-pale", SKIN, 0.82, 4.4, cap=(0.01, 0.008), flow=0)
    k.soft("head", "head", [(-0.07, -0.03, 0, 0.056, 0.05), (0.02, -0.022, 0, 0.096, 0.076), (0.13, -0.016, 0, 0.08, 0.07)], "burnt-sienna-pale", SKIN, 0.82, 5, cap=(0.015, 0.02), flow=1)
    k.soft("hair", "head", [(0.06, 0.012, 0, 0.08, 0.078), (0.14, -0.008, 0, 0.08, 0.07)], "sepia", HAIR, 0.3, 5.4, cap=(0.02, 0.022), flow=1)
    k.soft("headband", "head", [(0.07, -0.008, 0, 0.106, 0.085), (0.12, -0.008, 0, 0.104, 0.084)], "alizarin", NYLON, 0.5, (5.5, 5.5, 5.3), cap=(0.005, 0.005), flow=0)
    ground(k.s, 6)
    k.write(
        {
            "essence": text("A dancer in a few wet touches: pale sienna limbs, a pale ultramarine torso with one deeper wash down its front, neutral-tint shorts, one loose touch of stronger sienna down the standing leg, a sepia touch of hair and two alizarin accents, the headband and the armband.", "Ein Tänzer in wenigen nassen Tupfern: hell sienafarbene Glieder, ein hell ultramariner Rumpf mit einer tieferen Lavierung an der Vorderseite, Shorts in Neutraltinte, ein lockerer Tupfer kräftigerer Siena am Standbein, ein Sepia-Tupfer Haar und zwei Alizarin-Akzente, Stirnband und Armbinde."),
            "proportions": text("1.83 m at rest, shoulders 0.46 m; limbs keep their girth (80 to 180 mm), the two alizarin bands are 60 mm tall so they still print.", "1,83 m in Ruhe, Schultern 0,46 m; die Glieder behalten ihren Umfang (80 bis 180 mm), die beiden Alizarin-Bänder sind 60 mm hoch, damit sie noch drucken."),
            "simplified": text("Soft bodies of two placed sections; the shirt is one body from collar to hem, the sleeve part of the upper arm, the hand part of the forearm, the shoe one body.", "Weiche Körper aus zwei gesetzten Schnitten; das Shirt ist ein Körper vom Kragen zum Saum, der Ärmel Teil des Oberarms, die Hand Teil des Unterarms, der Schuh ein Körper."),
            "omitted": text("Face, sleeves, socks, the cool glaze, every graphite stroke, second washes on the working leg and the arms.", "Gesicht, Ärmel, Socken, die kühle Lasur, jeder Graphitstrich, Zweitlavierungen am Spielbein und an den Armen."),
        },
        {
            "essence": text("One soft body per mass: shirt, shorts with their two legs, two parts per arm and per leg so elbows and knees bend, shoes, head, hair cap; one proud wash on the chest and one down the standing leg; two alizarin rings.", "Ein weicher Körper je Masse: Shirt, Shorts mit ihren zwei Beinen, zwei Teile je Arm und Bein, damit Ellbogen und Knie sich beugen, Schuhe, Kopf, Haarkappe; eine vorstehende Lavierung an der Brust und eine am Standbein; zwei Alizarin-Ringe."),
            "proportions": text("As the drawing of this scale; second washes proud by 30 to 50 mm.", "Wie die Zeichnung dieses Massstabs; Zweitlavierungen stehen 30 bis 50 mm vor."),
            "simplified": text("Hands merged into the forearms, sleeves into the upper arms, toes into the shoes.", "Hände in den Unterarmen, Ärmel in den Oberarmen, Zehen in den Schuhen aufgegangen."),
            "omitted": text("Face, socks, the ground stroke.", "Gesicht, Socken, der Bodenstrich."),
        },
        NOTES,
    )


def scale500():
    k = Kit(PATH, 500)
    for side, m, leg, arm in (("l", 1, 1, 0.5), ("r", -1, 2, 6)):
        k.soft(f"shoe-{side}", f"foot-{side}", [(-0.05, -0.03, 0, 0.05, 0.055), (0.2, -0.04, 0, 0.043, 0.055)], "burnt-sienna", SHOE, 0.45, leg - 0.1, flow=0)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.006, 0, 0.065, 0.065), (0.43, -0.004, 0, 0.06, 0.06)], "burnt-sienna-pale", SKIN, 0.82, leg, cap=(0.03, 0.02), flow=0)
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.05, 0.0, 0.004 * m, 0.085, 0.082), (0.45, -0.002, 0, 0.068, 0.066)], "burnt-sienna-pale", SKIN, 0.82, leg + 0.1, cap=(0.02, 0.03), flow=0)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.055, 0.055), (0.37, 0.004, 0, 0.05, 0.05)], "burnt-sienna-pale", SKIN, 0.82, arm + 0.1, cap=(0.02, 0.03), flow=0)
        k.soft(f"upper-arm-{side}", f"upper-arm-{side}", [(0, 0, 0, 0.06, 0.06), (0.322, 0, 0, 0.055, 0.055)], "burnt-sienna-pale", SKIN, 0.82, arm + 0.2, cap=(0.03, 0.02), flow=0)
    k.soft("shorts", "pelvis", [(-0.14, 0.014, 0, 0.1, 0.17), (0.1, 0.022, 0, 0.11, 0.165)], "neutral-tint", NYLON, 0.4, 3, cap=(0.03, 0.02), flow=0)
    k.soft("shirt", "chest", [(-0.2, -0.02, 0, 0.11, 0.16), (0.05, -0.042, 0, 0.125, 0.175), (0.3, -0.035, 0, 0.1, 0.17)], "ultramarine-pale", NYLON, 0.8, 4, cap=(0.02, 0.03), flow=1)
    k.soft("drop", "chest", [(-0.1, -0.06, 0.05, 0.06, 0.09), (0.16, -0.066, 0.06, 0.07, 0.1)], "ultramarine", NYLON, 0.5, 4.1, line=False, flip_plan=True, proud=(-0.08, 0.02), flow=0)
    k.soft("head", "head", [(-0.06, -0.026, 0, 0.075, 0.075), (0.11, -0.018, 0, 0.09, 0.078)], "burnt-sienna-pale", SKIN, 0.82, 5, flow=0)
    k.soft("hair", "head", [(0.07, 0.008, 0, 0.085, 0.08), (0.14, -0.008, 0, 0.08, 0.072)], "sepia", HAIR, 0.3, 5.4, cap=(0.03, 0.022), flow=0)
    ground(k.s, 5)
    k.write(
        {
            "essence": text("A blot that dances: a pale ultramarine torso wash with one drop of full ultramarine low on its front, a neutral-tint touch for the shorts, pale sienna strokes for arms and legs, a head dot with a sepia touch and two sienna dabs for the shoes, on a blue dash.", "Ein Klecks, der tanzt: eine hell ultramarine Rumpflavierung mit einem Tropfen vollem Ultramarin tief an der Vorderseite, ein Neutraltinte-Tupfer für die Shorts, hell sienafarbene Striche für Arme und Beine, ein Kopfpunkt mit Sepia-Tupfer und zwei Siena-Tupfer für die Schuhe, auf einem blauen Strich."),
            "proportions": text("1.83 m at rest, 0.47 m across the arms; no stroke is thinner than 100 to 130 mm (0.2 to 0.25 mm on paper), so arms and shanks are heavier than grown.", "1,83 m in Ruhe, 0,47 m über die Arme; kein Strich ist dünner als 100 bis 130 mm (0,2 bis 0,25 mm auf dem Papier), Arme und Unterschenkel sind also kräftiger als gewachsen."),
            "simplified": text("Arms and legs stay two strokes each, because the arabesque is nothing without them; the shirt runs from neck to hip, the shorts cover the hips and the top of the thighs.", "Arme und Beine bleiben je zwei Striche, denn ohne sie ist die Arabesque nichts; das Shirt reicht vom Hals zur Hüfte, die Shorts decken Hüften und Oberschenkelansatz."),
            "omitted": text("Neck, face, hands, headband, armband, every graphite stroke and paper light.", "Hals, Gesicht, Hände, Stirnband, Armbinde, jeder Graphitstrich und jedes Papierlicht."),
        },
        {
            "essence": text("The blot as bodies: shirt, shorts, a proud drop, two strokes per arm and leg, shoe dabs, a head and a hair cap.", "Der Klecks als Körper: Shirt, Shorts, ein vorstehender Tropfen, zwei Striche je Arm und Bein, Schuhtupfer, Kopf und Haarkappe."),
            "proportions": text("As the drawing of this scale; strokes 100 to 130 mm, the drop proud by 80 mm.", "Wie die Zeichnung dieses Massstabs; Striche 100 bis 130 mm, der Tropfen steht 80 mm vor."),
            "simplified": text("Hands are the ends of the forearms, the neck the top of the shirt.", "Die Hände sind die Enden der Unterarme, der Hals das obere Ende des Shirts."),
            "omitted": text("Headband, armband, face, the ground stroke.", "Stirnband, Armbinde, Gesicht, der Bodenstrich."),
        },
        NOTES,
    )


SCALES = {"50": scale50, "100": scale100, "200": scale200, "500": scale500}
for name in sys.argv[1:] or SCALES:
    SCALES[name]()
