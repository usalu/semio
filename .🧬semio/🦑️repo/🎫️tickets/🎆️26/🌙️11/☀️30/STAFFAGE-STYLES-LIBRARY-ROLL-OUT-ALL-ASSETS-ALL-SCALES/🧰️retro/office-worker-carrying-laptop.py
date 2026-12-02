"""💼 Retro office worker carrying laptop: the hand-set drawing and body of `👤️humans/office-worker-carrying-laptop` at 1:50, 1:100, 1:200 and 1:500.

Every number is set by hand for this figure (rest-pose model metres: x ahead, y up, z left; the laptop lies in the
frame of its bone along the right forearm, on its inner side), one function per scale.
Run: python3 office-worker-carrying-laptop.py (needs `🗑️generated/retro/b/study-office-worker-carrying-laptop.json` of `retro-b-study.ts`).
"""
from retro_b_board import Board, taper

b = Board("office-worker-carrying-laptop", "👤️humans/office-worker-carrying-laptop")
SIDES = (("l", 1, True), ("r", -1, False))


def s50():
    b.sheet(50)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.092
        b.turned(f"thigh-{side}", f"thigh-{side}", taper(0.446, 0.086, 0.062), "brown-black", "wool-trouser", (1 + d, 1, 1.6))
        b.turned(f"coat-skirt-{side}", f"thigh-{side}", [(-0.04, 0), (-0.04, 0.102), (0.41, 0.125), (0.41, 0)], "teal", "wool-coat", (1.02 + d, 1.02, 1.7))
        b.turned(f"shank-{side}", f"shank-{side}", taper(0.42, 0.062, 0.036), "brown-black", "wool-trouser", (1.1 + d, 1.1, 1.4))
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(-0.062, 0.045, 0.045, 0.026, 3), (-0.045, 0.05, 0.05, 0.036, 4), (0.0, 0.05, 0.05, 0.046, 4), (0.06, 0.044, 0.044, 0.046, 4), (0.12, 0.032, 0.032, 0.045, 4), (0.176, 0.02, 0.02, 0.043, 4)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 1), side=z)
        b.loft(f"shoe-tip-{side}", f"toe-{side}", "along", [(0.17, 0.02, 0.02, 0.043, 4), (0.215, 0.012, 0.012, 0.024, 3), (0.241, 0.005, 0.005, 0.006, 2)], "brown-black", "leather-shoe", (1.21 + d, 2.6, 1.01), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", taper(0.338, 0.064, 0.05), "teal", "wool-coat", (0.5 if far else 6, 5, 5), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", taper(0.252, 0.05, 0.04), "teal", "wool-coat", (0.51 if far else 6.1, 5.5, 5.1), role="detail")
        b.turned(f"cuff-{side}", f"forearm-{side}", [(0.248, 0), (0.248, 0.036), (0.272, 0.034), (0.272, 0)], "cream", "cotton-shirt", (0.505 if far else 6.15, 5.55, 5.15), role="detail")
        b.turned(f"hand-{side}", f"hand-{side}", [(-0.02, 0), (-0.02, 0.02), (0.0, 0.024), (0.046, 0.034), (0.102, 0.027), (0.138, 0.012), (0.145, 0)], "cream", "skin", (0.49 if far else 6.2, 5.6, 5.2), role="detail", flat=0.55)
        b.loft(f"pocket-flap-{side}", "lumbar", "upright", [(1.03, 0.112, 0.005, 0.05, 4), (1.07, 0.114, 0.005, 0.055, 4)], "teal-flat", "wool-coat", (3.6, 3.1, 3.4), role="detail", side=s * 0.1)
        b.loft(f"eye-{side}", "head", "own", [(0.025, -0.088, 0.002, 0.003, 2), (0.038, -0.091, 0.006, 0.009, 2), (0.051, -0.088, 0.002, 0.003, 2)], "brown-black", "hair", (5.2, 6.3, 6.8), role="detail", side=s * 0.031)
        b.loft(f"ear-{side}", "head", "own", [(0.01, 0.004, 0.012, 0.004, 2), (0.036, 0.008, 0.017, 0.007, 2), (0.062, 0.004, 0.01, 0.004, 2)], "cream", "skin", (4.9 if far else 5.02, 5.95, 6.9), role="detail", side=s * 0.08)
    b.loft("hips", "pelvis", "upright", [(0.86, -0.004, 0.125, 0.18, 4), (1.0, -0.004, 0.118, 0.165, 4), (1.03, -0.002, 0.108, 0.146, 4)], "teal", "wool-coat", (3, 2, 3))
    b.loft("waist", "lumbar", "upright", [(1.0, 0.0, 0.108, 0.145, 3.5), (1.29, -0.002, 0.12, 0.168, 3.5)], "teal", "wool-coat", (3.5, 3, 3.5))
    b.loft("torso", "torso", "upright", [(1.24, -0.002, 0.118, 0.164, 3.5), (1.435, -0.004, 0.138, 0.205, 3.5), (1.505, -0.004, 0.133, 0.21, 3.5), (1.555, -0.006, 0.102, 0.185, 3.5), (1.59, -0.008, 0.06, 0.092, 3)], "teal", "wool-coat", 4)
    for id, bone, y, x in (("button-1", "torso", 1.36, 0.131), ("button-2", "lumbar", 1.22, 0.117), ("button-3", "lumbar", 1.08, 0.112)):
        b.loft(id, bone, "upright", [(y - 0.013, x, 0.004, 0.005, 2), (y, x + 0.002, 0.006, 0.013, 2), (y + 0.013, x, 0.004, 0.005, 2)], "brown-black", "wool-coat", (3.9, 4.15, 3.9), role="detail")
    b.turned("neck", "neck", [(-0.03, 0), (-0.03, 0.046), (0.13, 0.041), (0.13, 0)], "cream", "skin", (3.8, 3.5, 4.5), role="detail")
    b.turned("scarf", "neck", [(-0.02, 0), (-0.02, 0.085), (0.02, 0.088), (0.07, 0.075), (0.09, 0.055), (0.09, 0)], "mustard-flat", "wool-scarf", (4.3, 4.3, 4.6))
    b.loft("scarf-tail", "torso", "upright", [(1.41, 0.136, 0.012, 0.04, 3.5), (1.5, 0.136, 0.014, 0.055, 3.5), (1.575, 0.1, 0.014, 0.06, 3.5)], "mustard-flat", "wool-scarf", (4.2, 4.25, 3.95))
    b.turned("head", "head", [(-0.087, 0), (-0.077, 0.046), (-0.036, 0.082), (0.03, 0.099), (0.082, 0.092), (0.128, 0.062), (0.15, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.78)
    b.loft("nose", "head", "own", [(0.035, -0.096, 0.003, 0.003, 3), (0.012, -0.104, 0.012, 0.008, 3), (0.0, -0.105, 0.015, 0.01, 3)], "cream", "skin", (5.05, 6.2, 7.05), role="detail")
    b.loft("mouth", "head", "own", [(-0.035, -0.08, 0.004, 0.017, 2), (-0.027, -0.082, 0.004, 0.02, 2)], "brown-black", "skin", (5.2, 6.3, 6.8), role="detail")
    b.loft("hair", "head", "upright", [(1.66, -0.05, 0.04, 0.066, 2.5), (1.71, -0.04, 0.06, 0.084, 2.5), (1.78, -0.03, 0.066, 0.086, 2.5), (1.82, -0.02, 0.06, 0.075, 2.5)], "brown-black", "hair", (5.1, 5.9, 7.1), role="detail")
    b.loft("quiff", "head", "upright", [(1.79, 0.01, 0.096, 0.084, 2.5), (1.82, 0.012, 0.098, 0.082, 2.6), (1.8507, 0.02, 0.08, 0.06, 2.6)], "brown-black", "hair", (5.12, 6.4, 7.12), role="detail")
    b.loft("laptop", "laptop", "own", [(-0.075, 0.1545, 0.1225, 0.011, 5), (0.282, 0.1545, 0.1225, 0.011, 5)], "burnt-orange-flat", "laptop-aluminium", (5.9, 5.45, 4.9), side=0.0303)
    b.close(
        {
            "essence": {"en": "A commuter from a mid-century railway poster, an overcoat on legs: a teal inverted-wedge coat with three buttons, pocket flaps and a long bell over each thigh, a mustard scarf with its tail on the chest, brown-black tapered trousers and pointed shoes, cream cuffs and mittens, an egg head with ears under a brown-black quiff, and a burnt-orange slab of a laptop carried level on the forearm.", "de": "Ein Pendler von einem Bahnplakat der Jahrhundertmitte, ein Mantel auf Beinen: petrolfarbener Keilmantel mit drei Knöpfen, Taschenklappen und einer langen Glocke über jedem Oberschenkel, senfgelber Schal mit dem Ende auf der Brust, braunschwarze konische Hosen und spitze Schuhe, cremefarbene Manschetten und Fäustlinge, Eierkopf mit Ohren unter braunschwarzer Tolle und ein gebranntoranger Laptop als Platte waagrecht auf dem Unterarm."},
            "proportions": {"en": "Stature 1.81 m (1.85 m with hair), joints and limb lengths of the rig; shoulders 0.42 m, waist 0.29 m; the coat ends 0.41 m below the hip joints; limbs taper by about a third; laptop 357 by 245 by 22 mm as measured.", "de": "Körperhöhe 1,81 m (1,85 m mit Haar), Gelenke und Gliederlängen des Rigs; Schultern 0,42 m, Taille 0,29 m; der Mantel endet 0,41 m unter den Hüftgelenken; die Glieder verjüngen sich um etwa ein Drittel; Laptop 357 mal 245 mal 22 mm wie gemessen."},
            "simplified": {"en": "Every limb segment is one lathe-turned taper, the hand one flat mitten, the head a turned egg; coat (chest, waist, hips), hair and shoes are boxy or soft bodies, the coat skirt is one turned bell per thigh so it opens with the stride; the three views and the body are one figure in every pose; the face is two eye lozenges, a nose wedge and a mouth bar.", "de": "Jedes Gliedsegment ist ein gedrechselter Kegel, die Hand ein flacher Fäustling, der Kopf ein gedrechseltes Ei; Mantel (Brust, Taille, Hüfte), Haar und Schuhe sind kantige oder weiche Körper, der Mantelschoss ist je Oberschenkel eine gedrechselte Glocke und öffnet sich mit dem Schritt; die drei Ansichten und der Körper sind in jeder Pose eine Figur; das Gesicht besteht aus zwei Augenrauten, Nasenkeil und Mundbalken."},
            "omitted": {"en": "Fingers, brows, eyelids, lapels, coat collar, socks, heels and soles.", "de": "Finger, Brauen, Lider, Revers, Mantelkragen, Socken, Absätze und Sohlen."},
        }
    )


def s100():
    b.sheet(100)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.092
        b.turned(f"thigh-{side}", f"thigh-{side}", taper(0.446, 0.086, 0.062, n=3), "brown-black", "wool-trouser", (1 + d, 1, 1.6))
        b.turned(f"coat-skirt-{side}", f"thigh-{side}", [(-0.04, 0), (-0.04, 0.102), (0.41, 0.125), (0.41, 0)], "teal", "wool-coat", (1.02 + d, 1.02, 1.7))
        b.turned(f"shank-{side}", f"shank-{side}", taper(0.42, 0.062, 0.037, n=3), "brown-black", "wool-trouser", (1.1 + d, 1.1, 1.4))
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(-0.062, 0.045, 0.045, 0.028, 3), (-0.02, 0.05, 0.05, 0.044, 4), (0.07, 0.042, 0.042, 0.046, 4), (0.176, 0.02, 0.02, 0.043, 4)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 1), side=z)
        b.loft(f"shoe-tip-{side}", f"toe-{side}", "along", [(0.17, 0.02, 0.02, 0.043, 4), (0.241, 0.008, 0.008, 0.012, 3)], "brown-black", "leather-shoe", (1.21 + d, 2.6, 1.01), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", taper(0.338, 0.064, 0.05, n=3), "teal-flat", "wool-coat", (0.5 if far else 6, 5, 5), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", taper(0.267, 0.05, 0.04, n=3), "teal-flat", "wool-coat", (0.51 if far else 6.1, 5.5, 5.1), role="detail")
        b.turned(f"hand-{side}", f"hand-{side}", [(-0.02, 0), (-0.02, 0.022), (0.046, 0.035), (0.106, 0.027), (0.145, 0)], "cream", "skin", (0.49 if far else 6.2, 5.6, 5.2), role="detail", flat=0.6)
        b.loft(f"eye-{side}", "head", "own", [(0.023, -0.086, 0.003, 0.004, 2), (0.038, -0.09, 0.007, 0.012, 2), (0.053, -0.086, 0.003, 0.004, 2)], "brown-black", "hair", (5.2, 6.3, 6.8), role="detail", side=s * 0.033)
    b.loft("hips", "pelvis", "upright", [(0.86, -0.004, 0.125, 0.18, 4), (1.03, -0.002, 0.11, 0.15, 4)], "teal", "wool-coat", (3, 2, 3))
    b.loft("waist", "lumbar", "upright", [(1.0, 0.0, 0.108, 0.145, 3.5), (1.29, -0.002, 0.12, 0.168, 3.5)], "teal", "wool-coat", (3.5, 3, 3.5))
    b.loft("torso", "torso", "upright", [(1.24, -0.002, 0.118, 0.164, 3.5), (1.455, -0.004, 0.138, 0.207, 3.5), (1.525, -0.005, 0.125, 0.205, 3.5), (1.59, -0.008, 0.065, 0.1, 3)], "teal", "wool-coat", 4)
    b.turned("scarf", "neck", [(-0.03, 0), (-0.03, 0.085), (0.02, 0.09), (0.09, 0.06), (0.09, 0)], "mustard-flat", "wool-scarf", (4.3, 4.3, 4.6))
    b.loft("scarf-tail", "torso", "upright", [(1.41, 0.136, 0.014, 0.042, 3.5), (1.5, 0.136, 0.016, 0.056, 3.5), (1.575, 0.1, 0.016, 0.06, 3.5)], "mustard-flat", "wool-scarf", (4.2, 4.25, 3.95))
    b.turned("head", "head", [(-0.14, 0), (-0.14, 0.043), (-0.087, 0.046), (-0.036, 0.082), (0.03, 0.099), (0.088, 0.09), (0.15, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.78)
    b.loft("hair", "head", "upright", [(1.66, -0.05, 0.04, 0.066, 2.5), (1.74, -0.036, 0.064, 0.086, 2.5), (1.82, -0.02, 0.06, 0.075, 2.5)], "brown-black", "hair", (5.1, 5.9, 7.1), role="detail")
    b.loft("quiff", "head", "upright", [(1.79, 0.01, 0.096, 0.084, 2.5), (1.8507, 0.02, 0.082, 0.064, 2.6)], "brown-black", "hair", (5.12, 6.4, 7.12), role="detail")
    b.loft("laptop", "laptop", "own", [(-0.075, 0.1545, 0.1225, 0.012, 5), (0.282, 0.1545, 0.1225, 0.012, 5)], "burnt-orange-flat", "laptop-aluminium", (5.9, 5.45, 4.9), side=0.0303)
    b.close(
        {
            "essence": {"en": "The poster commuter of 1:50 with a coarser cut: teal wedge coat with a long bell per thigh, mustard scarf and tail, brown-black tapered trousers and pointed shoes, cream mittens, egg head under the brown-black quiff, burnt-orange laptop slab on the forearm.", "de": "Der Plakatpendler von 1:50 mit gröberem Schnitt: petrolfarbener Keilmantel mit einer langen Glocke je Oberschenkel, senfgelber Schal mit Ende, braunschwarze konische Hosen und spitze Schuhe, cremefarbene Fäustlinge, Eierkopf unter der braunschwarzen Tolle, gebranntorange Laptopplatte auf dem Unterarm."},
            "proportions": {"en": "Stature, joints and limb lengths as 1:50; the same tapers with fewer turning points; the eye lozenges are enlarged to 24 by 30 mm and the scarf tail to 32 mm so they print; the laptop is drawn 24 mm thick.", "de": "Körperhöhe, Gelenke und Gliederlängen wie 1:50; dieselben Kegel mit weniger Drehpunkten; die Augenrauten sind auf 24 mal 30 mm und das Schalende auf 32 mm vergrössert, damit sie drucken; der Laptop ist 24 mm dick gezeichnet."},
            "simplified": {"en": "Against 1:50: nose and neck merged into the egg of the head, cuff into the forearm; sleeves are printed solid without halftone; bodies have two to four sections.", "de": "Gegenüber 1:50: Nase und Hals im Ei des Kopfes aufgegangen, Manschette im Unterarm; die Ärmel sind ohne Raster im Vollton gedruckt; die Körper haben zwei bis vier Schnitte."},
            "omitted": {"en": "Against 1:50: mouth, ears, buttons and pocket flaps.", "de": "Gegenüber 1:50: Mund, Ohren, Knöpfe und Taschenklappen."},
        }
    )


def s200():
    b.sheet(200)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.092
        b.turned(f"thigh-{side}", f"thigh-{side}", [(-0.04, 0), (-0.04, 0.102), (0.42, 0.125), (0.42, 0)], "teal-flat", "wool-coat", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", [(-0.05, 0), (0.0, 0.062), (0.42, 0.038), (0.42, 0)], "brown-black", "wool-trouser", (1.1 + d, 1.1, 1.4))
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(-0.062, 0.045, 0.045, 0.03, 3), (0.0, 0.05, 0.05, 0.046, 4), (0.12, 0.034, 0.034, 0.045, 4), (0.241, 0.014, 0.014, 0.022, 3)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 1), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", [(-0.05, 0), (0.0, 0.064), (0.338, 0.05), (0.338, 0)], "teal-flat", "wool-coat", (0.5 if far else 6, 5, 5))
        b.turned(f"forearm-{side}", f"forearm-{side}", [(-0.04, 0), (0.0, 0.05), (0.267, 0.04), (0.267, 0)], "teal-flat", "wool-coat", (0.51 if far else 6.1, 5.5, 5.1))
        b.turned(f"hand-{side}", f"hand-{side}", [(-0.02, 0), (-0.02, 0.026), (0.05, 0.035), (0.145, 0)], "cream", "skin", (0.49 if far else 6.2, 5.6, 5.2), flat=0.75)
    b.loft("hips", "pelvis", "upright", [(0.86, -0.004, 0.125, 0.18, 4), (1.03, -0.002, 0.11, 0.15, 4)], "teal-flat", "wool-coat", (3, 2, 3))
    b.loft("torso", "torso", "upright", [(1.0, 0.0, 0.108, 0.145, 3.5), (1.49, -0.004, 0.138, 0.209, 3.5), (1.59, -0.008, 0.078, 0.125, 3.5)], "teal-flat", "wool-coat", 4)
    b.turned("scarf", "neck", [(-0.04, 0), (-0.04, 0.088), (0.03, 0.092), (0.1, 0.06), (0.1, 0)], "mustard-flat", "wool-scarf", (4.3, 4.3, 4.6))
    b.turned("head", "head", [(-0.1, 0), (-0.087, 0.05), (-0.03, 0.08), (0.04, 0.099), (0.15, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.78)
    b.loft("hair", "head", "upright", [(1.765, -0.006, 0.096, 0.088, 2.5), (1.815, 0.0, 0.098, 0.084, 2.6), (1.8507, 0.01, 0.07, 0.06, 2.6)], "brown-black", "hair", (5.1, 6.4, 7.1))
    b.loft("laptop", "laptop", "own", [(-0.075, 0.1545, 0.1225, 0.018, 5), (0.282, 0.1545, 0.1225, 0.018, 5)], "burnt-orange-flat", "laptop-aluminium", (5.9, 5.45, 4.9), side=0.031)
    b.close(
        {
            "essence": {"en": "A stencil of the commuter: a teal wedge coat that flares into two bells over the thighs, brown-black shank tapers and shoe wedges, the mustard scarf as the one accent, a cream egg head under a brown-black hair helmet, a burnt-orange laptop slab on the forearm.", "de": "Der Pendler als Schablone: petrolfarbener Keilmantel, der in zwei Glocken über den Oberschenkeln ausläuft, braunschwarze Unterschenkelkegel und Schuhkeile, der senfgelbe Schal als einziger Akzent, cremefarbener Eierkopf unter braunschwarzem Haarhelm, gebranntorange Laptopplatte auf dem Unterarm."},
            "proportions": {"en": "Stature and joints as 1:50; one taper per limb bone; the laptop is drawn 36 mm thick so it prints; the mitten is 52 mm thick; nothing else needed thickening.", "de": "Körperhöhe und Gelenke wie 1:50; ein Kegel je Gliedknochen; der Laptop ist 36 mm dick gezeichnet, damit er druckt; der Fäustling ist 52 mm dick; sonst musste nichts verstärkt werden."},
            "simplified": {"en": "Against 1:100: the coat bell is the whole thigh, shoe and toe one wedge on the foot, waist merged into the chest wedge, scarf tail into the scarf, hair and quiff into one helmet above the eye line; every colour is printed solid; only the head keeps a key line.", "de": "Gegenüber 1:100: die Mantelglocke ist der ganze Oberschenkel, Schuh und Spitze ein Keil am Fuss, Taille im Brustkeil aufgegangen, Schalende im Schal, Haar und Tolle in einem Helm über der Augenlinie; jede Farbe ist im Vollton gedruckt; nur der Kopf behält eine Konturlinie."},
            "omitted": {"en": "Against 1:100: eyes and the key lines of sleeves and hands.", "de": "Gegenüber 1:100: Augen und die Konturlinien von Ärmeln und Händen."},
        }
    )


def s500():
    b.sheet(500)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.092
        b.turned(f"thigh-{side}", f"thigh-{side}", [(-0.04, 0), (-0.04, 0.102), (0.42, 0.125), (0.42, 0)], "teal-flat", "wool-coat", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", [(-0.05, 0), (0.0, 0.062), (0.42, 0.04), (0.42, 0)], "brown-black", "wool-trouser", (1.1 + d, 1.1, 1.4))
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(-0.062, 0.045, 0.045, 0.04, 3), (0.06, 0.045, 0.045, 0.046, 4), (0.241, 0.022, 0.022, 0.04, 3)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 1), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", [(-0.05, 0), (0.0, 0.064), (0.338, 0.052), (0.338, 0)], "teal-flat", "wool-coat", (0.5 if far else 6, 5, 5))
        b.turned(f"forearm-{side}", f"forearm-{side}", [(-0.04, 0), (0.0, 0.052), (0.37, 0.042), (0.412, 0)], "teal-flat", "wool-coat", (0.51 if far else 6.1, 5.5, 5.1))
    b.loft("hips", "pelvis", "upright", [(0.86, -0.004, 0.125, 0.18, 4), (1.03, -0.002, 0.11, 0.15, 4)], "teal-flat", "wool-coat", (3, 2, 3))
    b.loft("torso", "torso", "upright", [(1.0, 0.0, 0.108, 0.145, 3.5), (1.49, -0.004, 0.138, 0.209, 3.5), (1.59, -0.008, 0.078, 0.125, 3.5)], "teal-flat", "wool-coat", 4)
    b.turned("head", "head", [(-0.14, 0), (-0.14, 0.055), (-0.03, 0.08), (0.04, 0.099), (0.15, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.78)
    b.loft("hair", "head", "upright", [(1.765, -0.006, 0.096, 0.088, 2.5), (1.8507, 0.004, 0.07, 0.062, 2.6)], "brown-black", "hair", (5.1, 6.4, 7.1))
    b.loft("laptop", "laptop", "own", [(-0.075, 0.1545, 0.1225, 0.04, 5), (0.282, 0.1545, 0.1225, 0.04, 5)], "burnt-orange-flat", "laptop-aluminium", (5.9, 5.45, 4.9), side=0.02)
    b.close(
        {
            "essence": {"en": "A pictogram of the commuter, 3.7 mm tall: a teal wedge coat with two bells over the thighs, brown-black shanks, shoe wedges and hair, a cream head, and the burnt-orange laptop slab on the forearm.", "de": "Der Pendler als Piktogramm, 3,7 mm hoch: petrolfarbener Keilmantel mit zwei Glocken über den Oberschenkeln, braunschwarze Unterschenkel, Schuhkeile und Haare, cremefarbener Kopf und die gebranntorange Laptopplatte auf dem Unterarm."},
            "proportions": {"en": "Stature and joints as 1:50; everything thin is drawn 80 mm thick so it prints: shank 80 mm at the ankle, forearm 84 mm at the wrist, laptop 80 mm, thickened towards the body; the forearm runs on as the hand, 0.41 m from the elbow.", "de": "Körperhöhe und Gelenke wie 1:50; alles Dünne ist 80 mm dick gezeichnet, damit es druckt: Unterschenkel 80 mm am Knöchel, Unterarm 84 mm am Handgelenk, Laptop 80 mm, zum Körper hin verstärkt; der Unterarm läuft als Hand weiter, 0,41 m ab Ellbogen."},
            "simplified": {"en": "Against 1:200: hand merged into the forearm; three inks on cream, all solid (the burnt-orange laptop of 357 by 245 mm is the accent that survives); only the head keeps a key line.", "de": "Gegenüber 1:200: Hand im Unterarm aufgegangen; drei Farben auf Creme, alle im Vollton (der gebranntorange Laptop von 357 mal 245 mm ist der Akzent, der bleibt); nur der Kopf behält eine Konturlinie."},
            "omitted": {"en": "Against 1:200: the mustard scarf (below the 100 mm a pictogram can print in height).", "de": "Gegenüber 1:200: der senfgelbe Schal (in der Höhe unter den 100 mm, die ein Piktogramm drucken kann)."},
        }
    )


s50()
s100()
s200()
s500()
b.write({"en": "Drawn as a commuter of a mid-century railway poster in four spot inks on cream: teal wedge overcoat with a bell per thigh, mustard scarf, brown-black trousers, shoes and quiff, burnt-orange laptop slab; one figure for the drawing and the body at every scale.", "de": "Als Pendler eines Bahnplakats der Jahrhundertmitte in vier Schmuckfarben auf Creme gezeichnet: petrolfarbener Keilmantel mit einer Glocke je Oberschenkel, senfgelber Schal, braunschwarze Hosen, Schuhe und Tolle, gebranntorange Laptopplatte; eine Figur für Zeichnung und Körper in jedem Maßstab."})
