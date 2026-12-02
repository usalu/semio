"""🏀 Retro basketball player: the hand-set drawing and body of `👤️humans/basketball-player` at 1:50, 1:100, 1:200 and 1:500.

Every number is set by hand for this figure (rest-pose model metres: x ahead, y up from the hip joints, z left; the
soles rest at y -1.046, the ball at x 0.35, y 0.119, z -0.4), one function per scale.
Run: python3 basketball-player.py (needs `🗑️generated/retro/b/study-basketball-player.json` of `retro-b-study.ts`).
"""
from retro_b_board import E, F, P, Board, arc, taper

b = Board("basketball-player", "👤️humans/basketball-player")
SIDES = (("l", 1, True), ("r", -1, False))
BALL = (0.35, 0.119, -0.4)


def s50():
    b.sheet(50)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.098
        b.turned(f"thigh-{side}", f"thigh-{side}", taper(0.484, 0.086, 0.058), "cream", "skin", (1 + d, 1, 1.6), role="detail")
        b.turned(f"shorts-leg-{side}", f"thigh-{side}", [(-0.03, 0), (-0.03, 0.098), (0.3, 0.108), (0.3, 0)], "teal", "nylon-clothing", (1.02 + d, 1.02, 1.7))
        b.turned(f"shank-{side}", f"shank-{side}", taper(0.4, 0.058, 0.04), "cream", "skin", (1.1 + d, 1.1, 1.4), role="detail")
        b.turned(f"sock-{side}", f"shank-{side}", [(0.37, 0), (0.37, 0.044), (0.468, 0.044), (0.468, 0)], "mustard-flat", "cotton-clothing", (1.15 + d, 1.15, 1.45))
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(-0.082, -1.0, 0.046, 0.03, 3), (-0.05, -0.996, 0.05, 0.045, 4), (0.03, -0.998, 0.048, 0.056, 4), (0.1, -1.008, 0.038, 0.056, 4), (0.152, -1.016, 0.03, 0.054, 4)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 1), side=z)
        b.loft(f"shoe-tip-{side}", f"toe-{side}", "along", [(0.146, -1.016, 0.03, 0.054, 4), (0.21, -1.026, 0.02, 0.04, 3), (0.246, -1.036, 0.01, 0.015, 2)], "brown-black", "leather-shoe", (1.21 + d, 2.6, 1.01), side=z)
        b.turned(f"upper-arm-{side}", f"upper-arm-{side}", taper(0.35, 0.056, 0.042), "cream", "skin", (0.5 if far else 6, 5, 5), role="detail")
        b.turned(f"cap-sleeve-{side}", f"upper-arm-{side}", [(-0.062, 0), (-0.035, 0.048), (0.0, 0.064), (0.09, 0.06), (0.09, 0)], "teal", "nylon-clothing", (0.52 if far else 6.05, 5.05, 5.05), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", taper(0.292, 0.042, 0.03), "cream", "skin", (0.51 if far else 6.1, 7, 5.1), role="detail")
        b.turned(f"hand-{side}", f"hand-{side}", [(-0.025, 0), (-0.025, 0.022), (0.0, 0.026), (0.06, 0.038), (0.13, 0.03), (0.17, 0.014), (0.18, 0)], "cream", "skin", (0.49 if far else 6.2, 7.2, 5.2), role="detail", flat=0.55)
        b.loft(f"eye-{side}", "head", "own", [(0.027, -0.088, 0.002, 0.003, 2), (0.04, -0.091, 0.006, 0.009, 2), (0.053, -0.088, 0.002, 0.003, 2)], "brown-black", "hair", (5.2, 6.3, 6.8), role="detail", side=s * 0.032)
        b.loft(f"ear-{side}", "head", "own", [(0.0, 0.004, 0.012, 0.004, 2), (0.026, 0.008, 0.017, 0.007, 2), (0.052, 0.004, 0.01, 0.004, 2)], "cream", "skin", (5.02 if not far else 4.9, 5.9, 6.9), role="detail", side=s * 0.084)
    b.loft("shorts", "pelvis", "upright", [(-0.13, -0.015, 0.125, 0.19, 4), (0.0, -0.015, 0.125, 0.186, 4), (0.1, -0.02, 0.112, 0.15, 4)], "teal", "nylon-clothing", (3, 2, 3))
    b.loft("waistband", "pelvis", "upright", [(0.095, -0.02, 0.114, 0.152, 4), (0.14, -0.02, 0.108, 0.14, 4)], "mustard-flat", "nylon-clothing", (3.1, 2.1, 2.9))
    b.loft("waist", "torso", "upright", [(0.1, -0.025, 0.1, 0.13, 3.5), (0.33, -0.02, 0.108, 0.146, 3.5)], "teal", "nylon-clothing", (3.5, 3, 3.5))
    b.loft("chest", "chest", "upright", [(0.3, -0.02, 0.105, 0.14, 3.5), (0.5, -0.01, 0.135, 0.2, 3.5), (0.6, -0.005, 0.13, 0.205, 3.5), (0.645, -0.01, 0.1, 0.18, 3.5), (0.668, -0.02, 0.06, 0.1, 3)], "teal", "nylon-clothing", 4)
    b.loft("hoop", "chest", "upright", [(0.44, -0.013, 0.129, 0.186, 3.5), (0.48, -0.011, 0.136, 0.198, 3.5)], "mustard-flat", "nylon-clothing", (4.1, 4.1, 3.9))
    b.turned("neck", "neck", [(-0.04, 0), (-0.04, 0.055), (0.12, 0.05), (0.12, 0)], "cream", "skin", (3.8, 3.5, 4.5), role="detail")
    b.turned("head", "head", [(-0.09, 0), (-0.078, 0.05), (-0.04, 0.084), (0.03, 0.1), (0.09, 0.09), (0.135, 0.06), (0.158, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.83)
    b.loft("nose", "head", "own", [(0.036, -0.096, 0.003, 0.003, 3), (0.012, -0.105, 0.012, 0.008, 3), (0.0, -0.107, 0.015, 0.01, 3)], "cream", "skin", (5.05, 6.2, 7.05), role="detail")
    b.loft("mouth", "head", "own", [(-0.046, -0.084, 0.004, 0.02, 2), (-0.038, -0.086, 0.004, 0.023, 2)], "brown-black", "skin", (5.2, 6.3, 6.8), role="detail")
    b.loft("headband", "head", "upright", [(0.845, -0.054, 0.1, 0.09, 2.5), (0.875, -0.054, 0.1, 0.09, 2.5)], "mustard-flat", "nylon-clothing", (5.25, 6.4, 7.1))
    b.loft("hair", "head", "upright", [(0.79, -0.112, 0.04, 0.066, 2.5), (0.84, -0.098, 0.056, 0.086, 3), (0.9, -0.09, 0.064, 0.088, 3)], "brown-black", "hair", (5.3, 5.9, 7.15))
    b.loft("hair-top", "head", "upright", [(0.868, -0.06, 0.092, 0.086, 3), (0.92, -0.058, 0.094, 0.088, 3.5), (0.946, -0.058, 0.085, 0.08, 4)], "brown-black", "hair", (5.3, 6.45, 7.2))
    b.turned("ball", "ball", arc(0, 0, 0.119, 0.119, 180, 0, n=14), "burnt-orange", "ball-composite", (7, 8, 4.9))
    x, y, z = BALL
    for view, (cx, cy) in ((E, (x, y)), (F, (z, y)), (P, (x, z))):
        b.poly(view, "seam-a", "ball", [(cx - 0.119, cy), (cx + 0.119, cy)], "brown-black", 9, closed=False, role="detail", pen=0.13)
        b.poly(view, "seam-b", "ball", arc(cx - 0.165, cy, 0.14, 0.14, -45, 45, n=8), "brown-black", 9, closed=False, role="detail", pen=0.13)
        b.poly(view, "seam-c", "ball", arc(cx + 0.165, cy, 0.14, 0.14, 135, 225, n=8), "brown-black", 9, closed=False, role="detail", pen=0.13)
    b.ball("seam-a", "ball", BALL, (0.1205, 0.005, 0.1205), "brown-black", "ball-composite", role="detail")
    b.ball("seam-b", "ball", BALL, (0.005, 0.1205, 0.1205), "brown-black", "ball-composite", role="detail")
    b.ball("seam-c", "ball", BALL, (0.1205, 0.1205, 0.005), "brown-black", "ball-composite", role="detail")
    b.close(
        {
            "essence": {"en": "A varsity player from a mid-century sports programme: a teal inverted-wedge jersey with a mustard chest hoop over flared teal shorts, bare cream limbs turned like table legs, mustard socks in pointed brown-black boots, an egg head with a mustard headband under a flat-top crew cut, and a burnt-orange ball with brown-black seams.", "de": "Ein Collegespieler aus einem Sportprogramm der Jahrhundertmitte: petrolfarbenes Keiltrikot mit senfgelbem Brustring über ausgestellten petrolfarbenen Shorts, nackte cremefarbene Glieder wie gedrechselte Tischbeine, senfgelbe Socken in spitzen braunschwarzen Stiefeln, Eierkopf mit senfgelbem Stirnband unter flachem Bürstenschnitt und ein gebranntoranger Ball mit braunschwarzen Nähten."},
            "proportions": {"en": "Stature 1.85 m, joints and limb lengths of the rig; shoulders 0.41 m, waist 0.26 m; every limb tapers by about a third from joint to joint; the ball is 238 mm across as measured.", "de": "Körperhöhe 1,85 m, Gelenke und Gliederlängen des Rigs; Schultern 0,41 m, Taille 0,26 m; jedes Glied verjüngt sich von Gelenk zu Gelenk um etwa ein Drittel; der Ball misst wie gemessen 238 mm."},
            "simplified": {"en": "Every limb segment is one lathe-turned taper, the hand one flat mitten, the head a turned egg; jersey, waist, shorts, hair and boots are boxy bodies, so the three views and the body are one figure in every pose; the face is two eye lozenges, a nose wedge and a mouth bar; the seams are a line and two arcs per view and three thin discs in the round.", "de": "Jedes Gliedsegment ist ein gedrechselter Kegel, die Hand ein flacher Fäustling, der Kopf ein gedrechseltes Ei; Trikot, Taille, Shorts, Haar und Stiefel sind kantige Körper, sodass die drei Ansichten und der Körper in jeder Pose eine Figur sind; das Gesicht besteht aus zwei Augenrauten, Nasenkeil und Mundbalken; die Nähte sind je Ansicht eine Linie und zwei Bögen und als Körper drei dünne Scheiben."},
            "omitted": {"en": "Fingers, thumbs, kneecaps, collar trim, laces, soles and the player's number.", "de": "Finger, Daumen, Kniescheiben, Kragenborte, Schnürsenkel, Sohlen und die Rückennummer."},
        }
    )


def s100():
    b.sheet(100)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.098
        b.turned(f"thigh-{side}", f"thigh-{side}", taper(0.484, 0.086, 0.058, n=3), "cream", "skin", (1 + d, 1, 1.6), role="detail")
        b.turned(f"shorts-leg-{side}", f"thigh-{side}", [(-0.03, 0), (-0.03, 0.098), (0.3, 0.108), (0.3, 0)], "teal-flat", "nylon-clothing", (1.02 + d, 1.02, 1.7))
        b.turned(f"shank-{side}", f"shank-{side}", taper(0.4, 0.058, 0.04, n=3), "cream", "skin", (1.1 + d, 1.1, 1.4), role="detail")
        b.turned(f"sock-{side}", f"shank-{side}", [(0.36, 0), (0.36, 0.045), (0.468, 0.045), (0.468, 0)], "mustard-flat", "cotton-clothing", (1.15 + d, 1.15, 1.45))
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(-0.082, -1.0, 0.046, 0.032, 3), (-0.03, -0.996, 0.05, 0.05, 4), (0.06, -1.002, 0.044, 0.056, 4), (0.152, -1.016, 0.03, 0.054, 4)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 1), side=z)
        b.loft(f"shoe-tip-{side}", f"toe-{side}", "along", [(0.146, -1.016, 0.03, 0.054, 4), (0.246, -1.032, 0.014, 0.02, 3)], "brown-black", "leather-shoe", (1.21 + d, 2.6, 1.01), side=z)
        b.turned(f"upper-arm-{side}", f"upper-arm-{side}", [(-0.062, 0), (-0.035, 0.05), (0.0, 0.06), (0.35, 0.043), (0.35, 0)], "cream", "skin", (0.5 if far else 6, 5, 5), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", taper(0.292, 0.043, 0.031, n=3), "cream", "skin", (0.51 if far else 6.1, 7, 5.1), role="detail")
        b.turned(f"hand-{side}", f"hand-{side}", [(-0.025, 0), (-0.025, 0.024), (0.06, 0.038), (0.135, 0.03), (0.18, 0)], "cream", "skin", (0.49 if far else 6.2, 7.2, 5.2), role="detail", flat=0.6)
        b.loft(f"eye-{side}", "head", "own", [(0.025, -0.086, 0.003, 0.004, 2), (0.04, -0.09, 0.007, 0.012, 2), (0.055, -0.086, 0.003, 0.004, 2)], "brown-black", "hair", (5.2, 6.3, 6.8), role="detail", side=s * 0.034)
    b.loft("shorts", "pelvis", "upright", [(-0.13, -0.015, 0.125, 0.19, 4), (0.0, -0.015, 0.125, 0.186, 4), (0.14, -0.02, 0.108, 0.14, 4)], "teal", "nylon-clothing", (3, 2, 3))
    b.loft("waist", "torso", "upright", [(0.1, -0.025, 0.1, 0.13, 3.5), (0.33, -0.02, 0.108, 0.146, 3.5)], "teal", "nylon-clothing", (3.5, 3, 3.5))
    b.loft("chest", "chest", "upright", [(0.3, -0.02, 0.105, 0.14, 3.5), (0.52, -0.008, 0.135, 0.202, 3.5), (0.62, -0.006, 0.124, 0.2, 3.5), (0.668, -0.02, 0.07, 0.12, 3)], "teal", "nylon-clothing", 4)
    b.loft("hoop", "chest", "upright", [(0.44, -0.014, 0.129, 0.182, 3.5), (0.485, -0.011, 0.136, 0.196, 3.5)], "mustard-flat", "nylon-clothing", (4.1, 4.1, 3.9))
    b.turned("head", "head", [(-0.13, 0), (-0.13, 0.05), (-0.07, 0.06), (-0.04, 0.084), (0.03, 0.1), (0.1, 0.086), (0.158, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.83)
    b.loft("headband", "head", "upright", [(0.843, -0.054, 0.101, 0.091, 2.5), (0.877, -0.054, 0.101, 0.091, 2.5)], "mustard-flat", "nylon-clothing", (5.25, 6.4, 7.1))
    b.loft("hair", "head", "upright", [(0.79, -0.112, 0.04, 0.066, 2.5), (0.9, -0.09, 0.064, 0.088, 3)], "brown-black", "hair", (5.3, 5.9, 7.15))
    b.loft("hair-top", "head", "upright", [(0.868, -0.06, 0.092, 0.086, 3), (0.946, -0.058, 0.088, 0.082, 4)], "brown-black", "hair", (5.3, 6.45, 7.2))
    b.turned("ball", "ball", arc(0, 0, 0.119, 0.119, 180, 0, n=10), "burnt-orange", "ball-composite", (7, 8, 4.9))
    x, y, z = BALL
    for view, (cx, cy) in ((E, (x, y)), (F, (z, y)), (P, (x, z))):
        b.poly(view, "seam-a", "ball", [(cx - 0.119, cy), (cx + 0.119, cy)], "brown-black", 9, closed=False, role="detail", pen=0.1)
    b.ball("seam-a", "ball", BALL, (0.121, 0.008, 0.121), "brown-black", "ball-composite", role="detail")
    b.close(
        {
            "essence": {"en": "The varsity player of 1:50 with a coarser cut: teal wedge jersey with the mustard chest hoop, flared teal shorts, bare cream tapers, mustard socks, pointed brown-black boots, egg head with mustard headband and flat crew cut, burnt-orange ball with one seam.", "de": "Der Collegespieler von 1:50 mit gröberem Schnitt: petrolfarbenes Keiltrikot mit senfgelbem Brustring, ausgestellte petrolfarbene Shorts, nackte cremefarbene Kegel, senfgelbe Socken, spitze braunschwarze Stiefel, Eierkopf mit senfgelbem Stirnband und flachem Bürstenschnitt, gebranntoranger Ball mit einer Naht."},
            "proportions": {"en": "Stature, joints and limb lengths as 1:50; the same tapers with fewer turning points; the eye lozenges are enlarged to 24 by 30 mm so they print.", "de": "Körperhöhe, Gelenke und Gliederlängen wie 1:50; dieselben Kegel mit weniger Drehpunkten; die Augenrauten sind auf 24 mal 30 mm vergrössert, damit sie drucken."},
            "simplified": {"en": "Against 1:50: nose merged into the egg of the head, neck into the head, cap sleeve into the shoulder end of the upper arm, waistband into the shorts, three seams into one; the shorts legs are printed solid without halftone.", "de": "Gegenüber 1:50: Nase im Ei des Kopfes aufgegangen, Hals im Kopf, Ärmelkappe im Schulterende des Oberarms, Bund in den Shorts, drei Nähte in einer; die Hosenbeine sind ohne Raster im Vollton gedruckt."},
            "omitted": {"en": "Against 1:50: mouth, ears and two of the seams; as before fingers, kneecaps, laces and the number.", "de": "Gegenüber 1:50: Mund, Ohren und zwei der Nähte; wie zuvor Finger, Kniescheiben, Schnürsenkel und die Nummer."},
        }
    )


def s200():
    b.sheet(200)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.098
        b.turned(f"thigh-{side}", f"thigh-{side}", [(-0.03, 0), (-0.03, 0.098), (0.44, 0.104), (0.44, 0)], "teal-flat", "nylon-clothing", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", [(-0.06, 0), (0.0, 0.06), (0.47, 0.042), (0.47, 0)], "cream", "skin", (1.1 + d, 1.1, 1.4), role="detail")
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(-0.082, -1.0, 0.046, 0.034, 3), (0.0, -0.996, 0.05, 0.054, 4), (0.14, -1.014, 0.032, 0.054, 4), (0.246, -1.03, 0.016, 0.024, 3)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 1), side=z)
        b.turned(f"upper-arm-{side}", f"upper-arm-{side}", [(-0.06, 0), (0.0, 0.06), (0.35, 0.044), (0.35, 0)], "cream", "skin", (0.5 if far else 6, 5, 5), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", [(-0.04, 0), (0.0, 0.044), (0.292, 0.032), (0.292, 0)], "cream", "skin", (0.51 if far else 6.1, 7, 5.1), role="detail")
        b.turned(f"hand-{side}", f"hand-{side}", [(-0.02, 0), (-0.02, 0.028), (0.06, 0.038), (0.14, 0.03), (0.178, 0)], "cream", "skin", (0.49 if far else 6.2, 7.2, 5.2), role="detail", flat=0.7)
    b.loft("shorts", "pelvis", "upright", [(-0.13, -0.015, 0.125, 0.19, 4), (0.14, -0.02, 0.11, 0.146, 4)], "teal-flat", "nylon-clothing", (3, 2, 3))
    b.loft("waist", "torso", "upright", [(0.1, -0.025, 0.1, 0.13, 3.5), (0.33, -0.02, 0.108, 0.146, 3.5)], "teal-flat", "nylon-clothing", (3.5, 3, 3.5))
    b.loft("chest", "chest", "upright", [(0.3, -0.02, 0.105, 0.14, 3.5), (0.58, -0.006, 0.134, 0.204, 3.5), (0.668, -0.02, 0.08, 0.13, 3.5)], "teal-flat", "nylon-clothing", 4)
    b.loft("hoop", "chest", "upright", [(0.435, -0.014, 0.128, 0.182, 3.5), (0.49, -0.011, 0.136, 0.198, 3.5)], "mustard-flat", "nylon-clothing", (4.1, 4.1, 3.9))
    b.turned("head", "head", [(-0.13, 0), (-0.13, 0.05), (-0.05, 0.075), (0.03, 0.1), (0.1, 0.086), (0.158, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.83)
    b.loft("hair", "head", "upright", [(0.85, -0.058, 0.098, 0.09, 3), (0.946, -0.058, 0.09, 0.084, 4)], "brown-black", "hair", (5.3, 6.45, 7.2))
    b.turned("ball", "ball", arc(0, 0, 0.119, 0.119, 180, 0, n=8), "burnt-orange-flat", "ball-composite", (7, 8, 4.9))
    b.close(
        {
            "essence": {"en": "A stencil of the player: teal wedge jersey with the mustard chest hoop as the one accent, long flared teal shorts, cream tapers for shanks and arms, brown-black boot wedges and crew cut, cream egg head, burnt-orange ball.", "de": "Der Spieler als Schablone: petrolfarbenes Keiltrikot mit dem senfgelben Brustring als einzigem Akzent, lange ausgestellte petrolfarbene Shorts, cremefarbene Kegel für Unterschenkel und Arme, braunschwarze Stiefelkeile und Bürstenschnitt, cremefarbener Eierkopf, gebranntoranger Ball."},
            "proportions": {"en": "Stature and joints as 1:50; one taper per limb bone with a pointed joint end; the chest hoop is widened to 55 mm so it prints; nothing is thinner than 64 mm (forearm at the wrist), so no carrier needed thickening.", "de": "Körperhöhe und Gelenke wie 1:50; ein Kegel je Gliedknochen mit spitzem Gelenkende; der Brustring ist auf 55 mm verbreitert, damit er druckt; nichts ist dünner als 64 mm (Unterarm am Handgelenk), kein Träger musste verstärkt werden."},
            "simplified": {"en": "Against 1:100: the shorts leg is the whole thigh down to the knee, sock merged into the shank, boot and toe into one wedge on the foot, headband into the crew cut; every colour is printed solid; the bare limbs keep their key line because they carry the figure.", "de": "Gegenüber 1:100: das Hosenbein ist der ganze Oberschenkel bis zum Knie, Socke im Unterschenkel aufgegangen, Stiefel und Spitze als ein Keil am Fuss, Stirnband im Bürstenschnitt; jede Farbe ist im Vollton gedruckt; die nackten Glieder behalten ihre Konturlinie, weil sie die Figur tragen."},
            "omitted": {"en": "Against 1:100: eyes, the seam of the ball, mustard socks and headband.", "de": "Gegenüber 1:100: Augen, die Naht des Balls, senfgelbe Socken und Stirnband."},
        }
    )


def s500():
    b.sheet(500)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.098
        b.turned(f"thigh-{side}", f"thigh-{side}", [(-0.03, 0), (-0.03, 0.098), (0.44, 0.104), (0.44, 0)], "teal-flat", "nylon-clothing", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", [(-0.06, 0), (0.0, 0.06), (0.47, 0.044), (0.47, 0)], "cream", "skin", (1.1 + d, 1.1, 1.4), role="detail")
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(-0.082, -1.0, 0.046, 0.04, 3), (0.06, -1.0, 0.046, 0.054, 4), (0.246, -1.022, 0.024, 0.04, 3)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 1), side=z)
        b.turned(f"upper-arm-{side}", f"upper-arm-{side}", [(-0.06, 0), (0.0, 0.06), (0.35, 0.046), (0.35, 0)], "cream", "skin", (0.5 if far else 6, 5, 5), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", [(-0.04, 0), (0.0, 0.046), (0.4, 0.04), (0.45, 0)], "cream", "skin", (0.51 if far else 6.1, 7, 5.1), role="detail")
    b.loft("shorts", "pelvis", "upright", [(-0.13, -0.015, 0.125, 0.19, 4), (0.14, -0.02, 0.11, 0.146, 4)], "teal-flat", "nylon-clothing", (3, 2, 3))
    b.loft("chest", "chest", "upright", [(0.12, -0.03, 0.1, 0.13, 3.5), (0.58, -0.006, 0.136, 0.204, 3.5), (0.668, -0.02, 0.08, 0.13, 3.5)], "teal-flat", "nylon-clothing", 4)
    b.turned("head", "head", [(-0.13, 0), (-0.13, 0.055), (-0.04, 0.08), (0.04, 0.1), (0.158, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.83)
    b.loft("hair", "head", "upright", [(0.85, -0.058, 0.098, 0.09, 3), (0.946, -0.058, 0.09, 0.084, 4)], "brown-black", "hair", (5.3, 6.45, 7.2))
    b.turned("ball", "ball", arc(0, 0, 0.119, 0.119, 180, 0, n=6), "burnt-orange-flat", "ball-composite", (7, 8, 4.9))
    b.close(
        {
            "essence": {"en": "A pictogram of the player, 3.7 mm tall: a teal wedge on long teal shorts, cream sticks for shanks and arms, brown-black boot wedges and hair, a cream head and the burnt-orange ball.", "de": "Der Spieler als Piktogramm, 3,7 mm hoch: petrolfarbener Keil auf langen petrolfarbenen Shorts, cremefarbene Stäbe für Unterschenkel und Arme, braunschwarze Stiefelkeile und Haare, cremefarbener Kopf und der gebranntorange Ball."},
            "proportions": {"en": "Stature and joints as 1:50; limbs are drawn at least 80 mm thick so they print (shank 88 mm at the ankle, forearm 80 mm at the wrist, upper arm 92 mm), thickened towards the body; the forearm runs on as the hand, 0.45 m from the elbow; the ball keeps its 238 mm.", "de": "Körperhöhe und Gelenke wie 1:50; die Glieder sind mindestens 80 mm dick gezeichnet, damit sie drucken (Unterschenkel 88 mm am Knöchel, Unterarm 80 mm am Handgelenk, Oberarm 92 mm), zum Körper hin verstärkt; der Unterarm läuft als Hand weiter, 0,45 m ab Ellbogen; der Ball behält seine 238 mm."},
            "simplified": {"en": "Against 1:200: waist merged into the wedge of the chest, hand into the forearm; three inks on cream, all solid. The bare limbs keep a key line besides the head, because unlined cream limbs would vanish on the paper.", "de": "Gegenüber 1:200: Taille im Keil der Brust aufgegangen, Hand im Unterarm; drei Farben auf Creme, alle im Vollton. Die nackten Glieder behalten neben dem Kopf eine Konturlinie, weil cremefarbene Glieder ohne Linie auf dem Papier verschwänden."},
            "omitted": {"en": "Against 1:200: the mustard chest hoop (55 mm, below the 100 mm a pictogram can print), so no mustard remains.", "de": "Gegenüber 1:200: der senfgelbe Brustring (55 mm, unter den 100 mm, die ein Piktogramm drucken kann), damit bleibt kein Senfgelb."},
        }
    )


s50()
s100()
s200()
s500()
b.write({"en": "Drawn as a varsity player of a mid-century sports programme in four spot inks on cream: teal wedge jersey and flared shorts, mustard hoop, headband and socks, brown-black boots and crew cut, bare cream tapers, burnt-orange ball; one figure for the drawing and the body at every scale.", "de": "Als Collegespieler eines Sportprogramms der Jahrhundertmitte in vier Schmuckfarben auf Creme gezeichnet: petrolfarbenes Keiltrikot und ausgestellte Shorts, senfgelber Ring, Stirnband und Socken, braunschwarze Stiefel und Bürstenschnitt, nackte cremefarbene Kegel, gebranntoranger Ball; eine Figur für Zeichnung und Körper in jedem Maßstab."})
