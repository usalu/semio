"""☕ Retro barista: the hand-set drawing and body of `👤️humans/barista` at 1:50, 1:100, 1:200 and 1:500.

Every number is set by hand for this figure (rest-pose model metres: x ahead, y up, z left), one function per scale.
Run: python3 barista.py (needs `🗑️generated/retro/b/study-barista.json` of `retro-b-study.ts`).
"""
from retro_b_board import Board, taper

b = Board("barista", "👤️humans/barista")
SIDES = (("l", 1, True), ("r", -1, False))


def s50():
    b.sheet(50)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.086
        b.turned(f"thigh-{side}", f"thigh-{side}", taper(0.4157, 0.078, 0.052), "brown-black", "denim", 1 + d)
        b.turned(f"shank-{side}", f"shank-{side}", taper(0.362, 0.052, 0.032), "brown-black", "denim", 1.1 + d)
        b.turned(f"sock-{side}", f"shank-{side}", [(0.35, 0), (0.35, 0.027), (0.412, 0.027), (0.412, 0)], "mustard-flat", "cotton-sock", 1.05 + d)
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(-0.062, 0.042, 0.042, 0.024, 3), (-0.048, 0.048, 0.048, 0.034, 4), (0.0, 0.048, 0.048, 0.043, 4), (0.05, 0.042, 0.042, 0.043, 4), (0.1, 0.03, 0.03, 0.042, 4), (0.152, 0.019, 0.019, 0.04, 4)], "brown-black", "canvas-sneaker", (1.2 + d, 2.5, 1), side=z)
        b.loft(f"shoe-tip-{side}", f"toe-{side}", "along", [(0.146, 0.019, 0.019, 0.04, 4), (0.19, 0.011, 0.011, 0.022, 3), (0.214, 0.004, 0.004, 0.005, 2)], "brown-black", "canvas-sneaker", (1.21 + d, 2.6, 1.01), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", taper(0.3154, 0.05, 0.038), "teal", "cotton-jersey", (0.5 if far else 6, 5, 5), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", taper(0.2485, 0.038, 0.027), "teal", "cotton-jersey", (0.51 if far else 6.1, 7, 5.1), role="detail")
        b.turned(f"hand-{side}", f"hand-{side}", [(-0.025, 0), (-0.025, 0.019), (0.0, 0.023), (0.05, 0.033), (0.11, 0.028), (0.148, 0.013), (0.156, 0)], "cream", "skin", (0.49 if far else 6.2, 7.2, 5.2), role="detail", flat=0.5)
        b.loft(f"eye-{side}", "head", "own", [(0.045, -0.082, 0.002, 0.003, 2), (0.058, -0.084, 0.006, 0.008, 2), (0.071, -0.081, 0.002, 0.003, 2)], "brown-black", "hair", (5.2, 6.3, 6.8), role="detail", side=s * 0.03)
        b.loft(f"cheek-{side}", "head", "own", [(0.002, -0.058, 0.003, 0.004, 2), (0.014, -0.066, 0.006, 0.012, 2), (0.026, -0.062, 0.003, 0.004, 2)], "burnt-orange-flat", "skin", (5.15, 6.15, 6.7), role="texture", side=s * 0.047)
        b.poly("front", f"strap-{side}", "torso", [(s * 0.074, 1.378), (s * 0.05, 1.47)], "brown-black", 4.55, closed=False, role="detail", pen=0.13)
        b.rod(f"strap-{side}", "torso", (0.106, 1.378, s * 0.074), (0.035, 1.478, s * 0.05), 0.006, 0.006, "brown-black", "waxed-canvas", role="detail")
    b.loft("hips", "pelvis", "upright", [(0.80, -0.008, 0.095, 0.166, 5), (0.90, -0.008, 0.094, 0.164, 5), (0.96, -0.008, 0.088, 0.14, 5), (0.992, -0.008, 0.082, 0.118, 5)], "brown-black", "denim", 3)
    b.loft("skirt", "pelvis", "upright", [(0.478, 0.05, 0.056, 0.176, 4), (0.74, 0.046, 0.055, 0.152, 4), (1.0, 0.04, 0.052, 0.124, 4)], "burnt-orange", "waxed-canvas", (3.5, 4.4, 3.2))
    b.loft("torso", "torso", "upright", [(0.97, -0.012, 0.08, 0.112, 3.5), (1.16, -0.011, 0.1, 0.148, 3.5), (1.36, -0.01, 0.118, 0.186, 3.5), (1.41, -0.01, 0.114, 0.19, 3.5), (1.455, -0.012, 0.09, 0.176, 3.5), (1.486, -0.014, 0.048, 0.078, 3)], "teal", "cotton-jersey", 4)
    b.loft("bib", "torso", "upright", [(0.985, 0.072, 0.012, 0.108, 5), (1.18, 0.092, 0.012, 0.106, 5), (1.345, 0.108, 0.012, 0.086, 5), (1.38, 0.106, 0.012, 0.08, 5)], "burnt-orange", "waxed-canvas", (4.2, 4.5, 4.1))
    b.loft("pocket", "pelvis", "upright", [(0.728, 0.105, 0.006, 0.012, 4), (0.752, 0.105, 0.006, 0.052, 4), (0.86, 0.103, 0.006, 0.062, 4)], "mustard-flat", "waxed-canvas", (3.6, 4.6, 3.3))
    b.turned("neck", "neck", [(-0.03, 0), (-0.03, 0.04), (0.13, 0.036), (0.13, 0)], "cream", "skin", (3.8, 3.5, 4.5), role="detail")
    b.turned("head", "head", [(-0.058, 0), (-0.05, 0.044), (-0.02, 0.078), (0.04, 0.092), (0.09, 0.08), (0.125, 0.05), (0.142, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.8)
    b.loft("nose", "head", "own", [(0.054, -0.089, 0.003, 0.003, 3), (0.034, -0.097, 0.011, 0.007, 3), (0.024, -0.099, 0.014, 0.009, 3)], "cream", "skin", (5.05, 6.2, 7.05), role="detail")
    b.loft("mouth", "head", "own", [(-0.021, -0.078, 0.004, 0.017, 2), (-0.013, -0.08, 0.004, 0.02, 2)], "brown-black", "skin", (5.2, 6.3, 6.8), role="detail")
    b.loft("hair", "head", "upright", [(1.575, -0.045, 0.035, 0.06, 2.5), (1.62, -0.035, 0.058, 0.08, 2.5), (1.68, -0.03, 0.062, 0.083, 2.5), (1.71, -0.02, 0.055, 0.07, 2.5)], "brown-black", "hair", (5.1, 5.9, 7.1), role="detail")
    b.loft("fringe", "head", "upright", [(1.652, 0.008, 0.093, 0.08, 2.5), (1.69, 0.0, 0.09, 0.08, 2.5), (1.718, 0.0, 0.07, 0.064, 2.5), (1.729, 0.0, 0.03, 0.03, 2)], "brown-black", "hair", (5.12, 6.4, 7.12), role="detail")
    b.turned("bun", "hair-bun", [(-0.004, 0), (0.0, 0.02), (0.014, 0.034), (0.035, 0.038), (0.056, 0.034), (0.068, 0.02), (0.072, 0)], "brown-black", "hair", (5.2, 5.8, 7.2), role="detail")
    b.turned("ribbon", "hair-bun", [(-0.008, 0), (-0.008, 0.026), (0.004, 0.026), (0.004, 0)], "mustard-flat", "hair", (5.3, 5.85, 7.3))
    b.turned("cup", "cup", [(0.0, 0), (0.0, 0.026), (0.012, 0.031), (0.066, 0.046), (0.066, 0)], "cream", "porcelain", (0.47, 7.5, 5.3), role="detail")
    b.turned("coffee", "cup", [(0.06, 0), (0.06, 0.039), (0.068, 0.039), (0.068, 0)], "brown-black", "porcelain", (0.48, 7.55, 5.35))
    b.loft("cup-handle", "cup", "own", [(0.022, 0.053, 0.012, 0.006, 4), (0.05, 0.057, 0.014, 0.006, 4)], "cream", "porcelain", (0.46, 7.45, 5.25), role="detail")
    b.turned("jug", "milk-jug", [(0.0, 0), (0.0, 0.045), (0.03, 0.047), (0.108, 0.034), (0.118, 0.038), (0.118, 0)], "mustard-flat", "stainless-steel", (6.3, 7.6, 5.4))
    b.loft("jug-spout", "milk-jug", "own", [(0.086, 0.034, 0.012, 0.012, 2), (0.118, 0.047, 0.01, 0.008, 2)], "mustard-flat", "stainless-steel", (6.31, 7.61, 5.41))
    b.loft("jug-handle", "milk-jug", "own", [(0.03, -0.056, 0.012, 0.007, 4), (0.095, -0.052, 0.012, 0.007, 4)], "brown-black", "stainless-steel", (6.29, 7.59, 5.39))
    b.close(
        {
            "essence": {"en": "A mid-century coffee-bar poster figure: a teal inverted-wedge top on brown-black cigarette legs with pointed flats, a burnt-orange apron of a trapezoid bib and a flared skirt with a mustard pocket, an egg head under a brown-black helmet of hair with a bun and a mustard ribbon, a mustard jug in the right mitten and a cream cup in the left.", "de": "Eine Kaffeebar-Plakatfigur der Jahrhundertmitte: petrolfarbenes Keiloberteil auf braunschwarzen Zigarettenbeinen mit spitzen Schuhen, gebranntorange Schürze aus Trapezlatz und ausgestelltem Rock mit senfgelber Tasche, Eierkopf unter braunschwarzem Haarhelm mit Knoten und senfgelbem Band, senfgelbes Kännchen im rechten Fäustling und cremefarbene Tasse im linken."},
            "proportions": {"en": "Stature 1.73 m, joints and limb lengths of the rig; shoulders 0.38 m, waist 0.22 m; every limb tapers by about a third from joint to joint; jug 118 mm high and 94 mm wide at the foot, cup 92 mm across, as measured.", "de": "Körperhöhe 1,73 m, Gelenke und Gliederlängen des Rigs; Schultern 0,38 m, Taille 0,22 m; jedes Glied verjüngt sich von Gelenk zu Gelenk um etwa ein Drittel; Kännchen 118 mm hoch und am Fuss 94 mm breit, Tasse 92 mm weit, wie gemessen."},
            "simplified": {"en": "Every limb segment is one lathe-turned taper, the hand one flat mitten, the head a turned egg; torso, hips, bib, skirt, hair and shoes are boxy or soft bodies, so the three views and the body are one figure in every pose; the face is two eye lozenges, two rouge dots, a nose wedge and a mouth bar.", "de": "Jedes Gliedsegment ist ein gedrechselter Kegel, die Hand ein flacher Fäustling, der Kopf ein gedrechseltes Ei; Oberteil, Hüfte, Latz, Rock, Haar und Schuhe sind kantige oder weiche Körper, sodass die drei Ansichten und der Körper in jeder Pose eine Figur sind; das Gesicht besteht aus zwei Augenrauten, zwei Rougepunkten, Nasenkeil und Mundbalken."},
            "omitted": {"en": "Fingers, ears, brows, drawstrings, laces, sleeve cuffs, kneecaps and the apron ties at the back.", "de": "Finger, Ohren, Brauen, Kordeln, Schnürsenkel, Ärmelbündchen, Kniescheiben und die Schürzenbänder im Rücken."},
        }
    )


def s100():
    b.sheet(100)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.086
        b.turned(f"thigh-{side}", f"thigh-{side}", taper(0.4157, 0.078, 0.053, n=3), "brown-black", "denim", 1 + d)
        b.turned(f"shank-{side}", f"shank-{side}", taper(0.36, 0.053, 0.034, n=3), "brown-black", "denim", 1.1 + d)
        b.turned(f"sock-{side}", f"shank-{side}", [(0.345, 0), (0.345, 0.029), (0.412, 0.029), (0.412, 0)], "mustard-flat", "cotton-sock", 1.05 + d)
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(-0.062, 0.042, 0.042, 0.026, 3), (-0.02, 0.048, 0.048, 0.042, 4), (0.06, 0.04, 0.04, 0.043, 4), (0.152, 0.02, 0.02, 0.04, 4)], "brown-black", "canvas-sneaker", (1.2 + d, 2.5, 1), side=z)
        b.loft(f"shoe-tip-{side}", f"toe-{side}", "along", [(0.146, 0.02, 0.02, 0.04, 4), (0.214, 0.008, 0.008, 0.012, 3)], "brown-black", "canvas-sneaker", (1.21 + d, 2.6, 1.01), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", taper(0.3154, 0.051, 0.039, n=3), "teal-flat", "cotton-jersey", (0.5 if far else 6, 5, 5), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", taper(0.2485, 0.039, 0.029, n=3), "teal-flat", "cotton-jersey", (0.51 if far else 6.1, 7, 5.1), role="detail")
        b.turned(f"hand-{side}", f"hand-{side}", [(-0.025, 0), (-0.025, 0.021), (0.05, 0.034), (0.115, 0.028), (0.156, 0)], "cream", "skin", (0.49 if far else 6.2, 7.2, 5.2), role="detail", flat=0.55)
        b.loft(f"eye-{side}", "head", "own", [(0.043, -0.08, 0.003, 0.004, 2), (0.058, -0.083, 0.007, 0.012, 2), (0.073, -0.079, 0.003, 0.004, 2)], "brown-black", "hair", (5.2, 6.3, 6.8), role="detail", side=s * 0.032)
    b.loft("hips", "pelvis", "upright", [(0.80, -0.008, 0.095, 0.166, 5), (0.92, -0.008, 0.093, 0.16, 5), (0.992, -0.008, 0.082, 0.118, 5)], "brown-black", "denim", 3)
    b.loft("skirt", "pelvis", "upright", [(0.478, 0.05, 0.056, 0.176, 4), (1.0, 0.04, 0.052, 0.124, 4)], "burnt-orange", "waxed-canvas", (3.5, 4.4, 3.2))
    b.loft("torso", "torso", "upright", [(0.97, -0.012, 0.08, 0.112, 3.5), (1.36, -0.01, 0.118, 0.186, 3.5), (1.42, -0.01, 0.112, 0.19, 3.5), (1.486, -0.014, 0.05, 0.08, 3)], "teal", "cotton-jersey", 4)
    b.loft("bib", "torso", "upright", [(0.985, 0.072, 0.014, 0.108, 5), (1.2, 0.094, 0.014, 0.104, 5), (1.38, 0.106, 0.014, 0.08, 5)], "burnt-orange-flat", "waxed-canvas", (4.2, 4.5, 4.1))
    b.loft("pocket", "pelvis", "upright", [(0.73, 0.105, 0.008, 0.045, 4), (0.86, 0.103, 0.008, 0.064, 4)], "mustard-flat", "waxed-canvas", (3.6, 4.6, 3.3))
    b.turned("neck", "neck", [(-0.03, 0), (-0.03, 0.04), (0.13, 0.037), (0.13, 0)], "cream", "skin", (3.8, 3.5, 4.5), role="detail")
    b.turned("head", "head", [(-0.058, 0), (-0.048, 0.048), (-0.015, 0.08), (0.045, 0.092), (0.1, 0.074), (0.142, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.8)
    b.loft("hair", "head", "upright", [(1.575, -0.045, 0.035, 0.06, 2.5), (1.63, -0.034, 0.06, 0.082, 2.5), (1.71, -0.02, 0.056, 0.07, 2.5)], "brown-black", "hair", (5.1, 5.9, 7.1), role="detail")
    b.loft("fringe", "head", "upright", [(1.652, 0.008, 0.093, 0.08, 2.5), (1.7, 0.0, 0.086, 0.076, 2.5), (1.729, 0.0, 0.034, 0.034, 2)], "brown-black", "hair", (5.12, 6.4, 7.12), role="detail")
    b.turned("bun", "hair-bun", [(-0.004, 0), (0.004, 0.026), (0.035, 0.038), (0.066, 0.026), (0.072, 0)], "brown-black", "hair", (5.2, 5.8, 7.2), role="detail")
    b.turned("cup", "cup", [(0.0, 0), (0.0, 0.028), (0.066, 0.046), (0.066, 0)], "cream", "porcelain", (0.47, 7.5, 5.3), role="detail")
    b.turned("jug", "milk-jug", [(0.0, 0), (0.0, 0.046), (0.03, 0.047), (0.118, 0.036), (0.118, 0)], "mustard-flat", "stainless-steel", (6.3, 7.6, 5.4))
    b.close(
        {
            "essence": {"en": "The poster figure of 1:50 with a coarser cut: teal wedge top, burnt-orange bib and flared skirt with the mustard pocket, brown-black tapered legs, egg head under the hair helmet with its bun, mustard jug and cream cup in the mittens.", "de": "Die Plakatfigur von 1:50 mit gröberem Schnitt: petrolfarbenes Keiloberteil, gebranntoranger Latz und ausgestellter Rock mit senfgelber Tasche, braunschwarze konische Beine, Eierkopf unter dem Haarhelm mit Knoten, senfgelbes Kännchen und cremefarbene Tasse in den Fäustlingen."},
            "proportions": {"en": "Stature, joints and limb lengths as 1:50; the same tapers with fewer turning points; the eye lozenges are enlarged to 24 by 30 mm so they print.", "de": "Körperhöhe, Gelenke und Gliederlängen wie 1:50; dieselben Kegel mit weniger Drehpunkten; die Augenrauten sind auf 24 mal 30 mm vergrössert, damit sie drucken."},
            "simplified": {"en": "Against 1:50: nose merged into the egg of the head, spout and handle merged into the jug, the handle and the coffee into the cup; sleeves, forearms and bib are printed solid without halftone; bodies have three or four sections.", "de": "Gegenüber 1:50: Nase im Ei des Kopfes aufgegangen, Ausguss und Henkel im Kännchen, Henkel und Kaffee in der Tasse; Ärmel, Unterarme und Latz sind ohne Raster im Vollton gedruckt; die Körper haben drei oder vier Schnitte."},
            "omitted": {"en": "Against 1:50: mouth, rouge dots, apron straps and the hair ribbon; as before fingers, ears, brows, laces and cuffs.", "de": "Gegenüber 1:50: Mund, Rougepunkte, Schürzenträger und Haarband; wie zuvor Finger, Ohren, Brauen, Schnürsenkel und Bündchen."},
        }
    )


def s200():
    b.sheet(200)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.086
        b.turned(f"thigh-{side}", f"thigh-{side}", [(-0.07, 0), (0.0, 0.08), (0.4157, 0.054), (0.4157, 0)], "brown-black", "denim", 1 + d)
        b.turned(f"shank-{side}", f"shank-{side}", [(-0.05, 0), (0.0, 0.054), (0.4, 0.036), (0.4, 0)], "brown-black", "denim", 1.1 + d)
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(-0.062, 0.04, 0.04, 0.03, 3), (0.0, 0.046, 0.046, 0.044, 4), (0.11, 0.03, 0.03, 0.043, 4), (0.214, 0.014, 0.014, 0.022, 3)], "brown-black", "canvas-sneaker", (1.2 + d, 2.5, 1), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", [(-0.045, 0), (0.0, 0.052), (0.3154, 0.04), (0.3154, 0)], "teal-flat", "cotton-jersey", (0.5 if far else 6, 5, 5))
        b.turned(f"forearm-{side}", f"forearm-{side}", [(-0.035, 0), (0.0, 0.04), (0.2485, 0.03), (0.2485, 0)], "teal-flat", "cotton-jersey", (0.51 if far else 6.1, 7, 5.1))
        b.turned(f"hand-{side}", f"hand-{side}", [(-0.02, 0), (-0.02, 0.026), (0.05, 0.034), (0.12, 0.028), (0.152, 0)], "cream", "skin", (0.49 if far else 6.2, 7.2, 5.2), flat=0.75)
    b.loft("hips", "pelvis", "upright", [(0.80, -0.008, 0.095, 0.166, 5), (0.992, -0.008, 0.084, 0.124, 5)], "brown-black", "denim", 3)
    b.loft("skirt", "pelvis", "upright", [(0.478, 0.05, 0.056, 0.176, 4), (1.0, 0.04, 0.052, 0.124, 4)], "burnt-orange-flat", "waxed-canvas", (3.5, 4.4, 3.2))
    b.loft("torso", "torso", "upright", [(0.97, -0.012, 0.08, 0.112, 3.5), (1.39, -0.01, 0.118, 0.19, 3.5), (1.486, -0.014, 0.06, 0.1, 3.5)], "teal-flat", "cotton-jersey", 4)
    b.loft("bib", "torso", "upright", [(0.985, 0.07, 0.018, 0.108, 5), (1.38, 0.104, 0.018, 0.082, 5)], "burnt-orange-flat", "waxed-canvas", (4.2, 4.5, 4.1))
    b.turned("head", "head", [(-0.075, 0), (-0.05, 0.05), (0.0, 0.086), (0.06, 0.09), (0.142, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.8)
    b.loft("hair", "head", "upright", [(1.642, -0.004, 0.09, 0.082, 2.5), (1.7, -0.002, 0.09, 0.078, 2.5), (1.729, 0.0, 0.04, 0.04, 2)], "brown-black", "hair", (5.1, 6.4, 7.1))
    b.turned("bun", "hair-bun", [(-0.02, 0), (0.0, 0.03), (0.035, 0.04), (0.072, 0)], "brown-black", "hair", (5.2, 5.8, 7.2))
    b.turned("cup", "cup", [(0.0, 0), (0.0, 0.03), (0.066, 0.048), (0.066, 0)], "cream", "porcelain", (0.47, 7.5, 5.3), role="detail")
    b.turned("jug", "milk-jug", [(0.0, 0), (0.0, 0.048), (0.118, 0.036), (0.118, 0)], "mustard-flat", "stainless-steel", (6.3, 7.6, 5.4))
    b.close(
        {
            "essence": {"en": "A stencil of the barista: teal wedge, burnt-orange apron of bib and flared skirt, brown-black legs, shoes and hair helmet with the bun, a cream egg head, the mustard jug as the one accent and the cream cup.", "de": "Die Barista als Schablone: petrolfarbener Keil, gebranntorange Schürze aus Latz und ausgestelltem Rock, braunschwarze Beine, Schuhe und Haarhelm mit Knoten, cremefarbener Eierkopf, das senfgelbe Kännchen als einziger Akzent und die cremefarbene Tasse."},
            "proportions": {"en": "Stature and joints as 1:50; one taper per limb bone with a pointed joint end; nothing is thinner than 56 mm (forearm at the wrist), so no carrier needed thickening; the mitten is 51 mm thick.", "de": "Körperhöhe und Gelenke wie 1:50; ein Kegel je Gliedknochen mit spitzem Gelenkende; nichts ist dünner als 56 mm (Unterarm am Handgelenk), kein Träger musste verstärkt werden; der Fäustling ist 51 mm dick."},
            "simplified": {"en": "Against 1:100: sock merged into the shank, shoe and toe into one wedge on the foot, fringe and cap into one hair helmet above the eye line, neck into head and torso; every colour is printed solid; only head and cup keep a key line.", "de": "Gegenüber 1:100: Socke im Unterschenkel aufgegangen, Schuh und Spitze als ein Keil am Fuss, Pony und Kappe als ein Haarhelm über der Augenlinie, Hals in Kopf und Oberteil; jede Farbe ist im Vollton gedruckt; nur Kopf und Tasse behalten eine Konturlinie."},
            "omitted": {"en": "Against 1:100: eyes, pocket, mustard socks and the key lines of sleeves and hands.", "de": "Gegenüber 1:100: Augen, Tasche, senfgelbe Socken und die Konturlinien von Ärmeln und Händen."},
        }
    )


def s500():
    b.sheet(500)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.086
        b.turned(f"thigh-{side}", f"thigh-{side}", [(-0.07, 0), (0.0, 0.08), (0.4157, 0.056), (0.4157, 0)], "brown-black", "denim", 1 + d)
        b.turned(f"shank-{side}", f"shank-{side}", [(-0.05, 0), (0.0, 0.056), (0.406, 0.04), (0.406, 0)], "brown-black", "denim", 1.1 + d)
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(-0.062, 0.04, 0.04, 0.04, 3), (0.06, 0.04, 0.04, 0.045, 4), (0.214, 0.02, 0.02, 0.04, 3)], "brown-black", "canvas-sneaker", (1.2 + d, 2.5, 1), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", [(-0.045, 0), (0.0, 0.055), (0.3154, 0.045), (0.3154, 0)], "teal-flat", "cotton-jersey", (0.5 if far else 6, 5, 5))
        b.turned(f"forearm-{side}", f"forearm-{side}", [(-0.035, 0), (0.0, 0.045), (0.36, 0.04), (0.4, 0)], "teal-flat", "cotton-jersey", (0.51 if far else 6.1, 7, 5.1))
    b.loft("hips", "pelvis", "upright", [(0.80, -0.008, 0.095, 0.166, 5), (0.992, -0.008, 0.084, 0.124, 5)], "brown-black", "denim", 3)
    b.loft("skirt", "pelvis", "upright", [(0.478, 0.05, 0.056, 0.176, 4), (1.0, 0.04, 0.052, 0.124, 4)], "burnt-orange-flat", "waxed-canvas", (3.5, 4.4, 3.2))
    b.loft("torso", "torso", "upright", [(0.97, -0.014, 0.084, 0.114, 3.5), (1.4, -0.016, 0.126, 0.19, 3.5), (1.486, -0.016, 0.07, 0.11, 3.5)], "teal-flat", "cotton-jersey", 4)
    b.loft("bib", "torso", "upright", [(0.985, 0.07, 0.025, 0.11, 5), (1.38, 0.104, 0.025, 0.09, 5)], "burnt-orange-flat", "waxed-canvas", (4.2, 4.5, 4.1))
    b.turned("head", "head", [(-0.085, 0), (-0.05, 0.055), (0.02, 0.09), (0.142, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.8)
    b.loft("hair", "head", "upright", [(1.642, -0.006, 0.09, 0.082, 2.5), (1.729, -0.004, 0.05, 0.05, 2.5)], "brown-black", "hair", (5.1, 6.4, 7.1))
    b.close(
        {
            "essence": {"en": "A pictogram of the barista, 3.4 mm tall: a teal wedge with both forearms raised, a burnt-orange apron, brown-black legs, shoe wedges and hair cap, a cream head.", "de": "Die Barista als Piktogramm, 3,4 mm hoch: petrolfarbener Keil mit zwei erhobenen Unterarmen, gebranntorange Schürze, braunschwarze Beine, Schuhkeile und Haarkappe, cremefarbener Kopf.", },
            "proportions": {"en": "Stature and joints as 1:50; limbs are drawn at least 80 mm thick so they print (shank 80 mm at the ankle, forearm 80 mm at the wrist, sleeve 90 mm, shoe 80 mm high), thickened towards the body; the forearm runs on as the hand, 0.40 m from the elbow.", "de": "Körperhöhe und Gelenke wie 1:50; die Glieder sind mindestens 80 mm dick gezeichnet, damit sie drucken (Unterschenkel 80 mm am Knöchel, Unterarm 80 mm am Handgelenk, Ärmel 90 mm, Schuh 80 mm hoch), zum Körper hin verstärkt; der Unterarm läuft als Hand weiter, 0,40 m ab Ellbogen."},
            "simplified": {"en": "Against 1:200: hand merged into the forearm, bun into the hair cap, the apron is two plain plates; three inks on cream, all solid; only the head keeps a key line.", "de": "Gegenüber 1:200: Hand im Unterarm aufgegangen, Knoten in der Haarkappe, die Schürze besteht aus zwei schlichten Platten; drei Farben auf Creme, alle im Vollton; nur der Kopf behält eine Konturlinie."},
            "omitted": {"en": "Against 1:200: jug and cup (89 and 92 mm, below the 100 mm a pictogram can print), so no mustard remains.", "de": "Gegenüber 1:200: Kännchen und Tasse (89 und 92 mm, unter den 100 mm, die ein Piktogramm drucken kann), damit bleibt kein Senfgelb."},
        }
    )


s50()
s100()
s200()
s500()
b.write({"en": "Drawn as a mid-century coffee-bar poster figure in four spot inks on cream: teal wedge top, burnt-orange apron, brown-black tapered legs and hair, mustard jug, pocket and socks; one figure for the drawing and the body at every scale.", "de": "Als Kaffeebar-Plakatfigur der Jahrhundertmitte in vier Schmuckfarben auf Creme gezeichnet: petrolfarbenes Keiloberteil, gebranntorange Schürze, braunschwarze konische Beine und Haare, senfgelbes Kännchen, Tasche und Socken; eine Figur für Zeichnung und Körper in jedem Maßstab."})
