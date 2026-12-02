"""🎨 Retro painter at easel: the hand-set drawing and body of `👤️humans/painter-at-easel` at 1:50, 1:100, 1:200 and 1:500.

Every number is set by hand for this figure (rest-pose model metres: x ahead, y up, z left; the soles rest at y -0.014).
Chest, head, cap, easel legs, mast, brace, tray, canvas, brush and palette are drawn in the frame of their own bone
(along the bone, on its normal, across), one function per scale.
Run: python3 painter-at-easel.py (needs `🗑️generated/retro/b/study-painter-at-easel.json` of `retro-b-study.ts`).
"""
from retro_b_board import Board, taper

b = Board("painter-at-easel", "👤️humans/painter-at-easel")
SIDES = (("l", 1, True), ("r", -1, False))


def s50():
    b.sheet(50)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.09
        b.loft(f"easel-leg-{side}", f"easel-leg-{side}", "own", [(0.0, 0.0, 0.009, 0.012, 4), (1.868, 0.0, 0.014, 0.02, 4)], "brown-black", "oiled-beech", (0.3 if far else 7, 8.3, 0.3))
        b.turned(f"thigh-{side}", f"thigh-{side}", taper(0.405, 0.085, 0.062), "teal", "wool-trouser", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", taper(0.385, 0.062, 0.04), "teal", "wool-trouser", (1.1 + d, 1.1, 1.4))
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(-0.068, 0.03, 0.044, 0.026, 3), (-0.05, 0.035, 0.049, 0.036, 4), (0.0, 0.035, 0.049, 0.046, 4), (0.06, 0.029, 0.043, 0.046, 4), (0.11, 0.018, 0.032, 0.045, 4), (0.16, 0.006, 0.02, 0.043, 4)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 1), side=z)
        b.loft(f"shoe-tip-{side}", f"toe-{side}", "along", [(0.154, 0.006, 0.02, 0.043, 4), (0.195, -0.002, 0.012, 0.024, 3), (0.219, -0.009, 0.005, 0.006, 2)], "brown-black", "leather-shoe", (1.21 + d, 2.6, 1.01), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", taper(0.307, 0.058, 0.045), "burnt-orange", "tweed", (0.5 if far else 6, 5, 5), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", taper(0.242, 0.045, 0.035), "burnt-orange", "tweed", (0.51 if far else 6.1, 7, 5.1), role="detail")
        b.turned(f"hand-{side}", f"hand-{side}", [(-0.02, 0), (-0.02, 0.02), (0.0, 0.023), (0.04, 0.032), (0.085, 0.026), (0.11, 0.012), (0.116, 0)], "cream", "skin", (0.49 if far else 6.2, 7.2, 5.2), role="detail", flat=0.55)
        b.loft(f"lens-{side}", "head", "own", [(-0.012, -0.087, 0.002, 0.006, 2), (0.01, -0.091, 0.003, 0.022, 2), (0.032, -0.087, 0.002, 0.006, 2)], "cream", "spectacle-frame", (5.18, 6.28, 6.78), role="detail", side=s * 0.032)
        b.loft(f"eye-{side}", "head", "own", [(-0.001, -0.092, 0.002, 0.003, 2), (0.01, -0.095, 0.005, 0.008, 2), (0.021, -0.092, 0.002, 0.003, 2)], "brown-black", "hair", (5.2, 6.3, 6.8), role="detail", side=s * 0.032)
        b.loft(f"ear-{side}", "head", "own", [(-0.02, 0.004, 0.012, 0.004, 2), (0.006, 0.008, 0.017, 0.007, 2), (0.032, 0.004, 0.01, 0.004, 2)], "cream", "skin", (4.9 if far else 5.02, 5.95, 6.9), role="detail", side=s * 0.08)
    b.loft("easel-mast", "easel-mast", "own", [(0.0, 0.0, 0.0125, 0.0225, 4), (1.459, 0.0, 0.009, 0.014, 4)], "brown-black", "oiled-beech", (0.4, 8.2, 0.7))
    b.loft("easel-leg-back", "easel-leg-back", "own", [(0.01, 0.0186, 0.009, 0.012, 4), (1.866, 0.0186, 0.012, 0.0175, 4)], "brown-black", "oiled-beech", (0.35, 8.5, 0.31))
    b.loft("easel-stay", "easel", "along", [(0.73, 0.84, 0.0125, 0.011, 4), (1.245, 0.84, 0.0125, 0.011, 4)], "brown-black", "oiled-beech", (0.36, 8.4, 0.33))
    b.loft("easel-brace", "easel-brace", "own", [(0.0, 0.0, 0.0155, 0.0155, 4), (0.52, 0.0, 0.0155, 0.0155, 4)], "brown-black", "oiled-beech", (0.38, 8.25, 0.32))
    b.loft("easel-tray", "easel-tray", "own", [(0.0, 0.0, 0.0155, 0.035, 4), (0.58, 0.0, 0.0155, 0.035, 4)], "brown-black", "oiled-beech", (0.65, 8.1, 0.5))
    b.loft("canvas", "canvas", "own", [(0.0, -0.011, 0.011, 0.25, 6), (0.6, -0.011, 0.011, 0.25, 6)], "cream", "primed-canvas", (0.6, 8, 0.6), role="detail")
    b.loft("painting", "canvas", "own", [(0.07, 0.002, 0.004, 0.2, 6), (0.52, 0.002, 0.004, 0.2, 6)], "teal-flat", "primed-canvas", (0.61, 7.9, 0.55))
    b.loft("painted-sun", "canvas", "own", [(0.31, 0.006, 0.003, 0.012, 2), (0.335, 0.006, 0.003, 0.052, 2), (0.38, 0.006, 0.003, 0.07, 2), (0.425, 0.006, 0.003, 0.052, 2), (0.45, 0.006, 0.003, 0.012, 2)], "mustard-flat", "primed-canvas", (0.62, 7.95, 0.54))
    b.turned("brush", "brush", [(0.0, 0), (0.0, 0.006), (0.25, 0.007), (0.25, 0)], "brown-black", "lacquered-brush", (6.3, 7.35, 5.35))
    b.turned("bristles", "brush", [(0.25, 0), (0.25, 0.009), (0.302, 0.006), (0.302, 0)], "burnt-orange-flat", "lacquered-brush", (6.31, 7.36, 5.36))
    b.loft("palette", "palette", "own", [(-0.035, 0.0, 0.004, 0.03, 2.5), (0.04, 0.0, 0.004, 0.118, 2.5), (0.14, 0.0, 0.004, 0.142, 2.5), (0.26, 0.0, 0.004, 0.128, 2.5), (0.335, 0.0, 0.004, 0.075, 2.5), (0.36, 0.0, 0.004, 0.02, 2.5)], "mustard-flat", "palette-plywood", (0.45, 7.4, 5.25))
    for id, u, w, swatch, role in (("dab-white", 0.09, 0.085, "cream", "detail"), ("dab-red", 0.22, 0.095, "burnt-orange-flat", "texture"), ("dab-blue", 0.31, 0.0, "teal-flat", "texture")):
        b.loft(id, "palette", "own", [(u - 0.016, 0.006, 0.004, 0.005, 2), (u, 0.006, 0.005, 0.017, 2), (u + 0.016, 0.006, 0.004, 0.005, 2)], swatch, "palette-plywood", (0.46, 7.45, 5.26), role=role, side=w)
    b.loft("seat", "pelvis", "upright", [(0.75, 0.02, 0.125, 0.168, 4), (0.9, 0.02, 0.125, 0.165, 4), (1.0, 0.01, 0.11, 0.14, 4)], "teal", "wool-trouser", (3, 2, 3))
    b.loft("jacket-skirt", "torso", "upright", [(0.78, 0.03, 0.15, 0.185, 4), (0.95, 0.03, 0.15, 0.18, 3.5), (1.12, 0.045, 0.14, 0.185, 3.5)], "burnt-orange", "tweed", (3.5, 3, 3.5))
    b.loft("jacket", "chest", "own", [(-0.07, -0.06, 0.14, 0.175, 3.5), (0.1, -0.05, 0.142, 0.19, 3.5), (0.2, -0.03, 0.135, 0.203, 3.5), (0.25, -0.02, 0.11, 0.19, 3.5), (0.285, -0.01, 0.06, 0.09, 3)], "burnt-orange", "tweed", 4)
    b.loft("waistcoat", "chest", "own", [(-0.02, -0.198, 0.006, 0.03, 4), (0.12, -0.189, 0.006, 0.03, 4)], "mustard-flat", "wool-knit", (4.1, 4.1, 3.95))
    b.turned("neck", "neck", [(-0.04, 0), (-0.04, 0.046), (0.11, 0.042), (0.11, 0)], "cream", "skin", (3.8, 3.5, 4.5), role="detail")
    b.turned("head", "head", [(-0.095, 0), (-0.085, 0.045), (-0.045, 0.08), (0.02, 0.097), (0.07, 0.09), (0.115, 0.06), (0.135, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.78)
    b.loft("nose", "head", "own", [(0.006, -0.094, 0.003, 0.003, 3), (-0.018, -0.103, 0.012, 0.008, 3), (-0.032, -0.104, 0.016, 0.011, 3)], "cream", "skin", (5.05, 6.2, 7.05), role="detail")
    b.loft("mouth", "head", "own", [(-0.062, -0.066, 0.004, 0.017, 2), (-0.054, -0.069, 0.004, 0.02, 2)], "brown-black", "skin", (5.2, 6.3, 6.8), role="detail")
    b.loft("hair-white", "head", "own", [(-0.03, 0.055, 0.04, 0.062, 2.5), (0.05, 0.05, 0.05, 0.078, 2.5)], "cream", "hair", (5.1, 5.8, 7.05), role="detail")
    b.loft("cap", "head", "own", [(0.06, 0.0, 0.105, 0.088, 2.6), (0.1, -0.01, 0.115, 0.088, 2.8), (0.135, -0.02, 0.1, 0.075, 2.8), (0.15, -0.02, 0.06, 0.05, 2.5)], "teal-flat", "cap-tweed", (5.3, 6.4, 7.3))
    b.loft("cap-brim", "head", "own", [(0.045, -0.115, 0.05, 0.07, 2.5), (0.062, -0.125, 0.05, 0.07, 2.5)], "brown-black", "cap-tweed", (5.35, 6.45, 7.2))
    b.close(
        {
            "essence": {"en": "A Sunday painter from a mid-century art-school prospectus, stooped at his easel: a burnt-orange wedge jacket bent forward over a flared skirt with a mustard waistcoat strip, teal tapered trousers and pointed shoes, cream mittens, an egg head with round spectacles, white hair at the nape and a teal flat cap with a dark peak, a mustard kidney palette with three dabs, a brush with a burnt-orange tip, and a brown-black tripod of tapered legs carrying a cream canvas with a teal field and a mustard sun.", "de": "Ein Sonntagsmaler aus einem Kunstschulprospekt der Jahrhundertmitte, gebeugt an der Staffelei: vorgeneigte gebranntorange Keiljacke über ausgestelltem Schoss mit senfgelbem Westenstreifen, petrolfarbene konische Hosen und spitze Schuhe, cremefarbene Fäustlinge, Eierkopf mit runder Brille, weissem Nackenhaar und petrolfarbener Schiebermütze mit dunklem Schirm, senfgelbe Nierenpalette mit drei Tupfern, Pinsel mit gebranntoranger Spitze und ein braunschwarzes Dreibein aus konischen Beinen mit cremefarbener Leinwand, petrolfarbenem Feld und senfgelber Sonne."},
            "proportions": {"en": "Stooped stature 1.62 m with cap, joints and limb lengths of the rig; shoulders 0.41 m; limbs taper by about a third; easel 1.85 m high, front legs 0.66 m apart, back leg 0.92 m behind, canvas 0.50 by 0.60 m on the tray at 0.87 m, palette 0.40 by 0.28 m, brush 0.30 m, as measured.", "de": "Gebeugte Körperhöhe 1,62 m mit Mütze, Gelenke und Gliederlängen des Rigs; Schultern 0,41 m; die Glieder verjüngen sich um etwa ein Drittel; Staffelei 1,85 m hoch, Vorderbeine 0,66 m auseinander, hinteres Bein 0,92 m dahinter, Leinwand 0,50 mal 0,60 m auf der Ablage in 0,87 m Höhe, Palette 0,40 mal 0,28 m, Pinsel 0,30 m, wie gemessen."},
            "simplified": {"en": "Every limb segment is one lathe-turned taper, the hand one flat mitten, the head a turned egg; jacket, skirt, seat, cap and shoes are boxy bodies, the jacket in the frame of the leaning chest; easel legs, mast, brace, tray, canvas, palette and brush are bars and plates in the frame of their own bone, so the three views and the body are one figure in every pose; the spectacles are two cream discs behind the eye lozenges.", "de": "Jedes Gliedsegment ist ein gedrechselter Kegel, die Hand ein flacher Fäustling, der Kopf ein gedrechseltes Ei; Jacke, Schoss, Hosenboden, Mütze und Schuhe sind kantige Körper, die Jacke im Rahmen der geneigten Brust; Staffeleibeine, Mast, Strebe, Ablage, Leinwand, Palette und Pinsel sind Stäbe und Platten im Rahmen ihres eigenen Knochens, sodass die drei Ansichten und der Körper in jeder Pose eine Figur sind; die Brille besteht aus zwei cremefarbenen Scheiben hinter den Augenrauten."},
            "omitted": {"en": "Fingers, thumbs, brows, cheeks, shirt collar and cuffs, lapels, pockets, buttons, socks, soles, spectacle temples and the ferrule of the brush.", "de": "Finger, Daumen, Brauen, Wangen, Hemdkragen und Manschetten, Revers, Taschen, Knöpfe, Socken, Sohlen, Brillenbügel und die Zwinge des Pinsels."},
        }
    )


def s100():
    b.sheet(100)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.09
        b.loft(f"easel-leg-{side}", f"easel-leg-{side}", "own", [(0.0, 0.0, 0.01, 0.012, 4), (1.868, 0.0, 0.014, 0.02, 4)], "brown-black", "oiled-beech", (0.3 if far else 7, 8.3, 0.3))
        b.turned(f"thigh-{side}", f"thigh-{side}", taper(0.405, 0.085, 0.062, n=3), "teal-flat", "wool-trouser", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", taper(0.385, 0.062, 0.04, n=3), "teal-flat", "wool-trouser", (1.1 + d, 1.1, 1.4))
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(-0.068, 0.03, 0.044, 0.028, 3), (-0.02, 0.035, 0.049, 0.044, 4), (0.06, 0.029, 0.043, 0.046, 4), (0.16, 0.006, 0.02, 0.043, 4)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 1), side=z)
        b.loft(f"shoe-tip-{side}", f"toe-{side}", "along", [(0.154, 0.006, 0.02, 0.043, 4), (0.219, -0.006, 0.008, 0.012, 3)], "brown-black", "leather-shoe", (1.21 + d, 2.6, 1.01), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", taper(0.307, 0.058, 0.045, n=3), "burnt-orange-flat", "tweed", (0.5 if far else 6, 5, 5), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", taper(0.242, 0.045, 0.035, n=3), "burnt-orange-flat", "tweed", (0.51 if far else 6.1, 7, 5.1), role="detail")
        b.turned(f"hand-{side}", f"hand-{side}", [(-0.02, 0), (-0.02, 0.022), (0.04, 0.033), (0.088, 0.026), (0.116, 0)], "cream", "skin", (0.49 if far else 6.2, 7.2, 5.2), role="detail", flat=0.6)
        b.loft(f"eye-{side}", "head", "own", [(-0.005, -0.084, 0.003, 0.004, 2), (0.01, -0.088, 0.007, 0.012, 2), (0.025, -0.084, 0.003, 0.004, 2)], "brown-black", "hair", (5.2, 6.3, 6.8), role="detail", side=s * 0.033)
    b.loft("easel-mast", "easel-mast", "own", [(0.0, 0.0, 0.0125, 0.0225, 4), (1.459, 0.0, 0.01, 0.014, 4)], "brown-black", "oiled-beech", (0.4, 8.2, 0.7))
    b.loft("easel-leg-back", "easel-leg-back", "own", [(0.01, 0.0186, 0.01, 0.012, 4), (1.866, 0.0186, 0.012, 0.0175, 4)], "brown-black", "oiled-beech", (0.35, 8.5, 0.31))
    b.loft("easel-brace", "easel-brace", "own", [(0.0, 0.0, 0.0155, 0.0155, 4), (0.52, 0.0, 0.0155, 0.0155, 4)], "brown-black", "oiled-beech", (0.38, 8.25, 0.32))
    b.loft("easel-tray", "easel-tray", "own", [(0.0, 0.0, 0.0155, 0.035, 4), (0.58, 0.0, 0.0155, 0.035, 4)], "brown-black", "oiled-beech", (0.65, 8.1, 0.5))
    b.loft("canvas", "canvas", "own", [(0.0, -0.011, 0.011, 0.25, 6), (0.6, -0.011, 0.011, 0.25, 6)], "cream", "primed-canvas", (0.6, 8, 0.6), role="detail")
    b.loft("painting", "canvas", "own", [(0.07, 0.003, 0.006, 0.2, 6), (0.52, 0.003, 0.006, 0.2, 6)], "teal-flat", "primed-canvas", (0.61, 7.9, 0.55))
    b.turned("brush", "brush", [(0.0, 0), (0.0, 0.01), (0.302, 0.01), (0.302, 0)], "brown-black", "lacquered-brush", (6.3, 7.35, 5.35))
    b.loft("palette", "palette", "own", [(-0.035, 0.0, 0.01, 0.03, 2.5), (0.05, 0.0, 0.01, 0.125, 2.5), (0.16, 0.0, 0.01, 0.142, 2.5), (0.3, 0.0, 0.01, 0.11, 2.5), (0.36, 0.0, 0.01, 0.02, 2.5)], "mustard-flat", "palette-plywood", (0.45, 7.4, 5.25))
    b.loft("seat", "pelvis", "upright", [(0.75, 0.02, 0.125, 0.168, 4), (1.0, 0.01, 0.11, 0.14, 4)], "teal", "wool-trouser", (3, 2, 3))
    b.loft("jacket-skirt", "torso", "upright", [(0.78, 0.03, 0.15, 0.185, 4), (1.12, 0.045, 0.14, 0.185, 3.5)], "burnt-orange", "tweed", (3.5, 3, 3.5))
    b.loft("jacket", "chest", "own", [(-0.07, -0.06, 0.14, 0.175, 3.5), (0.2, -0.03, 0.135, 0.203, 3.5), (0.25, -0.02, 0.11, 0.19, 3.5), (0.285, -0.01, 0.065, 0.1, 3)], "burnt-orange", "tweed", 4)
    b.loft("waistcoat", "chest", "own", [(-0.02, -0.199, 0.008, 0.032, 4), (0.12, -0.19, 0.008, 0.032, 4)], "mustard-flat", "wool-knit", (4.1, 4.1, 3.95))
    b.turned("head", "head", [(-0.17, 0), (-0.17, 0.044), (-0.09, 0.048), (-0.045, 0.08), (0.02, 0.097), (0.075, 0.088), (0.135, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.78)
    b.loft("hair-white", "head", "own", [(-0.03, 0.055, 0.04, 0.062, 2.5), (0.05, 0.05, 0.05, 0.078, 2.5)], "cream", "hair", (5.1, 5.8, 7.05), role="detail")
    b.loft("cap", "head", "own", [(0.06, 0.0, 0.105, 0.088, 2.6), (0.11, -0.012, 0.113, 0.086, 2.8), (0.15, -0.02, 0.065, 0.055, 2.5)], "teal-flat", "cap-tweed", (5.3, 6.4, 7.3))
    b.loft("cap-brim", "head", "own", [(0.04, -0.115, 0.05, 0.07, 2.5), (0.066, -0.125, 0.05, 0.07, 2.5)], "brown-black", "cap-tweed", (5.35, 6.45, 7.2))
    b.close(
        {
            "essence": {"en": "The Sunday painter of 1:50 with a coarser cut: stooped burnt-orange wedge jacket and skirt with the mustard waistcoat strip, teal tapers for the legs, cream mittens, egg head with white nape hair under the teal flat cap, mustard kidney palette, brush, and the brown-black tripod with its cream canvas and teal field.", "de": "Der Sonntagsmaler von 1:50 mit gröberem Schnitt: gebeugte gebranntorange Keiljacke und Schoss mit senfgelbem Westenstreifen, petrolfarbene Kegel für die Beine, cremefarbene Fäustlinge, Eierkopf mit weissem Nackenhaar unter der petrolfarbenen Schiebermütze, senfgelbe Nierenpalette, Pinsel und das braunschwarze Dreibein mit cremefarbener Leinwand und petrolfarbenem Feld."},
            "proportions": {"en": "Painter and easel measures as 1:50; thin parts are drawn at least 20 mm thick so they print: brush and palette 20 mm, easel legs 20 to 28 mm; the eye lozenges are enlarged to 24 by 30 mm.", "de": "Masse von Maler und Staffelei wie 1:50; Dünnes ist mindestens 20 mm dick gezeichnet, damit es druckt: Pinsel und Palette 20 mm, Staffeleibeine 20 bis 28 mm; die Augenrauten sind auf 24 mal 30 mm vergrössert."},
            "simplified": {"en": "Against 1:50: nose and neck merged into the egg of the head, bristles into the brush; trousers and sleeves are printed solid without halftone.", "de": "Gegenüber 1:50: Nase und Hals im Ei des Kopfes aufgegangen, Borsten im Pinsel; Hosen und Ärmel sind ohne Raster im Vollton gedruckt."},
            "omitted": {"en": "Against 1:50: mouth, ears, spectacles, the three paint dabs, the painted sun and the stay of the back leg.", "de": "Gegenüber 1:50: Mund, Ohren, Brille, die drei Farbtupfer, die gemalte Sonne und die Spreize des hinteren Beins."},
        }
    )


def s200():
    b.sheet(200)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.09
        b.loft(f"easel-leg-{side}", f"easel-leg-{side}", "own", [(0.0, 0.0, 0.018, 0.018, 4), (1.868, 0.0, 0.018, 0.02, 4)], "brown-black", "oiled-beech", (0.3 if far else 7, 8.3, 0.3))
        b.turned(f"thigh-{side}", f"thigh-{side}", [(-0.07, 0), (0.0, 0.085), (0.405, 0.062), (0.405, 0)], "teal-flat", "wool-trouser", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", [(-0.05, 0), (0.0, 0.062), (0.385, 0.04), (0.385, 0)], "teal-flat", "wool-trouser", (1.1 + d, 1.1, 1.4))
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(-0.068, 0.03, 0.044, 0.03, 3), (0.0, 0.035, 0.049, 0.046, 4), (0.11, 0.02, 0.034, 0.045, 4), (0.219, 0.0, 0.014, 0.022, 3)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 1), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", [(-0.05, 0), (0.0, 0.058), (0.307, 0.046), (0.307, 0)], "burnt-orange-flat", "tweed", (0.5 if far else 6, 5, 5))
        b.turned(f"forearm-{side}", f"forearm-{side}", [(-0.04, 0), (0.0, 0.046), (0.242, 0.036), (0.242, 0)], "burnt-orange-flat", "tweed", (0.51 if far else 6.1, 7, 5.1))
        b.turned(f"hand-{side}", f"hand-{side}", [(-0.02, 0), (-0.02, 0.026), (0.045, 0.034), (0.116, 0)], "cream", "skin", (0.49 if far else 6.2, 7.2, 5.2), flat=0.75)
    b.loft("easel-mast", "easel-mast", "own", [(0.0, 0.0, 0.018, 0.0225, 4), (1.459, 0.0, 0.018, 0.018, 4)], "brown-black", "oiled-beech", (0.4, 8.2, 0.7))
    b.loft("easel-leg-back", "easel-leg-back", "own", [(0.01, 0.0186, 0.018, 0.018, 4), (1.866, 0.0186, 0.018, 0.018, 4)], "brown-black", "oiled-beech", (0.35, 8.5, 0.31))
    b.loft("easel-tray", "easel-tray", "own", [(0.0, 0.0, 0.018, 0.035, 4), (0.58, 0.0, 0.018, 0.035, 4)], "brown-black", "oiled-beech", (0.65, 8.1, 0.5))
    b.loft("canvas", "canvas", "own", [(0.0, -0.012, 0.018, 0.25, 6), (0.6, -0.012, 0.018, 0.25, 6)], "cream", "primed-canvas", (0.6, 8, 0.6), role="detail")
    b.turned("brush", "brush", [(0.0, 0), (0.0, 0.018), (0.302, 0.018), (0.302, 0)], "brown-black", "lacquered-brush", (6.3, 7.35, 5.35))
    b.loft("palette", "palette", "own", [(-0.035, 0.0, 0.018, 0.04, 2.5), (0.1, 0.0, 0.018, 0.14, 2.5), (0.28, 0.0, 0.018, 0.12, 2.5), (0.36, 0.0, 0.018, 0.03, 2.5)], "mustard-flat", "palette-plywood", (0.45, 7.4, 5.25))
    b.loft("seat", "pelvis", "upright", [(0.75, 0.02, 0.125, 0.168, 4), (1.0, 0.01, 0.11, 0.14, 4)], "teal-flat", "wool-trouser", (3, 2, 3))
    b.loft("jacket-skirt", "torso", "upright", [(0.78, 0.03, 0.15, 0.185, 4), (1.12, 0.045, 0.14, 0.185, 3.5)], "burnt-orange-flat", "tweed", (3.5, 3, 3.5))
    b.loft("jacket", "chest", "own", [(-0.07, -0.06, 0.14, 0.175, 3.5), (0.22, -0.028, 0.135, 0.203, 3.5), (0.285, -0.01, 0.075, 0.12, 3.5)], "burnt-orange-flat", "tweed", 4)
    b.turned("head", "head", [(-0.17, 0), (-0.17, 0.046), (-0.06, 0.07), (0.02, 0.097), (0.135, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.78)
    b.loft("cap", "head", "own", [(0.045, -0.06, 0.16, 0.088, 2.6), (0.09, -0.01, 0.112, 0.088, 2.8), (0.15, -0.02, 0.065, 0.055, 2.5)], "teal-flat", "cap-tweed", (5.3, 6.4, 7.3))
    b.close(
        {
            "essence": {"en": "A stencil of the painter at his easel: stooped burnt-orange wedge jacket with skirt, teal leg tapers, brown-black shoe wedges, cream mittens, cream egg head under a teal peaked cap, the mustard kidney palette as the one accent, a brush stick, and the brown-black tripod with mast, tray and a cream canvas.", "de": "Der Maler an der Staffelei als Schablone: gebeugte gebranntorange Keiljacke mit Schoss, petrolfarbene Beinkegel, braunschwarze Schuhkeile, cremefarbene Fäustlinge, cremefarbener Eierkopf unter petrolfarbener Schirmmütze, die senfgelbe Nierenpalette als einziger Akzent, ein Pinselstab und das braunschwarze Dreibein mit Mast, Ablage und cremefarbener Leinwand."},
            "proportions": {"en": "Painter and easel measures as 1:50; thin carriers are thickened to at least 36 mm so they print: easel legs, mast and tray 36 to 45 mm, canvas, palette and brush 36 mm thick.", "de": "Masse von Maler und Staffelei wie 1:50; dünne Träger sind auf mindestens 36 mm verstärkt, damit sie drucken: Staffeleibeine, Mast und Ablage 36 bis 45 mm, Leinwand, Palette und Pinsel 36 mm dick."},
            "simplified": {"en": "Against 1:100: shoe and toe as one wedge on the foot, cap peak merged into the cap; every colour is printed solid; head and canvas keep a key line (the canvas is cream on cream paper and is what the scene is about).", "de": "Gegenüber 1:100: Schuh und Spitze als ein Keil am Fuss, Mützenschirm in der Mütze aufgegangen; jede Farbe ist im Vollton gedruckt; Kopf und Leinwand behalten eine Konturlinie (die Leinwand ist cremefarben auf cremefarbenem Papier und das Thema der Szene)."},
            "omitted": {"en": "Against 1:100: eyes, white hair, waistcoat strip, the teal field of the canvas, the easel brace and the key lines of sleeves and hands.", "de": "Gegenüber 1:100: Augen, weisses Haar, Westenstreifen, das petrolfarbene Feld der Leinwand, die Staffeleistrebe und die Konturlinien von Ärmeln und Händen."},
        }
    )


def s500():
    b.sheet(500)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.09
        b.loft(f"easel-leg-{side}", f"easel-leg-{side}", "own", [(0.0, 0.0, 0.04, 0.04, 4), (1.868, 0.0, 0.04, 0.04, 4)], "brown-black", "oiled-beech", (0.3 if far else 7, 8.3, 0.3))
        b.turned(f"thigh-{side}", f"thigh-{side}", [(-0.07, 0), (0.0, 0.085), (0.405, 0.064), (0.405, 0)], "teal-flat", "wool-trouser", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", [(-0.05, 0), (0.0, 0.064), (0.385, 0.042), (0.385, 0)], "teal-flat", "wool-trouser", (1.1 + d, 1.1, 1.4))
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(-0.068, 0.03, 0.044, 0.04, 3), (0.05, 0.03, 0.044, 0.046, 4), (0.219, 0.008, 0.022, 0.04, 3)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 1), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", [(-0.05, 0), (0.0, 0.058), (0.307, 0.048), (0.307, 0)], "burnt-orange-flat", "tweed", (0.5 if far else 6, 5, 5))
        b.turned(f"forearm-{side}", f"forearm-{side}", [(-0.04, 0), (0.0, 0.048), (0.32, 0.04), (0.36, 0)], "burnt-orange-flat", "tweed", (0.51 if far else 6.1, 7, 5.1))
    b.loft("easel-leg-back", "easel-leg-back", "own", [(0.03, 0.0186, 0.04, 0.04, 4), (1.866, 0.0186, 0.04, 0.04, 4)], "brown-black", "oiled-beech", (0.35, 8.5, 0.31))
    b.loft("canvas", "canvas", "own", [(0.0, -0.02, 0.04, 0.25, 6), (0.6, -0.02, 0.04, 0.25, 6)], "cream", "primed-canvas", (0.6, 8, 0.6), role="detail")
    b.loft("palette", "palette", "own", [(-0.035, 0.0, 0.04, 0.05, 2.5), (0.12, 0.0, 0.04, 0.14, 2.5), (0.36, 0.0, 0.04, 0.05, 2.5)], "mustard-flat", "palette-plywood", (0.45, 7.4, 5.25))
    b.loft("jacket-skirt", "torso", "upright", [(0.76, 0.025, 0.14, 0.18, 4), (1.12, 0.045, 0.14, 0.185, 3.5)], "burnt-orange-flat", "tweed", (3.5, 3, 3.5))
    b.loft("jacket", "chest", "own", [(-0.07, -0.06, 0.14, 0.175, 3.5), (0.22, -0.028, 0.135, 0.203, 3.5), (0.285, -0.01, 0.075, 0.12, 3.5)], "burnt-orange-flat", "tweed", 4)
    b.turned("head", "head", [(-0.17, 0), (-0.17, 0.05), (-0.05, 0.075), (0.02, 0.097), (0.135, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.78)
    b.loft("cap", "head", "own", [(0.045, -0.06, 0.16, 0.088, 2.6), (0.15, -0.02, 0.075, 0.06, 2.6)], "brown-black", "cap-tweed", (5.3, 6.4, 7.3))
    b.close(
        {
            "essence": {"en": "A pictogram of the painter at his easel, 3.7 mm tall: a stooped burnt-orange wedge on teal legs, brown-black shoe wedges and peaked cap, a cream head, a mustard palette, and a brown-black tripod holding a cream canvas.", "de": "Der Maler an der Staffelei als Piktogramm, 3,7 mm hoch: gebeugter gebranntoranger Keil auf petrolfarbenen Beinen, braunschwarze Schuhkeile und Schirmmütze, cremefarbener Kopf, senfgelbe Palette und ein braunschwarzes Dreibein mit cremefarbener Leinwand."},
            "proportions": {"en": "Painter and easel measures as 1:50; everything thin is drawn 80 mm thick so it prints: the three easel legs 80 mm, canvas and palette 80 mm thick, shank 84 mm at the ankle, forearm 80 mm at the wrist; the forearm runs on as the hand, 0.36 m from the elbow.", "de": "Masse von Maler und Staffelei wie 1:50; alles Dünne ist 80 mm dick gezeichnet, damit es druckt: die drei Staffeleibeine 80 mm, Leinwand und Palette 80 mm dick, Unterschenkel 84 mm am Knöchel, Unterarm 80 mm am Handgelenk; der Unterarm läuft als Hand weiter, 0,36 m ab Ellbogen."},
            "simplified": {"en": "Against 1:200: trouser seat merged into the jacket skirt, hand into the forearm, mast and tray into the canvas and the legs; the cap takes the brown-black of the shoes, so three inks remain on cream besides the mustard palette (0.40 by 0.28 m, the one accent large enough for a pictogram), all solid; head and canvas keep a key line.", "de": "Gegenüber 1:200: Hosenboden im Jackenschoss aufgegangen, Hand im Unterarm, Mast und Ablage in Leinwand und Beinen; die Mütze nimmt das Braunschwarz der Schuhe an, sodass neben der senfgelben Palette (0,40 mal 0,28 m, der einzige Akzent, der für ein Piktogramm gross genug ist) drei Farben auf Creme bleiben, alle im Vollton; Kopf und Leinwand behalten eine Konturlinie."},
            "omitted": {"en": "Against 1:200: the brush (36 mm, below the 100 mm a pictogram can print) and the teal of the cap.", "de": "Gegenüber 1:200: der Pinsel (36 mm, unter den 100 mm, die ein Piktogramm drucken kann) und das Petrol der Mütze."},
        }
    )


s50()
s100()
s200()
s500()
b.write({"en": "Drawn as a Sunday painter of a mid-century art-school prospectus in four spot inks on cream: stooped burnt-orange wedge jacket, teal trousers and flat cap, mustard palette and waistcoat, a brown-black tripod easel with a cream canvas; one figure for the drawing and the body at every scale.", "de": "Als Sonntagsmaler eines Kunstschulprospekts der Jahrhundertmitte in vier Schmuckfarben auf Creme gezeichnet: gebeugte gebranntorange Keiljacke, petrolfarbene Hosen und Schiebermütze, senfgelbe Palette und Weste, braunschwarze Dreibeinstaffelei mit cremefarbener Leinwand; eine Figur für Zeichnung und Körper in jedem Maßstab."})
