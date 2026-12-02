"""🎨 Goofy painter at an easel, handcrafted at 1:50, 1:100, 1:200 and 1:500: a stooped cream bobble head under a cocoa flat cap with cream side tufts and sky spectacles, a grass-green jacket pear, a sky trouser ball, ink hose limbs, cream mittens and cocoa bump shoes; a cherry brush with a sky bristle blob, a cocoa palette cushion with three paint dots, and a sunflower hose easel carrying a cream canvas cushion with a cherry sun.

Every number is placed by hand in rest-pose metres (ahead, up, left; the floor lies at -0.014) or in the frame of the bone; each part is one round body that is the solid and its drawing (`c_kit.py`), so the brush stroke, the mixing and the step back move drawing and model alike.

Usage: python3 painter-at-easel.py [50 100 200 500]
"""
import sys

from c_kit import Kit, text

SLUG = "👤️humans/painter-at-easel"
SKIN, HAIR, TWEED, TROUSER, SHOE, CAP, FRAME, BEECH, CANVAS, BRUSH, PALETTE = "skin", "hair", "tweed", "wool-trouser", "leather-shoe", "cap-tweed", "spectacle-frame", "oiled-beech", "primed-canvas", "lacquered-brush", "palette-plywood"
SIDES = (("l", 1), ("r", -1))
F = -0.014


