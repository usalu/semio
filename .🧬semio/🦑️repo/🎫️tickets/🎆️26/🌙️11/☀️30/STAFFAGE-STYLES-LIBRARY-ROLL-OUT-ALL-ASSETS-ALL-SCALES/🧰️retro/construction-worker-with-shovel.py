"""⛏️ Retro construction worker with shovel: the hand-set drawing and body of `👤️humans/construction-worker-with-shovel` at 1:50, 1:100, 1:200 and 1:500.

Every number is set by hand for this figure (rest-pose model metres: x ahead, y up from the hip joints, z left; the
soles rest at y -0.929; the shovel lies along its own bone, grip at 0, tip at 1.21), one function per scale.
Run: python3 construction-worker-with-shovel.py (needs `🗑️generated/retro/b/study-construction-worker-with-shovel.json` of `retro-b-study.ts`).
"""
from retro_b_board import Board, taper

b = Board("construction-worker-with-shovel", "👤️humans/construction-worker-with-shovel")
SIDES = (("l", 1, True), ("r", -1, False))


def s50():
    b.sheet(50)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.088
        b.turned(f"thigh-{side}", f"thigh-{side}", taper(0.415, 0.09, 0.064), "teal", "cotton-clothing", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", taper(0.34, 0.064, 0.05), "teal", "cotton-clothing", (1.1 + d, 1.1, 1.4))
        b.loft(f"knee-pad-{side}", f"shank-{side}", "own", [(-0.03, 0.05, 0.02, 0.04, 3), (0.04, 0.058, 0.022, 0.048, 3), (0.11, 0.05, 0.018, 0.04, 3)], "brown-black", "cotton-clothing", (1.12 + d, 1.3, 1.5), side=0.0)
        b.loft(f"boot-shaft-{side}", f"foot-{side}", "upright", [(-0.9, -0.005, 0.062, 0.05, 3), (-0.75, -0.008, 0.056, 0.048, 3)], "brown-black", "leather-shoe", (1.15 + d, 2.4, 1.3), side=z)
        b.loft(f"boot-{side}", f"foot-{side}", "along", [(-0.08, -0.883, 0.046, 0.034, 3), (-0.04, -0.879, 0.05, 0.05, 4), (0.04, -0.882, 0.047, 0.055, 4), (0.1, -0.892, 0.037, 0.055, 4), (0.136, -0.897, 0.032, 0.054, 4)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 1), side=z)
        b.loft(f"toe-cap-{side}", f"toe-{side}", "along", [(0.13, -0.897, 0.032, 0.054, 4), (0.185, -0.903, 0.026, 0.045, 3.5), (0.219, -0.912, 0.017, 0.025, 3)], "brown-black", "leather-shoe", (1.21 + d, 2.6, 1.01), side=z)
        b.turned(f"sleeve-{side}", f"upper-arm-{side}", taper(0.31, 0.058, 0.044), "teal", "cotton-clothing", (0.5 if far else 6, 5, 5), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", taper(0.27, 0.044, 0.034), "teal", "cotton-clothing", (0.51 if far else 6.1, 7, 5.1), role="detail")
        b.turned(f"glove-{side}", f"hand-{side}", [(-0.03, 0), (-0.03, 0.036), (0.0, 0.034), (0.04, 0.044), (0.09, 0.04), (0.118, 0.02), (0.124, 0)], "mustard-flat", "glove", (0.49 if far else 6.2, 7.3, 5.3), flat=0.7)
        b.loft(f"eye-{side}", "head", "own", [(-0.003, -0.082, 0.002, 0.003, 2), (0.01, -0.085, 0.006, 0.009, 2), (0.023, -0.082, 0.002, 0.003, 2)], "brown-black", "hair", (5.2, 6.3, 6.8), role="detail", side=s * 0.032)
        b.loft(f"brace-{side}", "torso", "upright", [(0.29, -0.008, 0.128, 0.025, 3.5), (0.47, -0.005, 0.139, 0.025, 3.5), (0.53, -0.006, 0.129, 0.025, 3.5), (0.575, -0.01, 0.091, 0.025, 3.5)], "cream", "retroreflective", (3.95, 4.15, 4.1), side=s * 0.1)
    b.loft("seat", "pelvis", "upright", [(-0.11, -0.012, 0.125, 0.185, 4), (0.0, -0.012, 0.125, 0.182, 4), (0.1, -0.014, 0.11, 0.15, 4)], "teal", "cotton-clothing", (3, 2, 3))
    b.loft("hem", "pelvis", "upright", [(-0.01, -0.01, 0.128, 0.186, 4), (0.13, -0.01, 0.112, 0.146, 4)], "burnt-orange", "hi-vis-polyester", (3.3, 3, 3.2))
    b.loft("torso", "torso", "upright", [(0.09, -0.01, 0.105, 0.135, 3.5), (0.3, -0.008, 0.125, 0.17, 3.5), (0.47, -0.005, 0.135, 0.2, 3.5), (0.53, -0.006, 0.125, 0.2, 3.5), (0.57, -0.01, 0.09, 0.17, 3.5), (0.6, -0.015, 0.05, 0.085, 3)], "burnt-orange", "hi-vis-polyester", 4)
    b.loft("band-low", "torso", "upright", [(0.12, -0.0095, 0.111, 0.143, 3.5), (0.165, -0.009, 0.115, 0.1505, 3.5)], "cream", "retroreflective", (4.1, 4.1, 3.9))
    b.loft("band-high", "torso", "upright", [(0.245, -0.0085, 0.123, 0.164, 3.5), (0.29, -0.008, 0.127, 0.171, 3.5)], "cream", "retroreflective", (4.1, 4.1, 3.9))
    b.turned("neck", "neck", [(-0.05, 0), (-0.05, 0.05), (0.12, 0.045), (0.12, 0)], "cream", "skin", (3.8, 3.5, 4.5), role="detail")
    b.turned("collar", "neck", [(-0.02, 0), (-0.02, 0.075), (0.01, 0.07), (0.045, 0.05), (0.045, 0)], "teal-flat", "cotton-clothing", (4.05, 4.2, 4.6), role="detail")
    b.turned("head", "head", [(-0.095, 0), (-0.085, 0.045), (-0.045, 0.08), (0.02, 0.095), (0.07, 0.09), (0.115, 0.06), (0.132, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.8)
    b.loft("nose", "head", "own", [(0.008, -0.09, 0.003, 0.003, 3), (-0.016, -0.1, 0.012, 0.008, 3), (-0.03, -0.102, 0.016, 0.011, 3)], "cream", "skin", (5.05, 6.2, 7.05), role="detail")
    b.loft("moustache", "head", "own", [(-0.052, -0.074, 0.005, 0.03, 2.5), (-0.036, -0.079, 0.006, 0.034, 2.5)], "brown-black", "hair", (5.2, 6.3, 6.8), role="detail")
    b.loft("hair", "head", "own", [(-0.03, 0.055, 0.04, 0.062, 2.5), (0.04, 0.05, 0.05, 0.078, 2.5)], "brown-black", "hair", (5.1, 5.8, 7.05), role="detail")
    b.loft("helmet", "head", "own", [(0.045, 0.005, 0.128, 0.11, 2.5), (0.1, 0.005, 0.12, 0.105, 2.5), (0.15, 0.004, 0.09, 0.078, 2.5), (0.175, 0.003, 0.04, 0.035, 2)], "mustard", "hdpe-shell", (5.3, 6.4, 7.3))
    b.loft("brim", "head", "own", [(0.033, -0.03, 0.155, 0.116, 2.5), (0.05, -0.03, 0.155, 0.116, 2.5)], "mustard-flat", "hdpe-shell", (5.35, 6.45, 7.2), role="detail")
    b.loft("ridge", "head", "own", [(0.14, 0.005, 0.105, 0.012, 3), (0.185, 0.004, 0.05, 0.012, 3)], "mustard-flat", "hdpe-shell", (5.4, 6.5, 7.4), role="detail")
    b.loft("grip", "shovel", "own", [(-0.017, 0.0, 0.062, 0.016, 4), (0.017, 0.0, 0.062, 0.016, 4), (0.115, 0.0, 0.02, 0.016, 3)], "brown-black", "pp-grip", (5.72, 7.22, 5.22))
    b.turned("shaft", "shovel", [(0.1, 0), (0.1, 0.02), (0.87, 0.017), (0.87, 0)], "mustard-flat", "ash-wood", (5.7, 7.2, 5.2))
    b.turned("socket", "shovel", [(0.85, 0), (0.85, 0.024), (0.95, 0.022), (0.965, 0)], "brown-black", "blade-steel", (5.74, 7.24, 5.24))
    b.loft("blade", "shovel", "own", [(0.945, 0.0, 0.118, 0.006, 4), (1.03, 0.0, 0.117, 0.006, 4), (1.125, 0.0, 0.087, 0.006, 3), (1.19, 0.0, 0.035, 0.006, 2.5), (1.21, 0.0, 0.006, 0.004, 2)], "teal-flat", "blade-steel", (5.76, 7.26, 5.26))
    b.close(
        {
            "essence": {"en": "A workman from a mid-century building-society poster: a burnt-orange inverted-wedge vest with two cream bands and braces over teal work clothes, tapered legs with brown-black knee pads in round-toed boots, mustard mitten gloves, an egg head with a moustache bar under a mustard hard hat with brim and a fin ridge, and a shovel with a mustard needle shaft, a brown-black wedge grip and a teal pointed blade.", "de": "Ein Arbeiter von einem Bausparkassenplakat der Jahrhundertmitte: gebranntorange Keilweste mit zwei cremefarbenen Bändern und Trägern über petrolfarbener Arbeitskleidung, konische Beine mit braunschwarzen Knieschonern in rundkappigen Stiefeln, senfgelbe Fäustlinge, Eierkopf mit Schnurrbartbalken unter senfgelbem Schutzhelm mit Krempe und Flossengrat und eine Schaufel mit senfgelbem Nadelstiel, braunschwarzem Keilgriff und petrolfarbenem spitzem Blatt."},
            "proportions": {"en": "Stature 1.72 m (1.80 m with hard hat), joints and limb lengths of the rig; shoulders 0.40 m, waist 0.27 m; limbs taper by about a third; shovel 1.21 m long with a blade 236 mm wide, as measured.", "de": "Körperhöhe 1,72 m (1,80 m mit Helm), Gelenke und Gliederlängen des Rigs; Schultern 0,40 m, Taille 0,27 m; die Glieder verjüngen sich um etwa ein Drittel; Schaufel 1,21 m lang mit 236 mm breitem Blatt, wie gemessen."},
            "simplified": {"en": "Every limb segment is one lathe-turned taper, the glove one flat mitten, the head a turned egg; vest, seat, boots, hard hat and blade are boxy or soft bodies, so the three views and the body are one figure in every pose; the reflective bands are hoops and the braces two slabs through the vest; the D-grip is one solid wedge; the face is two eye lozenges, a nose wedge and a moustache.", "de": "Jedes Gliedsegment ist ein gedrechselter Kegel, der Handschuh ein flacher Fäustling, der Kopf ein gedrechseltes Ei; Weste, Hosenboden, Stiefel, Helm und Blatt sind kantige oder weiche Körper, sodass die drei Ansichten und der Körper in jeder Pose eine Figur sind; die Reflexbänder sind Ringe und die Träger zwei Platten durch die Weste; der D-Griff ist ein massiver Keil; das Gesicht besteht aus zwei Augenrauten, Nasenkeil und Schnurrbart."},
            "omitted": {"en": "Fingers, thumbs, ears, brows, zip, cargo pockets, glove cuffs, boot soles and the opening of the D-grip.", "de": "Finger, Daumen, Ohren, Brauen, Reissverschluss, Beintaschen, Handschuhstulpen, Stiefelsohlen und die Öffnung des D-Griffs."},
        }
    )


def s100():
    b.sheet(100)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.088
        b.turned(f"thigh-{side}", f"thigh-{side}", taper(0.415, 0.09, 0.064, n=3), "teal-flat", "cotton-clothing", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", taper(0.34, 0.064, 0.05, n=3), "teal-flat", "cotton-clothing", (1.1 + d, 1.1, 1.4))
        b.loft(f"boot-{side}", f"foot-{side}", "along", [(-0.08, -0.845, 0.084, 0.04, 3), (-0.03, -0.842, 0.087, 0.05, 3.5), (0.04, -0.878, 0.051, 0.055, 4), (0.136, -0.897, 0.032, 0.054, 4)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 1), side=z)
        b.loft(f"toe-cap-{side}", f"toe-{side}", "along", [(0.13, -0.897, 0.032, 0.054, 4), (0.219, -0.911, 0.018, 0.03, 3)], "brown-black", "leather-shoe", (1.21 + d, 2.6, 1.01), side=z)
        b.turned(f"sleeve-{side}", f"upper-arm-{side}", taper(0.31, 0.058, 0.045, n=3), "teal-flat", "cotton-clothing", (0.5 if far else 6, 5, 5), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", taper(0.27, 0.045, 0.035, n=3), "teal-flat", "cotton-clothing", (0.51 if far else 6.1, 7, 5.1), role="detail")
        b.turned(f"glove-{side}", f"hand-{side}", [(-0.03, 0), (-0.03, 0.036), (0.04, 0.045), (0.095, 0.04), (0.124, 0)], "mustard-flat", "glove", (0.49 if far else 6.2, 7.3, 5.3), flat=0.75)
        b.loft(f"eye-{side}", "head", "own", [(-0.005, -0.08, 0.003, 0.004, 2), (0.01, -0.084, 0.007, 0.012, 2), (0.025, -0.08, 0.003, 0.004, 2)], "brown-black", "hair", (5.2, 6.3, 6.8), role="detail", side=s * 0.034)
        b.loft(f"brace-{side}", "torso", "upright", [(0.29, -0.008, 0.129, 0.028, 3.5), (0.5, -0.005, 0.139, 0.028, 3.5), (0.575, -0.01, 0.092, 0.028, 3.5)], "cream", "retroreflective", (3.95, 4.15, 4.1), side=s * 0.1)
    b.loft("seat", "pelvis", "upright", [(-0.11, -0.012, 0.125, 0.185, 4), (0.1, -0.014, 0.112, 0.152, 4)], "teal", "cotton-clothing", (3, 2, 3))
    b.loft("hem", "pelvis", "upright", [(-0.01, -0.01, 0.128, 0.186, 4), (0.13, -0.01, 0.112, 0.146, 4)], "burnt-orange", "hi-vis-polyester", (3.3, 3, 3.2))
    b.loft("torso", "torso", "upright", [(0.09, -0.01, 0.105, 0.135, 3.5), (0.47, -0.005, 0.135, 0.2, 3.5), (0.54, -0.006, 0.122, 0.198, 3.5), (0.6, -0.015, 0.055, 0.09, 3)], "burnt-orange", "hi-vis-polyester", 4)
    b.loft("band-low", "torso", "upright", [(0.115, -0.0095, 0.111, 0.143, 3.5), (0.17, -0.009, 0.116, 0.152, 3.5)], "cream", "retroreflective", (4.1, 4.1, 3.9))
    b.loft("band-high", "torso", "upright", [(0.24, -0.0085, 0.123, 0.164, 3.5), (0.295, -0.008, 0.128, 0.172, 3.5)], "cream", "retroreflective", (4.1, 4.1, 3.9))
    b.turned("head", "head", [(-0.16, 0), (-0.16, 0.05), (-0.09, 0.052), (-0.045, 0.08), (0.02, 0.095), (0.07, 0.09), (0.132, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.8)
    b.loft("hair", "head", "own", [(-0.03, 0.055, 0.04, 0.062, 2.5), (0.04, 0.05, 0.05, 0.078, 2.5)], "brown-black", "hair", (5.1, 5.8, 7.05), role="detail")
    b.loft("helmet", "head", "own", [(0.045, 0.005, 0.128, 0.11, 2.5), (0.11, 0.005, 0.118, 0.103, 2.5), (0.178, 0.003, 0.045, 0.04, 2)], "mustard", "hdpe-shell", (5.3, 6.4, 7.3))
    b.loft("brim", "head", "own", [(0.03, -0.03, 0.155, 0.116, 2.5), (0.055, -0.03, 0.155, 0.116, 2.5)], "mustard-flat", "hdpe-shell", (5.35, 6.45, 7.2), role="detail")
    b.loft("grip", "shovel", "own", [(-0.017, 0.0, 0.062, 0.016, 4), (0.017, 0.0, 0.062, 0.016, 4), (0.115, 0.0, 0.02, 0.016, 3)], "brown-black", "pp-grip", (5.72, 7.22, 5.22))
    b.turned("shaft", "shovel", [(0.1, 0), (0.1, 0.02), (0.95, 0.018), (0.95, 0)], "mustard-flat", "ash-wood", (5.7, 7.2, 5.2))
    b.loft("blade", "shovel", "own", [(0.94, 0.0, 0.118, 0.01, 4), (1.04, 0.0, 0.117, 0.01, 4), (1.14, 0.0, 0.08, 0.01, 3), (1.21, 0.0, 0.01, 0.008, 2)], "teal-flat", "blade-steel", (5.76, 7.26, 5.26))
    b.close(
        {
            "essence": {"en": "The poster workman of 1:50 with a coarser cut: burnt-orange wedge vest with two cream bands and braces, teal tapers for arms and legs, brown-black boots, mustard mitten gloves, egg head under the mustard hard hat with its brim, shovel with mustard needle shaft, wedge grip and teal pointed blade.", "de": "Der Plakatarbeiter von 1:50 mit gröberem Schnitt: gebranntorange Keilweste mit zwei cremefarbenen Bändern und Trägern, petrolfarbene Kegel für Arme und Beine, braunschwarze Stiefel, senfgelbe Fäustlinge, Eierkopf unter dem senfgelben Helm mit Krempe, Schaufel mit senfgelbem Nadelstiel, Keilgriff und petrolfarbenem spitzem Blatt."},
            "proportions": {"en": "Stature, joints and shovel length as 1:50; the blade is drawn 20 mm thick, the braces 56 mm and the bands 55 mm wide so they print; the eye lozenges are enlarged to 24 by 30 mm.", "de": "Körperhöhe, Gelenke und Schaufellänge wie 1:50; das Blatt ist 20 mm dick, die Träger sind 56 mm und die Bänder 55 mm breit gezeichnet, damit sie drucken; die Augenrauten sind auf 24 mal 30 mm vergrössert."},
            "simplified": {"en": "Against 1:50: nose, neck and collar merged into the egg of the head, boot shaft into one high boot wedge, blade socket into the shaft; arms and legs are printed solid without halftone.", "de": "Gegenüber 1:50: Nase, Hals und Kragen im Ei des Kopfes aufgegangen, Stiefelschaft in einem hohen Stiefelkeil, Blatttülle im Stiel; Arme und Beine sind ohne Raster im Vollton gedruckt."},
            "omitted": {"en": "Against 1:50: moustache, knee pads and the fin ridge of the hard hat.", "de": "Gegenüber 1:50: Schnurrbart, Knieschoner und der Flossengrat des Helms."},
        }
    )


def s200():
    b.sheet(200)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.088
        b.turned(f"thigh-{side}", f"thigh-{side}", [(-0.08, 0), (0.0, 0.09), (0.415, 0.064), (0.415, 0)], "teal-flat", "cotton-clothing", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", [(-0.06, 0), (0.0, 0.064), (0.34, 0.05), (0.34, 0)], "teal-flat", "cotton-clothing", (1.1 + d, 1.1, 1.4))
        b.loft(f"boot-{side}", f"foot-{side}", "along", [(-0.08, -0.845, 0.084, 0.04, 3), (-0.03, -0.842, 0.087, 0.05, 3.5), (0.06, -0.882, 0.047, 0.055, 4), (0.219, -0.909, 0.02, 0.034, 3)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 1), side=z)
        b.turned(f"sleeve-{side}", f"upper-arm-{side}", [(-0.05, 0), (0.0, 0.058), (0.31, 0.046), (0.31, 0)], "teal-flat", "cotton-clothing", (0.5 if far else 6, 5, 5))
        b.turned(f"forearm-{side}", f"forearm-{side}", [(-0.04, 0), (0.0, 0.046), (0.27, 0.036), (0.27, 0)], "teal-flat", "cotton-clothing", (0.51 if far else 6.1, 7, 5.1))
        b.turned(f"glove-{side}", f"hand-{side}", [(-0.03, 0), (-0.03, 0.038), (0.05, 0.046), (0.124, 0)], "mustard-flat", "glove", (0.49 if far else 6.2, 7.3, 5.3), flat=0.8)
    b.loft("seat", "pelvis", "upright", [(-0.11, -0.012, 0.125, 0.185, 4), (0.13, -0.012, 0.112, 0.15, 4)], "teal-flat", "cotton-clothing", (3, 2, 3))
    b.loft("torso", "torso", "upright", [(0.05, -0.01, 0.112, 0.15, 3.5), (0.5, -0.005, 0.135, 0.2, 3.5), (0.6, -0.015, 0.07, 0.12, 3.5)], "burnt-orange-flat", "hi-vis-polyester", 4)
    b.loft("band", "torso", "upright", [(0.2, -0.009, 0.122, 0.17, 3.5), (0.27, -0.008, 0.126, 0.178, 3.5)], "cream", "retroreflective", (4.1, 4.1, 3.9))
    b.turned("head", "head", [(-0.16, 0), (-0.16, 0.05), (-0.07, 0.065), (0.02, 0.095), (0.132, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.8)
    b.loft("helmet", "head", "own", [(0.03, -0.03, 0.155, 0.116, 2.5), (0.07, 0.0, 0.126, 0.11, 2.5), (0.178, 0.003, 0.05, 0.045, 2)], "mustard-flat", "hdpe-shell", (5.3, 6.4, 7.3))
    b.turned("shaft", "shovel", [(-0.017, 0), (-0.017, 0.03), (0.1, 0.02), (0.95, 0.02), (0.95, 0)], "mustard-flat", "ash-wood", (5.7, 7.2, 5.2))
    b.loft("blade", "shovel", "own", [(0.94, 0.0, 0.118, 0.018, 4), (1.06, 0.0, 0.114, 0.018, 4), (1.21, 0.0, 0.02, 0.018, 2.5)], "teal-flat", "blade-steel", (5.76, 7.26, 5.26))
    b.close(
        {
            "essence": {"en": "A stencil of the workman: burnt-orange wedge vest with one cream band, teal tapers for arms and legs, brown-black boot wedges, mustard mittens, cream egg head under the mustard hard hat, a mustard shaft with a teal pointed blade.", "de": "Der Arbeiter als Schablone: gebranntorange Keilweste mit einem cremefarbenen Band, petrolfarbene Kegel für Arme und Beine, braunschwarze Stiefelkeile, senfgelbe Fäustlinge, cremefarbener Eierkopf unter dem senfgelben Helm, senfgelber Stiel mit petrolfarbenem spitzem Blatt."},
            "proportions": {"en": "Stature, joints and shovel length as 1:50; thin parts are thickened to at least 36 mm so they print: shaft 40 mm, blade 36 mm thick; the cream band is 70 mm wide.", "de": "Körperhöhe, Gelenke und Schaufellänge wie 1:50; Dünnes ist auf mindestens 36 mm verstärkt, damit es druckt: Stiel 40 mm, Blatt 36 mm dick; das cremefarbene Band ist 70 mm breit."},
            "simplified": {"en": "Against 1:100: boot and toe cap as one wedge on the foot, vest hem merged into vest and seat, two bands into one, brim into the hard hat, grip into the thickened end of the shaft; every colour is printed solid; only the head keeps a key line.", "de": "Gegenüber 1:100: Stiefel und Kappe als ein Keil am Fuss, Westensaum in Weste und Hosenboden aufgegangen, zwei Bänder in einem, Krempe im Helm, Griff im verdickten Stielende; jede Farbe ist im Vollton gedruckt; nur der Kopf behält eine Konturlinie."},
            "omitted": {"en": "Against 1:100: eyes, hair, braces and the key lines of the sleeves.", "de": "Gegenüber 1:100: Augen, Haar, Träger und die Konturlinien der Ärmel."},
        }
    )


def s500():
    b.sheet(500)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.088
        b.turned(f"thigh-{side}", f"thigh-{side}", [(-0.08, 0), (0.0, 0.09), (0.415, 0.066), (0.415, 0)], "teal-flat", "cotton-clothing", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", [(-0.06, 0), (0.0, 0.066), (0.34, 0.05), (0.34, 0)], "teal-flat", "cotton-clothing", (1.1 + d, 1.1, 1.4))
        b.loft(f"boot-{side}", f"foot-{side}", "along", [(-0.08, -0.845, 0.084, 0.045, 3), (0.0, -0.86, 0.069, 0.055, 4), (0.219, -0.899, 0.03, 0.045, 3)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 1), side=z)
        b.turned(f"sleeve-{side}", f"upper-arm-{side}", [(-0.05, 0), (0.0, 0.058), (0.31, 0.048), (0.31, 0)], "teal-flat", "cotton-clothing", (0.5 if far else 6, 5, 5))
        b.turned(f"forearm-{side}", f"forearm-{side}", [(-0.04, 0), (0.0, 0.048), (0.34, 0.042), (0.385, 0)], "teal-flat", "cotton-clothing", (0.51 if far else 6.1, 7, 5.1))
    b.loft("seat", "pelvis", "upright", [(-0.11, -0.012, 0.125, 0.185, 4), (0.13, -0.012, 0.112, 0.15, 4)], "teal-flat", "cotton-clothing", (3, 2, 3))
    b.loft("torso", "torso", "upright", [(0.05, -0.012, 0.114, 0.15, 3.5), (0.5, -0.008, 0.137, 0.2, 3.5), (0.6, -0.015, 0.07, 0.12, 3.5)], "burnt-orange-flat", "hi-vis-polyester", 4)
    b.turned("head", "head", [(-0.16, 0), (-0.16, 0.055), (-0.05, 0.075), (0.03, 0.095), (0.132, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.8)
    b.loft("helmet", "head", "own", [(0.03, -0.03, 0.155, 0.116, 2.5), (0.178, 0.003, 0.06, 0.055, 2.5)], "mustard-flat", "hdpe-shell", (5.3, 6.4, 7.3))
    b.turned("shaft", "shovel", [(-0.017, 0), (-0.017, 0.04), (0.95, 0.04), (0.95, 0)], "brown-black", "ash-wood", (5.7, 7.2, 5.2))
    b.loft("blade", "shovel", "own", [(0.94, 0.0, 0.118, 0.04, 4), (1.06, 0.0, 0.114, 0.04, 4), (1.21, 0.0, 0.04, 0.04, 2.5)], "teal-flat", "blade-steel", (5.76, 7.26, 5.26))
    b.close(
        {
            "essence": {"en": "A pictogram of the workman, 3.5 mm tall: a burnt-orange wedge on teal legs and arms, brown-black boot wedges, a cream head under the mustard hard hat, a brown-black shaft with a teal blade.", "de": "Der Arbeiter als Piktogramm, 3,5 mm hoch: gebranntoranger Keil auf petrolfarbenen Beinen und Armen, braunschwarze Stiefelkeile, cremefarbener Kopf unter dem senfgelben Helm, braunschwarzer Stiel mit petrolfarbenem Blatt."},
            "proportions": {"en": "Stature, joints and shovel length as 1:50; everything thin is drawn 80 mm thick so it prints: shaft 80 mm, blade 80 mm thick, forearm 84 mm at the wrist, sleeve 96 mm; the forearm runs on as the glove, 0.39 m from the elbow.", "de": "Körperhöhe, Gelenke und Schaufellänge wie 1:50; alles Dünne ist 80 mm dick gezeichnet, damit es druckt: Stiel 80 mm, Blatt 80 mm dick, Unterarm 84 mm am Handgelenk, Ärmel 96 mm; der Unterarm läuft als Handschuh weiter, 0,39 m ab Ellbogen."},
            "simplified": {"en": "Against 1:200: glove merged into the forearm; the shaft takes the brown-black of the boots, so three inks remain on cream besides the mustard hard hat (250 mm, the one accent large enough for a pictogram), all solid.", "de": "Gegenüber 1:200: Handschuh im Unterarm aufgegangen; der Stiel nimmt das Braunschwarz der Stiefel an, sodass neben dem senfgelben Helm (250 mm, der einzige Akzent, der für ein Piktogramm gross genug ist) drei Farben auf Creme bleiben, alle im Vollton."},
            "omitted": {"en": "Against 1:200: the cream band (70 mm, below the 100 mm a pictogram can print) and the mustard of gloves and shaft.", "de": "Gegenüber 1:200: das cremefarbene Band (70 mm, unter den 100 mm, die ein Piktogramm drucken kann) und das Senfgelb von Handschuhen und Stiel."},
        }
    )


s50()
s100()
s200()
s500()
b.write({"en": "Drawn as a workman of a mid-century building-society poster in four spot inks on cream: burnt-orange wedge vest with cream bands, teal work clothes, brown-black boots, mustard hard hat, gloves and shovel shaft; one figure for the drawing and the body at every scale.", "de": "Als Arbeiter eines Bausparkassenplakats der Jahrhundertmitte in vier Schmuckfarben auf Creme gezeichnet: gebranntorange Keilweste mit cremefarbenen Bändern, petrolfarbene Arbeitskleidung, braunschwarze Stiefel, senfgelber Helm, Handschuhe und Schaufelstiel; eine Figur für Zeichnung und Körper in jedem Maßstab."})
