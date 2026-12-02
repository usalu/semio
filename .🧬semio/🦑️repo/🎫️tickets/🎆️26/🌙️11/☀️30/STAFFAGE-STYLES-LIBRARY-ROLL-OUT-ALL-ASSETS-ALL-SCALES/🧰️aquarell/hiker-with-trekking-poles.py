"""🥾 The hiker with trekking poles in aquarell at 1:50, 1:100, 1:200 and 1:500: a pale ochre softshell with a full ochre second wash, sap-green trousers, sienna boots, an ultramarine daypack, an alizarin cap and two poles as thin neutral-tint brush lines.

Every number is placed by hand in the frame of its bone (u along the bone, v its normal, w lateral); the kit lays each placed body into the three views and into the model.
Run: `python3 hiker-with-trekking-poles.py [50 100 200 500]`.
"""
import sys
from c_kit import *

PATH = "👤️humans/hiker-with-trekking-poles"
SKIN, HAIR, SHELL, TROUSER, BOOT, GLOVE, CAP, PACK, ALU, CORK, TIP = "skin", "hair", "softshell", "trekking-trouser", "leather-hiking-boot", "liner-glove", "wool-cap", "pack-nylon", "pole-aluminium", "cork-grip", "carbide-tip"
NOTES = text(
    "Painted by hand for the aquarell style on the rig of the hiker; the realistic asset was only read for the bone lengths, the joint positions, the girth of jacket and trousers, the size of the daypack, the length of the poles and the extents of each scale.",
    "Von Hand für den Aquarell-Stil auf dem Rig des Wanderers gemalt; das realistische Asset wurde nur für die Knochenlängen, die Gelenklagen, die Weite von Jacke und Hose, die Grösse des Tagesrucksacks, die Länge der Stöcke und die Ausmasse jedes Massstabs gelesen.",
)
GROUND = {
    E_: ("toe-r", [(-0.14, 0.004), (0.06, 0.011), (0.3, 0.007), (0.5, -0.003), (0.34, -0.017), (0.06, -0.021), (-0.14, -0.011)]),
    F_: ("toe-l", [(-0.27, 0.004), (-0.04, 0.011), (0.16, 0.006), (0.3, -0.004), (0.12, -0.018), (-0.12, -0.021), (-0.27, -0.01)]),
    P_: ("toe-r", [(0.04, -0.24), (0.24, -0.3), (0.44, -0.24), (0.5, -0.08), (0.44, -0.01), (0.37, -0.13), (0.2, -0.21)]),
}


def ground(s, count, fat=1.0):
    step = {7: [0, 1, 2, 3, 4, 5, 6], 6: [0, 1, 3, 4, 5, 6], 5: [0, 1, 3, 4, 6]}[count]
    for view, (bone, points) in GROUND.items():
        mid = sum(p[1] for p in points) / len(points)
        s.ground(view, "ground-wash", bone, [(points[i][0], points[i][1] if view == P_ else mid + (points[i][1] - mid) * fat) for i in step])


