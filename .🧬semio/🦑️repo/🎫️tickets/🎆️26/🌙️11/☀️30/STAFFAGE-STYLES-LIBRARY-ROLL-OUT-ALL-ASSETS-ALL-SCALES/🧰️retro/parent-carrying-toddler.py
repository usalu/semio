"""🧸 Retro parent carrying toddler: the hand-set drawing and body of `👤️humans/parent-carrying-toddler` at 1:50, 1:100, 1:200 and 1:500.

Every number is set by hand for this figure (rest-pose model metres: x ahead, y up from the hip joints, z left; the
soles rest at y -0.906). The toddler hangs on the right forearm and is drawn in the frames of its own bones (its trunk
and head lie ahead at rest, face down), one function per scale.
Run: python3 parent-carrying-toddler.py (needs `🗑️generated/retro/b/study-parent-carrying-toddler.json` of `retro-b-study.ts`).
"""
from retro_b_board import Board, taper

b = Board("parent-carrying-toddler", "👤️humans/parent-carrying-toddler")
SIDES = (("l", 1, True), ("r", -1, False))


def s50():
    b.sheet(50)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.091
        b.turned(f"thigh-{side}", f"thigh-{side}", taper(0.4, 0.086, 0.062), "brown-black", "denim", (1 + d, 1, 1.6))
        b.turned(f"coat-skirt-{side}", f"thigh-{side}", [(-0.04, 0), (-0.04, 0.105), (0.3, 0.124), (0.3, 0)], "teal", "wool", (1.02 + d, 1.02, 1.7))
        b.turned(f"shank-{side}", f"shank-{side}", taper(0.33, 0.062, 0.048), "brown-black", "denim", (1.1 + d, 1.1, 1.4))
        b.turned(f"boot-shaft-{side}", f"shank-{side}", [(0.31, 0), (0.31, 0.053), (0.43, 0.05), (0.43, 0)], "brown-black", "leather", (1.15 + d, 1.15, 1.45))
        b.loft(f"boot-{side}", f"foot-{side}", "along", [(-0.076, -0.86, 0.046, 0.03, 3), (-0.04, -0.856, 0.05, 0.045, 4), (0.04, -0.86, 0.046, 0.05, 4), (0.1, -0.87, 0.036, 0.05, 4), (0.136, -0.875, 0.031, 0.049, 4)], "brown-black", "leather", (1.2 + d, 2.5, 1), side=z)
        b.loft(f"boot-toe-{side}", f"toe-{side}", "along", [(0.13, -0.875, 0.031, 0.049, 4), (0.185, -0.884, 0.022, 0.035, 3.5), (0.216, -0.894, 0.012, 0.016, 3)], "brown-black", "leather", (1.21 + d, 2.6, 1.01), side=z)
        b.turned(f"sleeve-{side}", f"upper-arm-{side}", taper(0.316, 0.062, 0.048), "teal", "wool", (0.5 if far else 6, 5, 5), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", taper(0.248, 0.048, 0.038), "teal", "wool", (0.51 if far else 6.1, 8.9 if far else 7.9, 5.1 if far else 4.8), role="detail")
        b.turned(f"glove-{side}", f"hand-{side}", [(-0.02, 0), (-0.02, 0.034), (0.0, 0.032), (0.05, 0.04), (0.13, 0.032), (0.175, 0.014), (0.185, 0)], "brown-black", "leather-glove", (0.49 if far else 6.2, 8.95 if far else 7.95, 5.2 if far else 4.85), flat=0.55)
        b.loft(f"eye-{side}", "head", "own", [(0.0, -0.083, 0.002, 0.003, 2), (0.012, -0.086, 0.006, 0.009, 2), (0.024, -0.083, 0.002, 0.003, 2)], "brown-black", "hair", (5.2, 6.3, 6.8), role="detail", side=s * 0.03)
        t = 6.5 if far else 7.0
        b.turned(f"toddler-sleeve-{side}", f"toddler-arm-{side}", taper(0.135, 0.042, 0.036), "burnt-orange-flat", "padded-suit", (t, 8.6, 4.95), role="detail")
        b.turned(f"toddler-forearm-{side}", f"toddler-forearm-{side}", taper(0.11, 0.036, 0.03), "burnt-orange-flat", "padded-suit", (t + 0.01, 8.62, 4.96), role="detail")
        b.turned(f"toddler-mitten-{side}", f"toddler-hand-{side}", [(-0.01, 0), (-0.01, 0.026), (0.03, 0.033), (0.065, 0.024), (0.078, 0)], "mustard-flat", "knit-hat", (t + 0.02, 8.65, 4.97))
        b.turned(f"toddler-thigh-{side}", f"toddler-thigh-{side}", taper(0.18, 0.058, 0.048), "burnt-orange-flat", "padded-suit", (t + 0.03, 8.7, 4.92), role="detail")
        b.turned(f"toddler-shank-{side}", f"toddler-shank-{side}", taper(0.12, 0.048, 0.042), "burnt-orange-flat", "padded-suit", (t + 0.04, 8.75, 4.93), role="detail")
        b.turned(f"toddler-boot-shaft-{side}", f"toddler-shank-{side}", [(0.1, 0), (0.1, 0.046), (0.175, 0.044), (0.175, 0)], "brown-black", "rubber", (t + 0.05, 8.78, 4.94))
        b.loft(f"toddler-boot-{side}", f"toddler-foot-{side}", "own", [(-0.04, 0.0, 0.034, 0.037, 3), (0.06, 0.0, 0.034, 0.037, 3), (0.112, 0.0, 0.02, 0.025, 2.5)], "brown-black", "rubber", (t + 0.06, 8.8, 4.91))
        b.loft(f"toddler-eye-{side}", "toddler-head", "own", [(0.012, -0.07, 0.002, 0.003, 2), (0.024, -0.073, 0.006, 0.008, 2), (0.036, -0.07, 0.002, 0.003, 2)], "brown-black", "hair", (6.85, 8.4, 5.65), role="detail", side=s * 0.028)
        b.loft(f"toddler-cheek-{side}", "toddler-head", "own", [(-0.02, -0.052, 0.003, 0.004, 2), (-0.008, -0.058, 0.006, 0.012, 2), (0.004, -0.054, 0.003, 0.004, 2)], "burnt-orange-flat", "skin", (6.84, 8.35, 5.64), role="texture", side=s * 0.042)
    b.loft("coat-hip", "pelvis", "upright", [(-0.07, -0.006, 0.135, 0.19, 4), (0.13, -0.004, 0.125, 0.175, 4)], "teal", "wool", (3, 2, 3))
    b.loft("coat-waist", "lumbar", "upright", [(0.07, 0.0, 0.118, 0.165, 3.5), (0.3, -0.004, 0.12, 0.16, 3.5)], "teal", "wool", (3.5, 3, 3.5))
    b.loft("coat-chest", "thorax", "upright", [(0.23, -0.005, 0.115, 0.155, 3.5), (0.42, 0.0, 0.135, 0.185, 3.5), (0.5, 0.0, 0.132, 0.19, 3.5), (0.545, -0.004, 0.1, 0.17, 3.5), (0.578, -0.01, 0.06, 0.09, 3)], "teal", "wool", 4)
    b.loft("scarf", "thorax", "upright", [(0.535, -0.012, 0.1, 0.095, 2.5), (0.6, -0.01, 0.1, 0.095, 2.5), (0.65, -0.006, 0.08, 0.075, 2.5)], "mustard-flat", "knit-hat", (4.3, 4.3, 4.6))
    b.loft("scarf-end", "thorax", "upright", [(0.35, 0.142, 0.012, 0.04, 3.5), (0.5, 0.14, 0.014, 0.042, 3.5), (0.57, 0.11, 0.014, 0.042, 3.5)], "mustard-flat", "knit-hat", (4.2, 4.25, 3.95), side=0.05)
    b.turned("neck", "neck", [(-0.03, 0), (-0.03, 0.045), (0.11, 0.04), (0.11, 0)], "cream", "skin", (3.8, 3.5, 4.5), role="detail")
    b.turned("head", "head", [(-0.093, 0), (-0.083, 0.045), (-0.043, 0.08), (0.02, 0.096), (0.07, 0.09), (0.115, 0.06), (0.135, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.78)
    b.loft("nose", "head", "own", [(0.008, -0.092, 0.003, 0.003, 3), (-0.014, -0.1, 0.011, 0.007, 3), (-0.026, -0.101, 0.014, 0.009, 3)], "cream", "skin", (5.05, 6.2, 7.05), role="detail")
    b.loft("mouth", "head", "own", [(-0.058, -0.068, 0.004, 0.017, 2), (-0.05, -0.071, 0.004, 0.02, 2)], "brown-black", "skin", (5.2, 6.3, 6.8), role="detail")
    b.loft("hair", "head", "own", [(-0.04, 0.06, 0.04, 0.06, 2.5), (0.03, 0.055, 0.048, 0.07, 2.5)], "brown-black", "hair", (5.1, 5.8, 7.05), role="detail")
    b.loft("beanie", "head", "own", [(0.05, 0.004, 0.103, 0.085, 2.5), (0.095, 0.004, 0.1, 0.083, 2.5), (0.14, 0.003, 0.075, 0.062, 2.5), (0.162, 0.002, 0.035, 0.03, 2)], "burnt-orange-flat", "knit-hat", (5.3, 6.4, 7.3))
    b.loft("beanie-cuff", "head", "own", [(0.03, 0.004, 0.107, 0.088, 2.5), (0.068, 0.004, 0.107, 0.088, 2.5)], "brown-black", "knit-hat", (5.35, 6.45, 7.25))
    b.turned("toddler-suit", "toddler-torso", [(-0.06, 0), (-0.05, 0.07), (0.0, 0.1), (0.12, 0.105), (0.22, 0.09), (0.275, 0.06), (0.285, 0)], "burnt-orange", "padded-suit", (6.7, 8, 4.9))
    b.turned("toddler-head", "toddler-head", [(-0.05, 0), (-0.04, 0.045), (0.0, 0.075), (0.06, 0.085), (0.11, 0.07), (0.145, 0.04), (0.158, 0)], "cream", "skin", (6.8, 8.3, 5.6), role="detail")
    b.loft("toddler-hat", "toddler-head", "own", [(0.045, 0.0, 0.086, 0.08, 2.5), (0.1, 0.0, 0.082, 0.076, 2.5), (0.15, 0.0, 0.055, 0.05, 2.5), (0.168, 0.0, 0.02, 0.02, 2)], "mustard-flat", "knit-hat", (6.9, 8.5, 5.7))
    b.loft("toddler-pompom", "toddler-head", "own", [(0.16, 0.0, 0.01, 0.01, 2), (0.188, 0.0, 0.028, 0.028, 2), (0.214, 0.0, 0.01, 0.01, 2)], "teal-flat", "knit-hat", (6.95, 8.55, 5.75))
    b.close(
        {
            "essence": {"en": "A parent and child from a mid-century savings-bank poster: a teal inverted-wedge coat with a bell over each thigh, a mustard scarf with its end on the chest, brown-black tapered jeans in ankle boots, dark mittens, an egg head under a burnt-orange beanie with a dark cuff; on the forearm a toddler as a burnt-orange bean with four stubby tapers, mustard mittens and hat with a teal bobble, a round cream head with two eyes and rouge, and little dark boots.", "de": "Elternteil und Kind von einem Sparkassenplakat der Jahrhundertmitte: petrolfarbener Keilmantel mit einer Glocke über jedem Oberschenkel, senfgelber Schal mit dem Ende auf der Brust, braunschwarze konische Jeans in Stiefeletten, dunkle Fäustlinge, Eierkopf unter gebranntoranger Mütze mit dunklem Rand; auf dem Unterarm ein Kleinkind als gebranntorange Bohne mit vier kurzen Kegeln, senfgelben Fäustlingen und Mütze mit petrolfarbener Bommel, rundem cremefarbenem Kopf mit zwei Augen und Rouge und kleinen dunklen Stiefeln."},
            "proportions": {"en": "Parent 1.70 m (1.74 m with beanie), joints and limb lengths of the rig; shoulders 0.38 m, waist 0.32 m; the coat ends 0.30 m below the hip joints; toddler 0.87 m long with a head of 0.17 m, a quarter of its height, limbs as its rig; limbs taper by about a third (the toddler's by a sixth).", "de": "Elternteil 1,70 m (1,74 m mit Mütze), Gelenke und Gliederlängen des Rigs; Schultern 0,38 m, Taille 0,32 m; der Mantel endet 0,30 m unter den Hüftgelenken; Kleinkind 0,87 m lang mit einem Kopf von 0,17 m, einem Viertel seiner Höhe, Glieder wie sein Rig; die Glieder verjüngen sich um etwa ein Drittel (die des Kleinkinds um ein Sechstel)."},
            "simplified": {"en": "Every limb segment of both figures is one lathe-turned taper, the hands are mittens, the heads turned eggs, the toddler's trunk one turned bean; coat (chest, waist, hips), hats and boots are boxy or soft bodies, the coat skirt one turned bell per thigh; the three views and the body are one figure in every pose.", "de": "Jedes Gliedsegment beider Figuren ist ein gedrechselter Kegel, die Hände sind Fäustlinge, die Köpfe gedrechselte Eier, der Rumpf des Kleinkinds eine gedrechselte Bohne; Mantel (Brust, Taille, Hüfte), Mützen und Stiefel sind kantige oder weiche Körper, der Mantelschoss je Oberschenkel eine gedrechselte Glocke; die drei Ansichten und der Körper sind in jeder Pose eine Figur."},
            "omitted": {"en": "Fingers, thumbs, ears, cheeks of the parent, lips, lapels, yokes, buttons, pockets, glove cuffs, the toddler's nose, lips, ears, collar and zip.", "de": "Finger, Daumen, Ohren, Wangen des Elternteils, Lippen, Revers, Passen, Knöpfe, Taschen, Handschuhstulpen, Nase, Lippen, Ohren, Kragen und Reissverschluss des Kleinkinds."},
        }
    )


def s100():
    b.sheet(100)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.091
        b.turned(f"thigh-{side}", f"thigh-{side}", taper(0.4, 0.086, 0.062, n=3), "brown-black", "denim", (1 + d, 1, 1.6))
        b.turned(f"coat-skirt-{side}", f"thigh-{side}", [(-0.04, 0), (-0.04, 0.105), (0.3, 0.124), (0.3, 0)], "teal", "wool", (1.02 + d, 1.02, 1.7))
        b.turned(f"shank-{side}", f"shank-{side}", taper(0.33, 0.062, 0.05, n=3), "brown-black", "denim", (1.1 + d, 1.1, 1.4))
        b.loft(f"boot-{side}", f"foot-{side}", "along", [(-0.076, -0.82, 0.086, 0.036, 3), (-0.03, -0.818, 0.088, 0.048, 3.5), (0.04, -0.858, 0.048, 0.05, 4), (0.136, -0.875, 0.031, 0.049, 4)], "brown-black", "leather", (1.2 + d, 2.5, 1), side=z)
        b.loft(f"boot-toe-{side}", f"toe-{side}", "along", [(0.13, -0.875, 0.031, 0.049, 4), (0.216, -0.891, 0.015, 0.022, 3)], "brown-black", "leather", (1.21 + d, 2.6, 1.01), side=z)
        b.turned(f"sleeve-{side}", f"upper-arm-{side}", taper(0.316, 0.062, 0.048, n=3), "teal-flat", "wool", (0.5 if far else 6, 5, 5), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", taper(0.248, 0.048, 0.038, n=3), "teal-flat", "wool", (0.51 if far else 6.1, 8.9 if far else 7.9, 5.1 if far else 4.8), role="detail")
        b.turned(f"glove-{side}", f"hand-{side}", [(-0.02, 0), (-0.02, 0.034), (0.05, 0.04), (0.135, 0.032), (0.185, 0)], "brown-black", "leather-glove", (0.49 if far else 6.2, 8.95 if far else 7.95, 5.2 if far else 4.85), flat=0.6)
        b.loft(f"eye-{side}", "head", "own", [(-0.003, -0.081, 0.003, 0.004, 2), (0.012, -0.085, 0.007, 0.012, 2), (0.027, -0.081, 0.003, 0.004, 2)], "brown-black", "hair", (5.2, 6.3, 6.8), role="detail", side=s * 0.032)
        t = 6.5 if far else 7.0
        b.turned(f"toddler-sleeve-{side}", f"toddler-arm-{side}", taper(0.135, 0.042, 0.036, n=3), "burnt-orange-flat", "padded-suit", (t, 8.6, 4.95), role="detail")
        b.turned(f"toddler-forearm-{side}", f"toddler-forearm-{side}", taper(0.11, 0.036, 0.03, n=3), "burnt-orange-flat", "padded-suit", (t + 0.01, 8.62, 4.96), role="detail")
        b.turned(f"toddler-mitten-{side}", f"toddler-hand-{side}", [(-0.01, 0), (-0.01, 0.027), (0.03, 0.033), (0.078, 0)], "mustard-flat", "knit-hat", (t + 0.02, 8.65, 4.97))
        b.turned(f"toddler-thigh-{side}", f"toddler-thigh-{side}", taper(0.18, 0.058, 0.048, n=3), "burnt-orange-flat", "padded-suit", (t + 0.03, 8.7, 4.92), role="detail")
        b.turned(f"toddler-shank-{side}", f"toddler-shank-{side}", taper(0.11, 0.048, 0.043, n=3), "burnt-orange-flat", "padded-suit", (t + 0.04, 8.75, 4.93), role="detail")
        b.loft(f"toddler-boot-{side}", f"toddler-foot-{side}", "own", [(-0.075, 0.0, 0.04, 0.042, 3), (0.06, 0.0, 0.036, 0.038, 3), (0.112, 0.0, 0.022, 0.026, 2.5)], "brown-black", "rubber", (t + 0.06, 8.8, 4.91))
    b.loft("coat-hip", "pelvis", "upright", [(-0.07, -0.006, 0.135, 0.19, 4), (0.13, -0.004, 0.125, 0.175, 4)], "teal", "wool", (3, 2, 3))
    b.loft("coat-waist", "lumbar", "upright", [(0.07, 0.0, 0.118, 0.165, 3.5), (0.3, -0.004, 0.12, 0.16, 3.5)], "teal", "wool", (3.5, 3, 3.5))
    b.loft("coat-chest", "thorax", "upright", [(0.23, -0.005, 0.115, 0.155, 3.5), (0.44, 0.0, 0.135, 0.187, 3.5), (0.515, 0.0, 0.125, 0.188, 3.5), (0.578, -0.01, 0.065, 0.1, 3)], "teal", "wool", 4)
    b.loft("scarf", "thorax", "upright", [(0.53, -0.012, 0.1, 0.095, 2.5), (0.6, -0.01, 0.1, 0.095, 2.5), (0.65, -0.006, 0.08, 0.075, 2.5)], "mustard-flat", "knit-hat", (4.3, 4.3, 4.6))
    b.turned("head", "head", [(-0.093, 0), (-0.083, 0.045), (-0.043, 0.08), (0.02, 0.096), (0.075, 0.088), (0.135, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.78)
    b.loft("beanie", "head", "own", [(0.03, 0.004, 0.107, 0.088, 2.5), (0.095, 0.004, 0.1, 0.083, 2.5), (0.162, 0.002, 0.04, 0.034, 2)], "burnt-orange-flat", "knit-hat", (5.3, 6.4, 7.3))
    b.turned("toddler-suit", "toddler-torso", [(-0.06, 0), (-0.045, 0.075), (0.02, 0.102), (0.15, 0.104), (0.25, 0.075), (0.285, 0)], "burnt-orange", "padded-suit", (6.7, 8, 4.9))
    b.turned("toddler-head", "toddler-head", [(-0.05, 0), (-0.035, 0.05), (0.02, 0.08), (0.08, 0.082), (0.158, 0)], "cream", "skin", (6.8, 8.3, 5.6), role="detail")
    b.loft("toddler-hat", "toddler-head", "own", [(0.045, 0.0, 0.086, 0.08, 2.5), (0.11, 0.0, 0.08, 0.074, 2.5), (0.168, 0.0, 0.024, 0.024, 2)], "mustard-flat", "knit-hat", (6.9, 8.5, 5.7))
    b.loft("toddler-pompom", "toddler-head", "own", [(0.158, 0.0, 0.014, 0.014, 2), (0.188, 0.0, 0.03, 0.03, 2), (0.214, 0.0, 0.012, 0.012, 2)], "teal-flat", "knit-hat", (6.95, 8.55, 5.75))
    b.close(
        {
            "essence": {"en": "The poster parent and child of 1:50 with a coarser cut: teal wedge coat with a bell per thigh, mustard scarf, brown-black tapered jeans in boots, dark mittens, egg head under the burnt-orange beanie; the toddler keeps its burnt-orange bean and four stubby tapers, mustard mittens and hat with the teal bobble, round cream head and dark boots.", "de": "Elternteil und Kind vom Plakat von 1:50 mit gröberem Schnitt: petrolfarbener Keilmantel mit einer Glocke je Oberschenkel, senfgelber Schal, braunschwarze konische Jeans in Stiefeln, dunkle Fäustlinge, Eierkopf unter der gebranntorangen Mütze; das Kleinkind behält seine gebranntorange Bohne und vier kurze Kegel, senfgelbe Fäustlinge und Mütze mit petrolfarbener Bommel, runden cremefarbenen Kopf und dunkle Stiefel."},
            "proportions": {"en": "Both figures as 1:50 with fewer turning points; the parent's eye lozenges are enlarged to 24 by 30 mm so they print; the toddler's bobble is 60 mm.", "de": "Beide Figuren wie 1:50 mit weniger Drehpunkten; die Augenrauten des Elternteils sind auf 24 mal 30 mm vergrössert, damit sie drucken; die Bommel des Kleinkinds misst 60 mm."},
            "simplified": {"en": "Against 1:50: nose and neck merged into the egg of the parent's head, beanie cuff into the beanie, the boot shafts of both into high boot wedges; sleeves are printed solid without halftone.", "de": "Gegenüber 1:50: Nase und Hals im Ei des Elternkopfs aufgegangen, Mützenrand in der Mütze, die Stiefelschäfte beider in hohen Stiefelkeilen; die Ärmel sind ohne Raster im Vollton gedruckt."},
            "omitted": {"en": "Against 1:50: the parent's mouth, hair and scarf end, the toddler's eyes (16 mm) and rouge.", "de": "Gegenüber 1:50: Mund, Haar und Schalende des Elternteils, Augen (16 mm) und Rouge des Kleinkinds."},
        }
    )


def s200():
    b.sheet(200)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.091
        b.turned(f"thigh-{side}", f"thigh-{side}", [(-0.04, 0), (-0.04, 0.105), (0.38, 0.124), (0.38, 0)], "teal-flat", "wool", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", [(-0.05, 0), (0.0, 0.062), (0.34, 0.05), (0.34, 0)], "brown-black", "denim", (1.1 + d, 1.1, 1.4))
        b.loft(f"boot-{side}", f"foot-{side}", "along", [(-0.076, -0.82, 0.086, 0.036, 3), (-0.03, -0.818, 0.088, 0.048, 3.5), (0.06, -0.862, 0.044, 0.05, 4), (0.216, -0.886, 0.02, 0.03, 3)], "brown-black", "leather", (1.2 + d, 2.5, 1), side=z)
        b.turned(f"sleeve-{side}", f"upper-arm-{side}", [(-0.05, 0), (0.0, 0.062), (0.316, 0.05), (0.316, 0)], "teal-flat", "wool", (0.5 if far else 6, 5, 5))
        b.turned(f"forearm-{side}", f"forearm-{side}", [(-0.04, 0), (0.0, 0.05), (0.248, 0.04), (0.248, 0)], "teal-flat", "wool", (0.51 if far else 6.1, 8.9 if far else 7.9, 5.1 if far else 4.8))
        b.turned(f"glove-{side}", f"hand-{side}", [(-0.02, 0), (-0.02, 0.036), (0.06, 0.04), (0.185, 0)], "brown-black", "leather-glove", (0.49 if far else 6.2, 8.95 if far else 7.95, 5.2 if far else 4.85), flat=0.7)
        t = 6.5 if far else 7.0
        b.turned(f"toddler-sleeve-{side}", f"toddler-arm-{side}", [(-0.03, 0), (0.0, 0.042), (0.135, 0.036), (0.135, 0)], "burnt-orange-flat", "padded-suit", (t, 8.6, 4.95))
        b.turned(f"toddler-forearm-{side}", f"toddler-forearm-{side}", [(-0.025, 0), (0.0, 0.036), (0.13, 0.032), (0.18, 0.026), (0.19, 0)], "burnt-orange-flat", "padded-suit", (t + 0.01, 8.62, 4.96))
        b.turned(f"toddler-thigh-{side}", f"toddler-thigh-{side}", [(-0.04, 0), (0.0, 0.058), (0.18, 0.05), (0.18, 0)], "burnt-orange-flat", "padded-suit", (t + 0.03, 8.7, 4.92))
        b.turned(f"toddler-shank-{side}", f"toddler-shank-{side}", [(-0.035, 0), (0.0, 0.05), (0.2, 0.044), (0.2, 0)], "burnt-orange-flat", "padded-suit", (t + 0.04, 8.75, 4.93))
        b.loft(f"toddler-boot-{side}", f"toddler-foot-{side}", "own", [(-0.04, 0.0, 0.04, 0.042, 3), (0.112, 0.0, 0.026, 0.03, 2.5)], "brown-black", "rubber", (t + 0.06, 8.8, 4.91))
    b.loft("coat-hip", "pelvis", "upright", [(-0.07, -0.006, 0.135, 0.19, 4), (0.13, -0.004, 0.125, 0.175, 4)], "teal-flat", "wool", (3, 2, 3))
    b.loft("coat-waist", "lumbar", "upright", [(0.07, 0.0, 0.118, 0.165, 3.5), (0.3, -0.004, 0.12, 0.16, 3.5)], "teal-flat", "wool", (3.5, 3, 3.5))
    b.loft("coat-chest", "thorax", "upright", [(0.23, -0.005, 0.115, 0.155, 3.5), (0.48, 0.0, 0.135, 0.19, 3.5), (0.578, -0.01, 0.08, 0.12, 3.5)], "teal-flat", "wool", 4)
    b.loft("scarf", "thorax", "upright", [(0.53, -0.012, 0.102, 0.1, 2.5), (0.65, -0.006, 0.085, 0.08, 2.5)], "mustard-flat", "knit-hat", (4.3, 4.3, 4.6))
    b.turned("head", "head", [(-0.093, 0), (-0.075, 0.05), (-0.03, 0.08), (0.03, 0.096), (0.135, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.78)
    b.loft("beanie", "head", "own", [(0.03, 0.004, 0.107, 0.088, 2.5), (0.095, 0.004, 0.1, 0.083, 2.5), (0.162, 0.002, 0.045, 0.04, 2)], "burnt-orange-flat", "knit-hat", (5.3, 6.4, 7.3))
    b.turned("toddler-suit", "toddler-torso", [(-0.06, 0), (-0.04, 0.08), (0.08, 0.105), (0.22, 0.09), (0.285, 0)], "burnt-orange-flat", "padded-suit", (6.7, 8, 4.9))
    b.turned("toddler-head", "toddler-head", [(-0.05, 0), (-0.03, 0.055), (0.04, 0.084), (0.158, 0)], "cream", "skin", (6.8, 8.3, 5.6), role="detail")
    b.loft("toddler-hat", "toddler-head", "own", [(0.045, 0.0, 0.086, 0.08, 2.5), (0.12, 0.0, 0.078, 0.072, 2.5), (0.214, 0.0, 0.025, 0.025, 2)], "mustard-flat", "knit-hat", (6.9, 8.5, 5.7))
    b.close(
        {
            "essence": {"en": "A stencil of parent and child: a teal wedge coat that flares into two bells over the thighs, brown-black shank tapers, boot wedges and mittens, the mustard scarf, a cream egg head under a burnt-orange beanie; the toddler is a burnt-orange bean with four bent stubs, dark boots, a round cream head and a pointed mustard hat.", "de": "Elternteil und Kind als Schablone: petrolfarbener Keilmantel, der in zwei Glocken über den Oberschenkeln ausläuft, braunschwarze Unterschenkelkegel, Stiefelkeile und Fäustlinge, der senfgelbe Schal, cremefarbener Eierkopf unter gebranntoranger Mütze; das Kleinkind ist eine gebranntorange Bohne mit vier geknickten Stummeln, dunklen Stiefeln, rundem cremefarbenem Kopf und spitzer senfgelber Mütze."},
            "proportions": {"en": "Both figures as 1:50, one taper per limb bone; the toddler's forearm runs on as the mitten, 0.19 m from the elbow, 52 mm thick at the end; nothing is thinner than 52 mm, so no carrier needed thickening.", "de": "Beide Figuren wie 1:50, ein Kegel je Gliedknochen; der Unterarm des Kleinkinds läuft als Fäustling weiter, 0,19 m ab Ellbogen, am Ende 52 mm dick; nichts ist dünner als 52 mm, kein Träger musste verstärkt werden."},
            "simplified": {"en": "Against 1:100: the coat bell is the whole thigh, boot and toe one wedge on the foot, the toddler's mitten merged into its forearm and its bobble into the point of the hat; every colour is printed solid; only the two heads keep a key line.", "de": "Gegenüber 1:100: die Mantelglocke ist der ganze Oberschenkel, Stiefel und Kappe ein Keil am Fuss, der Fäustling des Kleinkinds im Unterarm aufgegangen und seine Bommel in der Mützenspitze; jede Farbe ist im Vollton gedruckt; nur die zwei Köpfe behalten eine Konturlinie."},
            "omitted": {"en": "Against 1:100: the parent's eyes, the mustard of the toddler's mittens, the teal bobble and the key lines of all sleeves.", "de": "Gegenüber 1:100: die Augen des Elternteils, das Senfgelb der Kinderfäustlinge, die petrolfarbene Bommel und die Konturlinien aller Ärmel."},
        }
    )


def s500():
    b.sheet(500)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.091
        b.turned(f"thigh-{side}", f"thigh-{side}", [(-0.04, 0), (-0.04, 0.105), (0.38, 0.124), (0.38, 0)], "teal-flat", "wool", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", [(-0.05, 0), (0.0, 0.062), (0.34, 0.05), (0.34, 0)], "brown-black", "denim", (1.1 + d, 1.1, 1.4))
        b.loft(f"boot-{side}", f"foot-{side}", "along", [(-0.076, -0.82, 0.086, 0.045, 3), (0.0, -0.835, 0.071, 0.05, 4), (0.216, -0.876, 0.03, 0.04, 3)], "brown-black", "leather", (1.2 + d, 2.5, 1), side=z)
        b.turned(f"sleeve-{side}", f"upper-arm-{side}", [(-0.05, 0), (0.0, 0.062), (0.316, 0.05), (0.316, 0)], "teal-flat", "wool", (0.5 if far else 6, 5, 5))
        b.turned(f"forearm-{side}", f"forearm-{side}", [(-0.04, 0), (0.0, 0.05), (0.38, 0.042), (0.425, 0)], "teal-flat", "wool", (0.51 if far else 6.1, 8.9 if far else 7.9, 5.1 if far else 4.8))
        t = 6.5 if far else 7.0
        b.turned(f"toddler-sleeve-{side}", f"toddler-arm-{side}", [(-0.03, 0), (0.0, 0.042), (0.135, 0.04), (0.135, 0)], "burnt-orange-flat", "padded-suit", (t, 8.6, 4.95))
        b.turned(f"toddler-forearm-{side}", f"toddler-forearm-{side}", [(-0.03, 0), (0.0, 0.04), (0.15, 0.04), (0.19, 0)], "burnt-orange-flat", "padded-suit", (t + 0.01, 8.62, 4.96))
        b.turned(f"toddler-thigh-{side}", f"toddler-thigh-{side}", [(-0.04, 0), (0.0, 0.058), (0.18, 0.05), (0.18, 0)], "burnt-orange-flat", "padded-suit", (t + 0.03, 8.7, 4.92))
        b.turned(f"toddler-shank-{side}", f"toddler-shank-{side}", [(-0.035, 0), (0.0, 0.05), (0.2, 0.044), (0.2, 0)], "burnt-orange-flat", "padded-suit", (t + 0.04, 8.75, 4.93))
        b.loft(f"toddler-boot-{side}", f"toddler-foot-{side}", "own", [(-0.04, 0.0, 0.04, 0.042, 3), (0.112, 0.0, 0.03, 0.034, 2.5)], "brown-black", "rubber", (t + 0.06, 8.8, 4.91))
    b.loft("coat-hip", "pelvis", "upright", [(-0.07, -0.006, 0.135, 0.19, 4), (0.13, -0.004, 0.125, 0.175, 4)], "teal-flat", "wool", (3, 2, 3))
    b.loft("coat-waist", "lumbar", "upright", [(0.07, 0.0, 0.118, 0.165, 3.5), (0.3, -0.004, 0.12, 0.16, 3.5)], "teal-flat", "wool", (3.5, 3, 3.5))
    b.loft("coat-chest", "thorax", "upright", [(0.23, -0.008, 0.118, 0.155, 3.5), (0.48, -0.004, 0.14, 0.19, 3.5), (0.6, -0.01, 0.085, 0.12, 3.5)], "teal-flat", "wool", 4)
    b.turned("head", "head", [(-0.093, 0), (-0.075, 0.055), (-0.03, 0.08), (0.03, 0.096), (0.135, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.78)
    b.loft("beanie", "head", "own", [(0.03, 0.004, 0.107, 0.088, 2.5), (0.162, 0.002, 0.055, 0.05, 2.5)], "burnt-orange-flat", "knit-hat", (5.3, 6.4, 7.3))
    b.turned("toddler-suit", "toddler-torso", [(-0.06, 0), (-0.04, 0.08), (0.08, 0.105), (0.22, 0.09), (0.285, 0)], "burnt-orange-flat", "padded-suit", (6.7, 8, 4.9))
    b.turned("toddler-head", "toddler-head", [(-0.05, 0), (-0.03, 0.055), (0.04, 0.084), (0.158, 0)], "cream", "skin", (6.8, 8.3, 5.6), role="detail")
    b.loft("toddler-hat", "toddler-head", "own", [(0.045, 0.0, 0.086, 0.08, 2.5), (0.214, 0.0, 0.035, 0.035, 2)], "brown-black", "knit-hat", (6.9, 8.5, 5.7))
    b.close(
        {
            "essence": {"en": "A pictogram of parent and child, 3.5 mm tall: a teal wedge coat with two bells over the thighs, brown-black shanks and boot wedges, a cream head under a burnt-orange beanie, and on the arm a burnt-orange bean with four stubs, dark boots, a cream head and a dark pointed hat.", "de": "Elternteil und Kind als Piktogramm, 3,5 mm hoch: petrolfarbener Keilmantel mit zwei Glocken über den Oberschenkeln, braunschwarze Unterschenkel und Stiefelkeile, cremefarbener Kopf unter gebranntoranger Mütze und auf dem Arm eine gebranntorange Bohne mit vier Stummeln, dunklen Stiefeln, cremefarbenem Kopf und dunkler Zipfelmütze."},
            "proportions": {"en": "Both figures as 1:50; limbs are drawn at least 80 mm thick so they print: the parent's forearm 84 mm at the wrist and running on as the glove, 0.43 m from the elbow, the toddler's arms 80 mm, its legs 88 to 100 mm.", "de": "Beide Figuren wie 1:50; die Glieder sind mindestens 80 mm dick gezeichnet, damit sie drucken: der Unterarm des Elternteils 84 mm am Handgelenk und als Handschuh weiterlaufend, 0,43 m ab Ellbogen, die Arme des Kleinkinds 80 mm, seine Beine 88 bis 100 mm."},
            "simplified": {"en": "Against 1:200: the parent's glove merged into the forearm, the scarf into the coat; the toddler's hat takes the brown-black of the boots; three inks on cream, all solid; the two heads keep a key line.", "de": "Gegenüber 1:200: der Handschuh des Elternteils im Unterarm aufgegangen, der Schal im Mantel; die Mütze des Kleinkinds nimmt das Braunschwarz der Stiefel an; drei Farben auf Creme, alle im Vollton; die zwei Köpfe behalten eine Konturlinie."},
            "omitted": {"en": "Against 1:200: all mustard (scarf, toddler's hat).", "de": "Gegenüber 1:200: alles Senfgelb (Schal, Mütze des Kleinkinds)."},
        }
    )


s50()
s100()
s200()
s500()
b.write({"en": "Drawn as parent and child of a mid-century savings-bank poster in four spot inks on cream: teal wedge coat, mustard scarf, burnt-orange beanie, brown-black jeans and boots, and a toddler as a burnt-orange bean with a mustard hat; one figure for the drawing and the body at every scale.", "de": "Als Elternteil und Kind eines Sparkassenplakats der Jahrhundertmitte in vier Schmuckfarben auf Creme gezeichnet: petrolfarbener Keilmantel, senfgelber Schal, gebranntorange Mütze, braunschwarze Jeans und Stiefel und ein Kleinkind als gebranntorange Bohne mit senfgelber Mütze; eine Figur für Zeichnung und Körper in jedem Maßstab."})