def build(scale):
    k = Kit(SLUG, scale, pen=0.04 if scale == 500 else None)
    s = {50: 0, 100: 1, 200: 2, 500: 3}[scale]
    pick = lambda *values: values[s]
    arm, leg = pick(0.027, 0.029, 0.033, 0.041), pick(0.03, 0.032, 0.036, 0.045)
    under = {"e": -0.3}
    for side, m in SIDES:
        k.noodle("thigh-" + side, "thigh-" + side, "ink", TROUSER, 0.02, 0.4046, leg, near=under)
        k.noodle("shank-" + side, "shank-" + side, "ink", TROUSER, 0.0, 0.395, leg, near=under)
        z = m * 0.094
        if s == 0:
            k.egg("shoe-" + side, "foot-" + side, "shade", SHOE, "x", [(-0.08, F + 0.048, 0.034, 0.044), (-0.056, F + 0.06, 0.06, 0.068), (0.0, F + 0.066, 0.066, 0.078), (0.085, F + 0.062, 0.062, 0.082), (0.165, F + 0.052, 0.052, 0.074), (0.218, F + 0.04, 0.04, 0.056), (0.242, F + 0.03, 0.026, 0.034)], cz=z)
        elif s == 1:
            k.egg("shoe-" + side, "foot-" + side, "shade", SHOE, "x", [(-0.078, F + 0.05, 0.04, 0.05), (-0.036, F + 0.066, 0.066, 0.078), (0.08, F + 0.064, 0.064, 0.084), (0.195, F + 0.05, 0.05, 0.068), (0.242, F + 0.034, 0.03, 0.04)], cz=z)
        elif s == 2:
            k.bead("shoe-" + side, "foot-" + side, "shade", SHOE, (0.08, F + 0.078, m * 0.1), (0.162, 0.078, 0.088), along="x")
        else:
            k.bead("shoe-" + side, "foot-" + side, "shade", SHOE, (0.07, F + 0.1, m * 0.11), (0.165, 0.1, 0.1), along="x")
    if s == 0:
        k.egg("trousers", "pelvis", "sky", TROUSER, "y", [(0.71, 0.0, 0.056, 0.07), (0.724, 0.0, 0.1, 0.122), (0.756, 0.0, 0.132, 0.16), (0.81, 0.0, 0.146, 0.174), (0.88, -0.004, 0.144, 0.17), (0.94, -0.01, 0.128, 0.15), (0.98, -0.014, 0.096, 0.112), (1.0, -0.016, 0.052, 0.06)], exponent=2.3)
        k.egg("jacket", "chest", "grass", TWEED, "y", [(0.9, -0.03, 0.06, 0.07), (0.915, -0.03, 0.105, 0.124), (0.94, -0.03, 0.132, 0.158), (1.0, -0.026, 0.148, 0.176), (1.08, -0.016, 0.146, 0.172), (1.15, -0.004, 0.132, 0.154), (1.21, 0.01, 0.11, 0.126), (1.255, 0.024, 0.08, 0.09), (1.28, 0.032, 0.044, 0.05)])
        k.bead("button-top", "chest", "sunflower", TWEED, (0.126, 1.1, 0.0), (0.016, 0.03, 0.03), role="detail")
        k.bead("button-low", "chest", "sunflower", TWEED, (0.122, 1.0, 0.0), (0.016, 0.03, 0.03), role="detail")
    elif s == 1:
        k.egg("trousers", "pelvis", "sky", TROUSER, "y", [(0.71, 0.0, 0.064, 0.08), (0.74, 0.0, 0.124, 0.15), (0.82, 0.0, 0.146, 0.174), (0.92, -0.008, 0.134, 0.158), (0.98, -0.014, 0.096, 0.112), (1.0, -0.016, 0.052, 0.06)], exponent=2.3)
        k.egg("jacket", "chest", "grass", TWEED, "y", [(0.9, -0.03, 0.06, 0.07), (0.93, -0.03, 0.126, 0.15), (1.01, -0.025, 0.148, 0.176), (1.13, -0.008, 0.136, 0.16), (1.22, 0.012, 0.104, 0.118), (1.28, 0.032, 0.044, 0.05)])
    elif s == 2:
        k.bead("trousers", "pelvis", "sky", TROUSER, (-0.004, 0.845, 0.0), (0.148, 0.15, 0.176))
        k.bead("jacket", "chest", "grass", TWEED, (-0.012, 1.075, 0.0), (0.15, 0.2, 0.178))
    else:
        k.bead("trousers", "pelvis", "sky", TROUSER, (-0.004, 0.835, 0.0), (0.164, 0.165, 0.196))
        k.bead("jacket", "chest", "grass", TWEED, (-0.012, 1.075, 0.0), (0.166, 0.2, 0.204))
    for side, m in SIDES:
        k.noodle("arm-" + side, "arm-" + side, "ink", TWEED, 0.0, 0.3069, arm, near=under)
        k.noodle("forearm-" + side, "forearm-" + side, "ink", TWEED, 0.0, 0.2418, arm)
    if s == 0:
        k.egg("head", "head", "cream", SKIN, "y", [(1.18, 0.12, 0.054, 0.066), (1.194, 0.12, 0.1, 0.12), (1.222, 0.123, 0.14, 0.168), (1.266, 0.127, 0.167, 0.2), (1.33, 0.132, 0.182, 0.226), (1.402, 0.137, 0.186, 0.234), (1.474, 0.141, 0.181, 0.228), (1.538, 0.144, 0.165, 0.206), (1.59, 0.146, 0.139, 0.172), (1.628, 0.147, 0.105, 0.128), (1.652, 0.148, 0.068, 0.082), (1.664, 0.148, 0.035, 0.042)])
    elif s == 1:
        k.egg("head", "head", "cream", SKIN, "y", [(1.18, 0.12, 0.064, 0.078), (1.208, 0.122, 0.126, 0.152), (1.276, 0.128, 0.171, 0.206), (1.394, 0.136, 0.186, 0.234), (1.502, 0.142, 0.175, 0.218), (1.588, 0.146, 0.14, 0.174), (1.642, 0.148, 0.088, 0.106), (1.664, 0.148, 0.04, 0.048)])
    else:
        k.bead("head", "head", "cream", SKIN, (0.136, 1.422, 0.0), (0.186, 0.243, 0.234))
    top = {"f": 0.1}
    if s <= 1:
        for side, m in SIDES:
            k.bead("tuft-" + side, "head", "cream", HAIR, (0.05, 1.5, m * 0.204), pick((0.06, 0.07, 0.05), (0.064, 0.074, 0.054)))
    k.bead("cap", "head", "shade", CAP, (pick(0.15, 0.15, 0.152, 0.16), pick(1.628, 1.628, 1.626, 1.612), 0.0), pick((0.19, 0.058, 0.222), (0.19, 0.06, 0.222), (0.192, 0.07, 0.224), (0.2, 0.09, 0.228)), near=top)
    if s <= 2:
        k.bead("cap-peak", "head", "shade", CAP, (pick(0.318, 0.316, 0.312), pick(1.598, 1.598, 1.596), 0.0), pick((0.07, 0.03, 0.12), (0.072, 0.04, 0.124), (0.078, 0.058, 0.13)), near=top)
        if s <= 1:
            for side, m in SIDES:
                k.bead("lens-" + side, "head", "sky", FRAME, (pick(0.3, 0.298), 1.44, m * pick(0.086, 0.09)), pick((0.016, 0.06, 0.05), (0.02, 0.064, 0.054)))
        eye = pick((0.012, 0.04, 0.022), (0.014, 0.044, 0.026), (0.02, 0.048, 0.042))
        for side, m in SIDES:
            k.bead("eye-" + side, "head", "ink", SKIN, (pick(0.314, 0.314, 0.3), 1.44, m * pick(0.086, 0.09, 0.094)), eye, role="detail")
    k.bead("nose", "head", "cherry", SKIN, (pick(0.33, 0.328, 0.324, 0.316), 1.364, 0.0), pick((0.037, 0.035, 0.041), (0.045, 0.044, 0.047), (0.06, 0.058, 0.062), (0.072, 0.07, 0.076)))
    if s == 0:
        k.bend("smile", "head", "ink", SKIN, [(0.27, 1.326, -0.104, 0.008), (0.285, 1.3, -0.068, 0.016), (0.3, 1.284, 0.0, 0.02), (0.285, 1.3, 0.068, 0.016), (0.27, 1.326, 0.104, 0.008)], role="detail", sagittal=False)
    for side, m in SIDES:
        hand = "hand-" + side
        if s == 0:
            k.noodle("cuff-" + side, hand, "cream", SKIN, -0.014, 0.01, 0.044)
            k.own("palm-" + side, hand, "cream", SKIN, [(0.0, 0.0, 0.032, 0.029), (0.028, 0.0, 0.056, 0.046), (0.072, 0.0, 0.064, 0.052), (0.11, 0.0, 0.054, 0.044), (0.13, 0.0, 0.032, 0.029)])
            k.own_rope("thumb-" + side, hand, "cream", SKIN, (0.038, 0.048, 0.0), (0.074, 0.104, 0.0), 0.024)
            for name, v in (("index", 0.044), ("middle", 0.0), ("little", -0.044)):
                k.noodle(name + "-" + side, hand, "cream", SKIN, 0.11, 0.162, 0.025, v=v)
        elif s == 1:
            k.own("palm-" + side, hand, "cream", SKIN, [(-0.01, 0.0, 0.035, 0.033), (0.03, 0.0, 0.061, 0.051), (0.088, 0.0, 0.071, 0.057), (0.146, 0.0, 0.061, 0.049), (0.18, 0.0, 0.033, 0.029)])
            k.own_rope("thumb-" + side, hand, "cream", SKIN, (0.04, 0.05, 0.0), (0.072, 0.098, 0.0), 0.034)
        else:
            k.own_bead("palm-" + side, hand, "cream", SKIN, (pick(0, 0, 0.078, 0.073), 0.0, 0.0), pick(0, 0, (0.098, 0.08, 0.07), (0.113, 0.1, 0.09)))
    handle = pick(0.025, 0.04, 0.05, 0.055)
    k.noodle("brush", "brush", "cherry", BRUSH, 0.0, pick(0.235, 0.225, 0.25, 0.245), handle)
    if s <= 1:
        k.own_bead("bristles", "brush", "sky", BRUSH, (pick(0.288, 0.292), 0.0, 0.0), pick((0.042, 0.032, 0.032), (0.05, 0.046, 0.046)))
    flat = pick(0.028, 0.04, 0.06, 0.06)
    k.own("palette", "palette", "shade", PALETTE, pick([(-0.04, 0.0, flat * 0.7, 0.07), (0.0, 0.0, flat * 0.94, 0.12), (0.08, 0.0, flat, 0.14), (0.24, 0.0, flat, 0.14), (0.32, 0.0, flat * 0.94, 0.115), (0.36, 0.0, flat * 0.7, 0.06)], [(-0.04, 0.0, flat * 0.7, 0.08), (0.03, 0.0, flat, 0.134), (0.26, 0.0, flat, 0.136), (0.36, 0.0, flat * 0.7, 0.07)], [(-0.04, 0.0, flat * 0.7, 0.085), (0.04, 0.0, flat, 0.136), (0.26, 0.0, flat, 0.136), (0.36, 0.0, flat * 0.7, 0.08)], [(-0.04, 0.0, flat * 0.7, 0.09), (0.05, 0.0, flat, 0.138), (0.26, 0.0, flat, 0.138), (0.36, 0.0, flat * 0.7, 0.09)]))
    dots = pick((("cherry", 0.1, 0.06), ("sky", 0.2, 0.068), ("sunflower", 0.27, -0.02)), (("cherry", 0.09, 0.056), ("sky", 0.2, 0.064), ("sunflower", 0.28, -0.03)), (("cherry", 0.17, 0.02),), ())
    for sw, a, w in dots:
        k.own_bead("paint-" + sw, "palette", sw, PALETTE, (a, 0.0, w), pick((0.034, 0.04, 0.034), (0.042, 0.054, 0.042), (0.062, 0.076, 0.062)), near={"p": 0.2, "e": 0.2, "f": 0.2})
    tube = pick(0.026, 0.04, 0.055, 0.06)
    k.noodle("easel-leg-back", "easel-leg-back", "sunflower", BEECH, tube + 0.01, 1.8563 - tube, tube)
    for side, m in SIDES:
        k.noodle("easel-leg-" + side, "easel-leg-" + side, "sunflower", BEECH, tube + 0.01, 1.868 - tube, tube)
    k.noodle("easel-mast", "easel-mast", "sunflower", BEECH, 0.0, 1.459 - tube, tube)
    if s <= 1:
        k.noodle("easel-brace", "easel-brace", "sunflower", BEECH, 0.0, 0.52, tube)
    k.noodle("easel-tray", "easel-tray", "sunflower", BEECH, 0.0, 0.58, pick(0.034, 0.044, 0.058, 0.062))
    board = pick(0.026, 0.04, 0.06, 0.06)
    k.own("canvas", "canvas", "cream", CANVAS, pick([(0.0, -0.012, board * 0.62, 0.2), (0.02, -0.012, board * 0.92, 0.24), (0.06, -0.012, board, 0.25), (0.54, -0.012, board, 0.25), (0.58, -0.012, board * 0.92, 0.24), (0.6, -0.012, board * 0.62, 0.2)], [(0.0, -0.012, board * 0.7, 0.21), (0.04, -0.012, board, 0.25), (0.56, -0.012, board, 0.25), (0.6, -0.012, board * 0.7, 0.21)], [(0.0, -0.012, board * 0.7, 0.215), (0.05, -0.012, board, 0.25), (0.55, -0.012, board, 0.25), (0.6, -0.012, board * 0.7, 0.215)], [(0.0, -0.012, board * 0.7, 0.22), (0.06, -0.012, board, 0.25), (0.54, -0.012, board, 0.25), (0.6, -0.012, board * 0.7, 0.22)]), exponent=3)
    marks = pick((("cherry", 0.4, 0.08, 0.085, 0.08), ("sky", 0.2, -0.05, 0.08, 0.14), ("grass", 0.09, 0.1, 0.05, 0.09)), (("cherry", 0.4, 0.07, 0.09, 0.085), ("sky", 0.17, -0.02, 0.09, 0.16)), (("cherry", 0.32, 0.03, 0.12, 0.12),), ())
    for sw, a, w, ra, rw in marks:
        k.own_bead("painted-" + sw, "canvas", sw, CANVAS, (a, board * 0.4, w), (ra, board * 1.2, rw), near={"e": -0.05, "f": -0.3})
    k.finish()
    essence = pick(
        text("A stooped, beaming bobble-headed painter: flat cap, white side tufts, sky spectacles, a grass jacket pear, a cherry brush raised to a fat cream canvas on a sunflower noodle easel, the paint-dotted palette in the other mitten.", "Ein gebeugter, strahlender Maler mit Wackelkopf: Schiebermütze, weiße Seitenbüschel, himmelblaue Brille, eine grasgrüne Jackenbirne, ein kirschroter Pinsel an einer dicken cremefarbenen Leinwand auf einer gelben Nudelstaffelei, die farbgetupfte Palette im anderen Fäustling."),
        text("The toy painter: bobble head with cap, peak, tufts and spectacles, jacket, trouser ball, hoses, mittens and shoes; brush with bristle blob, palette with three dots, the easel of six hoses and the canvas with a sun and a sky.", "Der Spielzeugmaler: Wackelkopf mit Mütze, Schirm, Büscheln und Brille, Jacke, Hosenkugel, Schläuche, Fäustlinge und Schuhe; Pinsel mit Borstenklecks, Palette mit drei Tupfen, die Staffelei aus sechs Schläuchen und die Leinwand mit Sonne und Himmel."),
        text("The pictogram painter: a big capped head on a grass ball and a sky ball, hoses with ball hands, a cherry brush and a cocoa palette, in front of a sunflower tripod with a cream slab and one cherry sun.", "Der Piktogramm-Maler: ein großer Kopf mit Mütze auf grüner und blauer Kugel, Schläuche mit Kugelhänden, ein Kirschpinsel und eine Kakaopalette, vor einem gelben Dreibein mit cremefarbener Platte und einer Kirschsonne."),
        text("Confetti: a cream head ball with a cocoa top and cherry nose, a grass and a sky ball on fat ink hoses, a cherry stick, a cocoa blob, and a sunflower tripod holding a cream slab.", "Konfetti: eine cremefarbene Kopfkugel mit Kakaohaube und Kirschnase, eine grüne und eine blaue Kugel auf dicken Tuscheschläuchen, ein Kirschstab, ein Kakaoklecks und ein gelbes Dreibein mit cremefarbener Platte."))
    proportions = pick(
        text("Head 0.48 m of 1.66 m, 0.47 m wide and 0.37 m deep, hung 0.14 m ahead of the hips by the stoop; jacket 0.35 m, trousers 0.35 m wide. The easel keeps its own feet, its 1.86 m height and the 0.5 m by 0.6 m canvas; its beech laths are 0.05 m hoses, the canvas a 0.05 m cushion, the palette 0.4 m by 0.28 m and 0.06 m fat, the brush a 0.05 m hose 0.3 m long.", "Kopf 0,48 m von 1,66 m, 0,47 m breit und 0,37 m tief, durch die gebeugte Haltung 0,14 m vor der Hüfte; Jacke 0,35 m, Hose 0,35 m breit. Die Staffelei behält ihre Füße, ihre 1,86 m Höhe und die Leinwand von 0,5 m mal 0,6 m; ihre Buchenleisten sind 0,05-m-Schläuche, die Leinwand ein 0,05-m-Kissen, die Palette 0,4 m mal 0,28 m und 0,06 m dick, der Pinsel ein 0,05-m-Schlauch von 0,3 m Länge."),
        text("Head as at 1:50; eyes 0.05 m, lenses 0.11 m, nose 0.09 m, peak 0.08 m thick; easel hoses, canvas, palette and brush swollen to 0.08 m, paint dots to 0.08 m.", "Kopf wie bei 1:50; Augen 0,05 m, Gläser 0,11 m, Nase 0,09 m, Schirm 0,08 m dick; Staffeleischläuche, Leinwand, Palette und Pinsel auf 0,08 m, Farbtupfen auf 0,08 m geschwollen."),
        text("Head as at 1:50; nose swollen to 0.12 m, eye dots 0.08 m, hoses 1.2 times, hands 0.16 m balls; easel hoses 0.11 m, canvas and palette 0.12 m thick, brush 0.1 m, the sun 0.24 m.", "Kopf wie bei 1:50; Nase auf 0,12 m geschwollen, Augenpunkte 0,08 m, Schläuche 1,2-fach, Hände 0,16-m-Kugeln; Staffeleischläuche 0,11 m, Leinwand und Palette 0,12 m dick, Pinsel 0,1 m, die Sonne 0,24 m."),
        text("Head as at 1:50; nose swollen to 0.15 m (twice), hoses 1.5 times, hands and shoes 0.2 m balls, easel hoses 0.12 m, brush 0.11 m; drawn with the 0.04 mm pen of small figures.", "Kopf wie bei 1:50; Nase auf 0,15 m geschwollen (doppelt), Schläuche 1,5-fach, Hände und Schuhe 0,2-m-Kugeln, Staffeleischläuche 0,12 m, Pinsel 0,11 m; mit dem 0,04-mm-Stift kleiner Figuren gezeichnet."))
    simplified = pick(
        text("Jacket and trousers are a pear on the chest and a ball on the pelvis with two sunflower buttons; sleeves and legs are ink hoses; the hand is cuff, palm, thumb and three finger bumps; the flat cap is a low dome with a peak, the white hair two cream tufts, the spectacles two sky discs under the pie eyes. Each easel lath is one hose on its own bone (two front legs, back leg, mast, brace, tray); the canvas is a rounded cushion with three painted blobs, the palette a cushion with three paint dots, the brush a hose with a bristle blob.", "Jacke und Hose sind eine Birne an der Brust und eine Kugel am Becken mit zwei gelben Knöpfen; Ärmel und Beine sind Tuscheschläuche; die Hand ist Manschette, Handfläche, Daumen und drei Fingerhöcker; die Schiebermütze ist eine flache Kuppel mit Schirm, das weiße Haar zwei cremefarbene Büschel, die Brille zwei blaue Scheiben unter den Augen. Jede Staffeleileiste ist ein Schlauch an ihrem eigenen Knochen (zwei Vorderbeine, Hinterbein, Mast, Strebe, Ablage); die Leinwand ist ein rundes Kissen mit drei gemalten Klecksen, die Palette ein Kissen mit drei Farbtupfen, der Pinsel ein Schlauch mit Borstenklecks."),
        text("Fingers and cuff merged into a mitten with a thumb; the grass blob of the painting merged into the sky; fewer sections on head, jacket, trousers, shoes, canvas and palette.", "Finger und Manschette sind zum Fäustling mit Daumen verschmolzen; der grüne Klecks des Bildes ist im Himmel aufgegangen; weniger Schnitte an Kopf, Jacke, Hose, Schuhen, Leinwand und Palette."),
        text("Mitten and thumb merged into one ball per hand; head, jacket and trousers are balls; the bristles merged into the brush, the paint dots into one cherry dot, the painting into one sun, the tufts into the head.", "Fäustling und Daumen sind zu einer Kugel je Hand verschmolzen; Kopf, Jacke und Hose sind Kugeln; die Borsten sind im Pinsel, die Farbtupfen in einem Kirschtupfen, das Bild in einer Sonne, die Büschel im Kopf aufgegangen."),
        text("The peak merged into the cap; the palette and the canvas are plain cushions.", "Der Schirm ist in der Mütze aufgegangen; Palette und Leinwand sind schlichte Kissen."))
    omitted = pick(
        text("Neck, ears, shirt and pullover under the jacket, pockets, the easel stay and its hinges, stretcher bars, the brush ferrule, finger joints and every hatch.", "Hals, Ohren, Hemd und Pullover unter der Jacke, Taschen, die Staffeleikette und ihre Scharniere, Keilrahmenleisten, die Pinselzwinge, Fingergelenke und jede Schraffur."),
        text("As at 1:50, and the smile, the buttons, the cuffs and the fingers.", "Wie bei 1:50, dazu Lächeln, Knöpfe, Manschetten und Finger."),
        text("As at 1:100, and the thumbs, the spectacles and the easel brace.", "Wie bei 1:100, dazu Daumen, Brille und Staffeleistrebe."),
        text("As at 1:200, and the eyes, the paint dot and the painted sun.", "Wie bei 1:200, dazu Augen, Farbtupfen und gemalte Sonne."))
    notes = text("Drawn by hand as a rubber-hose character on the painter's own rig, one figure for drawing and body at each of the four scales: every part is one round body in space whose projections are the three views, so the brush stroke, the mixing and the step back move painter, brush, palette and easel in drawing and model alike.", "Von Hand als Gummischlauch-Figur auf dem Rig des Malers gezeichnet, je Maßstab eine Figur für Zeichnung und Körper: jedes Teil ist ein runder Körper im Raum, dessen Projektionen die drei Ansichten sind, sodass Pinselstrich, Mischen und Zurücktreten Maler, Pinsel, Palette und Staffelei in Zeichnung und Modell gleich bewegen.")
    decisions = {"essence": essence, "proportions": proportions, "simplified": simplified, "omitted": omitted}
    k.write(decisions, decisions, notes)


for value in sys.argv[1:] or ("50", "100", "200", "500"):
    build(int(value))