def scale50():
    k = Kit(PATH, 50)
    for side, m, leg, arm, pole in (("l", 1, 1, (0.5, 6.0, 4.2), (0.4, 6.6, 0.8)), ("r", -1, 2, (6.0, 6.0, 4.2), (6.6, 6.6, 0.8))):
        z = lambda d: tuple(c + d for c in arm)
        k.soft(f"boot-{side}", f"toe-{side}", [(-0.245, 0.044, 0, 0.04, 0.042), (-0.17, 0.06, 0, 0.06, 0.05), (-0.06, 0.05, 0, 0.05, 0.057), (0.02, 0.04, 0, 0.04, 0.055), (0.076, 0.032, 0, 0.03, 0.044)], "burnt-sienna", BOOT, 0.5, leg - 0.1)
        k.soft(f"boot-pool-{side}", f"toe-{side}", [(-0.22, 0.02, 0.006, 0.014, 0.03), (-0.08, 0.016, 0.006, 0.014, 0.042), (0.05, 0.014, 0.006, 0.011, 0.034)], "sepia", BOOT, 0.3, leg - 0.05, line=False, views=(E_, F_), proud=(-0.006, 0.006))
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, 0.0, 0, 0.06, 0.064), (0.13, -0.01, 0, 0.064, 0.07), (0.27, -0.004, 0, 0.056, 0.062), (0.36, 0.0, 0, 0.054, 0.06)], "sap-green-pale", TROUSER, 0.8, leg, cap=(0.02, 0.01))
        k.soft(f"boot-cuff-{side}", f"shank-{side}", [(0.33, 0.002, 0, 0.058, 0.063), (0.38, 0.004, 0, 0.06, 0.064), (0.425, 0.006, 0, 0.056, 0.058)], "burnt-sienna", BOOT, 0.5, leg + 0.02, cap=(0.008, 0.004), flow=1)
        k.soft(f"shank-shade-{side}", f"shank-{side}", [(0.08, 0.02, 0.014, 0.018, 0.018), (0.2, 0.02, 0.012, 0.03, 0.028), (0.31, 0.02, 0.01, 0.016, 0.016)], "sap-green", TROUSER, 0.5, leg + 0.05, line=False, views=(E_, F_), proud=(0.012, 0.004))
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.0, 0.0, 0.004 * m, 0.09, 0.094), (0.15, 0.004, 0.002 * m, 0.084, 0.088), (0.3, 0.004, 0, 0.074, 0.078), (0.44, 0.0, 0, 0.062, 0.066)], "sap-green-pale", TROUSER, 0.8, leg + 0.1, cap=(0.03, 0.02))
        k.soft(f"thigh-shade-{side}", f"thigh-{side}", [(0.12, 0.03, 0.016, 0.02, 0.022), (0.25, 0.032, 0.014, 0.034, 0.032), (0.4, 0.026, 0.012, 0.018, 0.018)], "sap-green", TROUSER, 0.5, leg + 0.15, line=False, views=(E_, F_), proud=(0.014, 0.004))
        k.soft(f"glove-{side}", f"hand-{side}", [(0.0, 0.0, 0, 0.034, 0.028), (0.05, 0.0, 0, 0.05, 0.036), (0.1, -0.012, 0, 0.04, 0.03)], "neutral-tint", GLOVE, 0.45, z(0.9), cap=(0.006, 0.016))
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.05, 0.052), (0.13, 0.002, 0, 0.044, 0.046), (0.25, 0.0, 0, 0.038, 0.04)], "yellow-ochre-pale", SHELL, 0.85, z(0.1), cap=(0.02, 0.006))
        k.soft(f"forearm-shade-{side}", f"forearm-{side}", [(0.02, -0.018, 0.012, 0.012, 0.012), (0.12, -0.018, 0.012, 0.022, 0.022), (0.23, -0.014, 0.01, 0.014, 0.014)], "yellow-ochre", SHELL, 0.6, z(0.15), line=False, views=(E_, F_), proud=(-0.012, 0.004))
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.062, 0.066), (0.14, 0, 0, 0.058, 0.062), (0.33, 0.0, 0, 0.05, 0.052)], "yellow-ochre-pale", SHELL, 0.85, z(0.2), cap=(0.035, 0.02))
        k.soft(f"sleeve-shade-{side}", f"arm-{side}", [(0.04, 0.02, 0.014, 0.016, 0.016), (0.15, 0.022, 0.016, 0.03, 0.028), (0.3, 0.018, 0.012, 0.016, 0.016)], "yellow-ochre", SHELL, 0.6, z(0.25), line=False, views=(E_, F_), proud=(0.014, 0.004))
        k.tube(f"pole-{side}", f"pole-{side}", [(0.12, 0, 0, 0.009, 0.009), (0.55, 0.001, 0, 0.009, 0.009), (1.025, 0, 0, 0.008, 0.008)], "neutral-tint", ALU, 0.45, pole)
        k.soft(f"grip-{side}", f"pole-{side}", [(0.0, 0, 0, 0.017, 0.017), (0.065, 0, 0, 0.018, 0.018), (0.13, 0, 0, 0.016, 0.016)], "yellow-ochre", CORK, 0.6, tuple(c + 0.02 for c in pole), cap=(0.008, 0.006), flow=1)
        k.soft(f"basket-{side}", f"pole-{side}", [(1.02, 0, 0, 0.028, 0.028), (1.037, 0, 0, 0.028, 0.028)], "sepia", TIP, 0.3, tuple(c + 0.03 for c in pole), cap=(0.004, 0.004), flow=0)
        k.tube(f"tip-{side}", f"pole-{side}", [(1.036, 0, 0, 0.008, 0.008), (1.098, 0, 0, 0.0075, 0.0075)], "sepia", TIP, 0.3, tuple(c + 0.04 for c in pole), tips=False)
        k.tube(f"strap-{side}", "torso", [(0.2, -0.128, 0.1 * m, 0.008, 0.022), (0.36, -0.118, 0.11 * m, 0.008, 0.022), (0.468, -0.03, 0.108 * m, 0.008, 0.022), (0.44, 0.1, 0.1 * m, 0.008, 0.022)], "ultramarine", PACK, 0.5, (4.3, 4.3, 4.3), role="detail")
    k.soft("seat", "pelvis", [(-0.1, 0.0, 0, 0.07, 0.08), (0.0, 0.006, 0, 0.115, 0.168), (0.1, 0.0, 0, 0.112, 0.158)], "sap-green-pale", TROUSER, 0.8, 2.4, cap=(0.03, 0.01))
    k.soft("pack", "daypack", [(0.0, 0.19, 0, 0.07, 0.12), (0.06, 0.21, 0, 0.095, 0.145), (0.22, 0.215, 0, 0.1, 0.15), (0.37, 0.205, 0, 0.09, 0.14), (0.43, 0.19, 0, 0.07, 0.12)], "ultramarine-pale", PACK, 0.78, (3.9, 0.3, 4.1), cap=(0.012, 0.01))
    k.soft("pack-shade", "daypack", [(0.03, 0.25, 0.0, 0.04, 0.08), (0.15, 0.262, 0.0, 0.05, 0.1), (0.3, 0.255, 0.0, 0.034, 0.08)], "ultramarine", PACK, 0.5, (3.95, 0.35, 4.15), line=False, views=(E_,), proud=(0.02, 0.0))
    k.soft("pack-pool", "daypack", [(0.0, 0.2, 0.0, 0.04, 0.07), (0.035, 0.22, 0.0, 0.05, 0.09), (0.07, 0.24, 0.0, 0.03, 0.07)], "sepia", PACK, 0.3, (3.97, 0.37, 4.17), line=False, views=(E_,), proud=(0.03, 0.0))
    k.soft("pack-lid", "daypack", [(0.405, 0.2, 0, 0.082, 0.13), (0.46, 0.212, 0, 0.088, 0.128), (0.512, 0.2, 0, 0.062, 0.1)], "ultramarine", PACK, 0.5, (3.98, 0.38, 4.5), cap=(0.01, 0.014))
    k.soft("jacket", "torso", [(-0.12, 0.0, 0, 0.125, 0.186), (0.0, 0.004, 0, 0.13, 0.192), (0.15, 0.006, 0, 0.128, 0.19), (0.3, 0.008, 0, 0.125, 0.2), (0.42, 0.01, 0, 0.112, 0.2), (0.49, 0.012, 0, 0.075, 0.13)], "yellow-ochre-pale", SHELL, 0.85, 4, cap=(0.01, 0.02))
    k.soft("jacket-shade", "torso", [(-0.04, -0.056, 0.07, 0.045, 0.075), (0.12, -0.06, 0.076, 0.06, 0.1), (0.28, -0.058, 0.08, 0.055, 0.1), (0.41, -0.044, 0.07, 0.03, 0.06)], "yellow-ochre", SHELL, 0.6, 4.05, line=False, flip_plan=True, proud=(-0.016, 0.004))
    k.soft("jacket-glaze", "torso", [(-0.1, -0.04, 0.05, 0.03, 0.05), (-0.055, -0.05, 0.05, 0.04, 0.075), (-0.01, -0.04, 0.05, 0.026, 0.05)], "shadow-blue", SHELL, 0.6, 4.1, line=False, views=(E_, F_), proud=(-0.05, 0.03))
    k.soft("neck", "neck", [(-0.03, 0, 0, 0.058, 0.06), (0.11, -0.004, 0, 0.05, 0.054)], "burnt-sienna-pale", SKIN, 0.82, 4.4, cap=(0.01, 0.008))
    k.soft("collar", "neck", [(-0.03, 0.0, 0, 0.072, 0.076), (0.02, 0.0, 0, 0.07, 0.072), (0.052, 0.0, 0, 0.064, 0.066)], "yellow-ochre", SHELL, 0.6, 4.5, cap=(0.012, 0.008))
    k.soft("head", "head", [(-0.04, -0.05, 0, 0.04, 0.04), (-0.01, -0.032, 0, 0.07, 0.058), (0.04, -0.016, 0, 0.09, 0.072), (0.09, -0.01, 0, 0.096, 0.077), (0.14, -0.008, 0, 0.085, 0.07), (0.168, -0.006, 0, 0.05, 0.045)], "burnt-sienna-pale", SKIN, 0.82, 5, cap=(0.012, 0.012))
    k.soft("hair", "head", [(0.0, 0.05, 0, 0.038, 0.06), (0.04, 0.06, 0, 0.048, 0.07), (0.078, 0.056, 0, 0.048, 0.07)], "sepia", HAIR, 0.3, 5.3, cap=(0.02, 0.008), views=(E_, P_))
    k.soft("cap", "head", [(0.078, -0.012, 0, 0.1, 0.087), (0.12, -0.008, 0, 0.098, 0.085), (0.16, -0.004, 0, 0.08, 0.07), (0.182, 0.0, 0, 0.04, 0.04)], "alizarin", CAP, 0.5, 5.5, cap=(0.01, 0.012))
    k.tube("cap-brim", "head", [(0.08, -0.1, 0, 0.008, 0.07), (0.068, -0.14, 0, 0.008, 0.062), (0.058, -0.172, 0, 0.007, 0.032)], "alizarin", CAP, 0.5, 5.55)
    k.dot("nose", "head", (0.03, -0.108, 0), 0.018, "burnt-sienna-pale", SKIN, 0.82, 5.1, line=True, views=(E_, P_), squash=(0.8, 0.7))
    for side, m in (("l", 1), ("r", -1)):
        k.dot(f"eye-{side}", "head", (0.062, -0.094, 0.03 * m), 0.007, "sepia", SKIN, 0.3, 5.2, views=(E_, F_) if m < 0 else (F_,))
        k.pencil(f"pocket-{side}", "torso", [(0.05, -0.128, 0.06 * m), (0.0, -0.126, 0.1 * m), (-0.04, -0.118, 0.13 * m)], 4.2, views=(F_,), material=SHELL)
        k.pencil(f"knee-{side}", f"shank-{side}", [(-0.02, 0.058, 0.03 * m), (0.02, 0.064, 0.0), (0.0, 0.056, -0.03 * m)], 2.2, views=(F_,))
    k.pencil("zip", "torso", [(0.44, -0.11, 0.004), (0.2, -0.132, -0.004), (-0.12, -0.126, 0.003)], 4.2, views=(F_,), material=SHELL)
    k.pencil("mouth", "head", [(-0.012, -0.086, -0.018), (-0.016, -0.09, 0.0), (-0.012, -0.086, 0.018)], 5.2, views=(F_,), material=SKIN)
    k.pencil("jaw", "head", [(0.01, -0.03, -0.066), (-0.03, -0.05, -0.04), (-0.044, -0.07, -0.01)], 5.2, views=(E_,))
    k.pencil("pack-seam", "daypack", [(0.4, 0.14, -0.15), (0.38, 0.22, -0.15), (0.39, 0.3, -0.13)], (3.99, 0.39, 4.19), views=(E_,))
    k.pencil("pack-pocket", "daypack", [(0.22, 0.3, -0.15), (0.12, 0.312, -0.15), (0.05, 0.296, -0.14)], (3.99, 0.39, 4.19), views=(E_,))
    k.pencil("knee-fold", "shank-r", [(-0.01, 0.05, -0.05), (0.02, 0.02, -0.064), (0.01, -0.03, -0.058)], 2.2, views=(E_,))
    k.pencil("lace", "toe-r", [(-0.1, 0.1, -0.05), (-0.06, 0.084, -0.056), (-0.02, 0.072, -0.05)], 1.95, views=(E_,))
    ground(k.s, 7)
    k.write(
        {
            "essence": text(
                "A hiker standing on two poles: a pale yellow-ochre softshell with a full ochre second wash down the front, a cool glaze under the hem and a dark ochre collar; pale sap-green trousers with a green spindle per segment, burnt-sienna boots with a pooled sepia sole, neutral-tint gloves, an alizarin cap with its brim over a sepia touch of hair; on the back a pale ultramarine daypack with a full ultramarine wash, a sepia pool at its bottom and a dark lid, its straps two blue strokes over the shoulders; the poles are thin neutral-tint brush lines with ochre cork grips and sepia baskets.",
                "Ein Wanderer, auf zwei Stöcke gestützt: eine hell ockergelbe Softshelljacke mit kräftiger Ocker-Zweitlavierung an der Vorderseite, kühler Lasur unter dem Saum und dunklem Ockerkragen; hell saftgrüne Hose mit grüner Spindel je Segment, Stiefel in gebrannter Siena mit zusammengelaufener Sepia-Sohle, Handschuhe in Neutraltinte, eine Alizarin-Mütze mit Schirm über einem Sepia-Haartupfer; auf dem Rücken ein hell ultramariner Tagesrucksack mit kräftiger Ultramarin-Lavierung, Sepia-Fleck am Boden und dunklem Deckel, seine Träger zwei blaue Striche über die Schultern; die Stöcke sind dünne Pinselstriche in Neutraltinte mit ockerfarbenen Korkgriffen und Sepia-Tellern.",
            ),
            "proportions": text(
                "1.82 m tall with the cap, 0.5 m across the sleeves, daypack 0.3 m deep and 0.5 m high; poles 1.10 m long and 18 mm thick. Head ratio about 1:7.5. Sleeves, gloves and poles sit on their own bones, so the uphill stride plants each pole with its arm.",
                "1,82 m gross mit Mütze, 0,5 m über die Ärmel, Tagesrucksack 0,3 m tief und 0,5 m hoch; Stöcke 1,10 m lang und 18 mm stark. Kopfverhältnis etwa 1:7,5. Ärmel, Handschuhe und Stöcke sitzen auf ihren eigenen Knochen, so dass der Bergaufschritt jeden Stock mit seinem Arm setzt.",
            ),
            "simplified": text(
                "Each limb segment is one soft body; the gloves are fists, the boot is a shoe body with a cuff on the shank; the daypack is one body with a lid; the zip, pockets, knees, a knee fold, a lace, the jaw and two pack seams are graphite.",
                "Jedes Gliedsegment ist ein weicher Körper; die Handschuhe sind Fäuste, der Stiefel ist ein Schuhkörper mit Schaft am Unterschenkel; der Tagesrucksack ist ein Körper mit Deckel; Reissverschluss, Taschen, Knie, eine Kniefalte, ein Schnürsenkel, der Kiefer und zwei Rucksacknähte sind Graphit.",
            ),
            "omitted": text(
                "Fingers, ears, brows, socks, fleece liner, hip belt and chest strap, pole straps and length locks, boot lugs.",
                "Finger, Ohren, Brauen, Socken, Fleecefutter, Hüftgurt und Brustgurt, Stockschlaufen und Längenklemmen, Stiefelprofil.",
            ),
        },
        {
            "essence": text(
                "The hiker is the soft bodies of the drawing in pale washes; the full ochre, green and blue second washes are smaller bodies that stand proud on the shadow side, the cool glaze a third under the hem, the sepia pools under the boots and the pack. The poles are thin round strokes with a grip, a basket and a tip, the straps flat strokes over the shoulders.",
                "Der Wanderer besteht aus den weichen Körpern der Zeichnung in hellen Lavierungen; die kräftigen Ocker-, Grün- und Blau-Zweitlavierungen sind kleinere Körper, die auf der Schattenseite vorstehen, die kühle Lasur ein dritter unter dem Saum, die Sepia-Flecken unter Stiefeln und Rucksack. Die Stöcke sind dünne runde Striche mit Griff, Teller und Spitze, die Träger flache Striche über die Schultern.",
            ),
            "proportions": text("As the drawing: 1.82 m tall, 0.5 m wide, pack to 0.32 m behind the spine; poles 1.10 m, pointing back at rest.", "Wie die Zeichnung: 1,82 m gross, 0,5 m breit, Rucksack bis 0,32 m hinter der Wirbelsäule; Stöcke 1,10 m, in Ruhe nach hinten weisend."),
            "simplified": text("One body per limb segment, fist gloves, boot in two bodies; pack and lid; zip, pockets and mouth as thin strokes.", "Ein Körper je Gliedsegment, Faust-Handschuhe, Stiefel in zwei Körpern; Rucksack und Deckel; Reissverschluss, Taschen und Mund als dünne Striche."),
            "omitted": text("Fingers, ears, belts, pole straps, pack seams; the ground stroke of the drawing (paint on the paper).", "Finger, Ohren, Gurte, Stockschlaufen, Rucksacknähte; der Bodenstrich der Zeichnung (Farbe auf dem Papier)."),
        },
        NOTES,
    )


