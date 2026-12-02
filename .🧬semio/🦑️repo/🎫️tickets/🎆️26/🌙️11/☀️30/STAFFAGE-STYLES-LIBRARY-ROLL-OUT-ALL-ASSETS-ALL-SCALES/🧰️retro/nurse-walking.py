"""🩺 Retro nurse walking: the hand-set drawing and body of `👤️humans/nurse-walking` at 1:50, 1:100, 1:200 and 1:500.

Every number is set by hand for this figure (rest-pose model metres: x ahead, y up, z left), one function per scale.
Run: python3 nurse-walking.py (needs `🗑️generated/retro/b/study-nurse-walking.json` of `retro-b-study.ts`).
"""
from retro_b_board import Board, taper

b = Board("nurse-walking", "👤️humans/nurse-walking")
SIDES = (("l", 1, True), ("r", -1, False))


def s50():
    b.sheet(50)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.089
        b.turned(f"thigh-{side}", f"thigh-{side}", taper(0.435, 0.084, 0.06), "brown-black", "scrub-trouser", (1 + d, 1, 1.6))
        b.turned(f"skirt-{side}", f"thigh-{side}", [(-0.04, 0), (-0.04, 0.1), (0.195, 0.118), (0.195, 0)], "teal", "scrub-twill", (1.02 + d, 1.02, 1.7))
        b.turned(f"shank-{side}", f"shank-{side}", taper(0.345, 0.06, 0.042), "brown-black", "scrub-trouser", (1.1 + d, 1.1, 1.4))
        b.turned(f"sock-{side}", f"shank-{side}", [(0.335, 0), (0.335, 0.04), (0.42, 0.036), (0.42, 0)], "mustard-flat", "compression-sock", (1.15 + d, 1.15, 1.45))
        b.loft(f"clog-{side}", f"foot-{side}", "along", [(-0.06, 0.048, 0.048, 0.03, 3), (-0.03, 0.05, 0.05, 0.045, 4), (0.05, 0.05, 0.05, 0.052, 4), (0.12, 0.045, 0.045, 0.052, 4), (0.172, 0.036, 0.036, 0.05, 4)], "cream", "clog-eva", (1.2 + d, 2.5, 1), role="detail", side=z)
        b.loft(f"clog-toe-{side}", f"toe-{side}", "along", [(0.165, 0.036, 0.036, 0.05, 4), (0.21, 0.03, 0.03, 0.042, 3.5), (0.2345, 0.02, 0.02, 0.025, 3)], "cream", "clog-eva", (1.21 + d, 2.6, 1.01), role="detail", side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", taper(0.33, 0.062, 0.048), "teal", "scrub-twill", (0.5 if far else 6, 5, 5), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", taper(0.26, 0.042, 0.03), "cream", "skin", (0.51 if far else 6.1, 5.5, 5.1), role="detail")
        b.turned(f"hand-{side}", f"hand-{side}", [(-0.02, 0), (-0.02, 0.02), (0.0, 0.024), (0.045, 0.033), (0.1, 0.026), (0.135, 0.012), (0.142, 0)], "cream", "skin", (0.49 if far else 6.2, 5.6, 5.2), role="detail", flat=0.55)
        b.loft(f"pocket-{side}", "pelvis", "upright", [(0.86, 0.117, 0.005, 0.05, 4), (0.95, 0.113, 0.005, 0.055, 4)], "teal-flat", "scrub-twill", (3.1, 2.1, 2.9), role="detail", side=s * 0.09)
        b.loft(f"eye-{side}", "head", "own", [(0.024, -0.086, 0.002, 0.003, 2), (0.037, -0.089, 0.006, 0.009, 2), (0.05, -0.086, 0.002, 0.003, 2)], "brown-black", "hair", (5.2, 6.3, 6.8), role="detail", side=s * 0.03)
        b.loft(f"cheek-{side}", "head", "own", [(-0.012, -0.058, 0.003, 0.004, 2), (0.0, -0.064, 0.006, 0.011, 2), (0.012, -0.06, 0.003, 0.004, 2)], "burnt-orange-flat", "skin", (5.15, 6.15, 6.7), role="texture", side=s * 0.046)
    b.loft("hips", "pelvis", "upright", [(0.84, -0.006, 0.12, 0.175, 4), (0.98, -0.006, 0.115, 0.16, 4), (1.0, -0.004, 0.105, 0.142, 4)], "teal", "scrub-twill", (3, 2, 3))
    b.loft("waist", "lumbar", "upright", [(0.975, 0.0, 0.105, 0.14, 3.5), (1.26, -0.002, 0.118, 0.165, 3.5)], "teal", "scrub-twill", (3.5, 3, 3.5))
    b.loft("torso", "torso", "upright", [(1.21, -0.002, 0.115, 0.16, 3.5), (1.4, -0.004, 0.135, 0.2, 3.5), (1.47, -0.004, 0.13, 0.205, 3.5), (1.52, -0.006, 0.1, 0.18, 3.5), (1.55, -0.008, 0.06, 0.09, 3)], "teal", "scrub-twill", 4)
    b.loft("v-neck", "torso", "upright", [(1.385, 0.128, 0.006, 0.006, 3), (1.46, 0.124, 0.008, 0.04, 3), (1.52, 0.092, 0.008, 0.065, 3)], "cream", "skin", (4.1, 4.1, 3.95), role="detail")
    b.loft("fob-watch", "torso", "upright", [(1.345, 0.134, 0.005, 0.01, 2), (1.365, 0.134, 0.006, 0.02, 2), (1.385, 0.133, 0.005, 0.01, 2)], "mustard-flat", "scrub-twill", (4.12, 4.12, 3.96), role="texture", side=0.1)
    b.turned("neck", "neck", [(-0.03, 0), (-0.03, 0.045), (0.13, 0.04), (0.13, 0)], "cream", "skin", (3.8, 3.5, 4.5), role="detail")
    b.turned("head", "head", [(-0.085, 0), (-0.075, 0.045), (-0.035, 0.08), (0.03, 0.097), (0.08, 0.09), (0.125, 0.06), (0.146, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.78)
    b.loft("nose", "head", "own", [(0.034, -0.094, 0.003, 0.003, 3), (0.012, -0.101, 0.011, 0.007, 3), (0.0, -0.102, 0.014, 0.009, 3)], "cream", "skin", (5.05, 6.2, 7.05), role="detail")
    b.loft("lips", "head", "own", [(-0.034, -0.078, 0.004, 0.016, 2), (-0.026, -0.08, 0.004, 0.019, 2)], "burnt-orange-flat", "skin", (5.2, 6.3, 6.8), role="texture")
    b.loft("hair", "head", "upright", [(1.6, -0.045, 0.04, 0.065, 2.5), (1.65, -0.035, 0.062, 0.084, 2.5), (1.72, -0.03, 0.066, 0.086, 2.5), (1.77, -0.02, 0.06, 0.075, 2.5)], "burnt-orange-flat", "hair", (5.1, 5.9, 7.1), role="detail")
    b.loft("fringe", "head", "upright", [(1.735, 0.012, 0.094, 0.082, 2.5), (1.77, 0.006, 0.092, 0.082, 2.5), (1.795, 0.004, 0.07, 0.064, 2.5), (1.8056, 0.004, 0.03, 0.03, 2)], "burnt-orange-flat", "hair", (5.12, 6.4, 7.12), role="detail")
    b.close(
        {
            "essence": {"en": "A ward nurse from a mid-century hospital recruitment poster, striding: a teal inverted-wedge tunic with a cream V-neck, a mustard fob watch, patch pockets and a flared hem over each thigh, brown-black tapered trousers, mustard compression socks in cream clogs, bare cream forearm tapers and mittens, an egg head with rouge and lips under a burnt-orange bob.", "de": "Eine Stationspflegerin von einem Spital-Werbeplakat der Jahrhundertmitte, ausschreitend: petrolfarbener Keilkasack mit cremefarbenem V-Ausschnitt, senfgelber Schwesternuhr, aufgesetzten Taschen und ausgestelltem Saum über jedem Oberschenkel, braunschwarze konische Hosen, senfgelbe Kompressionssocken in cremefarbenen Clogs, nackte cremefarbene Unterarmkegel und Fäustlinge, Eierkopf mit Rouge und Lippen unter gebranntorangem Bob."},
            "proportions": {"en": "Stature 1.78 m (1.81 m with hair), joints and limb lengths of the rig; shoulders 0.41 m, waist 0.28 m; limbs taper by about a third; the tunic hem ends 0.19 m below the hip joints.", "de": "Körperhöhe 1,78 m (1,81 m mit Haar), Gelenke und Gliederlängen des Rigs; Schultern 0,41 m, Taille 0,28 m; die Glieder verjüngen sich um etwa ein Drittel; der Kasacksaum endet 0,19 m unter den Hüftgelenken."},
            "simplified": {"en": "Every limb segment is one lathe-turned taper, the hand one flat mitten, the head a turned egg; tunic (chest, waist, hips), hair and clogs are boxy or soft bodies, the hem is one turned bell per thigh so it swings with the stride; the three views and the body are one figure in every pose; the face is two eye lozenges, two rouge dots, a nose wedge and lips.", "de": "Jedes Gliedsegment ist ein gedrechselter Kegel, die Hand ein flacher Fäustling, der Kopf ein gedrechseltes Ei; Kasack (Brust, Taille, Hüfte), Haar und Clogs sind kantige oder weiche Körper, der Saum ist je Oberschenkel eine gedrechselte Glocke und schwingt mit dem Schritt; die drei Ansichten und der Körper sind in jeder Pose eine Figur; das Gesicht besteht aus zwei Augenrauten, zwei Rougepunkten, Nasenkeil und Lippen."},
            "omitted": {"en": "Fingers, ears, brows, eyelids, drawstring, clog heels and soles, wrist creases.", "de": "Finger, Ohren, Brauen, Lider, Kordel, Absätze und Sohlen der Clogs, Handgelenkfalten."},
        }
    )


def s100():
    b.sheet(100)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.089
        b.turned(f"thigh-{side}", f"thigh-{side}", taper(0.435, 0.084, 0.06, n=3), "brown-black", "scrub-trouser", (1 + d, 1, 1.6))
        b.turned(f"skirt-{side}", f"thigh-{side}", [(-0.04, 0), (-0.04, 0.1), (0.195, 0.118), (0.195, 0)], "teal-flat", "scrub-twill", (1.02 + d, 1.02, 1.7))
        b.turned(f"shank-{side}", f"shank-{side}", taper(0.345, 0.06, 0.042, n=3), "brown-black", "scrub-trouser", (1.1 + d, 1.1, 1.4))
        b.turned(f"sock-{side}", f"shank-{side}", [(0.33, 0), (0.33, 0.042), (0.42, 0.038), (0.42, 0)], "mustard-flat", "compression-sock", (1.15 + d, 1.15, 1.45))
        b.loft(f"clog-{side}", f"foot-{side}", "along", [(-0.06, 0.048, 0.048, 0.032, 3), (-0.01, 0.05, 0.05, 0.05, 4), (0.09, 0.048, 0.048, 0.052, 4), (0.172, 0.036, 0.036, 0.05, 4)], "cream", "clog-eva", (1.2 + d, 2.5, 1), role="detail", side=z)
        b.loft(f"clog-toe-{side}", f"toe-{side}", "along", [(0.165, 0.036, 0.036, 0.05, 4), (0.2345, 0.022, 0.022, 0.03, 3)], "cream", "clog-eva", (1.21 + d, 2.6, 1.01), role="detail", side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", taper(0.33, 0.062, 0.048, n=3), "teal-flat", "scrub-twill", (0.5 if far else 6, 5, 5), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", taper(0.26, 0.042, 0.031, n=3), "cream", "skin", (0.51 if far else 6.1, 5.5, 5.1), role="detail")
        b.turned(f"hand-{side}", f"hand-{side}", [(-0.02, 0), (-0.02, 0.022), (0.045, 0.034), (0.105, 0.026), (0.142, 0)], "cream", "skin", (0.49 if far else 6.2, 5.6, 5.2), role="detail", flat=0.6)
        b.loft(f"eye-{side}", "head", "own", [(0.022, -0.084, 0.003, 0.004, 2), (0.037, -0.088, 0.007, 0.012, 2), (0.052, -0.084, 0.003, 0.004, 2)], "brown-black", "hair", (5.2, 6.3, 6.8), role="detail", side=s * 0.032)
    b.loft("hips", "pelvis", "upright", [(0.84, -0.006, 0.12, 0.175, 4), (1.0, -0.004, 0.108, 0.146, 4)], "teal", "scrub-twill", (3, 2, 3))
    b.loft("waist", "lumbar", "upright", [(0.975, 0.0, 0.105, 0.14, 3.5), (1.26, -0.002, 0.118, 0.165, 3.5)], "teal", "scrub-twill", (3.5, 3, 3.5))
    b.loft("torso", "torso", "upright", [(1.21, -0.002, 0.115, 0.16, 3.5), (1.42, -0.004, 0.135, 0.202, 3.5), (1.49, -0.005, 0.122, 0.2, 3.5), (1.55, -0.008, 0.065, 0.1, 3)], "teal", "scrub-twill", 4)
    b.loft("v-neck", "torso", "upright", [(1.385, 0.128, 0.008, 0.008, 3), (1.46, 0.124, 0.01, 0.042, 3), (1.52, 0.092, 0.01, 0.068, 3)], "cream", "skin", (4.1, 4.1, 3.95), role="detail")
    b.turned("head", "head", [(-0.15, 0), (-0.15, 0.042), (-0.085, 0.045), (-0.035, 0.08), (0.03, 0.097), (0.085, 0.088), (0.146, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.78)
    b.loft("hair", "head", "upright", [(1.6, -0.045, 0.04, 0.065, 2.5), (1.68, -0.034, 0.064, 0.085, 2.5), (1.77, -0.02, 0.06, 0.075, 2.5)], "burnt-orange-flat", "hair", (5.1, 5.9, 7.1), role="detail")
    b.loft("fringe", "head", "upright", [(1.735, 0.012, 0.094, 0.082, 2.5), (1.78, 0.006, 0.088, 0.078, 2.5), (1.8056, 0.004, 0.034, 0.034, 2)], "burnt-orange-flat", "hair", (5.12, 6.4, 7.12), role="detail")
    b.close(
        {
            "essence": {"en": "The poster nurse of 1:50 with a coarser cut: teal wedge tunic with the cream V-neck and a flared hem per thigh, brown-black tapered trousers, mustard socks in cream clogs, bare cream forearms and mittens, egg head under the burnt-orange bob.", "de": "Die Plakatpflegerin von 1:50 mit gröberem Schnitt: petrolfarbener Keilkasack mit cremefarbenem V-Ausschnitt und ausgestelltem Saum je Oberschenkel, braunschwarze konische Hosen, senfgelbe Socken in cremefarbenen Clogs, nackte cremefarbene Unterarme und Fäustlinge, Eierkopf unter dem gebranntorangen Bob."},
            "proportions": {"en": "Stature, joints and limb lengths as 1:50; the same tapers with fewer turning points; the eye lozenges are enlarged to 24 by 30 mm so they print.", "de": "Körperhöhe, Gelenke und Gliederlängen wie 1:50; dieselben Kegel mit weniger Drehpunkten; die Augenrauten sind auf 24 mal 30 mm vergrössert, damit sie drucken."},
            "simplified": {"en": "Against 1:50: nose and neck merged into the egg of the head; sleeves and hem bells are printed solid without halftone; bodies have two to four sections.", "de": "Gegenüber 1:50: Nase und Hals im Ei des Kopfes aufgegangen; Ärmel und Saumglocken sind ohne Raster im Vollton gedruckt; die Körper haben zwei bis vier Schnitte."},
            "omitted": {"en": "Against 1:50: lips, rouge dots, patch pockets and the fob watch.", "de": "Gegenüber 1:50: Lippen, Rougepunkte, aufgesetzte Taschen und die Schwesternuhr."},
        }
    )


def s200():
    b.sheet(200)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.089
        b.turned(f"thigh-{side}", f"thigh-{side}", [(-0.07, 0), (0.0, 0.084), (0.435, 0.06), (0.435, 0)], "brown-black", "scrub-trouser", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", [(-0.05, 0), (0.0, 0.06), (0.34, 0.044), (0.34, 0)], "brown-black", "scrub-trouser", (1.1 + d, 1.1, 1.4))
        b.turned(f"sock-{side}", f"shank-{side}", [(0.33, 0), (0.33, 0.046), (0.425, 0.04), (0.425, 0)], "mustard-flat", "compression-sock", (1.15 + d, 1.15, 1.45))
        b.loft(f"clog-{side}", f"foot-{side}", "along", [(-0.06, 0.048, 0.048, 0.034, 3), (0.0, 0.05, 0.05, 0.05, 4), (0.12, 0.045, 0.045, 0.052, 4), (0.2345, 0.024, 0.024, 0.032, 3)], "cream", "clog-eva", (1.2 + d, 2.5, 1), role="detail", side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", [(-0.05, 0), (0.0, 0.062), (0.33, 0.05), (0.33, 0)], "teal-flat", "scrub-twill", (0.5 if far else 6, 5, 5))
        b.turned(f"forearm-{side}", f"forearm-{side}", [(-0.03, 0), (0.0, 0.044), (0.33, 0.034), (0.39, 0.026), (0.405, 0)], "cream", "skin", (0.51 if far else 6.1, 5.5, 5.1), role="detail")
    b.loft("hips", "pelvis", "upright", [(0.77, -0.004, 0.13, 0.2, 4), (1.0, -0.004, 0.108, 0.146, 4)], "teal-flat", "scrub-twill", (3, 2, 3))
    b.loft("torso", "torso", "upright", [(0.98, 0.0, 0.105, 0.14, 3.5), (1.45, -0.004, 0.135, 0.204, 3.5), (1.55, -0.008, 0.075, 0.12, 3.5)], "teal-flat", "scrub-twill", 4)
    b.turned("head", "head", [(-0.15, 0), (-0.15, 0.045), (-0.05, 0.07), (0.04, 0.097), (0.146, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.78)
    b.loft("hair", "head", "upright", [(1.72, -0.008, 0.094, 0.086, 2.5), (1.77, -0.004, 0.094, 0.082, 2.5), (1.8056, 0.0, 0.045, 0.045, 2)], "burnt-orange-flat", "hair", (5.1, 6.4, 7.1))
    b.close(
        {
            "essence": {"en": "A stencil of the striding nurse: teal wedge tunic flaring over the hips, brown-black leg tapers with the mustard sock band as the one accent, cream clog wedges, cream forearms that end in the hand, cream egg head under a burnt-orange hair helmet.", "de": "Die ausschreitende Pflegerin als Schablone: petrolfarbener, über der Hüfte ausgestellter Keilkasack, braunschwarze Beinkegel mit dem senfgelben Sockenband als einzigem Akzent, cremefarbene Clogkeile, cremefarbene Unterarme, die in der Hand enden, cremefarbener Eierkopf unter gebranntorangem Haarhelm."},
            "proportions": {"en": "Stature and joints as 1:50; one taper per limb bone with a pointed joint end; the sock band is 95 mm high; the forearm runs on as the hand, 0.40 m from the elbow, 52 mm thick at its end; nothing needed thickening.", "de": "Körperhöhe und Gelenke wie 1:50; ein Kegel je Gliedknochen mit spitzem Gelenkende; das Sockenband ist 95 mm hoch; der Unterarm läuft als Hand weiter, 0,40 m ab Ellbogen, am Ende 52 mm dick; nichts musste verstärkt werden."},
            "simplified": {"en": "Against 1:100: clog and toe as one wedge on the foot, hand merged into the forearm, the two hem bells into one flared hip block on the pelvis, waist into the chest wedge, bob and fringe into one hair helmet above the eye line; every colour is printed solid; head, forearms and clogs keep a key line because they are cream on cream paper and carry the stride.", "de": "Gegenüber 1:100: Clog und Spitze als ein Keil am Fuss, Hand im Unterarm aufgegangen, die zwei Saumglocken in einem ausgestellten Hüftblock am Becken, Taille im Brustkeil, Bob und Pony in einem Haarhelm über der Augenlinie; jede Farbe ist im Vollton gedruckt; Kopf, Unterarme und Clogs behalten eine Konturlinie, weil sie cremefarben auf cremefarbenem Papier sind und den Schritt tragen."},
            "omitted": {"en": "Against 1:100: eyes, V-neck and the key lines of the sleeves.", "de": "Gegenüber 1:100: Augen, V-Ausschnitt und die Konturlinien der Ärmel."},
        }
    )


def s500():
    b.sheet(500)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.089
        b.turned(f"thigh-{side}", f"thigh-{side}", [(-0.07, 0), (0.0, 0.084), (0.435, 0.062), (0.435, 0)], "brown-black", "scrub-trouser", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", [(-0.05, 0), (0.0, 0.062), (0.4, 0.042), (0.4, 0)], "brown-black", "scrub-trouser", (1.1 + d, 1.1, 1.4))
        b.loft(f"clog-{side}", f"foot-{side}", "along", [(-0.06, 0.048, 0.048, 0.04, 3), (0.06, 0.048, 0.048, 0.052, 4), (0.2345, 0.03, 0.03, 0.04, 3)], "brown-black", "clog-eva", (1.2 + d, 2.5, 1), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", [(-0.05, 0), (0.0, 0.062), (0.33, 0.05), (0.33, 0)], "teal-flat", "scrub-twill", (0.5 if far else 6, 5, 5))
        b.turned(f"forearm-{side}", f"forearm-{side}", [(-0.03, 0), (0.0, 0.046), (0.36, 0.04), (0.405, 0)], "cream", "skin", (0.51 if far else 6.1, 5.5, 5.1), role="detail")
    b.loft("hips", "pelvis", "upright", [(0.77, -0.004, 0.13, 0.2, 4), (1.0, -0.004, 0.108, 0.146, 4)], "teal-flat", "scrub-twill", (3, 2, 3))
    b.loft("torso", "torso", "upright", [(0.98, 0.0, 0.105, 0.14, 3.5), (1.45, -0.006, 0.137, 0.204, 3.5), (1.55, -0.008, 0.075, 0.12, 3.5)], "teal-flat", "scrub-twill", 4)
    b.turned("head", "head", [(-0.15, 0), (-0.15, 0.05), (-0.04, 0.075), (0.04, 0.097), (0.146, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.78)
    b.loft("hair", "head", "upright", [(1.72, -0.008, 0.094, 0.086, 2.5), (1.8056, -0.002, 0.055, 0.055, 2.5)], "burnt-orange-flat", "hair", (5.1, 6.4, 7.1))
    b.close(
        {
            "essence": {"en": "A pictogram of the striding nurse, 3.6 mm tall: a teal wedge flaring over the hips, brown-black legs and shoe wedges, cream forearm sticks, a cream head under burnt-orange hair.", "de": "Die ausschreitende Pflegerin als Piktogramm, 3,6 mm hoch: petrolfarbener, über der Hüfte ausgestellter Keil, braunschwarze Beine und Schuhkeile, cremefarbene Unterarmstäbe, cremefarbener Kopf unter gebranntorangem Haar.", },
            "proportions": {"en": "Stature and joints as 1:50; limbs are drawn at least 80 mm thick so they print (shank 84 mm at the ankle, forearm 80 mm at the wrist, sleeve 100 mm), thickened towards the body; the forearm runs on as the hand, 0.41 m from the elbow.", "de": "Körperhöhe und Gelenke wie 1:50; die Glieder sind mindestens 80 mm dick gezeichnet, damit sie drucken (Unterschenkel 84 mm am Knöchel, Unterarm 80 mm am Handgelenk, Ärmel 100 mm), zum Körper hin verstärkt; der Unterarm läuft als Hand weiter, 0,41 m ab Ellbogen."},
            "simplified": {"en": "Against 1:200: sock merged into the shank; the clogs take the brown-black of the legs; three inks on cream, all solid. The bare forearms keep a key line besides the head, because unlined cream forearms would vanish on the paper.", "de": "Gegenüber 1:200: Socke im Unterschenkel aufgegangen; die Clogs nehmen das Braunschwarz der Beine an; drei Farben auf Creme, alle im Vollton. Die nackten Unterarme behalten neben dem Kopf eine Konturlinie, weil cremefarbene Unterarme ohne Linie auf dem Papier verschwänden."},
            "omitted": {"en": "Against 1:200: the mustard sock band (95 mm, below the 100 mm a pictogram can print) and the cream of the clogs.", "de": "Gegenüber 1:200: das senfgelbe Sockenband (95 mm, unter den 100 mm, die ein Piktogramm drucken kann) und das Creme der Clogs."},
        }
    )


s50()
s100()
s200()
s500()
b.write({"en": "Drawn as a ward nurse of a mid-century hospital recruitment poster in four spot inks on cream: teal wedge tunic with flared hem, brown-black trousers, mustard socks and fob watch, cream clogs and forearms, burnt-orange bob; one figure for the drawing and the body at every scale.", "de": "Als Stationspflegerin eines Spital-Werbeplakats der Jahrhundertmitte in vier Schmuckfarben auf Creme gezeichnet: petrolfarbener Keilkasack mit ausgestelltem Saum, braunschwarze Hosen, senfgelbe Socken und Schwesternuhr, cremefarbene Clogs und Unterarme, gebranntoranger Bob; eine Figur für Zeichnung und Körper in jedem Maßstab."})