def scale100():
    k = Kit(PATH, 100)
    for side, m, leg, arm, pole in (("l", 1, 1, (0.5, 6.0, 4.2), (0.4, 6.6, 0.8)), ("r", -1, 2, (6.0, 6.0, 4.2), (6.6, 6.6, 0.8))):
        z = lambda d: tuple(c + d for c in arm)
        k.soft(f"boot-{side}", f"toe-{side}", [(-0.245, 0.046, 0, 0.042, 0.044), (-0.14, 0.06, 0, 0.06, 0.054), (0.076, 0.034, 0, 0.032, 0.046)], "burnt-sienna", BOOT, 0.5, leg - 0.1, flow=2)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, 0.0, 0, 0.06, 0.064), (0.14, -0.01, 0, 0.064, 0.07), (0.36, 0.0, 0, 0.054, 0.06)], "sap-green-pale", TROUSER, 0.8, leg, cap=(0.02, 0.01), flow=2)
        k.soft(f"boot-cuff-{side}", f"shank-{side}", [(0.33, 0.002, 0, 0.058, 0.063), (0.425, 0.006, 0, 0.057, 0.06)], "burnt-sienna", BOOT, 0.5, leg + 0.02, cap=(0.008, 0.004), flow=1)
        k.soft(f"shank-shade-{side}", f"shank-{side}", [(0.08, 0.014, 0.014, 0.02, 0.02), (0.2, 0.014, 0.012, 0.03, 0.03), (0.31, 0.014, 0.01, 0.018, 0.018)], "sap-green", TROUSER, 0.5, leg + 0.05, line=False, views=(E_, F_), proud=(0.02, 0.004), flow=2)
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.0, 0.0, 0.004 * m, 0.09, 0.094), (0.22, 0.004, 0.001 * m, 0.08, 0.084), (0.44, 0.0, 0, 0.062, 0.066)], "sap-green-pale", TROUSER, 0.8, leg + 0.1, cap=(0.03, 0.02), flow=2)
        k.soft(f"thigh-shade-{side}", f"thigh-{side}", [(0.12, 0.024, 0.016, 0.022, 0.024), (0.26, 0.026, 0.014, 0.034, 0.032), (0.4, 0.02, 0.012, 0.02, 0.02)], "sap-green", TROUSER, 0.5, leg + 0.15, line=False, views=(E_, F_), proud=(0.022, 0.004), flow=2)
        k.soft(f"glove-{side}", f"hand-{side}", [(0.0, 0.0, 0, 0.034, 0.028), (0.05, 0.0, 0, 0.05, 0.036), (0.1, -0.012, 0, 0.04, 0.03)], "neutral-tint", GLOVE, 0.45, z(0.9), cap=(0.006, 0.016), flow=2)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.05, 0.052), (0.25, 0.0, 0, 0.039, 0.041)], "yellow-ochre-pale", SHELL, 0.85, z(0.1), cap=(0.02, 0.006), flow=2)
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.062, 0.066), (0.33, 0.0, 0, 0.05, 0.052)], "yellow-ochre-pale", SHELL, 0.85, z(0.2), cap=(0.035, 0.02), flow=2)
        k.tube(f"pole-{side}", f"pole-{side}", [(0.12, 0, 0, 0.015, 0.015), (0.55, 0.001, 0, 0.015, 0.015), (1.085, 0, 0, 0.015, 0.015)], "neutral-tint", ALU, 0.45, pole)
        k.soft(f"grip-{side}", f"pole-{side}", [(0.0, 0, 0, 0.019, 0.019), (0.13, 0, 0, 0.018, 0.018)], "yellow-ochre", CORK, 0.6, tuple(c + 0.02 for c in pole), cap=(0.008, 0.006), flow=0)
        k.soft(f"basket-{side}", f"pole-{side}", [(1.012, 0, 0, 0.03, 0.03), (1.042, 0, 0, 0.03, 0.03)], "sepia", TIP, 0.3, tuple(c + 0.03 for c in pole), cap=(0.004, 0.004), flow=0)
        k.tube(f"strap-{side}", "torso", [(0.2, -0.132, 0.1 * m, 0.015, 0.024), (0.36, -0.122, 0.11 * m, 0.015, 0.024), (0.472, -0.03, 0.108 * m, 0.015, 0.024), (0.44, 0.1, 0.1 * m, 0.015, 0.024)], "ultramarine", PACK, 0.5, (4.3, 4.3, 4.3), role="detail")
    k.soft("sleeve-shade-r", "arm-r", [(0.04, 0.014, 0.014, 0.018, 0.018), (0.16, 0.016, 0.016, 0.03, 0.028), (0.3, 0.012, 0.012, 0.018, 0.018)], "yellow-ochre", SHELL, 0.6, (6.25, 6.25, 4.45), line=False, views=(E_, F_), proud=(0.022, 0.004), flow=2)
    k.soft("seat", "pelvis", [(-0.1, 0.0, 0, 0.07, 0.08), (0.0, 0.006, 0, 0.115, 0.168), (0.1, 0.0, 0, 0.112, 0.158)], "sap-green-pale", TROUSER, 0.8, 2.4, cap=(0.03, 0.01), flow=2)
    k.soft("pack", "daypack", [(0.0, 0.19, 0, 0.07, 0.12), (0.08, 0.212, 0, 0.097, 0.146), (0.3, 0.212, 0, 0.097, 0.146), (0.43, 0.19, 0, 0.07, 0.12)], "ultramarine-pale", PACK, 0.78, (3.9, 0.3, 4.1), cap=(0.012, 0.01), flow=2)
    k.soft("pack-shade", "daypack", [(0.02, 0.24, 0.0, 0.04, 0.08), (0.14, 0.256, 0.0, 0.052, 0.1), (0.3, 0.246, 0.0, 0.036, 0.08)], "ultramarine", PACK, 0.5, (3.95, 0.35, 4.15), line=False, views=(E_,), proud=(0.03, 0.0), flow=2)
    k.soft("pack-lid", "daypack", [(0.405, 0.2, 0, 0.082, 0.13), (0.46, 0.212, 0, 0.088, 0.128), (0.512, 0.2, 0, 0.062, 0.1)], "ultramarine", PACK, 0.5, (3.98, 0.38, 4.5), cap=(0.01, 0.014), flow=1)
    k.soft("jacket", "torso", [(-0.12, 0.0, 0, 0.125, 0.186), (0.08, 0.005, 0, 0.13, 0.192), (0.3, 0.008, 0, 0.125, 0.2), (0.42, 0.01, 0, 0.112, 0.2), (0.49, 0.012, 0, 0.075, 0.13)], "yellow-ochre-pale", SHELL, 0.85, 4, cap=(0.01, 0.02), flow=2)
    k.soft("jacket-shade", "torso", [(-0.04, -0.046, 0.07, 0.045, 0.075), (0.2, -0.05, 0.078, 0.06, 0.1), (0.41, -0.036, 0.07, 0.032, 0.064)], "yellow-ochre", SHELL, 0.6, 4.05, line=False, flip_plan=True, proud=(-0.03, 0.006), flow=2)
    k.soft("jacket-glaze", "torso", [(-0.1, -0.04, 0.05, 0.03, 0.05), (-0.055, -0.05, 0.05, 0.042, 0.076), (-0.01, -0.04, 0.05, 0.028, 0.05)], "shadow-blue", SHELL, 0.6, 4.1, line=False, views=(E_, F_), proud=(-0.06, 0.03), flow=2)
    k.soft("neck", "neck", [(-0.03, 0, 0, 0.058, 0.06), (0.11, -0.004, 0, 0.05, 0.054)], "burnt-sienna-pale", SKIN, 0.82, 4.4, cap=(0.01, 0.008), flow=0)
    k.soft("collar", "neck", [(-0.03, 0.0, 0, 0.072, 0.076), (0.052, 0.0, 0, 0.064, 0.066)], "yellow-ochre", SHELL, 0.6, 4.5, cap=(0.012, 0.008), flow=1)
    k.soft("head", "head", [(-0.036, -0.048, 0, 0.044, 0.044), (0.02, -0.022, 0, 0.084, 0.068), (0.1, -0.01, 0, 0.096, 0.077), (0.168, -0.006, 0, 0.05, 0.045)], "burnt-sienna-pale", SKIN, 0.82, 5, cap=(0.012, 0.012), flow=2)
    k.soft("hair", "head", [(0.0, 0.05, 0, 0.038, 0.06), (0.078, 0.056, 0, 0.048, 0.07)], "sepia", HAIR, 0.3, 5.3, cap=(0.02, 0.008), views=(E_, P_), flow=1)
    k.soft("cap", "head", [(0.078, -0.012, 0, 0.1, 0.087), (0.13, -0.008, 0, 0.096, 0.083), (0.182, 0.0, 0, 0.046, 0.044)], "alizarin", CAP, 0.5, 5.5, cap=(0.01, 0.012), flow=2)
    k.tube("cap-brim", "head", [(0.08, -0.1, 0, 0.015, 0.07), (0.068, -0.14, 0, 0.015, 0.06), (0.058, -0.172, 0, 0.014, 0.036)], "alizarin", CAP, 0.5, 5.55)
    for side, m in (("l", 1), ("r", -1)):
        k.dot(f"eye-{side}", "head", (0.06, -0.092, 0.03 * m), 0.01, "sepia", SKIN, 0.3, 5.2, views=(E_, F_) if m < 0 else (F_,))
    k.pencil("zip", "torso", [(0.44, -0.11, 0.004), (0.2, -0.132, -0.004), (-0.12, -0.126, 0.003)], 4.2, views=(F_,))
    k.pencil("pack-seam", "daypack", [(0.4, 0.14, -0.15), (0.38, 0.22, -0.15), (0.39, 0.3, -0.13)], (3.99, 0.39, 4.19), views=(E_,))
    k.pencil("knee-fold", "shank-r", [(-0.01, 0.05, -0.05), (0.02, 0.02, -0.064), (0.01, -0.03, -0.058)], 2.2, views=(E_,))
    ground(k.s, 6, 1.7)
    k.write(
        {
            "essence": text("The same hiker with a bigger brush: a pale ochre jacket with one full ochre wash down the front, a cool touch under the hem and one on the near sleeve, green legs with a spindle per segment, sienna boots, grey fists, a red cap with brim, the ultramarine pack with one darker wash and a dark lid, two blue straps and the two poles as grey brush lines with ochre grips and sepia baskets.", "Derselbe Wanderer mit grösserem Pinsel: eine hell ockerfarbene Jacke mit einer kräftigen Ockerlavierung an der Vorderseite, einem kühlen Tupfer unter dem Saum und einem am nahen Ärmel, grüne Beine mit Spindel je Segment, Siena-Stiefel, graue Fäuste, eine rote Mütze mit Schirm, der ultramarine Rucksack mit einer dunkleren Lavierung und dunklem Deckel, zwei blaue Träger und die beiden Stöcke als graue Pinselstriche mit Ockergriffen und Sepia-Tellern."),
            "proportions": text("Unchanged: 1.82 m tall, 0.5 m wide, pack 0.3 m deep; the poles, the straps and the brim are 30 mm thick so they stay a wash.", "Unverändert: 1,82 m gross, 0,5 m breit, Rucksack 0,3 m tief; Stöcke, Träger und Schirm sind 30 mm stark, damit sie eine Lavierung bleiben."),
            "simplified": text("Soft bodies of two or three placed sections; the pole tip is the end of the pole stroke, the face is two sepia dots; the zip, one pack seam and one knee fold are the only graphite.", "Weiche Körper aus zwei oder drei gesetzten Schnitten; die Stockspitze ist das Ende des Stockstrichs, das Gesicht besteht aus zwei Sepia-Punkten; Reissverschluss, eine Rucksacknaht und eine Kniefalte sind der einzige Graphit."),
            "omitted": text("Second washes on forearms and the far sleeve, the sepia pools, nose, mouth, pockets, laces and everything already left out at 1:50.", "Zweitlavierungen an Unterarmen und dem fernen Ärmel, die Sepia-Flecken, Nase, Mund, Taschen, Schnürsenkel und alles, was schon bei 1:50 fehlt."),
        },
        {
            "essence": text("The soft bodies of the 1:100 drawing: jacket with a proud ochre wash and a cool third body under the hem, green legs with proud spindles, boots with cuffs, pack with a proud blue wash and lid, straps, poles with grips and baskets.", "Die weichen Körper der Zeichnung 1:100: Jacke mit vorstehender Ockerlavierung und einem kühlen dritten Körper unter dem Saum, grüne Beine mit vorstehenden Spindeln, Stiefel mit Schaft, Rucksack mit vorstehender blauer Lavierung und Deckel, Träger, Stöcke mit Griffen und Tellern."),
            "proportions": text("As the drawing of this scale; second washes proud by 20 to 60 mm.", "Wie die Zeichnung dieses Massstabs; Zweitlavierungen stehen 20 bis 60 mm vor."),
            "simplified": text("Fist gloves; the poles 30 mm strokes with the tip as their end.", "Faust-Handschuhe; die Stöcke 30-mm-Striche mit der Spitze als Ende."),
            "omitted": text("Nose, mouth, pockets, zip, seams, the ground stroke.", "Nase, Mund, Taschen, Reissverschluss, Nähte, der Bodenstrich."),
        },
        NOTES,
    )


def scale200():
    k = Kit(PATH, 200)
    for side, m, leg, arm, pole in (("l", 1, 1, (0.5, 6.0, 4.2), (0.4, 6.6, 0.8)), ("r", -1, 2, (6.0, 6.0, 4.2), (6.6, 6.6, 0.8))):
        z = lambda d: tuple(c + d for c in arm)
        k.soft(f"boot-{side}", f"toe-{side}", [(-0.24, 0.05, 0, 0.048, 0.05), (0.07, 0.036, 0, 0.034, 0.05)], "burnt-sienna", BOOT, 0.5, leg - 0.1, flow=1)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, 0.0, 0, 0.062, 0.066), (0.41, 0.002, 0, 0.056, 0.06)], "sap-green-pale", TROUSER, 0.8, leg, cap=(0.02, 0.01), flow=1)
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.0, 0.0, 0.004 * m, 0.09, 0.094), (0.44, 0.0, 0, 0.064, 0.068)], "sap-green-pale", TROUSER, 0.8, leg + 0.1, cap=(0.03, 0.02), flow=1)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.05, 0.052), (0.25, 0.0, 0, 0.042, 0.044), (0.36, 0.0, 0, 0.04, 0.036)], "yellow-ochre-pale", SHELL, 0.85, z(0.1), cap=(0.02, 0.016), flow=1)
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.062, 0.066), (0.33, 0.0, 0, 0.052, 0.054)], "yellow-ochre-pale", SHELL, 0.85, z(0.2), cap=(0.035, 0.02), flow=1)
        k.tube(f"pole-{side}", f"pole-{side}", [(0.0, 0, 0, 0.03, 0.03), (0.55, 0.001, 0, 0.03, 0.03), (1.07, 0, 0, 0.03, 0.03)], "neutral-tint", ALU, 0.45, pole)
    k.soft("leg-shade", "thigh-r", [(0.1, 0.014, 0.01, 0.03, 0.032), (0.4, 0.012, 0.008, 0.03, 0.03)], "sap-green", TROUSER, 0.5, 2.15, line=False, views=(E_, F_), proud=(0.03, 0.006), flow=0)
    k.soft("pack", "daypack", [(0.0, 0.19, 0, 0.07, 0.12), (0.1, 0.212, 0, 0.097, 0.146), (0.38, 0.21, 0, 0.096, 0.142), (0.51, 0.2, 0, 0.064, 0.104)], "ultramarine", PACK, 0.5, (3.9, 0.3, 4.1), cap=(0.012, 0.014), flow=1)
    k.soft("jacket", "torso", [(-0.2, 0.0, 0, 0.11, 0.165), (-0.06, 0.002, 0, 0.126, 0.188), (0.3, 0.008, 0, 0.125, 0.2), (0.42, 0.01, 0, 0.112, 0.2), (0.5, 0.012, 0, 0.07, 0.12)], "yellow-ochre-pale", SHELL, 0.85, 4, cap=(0.02, 0.03), flow=1)
    k.soft("jacket-shade", "torso", [(-0.14, -0.04, 0.07, 0.04, 0.07), (0.15, -0.046, 0.076, 0.06, 0.1), (0.4, -0.034, 0.07, 0.036, 0.07)], "yellow-ochre", SHELL, 0.6, 4.05, line=False, flip_plan=True, proud=(-0.04, 0.01), flow=1)
    k.soft("neck", "neck", [(-0.03, 0, 0, 0.058, 0.06), (0.11, -0.004, 0, 0.05, 0.054)], "burnt-sienna-pale", SKIN, 0.82, 4.4, cap=(0.01, 0.008), flow=0)
    k.soft("head", "head", [(-0.03, -0.044, 0, 0.05, 0.05), (0.06, -0.014, 0, 0.094, 0.076), (0.165, -0.006, 0, 0.056, 0.05)], "burnt-sienna-pale", SKIN, 0.82, 5, cap=(0.012, 0.012), flow=1)
    k.soft("cap", "head", [(0.08, -0.016, 0, 0.104, 0.088), (0.13, -0.01, 0, 0.1, 0.085), (0.182, 0.0, 0, 0.05, 0.046)], "alizarin", CAP, 0.5, 5.5, cap=(0.012, 0.012), flow=1)
    k.tube("cap-brim", "head", [(0.082, -0.11, 0, 0.03, 0.066), (0.07, -0.165, 0, 0.028, 0.042)], "alizarin", CAP, 0.5, 5.55)
    k.pencil("zip", "torso", [(0.44, -0.11, 0.004), (0.2, -0.132, -0.004), (-0.12, -0.126, 0.003)], 4.2, views=(F_,))
    ground(k.s, 6, 3.4)
    k.write(
        {
            "essence": text("A hiker in a few wet touches: one pale ochre jacket from collar to seat with a single full ochre wash down its front, green legs with one darker touch on the near thigh, sienna boots, a red cap with brim, the daypack as one ultramarine touch on the back and the poles as two grey strokes.", "Ein Wanderer in wenigen nassen Tupfern: eine hell ockerfarbene Jacke vom Kragen bis zum Gesäss mit einer einzigen kräftigen Ockerlavierung an der Vorderseite, grüne Beine mit einem dunkleren Tupfer am nahen Oberschenkel, Siena-Stiefel, eine rote Mütze mit Schirm, der Tagesrucksack als ein Ultramarin-Tupfer am Rücken und die Stöcke als zwei graue Striche."),
            "proportions": text("1.82 m tall, 0.5 m wide, pack to 0.31 m behind the spine; the poles and the brim are drawn 60 mm thick so they stay a wash.", "1,82 m gross, 0,5 m breit, Rucksack bis 0,31 m hinter der Wirbelsäule; Stöcke und Schirm sind 60 mm stark gezeichnet, damit sie eine Lavierung bleiben."),
            "simplified": text("Jacket and seat are one body, pack and lid one body in full pigment, the glove is the end of the forearm, grip, basket and tip are part of the pole stroke, the boot one body; soft bodies of two placed sections; one graphite zip.", "Jacke und Gesäss sind ein Körper, Rucksack und Deckel ein Körper in vollem Pigment, der Handschuh ist das Ende des Unterarms, Griff, Teller und Spitze sind Teil des Stockstrichs, der Stiefel ein Körper; weiche Körper aus zwei gesetzten Schnitten; ein Reissverschluss in Graphit."),
            "omitted": text("Face, hair, collar, gloves, straps, the cool glaze, the pack seam.", "Gesicht, Haar, Kragen, Handschuhe, Träger, die kühle Lasur, die Rucksacknaht."),
        },
        {
            "essence": text("One soft body per mass: jacket, pack, two parts per arm and leg, boots, head, cap with brim; one proud ochre wash down the jacket, one green touch on a thigh; each pole one stroke.", "Ein weicher Körper je Masse: Jacke, Rucksack, zwei Teile je Arm und Bein, Stiefel, Kopf, Mütze mit Schirm; eine vorstehende Ockerlavierung an der Jacke, ein grüner Tupfer an einem Oberschenkel; jeder Stock ein Strich."),
            "proportions": text("As the drawing of this scale; second washes proud by 30 to 40 mm.", "Wie die Zeichnung dieses Massstabs; Zweitlavierungen stehen 30 bis 40 mm vor."),
            "simplified": text("Gloves merged into the forearms, collar and seat into the jacket, grips and baskets into the poles.", "Handschuhe in den Unterarmen, Kragen und Gesäss in der Jacke, Griffe und Teller in den Stöcken aufgegangen."),
            "omitted": text("Face, hair, straps, zip, the ground stroke.", "Gesicht, Haar, Träger, Reissverschluss, der Bodenstrich."),
        },
        NOTES,
    )


def scale500():
    k = Kit(PATH, 500)
    for side, m, leg, arm, pole in (("l", 1, 1, (0.5, 6.0, 4.2), (0.4, 6.6, 0.8)), ("r", -1, 2, (6.0, 6.0, 4.2), (6.6, 6.6, 0.8))):
        k.soft(f"boot-{side}", f"toe-{side}", [(-0.22, 0.05, 0, 0.05, 0.054), (0.05, 0.044, 0, 0.044, 0.054)], "burnt-sienna", BOOT, 0.5, leg - 0.1, flow=0)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, 0.0, 0, 0.062, 0.064), (0.4, 0.002, 0, 0.06, 0.062)], "sap-green-pale", TROUSER, 0.8, leg, cap=(0.03, 0.02), flow=0)
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.02, 0.0, 0, 0.074, 0.074), (0.44, 0.0, 0, 0.064, 0.064)], "sap-green-pale", TROUSER, 0.8, leg + 0.1, cap=(0.03, 0.03), flow=0)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.054, 0.054), (0.34, 0.0, 0, 0.05, 0.046)], "yellow-ochre-pale", SHELL, 0.85, tuple(c + 0.1 for c in arm), cap=(0.02, 0.03), flow=0)
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.062, 0.064), (0.33, 0.0, 0, 0.056, 0.056)], "yellow-ochre-pale", SHELL, 0.85, tuple(c + 0.2 for c in arm), cap=(0.035, 0.02), flow=0)
        k.tube(f"pole-{side}", f"pole-{side}", [(0.0, 0, 0, 0.05, 0.05), (0.55, 0, 0, 0.05, 0.05), (1.05, 0, 0, 0.05, 0.05)], "neutral-tint", ALU, 0.45, pole)
    k.soft("pack", "daypack", [(0.02, 0.2, 0, 0.085, 0.13), (0.26, 0.21, 0, 0.098, 0.146), (0.5, 0.2, 0, 0.07, 0.11)], "ultramarine", PACK, 0.5, (3.9, 0.3, 4.1), cap=(0.02, 0.02), flow=1)
    k.soft("jacket", "torso", [(-0.2, 0.0, 0, 0.115, 0.17), (0.1, 0.004, 0, 0.128, 0.192), (0.4, 0.01, 0, 0.116, 0.2), (0.5, 0.012, 0, 0.076, 0.13)], "yellow-ochre-pale", SHELL, 0.85, 4, cap=(0.02, 0.03), flow=1)
    k.soft("drop", "torso", [(-0.14, -0.04, 0.06, 0.07, 0.1), (0.14, -0.04, 0.07, 0.075, 0.11)], "yellow-ochre", SHELL, 0.6, 4.1, line=False, flip_plan=True, proud=(-0.07, 0.02), flow=0)
    k.soft("head", "head", [(-0.02, -0.03, 0, 0.074, 0.072), (0.11, -0.01, 0, 0.094, 0.078)], "burnt-sienna-pale", SKIN, 0.82, 5, flow=0)
    k.soft("cap", "head", [(0.09, -0.05, 0, 0.13, 0.09), (0.17, -0.02, 0, 0.1, 0.078)], "alizarin", CAP, 0.5, 5.5, cap=(0.03, 0.014), flow=0)
    ground(k.s, 5, 7.0)
    k.write(
        {
            "essence": text("An ochre blot with a blue back and a red dot on top: the jacket is one pale ochre wash that reaches over the seat, with two strokes per arm and one drop of full ochre low on its front; the daypack one ultramarine touch behind it, two green strokes per leg on sienna boot touches, a pale head dot under the red cap touch and the poles as two grey strokes, on a blue dash.", "Ein ockerfarbener Klecks mit blauem Rücken und rotem Punkt obenauf: die Jacke ist eine hell ockerfarbene Lavierung, die über das Gesäss reicht, mit zwei Strichen je Arm und einem Tropfen kräftigem Ocker tief an der Vorderseite; der Tagesrucksack ein Ultramarin-Tupfer dahinter, zwei grüne Striche je Bein auf Siena-Stiefeltupfern, ein heller Kopfpunkt unter dem roten Mützentupfer und die Stöcke als zwei graue Striche, auf einem blauen Strich."),
            "proportions": text("1.82 m tall, 0.52 m wide; legs 125 mm and the poles 100 mm thick, so both still print without closing the figure into a block.", "1,82 m gross, 0,52 m breit; Beine 125 mm und die Stöcke 100 mm stark, damit beide noch drucken, ohne die Figur zu einem Block zu schliessen."),
            "simplified": text("Jacket, seat and collar are one wash on the trunk, each arm two strokes so the elbows still bend to the poles and the glove is the end of the forearm; each leg is two strokes so the knees still bend in the stride; the cap carries its brim, the pack its lid.", "Jacke, Gesäss und Kragen sind eine Lavierung am Rumpf, jeder Arm zwei Striche, damit die Ellbogen sich weiter zu den Stöcken beugen und der Handschuh das Ende des Unterarms ist; jedes Bein besteht aus zwei Strichen, damit die Knie im Schritt weiter beugen; die Mütze trägt ihren Schirm, der Rucksack seinen Deckel."),
            "omitted": text("Neck, face, hair, gloves, straps, grips and baskets, every graphite stroke.", "Hals, Gesicht, Haar, Handschuhe, Träger, Griffe und Teller, jeder Graphitstrich."),
        },
        {
            "essence": text("The blot as bodies: one soft jacket with two strokes per arm and a proud ochre drop, the pack one blue body behind, two strokes per leg on boot touches, head, cap and two pole strokes.", "Der Klecks als Körper: eine weiche Jacke mit zwei Strichen je Arm und vorstehendem Ockertropfen, der Rucksack ein blauer Körper dahinter, zwei Striche je Bein auf Stiefeltupfern, Kopf, Mütze und zwei Stockstriche."),
            "proportions": text("As the drawing of this scale; the drop proud by 70 mm.", "Wie die Zeichnung dieses Massstabs; der Tropfen steht 70 mm vor."),
            "simplified": text("Gloves are the ends of the forearms; each pole stays on its own bone in its hand.", "Die Handschuhe sind die Enden der Unterarme; jeder Stock bleibt auf seinem eigenen Knochen in seiner Hand."),
            "omitted": text("Neck, hair, gloves, straps, the ground stroke.", "Hals, Haar, Handschuhe, Träger, der Bodenstrich."),
        },
        NOTES,
    )


SCALES = {"50": scale50, "100": scale100, "200": scale200, "500": scale500}
for name in sys.argv[1:] or SCALES:
    SCALES[name]()
