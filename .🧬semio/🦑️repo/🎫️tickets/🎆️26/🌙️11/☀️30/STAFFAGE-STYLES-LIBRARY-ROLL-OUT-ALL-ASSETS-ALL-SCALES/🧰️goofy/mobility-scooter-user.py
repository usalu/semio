"""🛵 Goofy mobility scooter user, handcrafted at 1:50, 1:100, 1:200 and 1:500: a cream bobble head under a cherry knitted cap with a cream pompom, a sky quilted jacket pear, a sunflower trouser cushion, ink hose limbs, cream mittens and cherry bump shoes, riding a grass-green scooter of three fat blobs with a cyclops headlight, a cocoa seat and backrest, an ink tiller, a sunflower basket and four ink doughnut wheels with cream hubs.

Every number is placed by hand in rest-pose metres (ahead, up, left; the floor lies at 0, the rear axle at the origin of the length) or in the frame of the bone; each part is one round body that is the solid and its drawing (`c_kit.py`), so driving, waving and reaching into the basket move drawing and model alike.

Usage: python3 mobility-scooter-user.py [50 100 200 500]
"""
import sys

from c_kit import Kit, text

SLUG = "👤️humans/mobility-scooter-user"
SKIN, WOOL, FLEECE, GLOVE, DENIM, SNEAKER, SHELL, VINYL, TYRE, RIM, TUBE, WIRE, LENS = "skin", "knit-wool", "fleece", "leather-glove", "denim", "canvas-sneaker", "abs-shell", "vinyl", "pu-tyre", "aluminium-rim", "steel-tube", "steel-wire", "lamp-lens"
SIDES = (("l", 1), ("r", -1))
AXLES = (("rear", 0.0), ("front", 0.92))
D = 0.158


def build(scale):
    k = Kit(SLUG, scale, pen=0.04 if scale == 500 else None)
    s = {50: 0, 100: 1, 200: 2, 500: 3}[scale]
    pick = lambda *values: values[s]
    arm, leg = pick(0.027, 0.029, 0.033, 0.041), pick(0.03, 0.032, 0.036, 0.045)
    tyre = pick(0.046, 0.048, 0.05, 0.052)
    for axle, x in AXLES:
        for side, m in SIDES:
            k.wheel(axle + "-tyre-" + side, axle + "-wheel", "ink", TYRE, (x, 0.125, m * 0.25), 0.125, 0.125, tyre)
            if s <= 2:
                k.wheel(axle + "-hub-" + side, axle + "-wheel", "cream", RIM, (x, 0.125, m * pick(0.268, 0.268, 0.264)), pick(0.062, 0.066, 0.074), pick(0.062, 0.066, 0.074), pick(0.036, 0.038, 0.044), near={"e": -m * 0.3})
            if s == 0:
                k.bead(axle + "-nut-" + side, axle + "-wheel", "ink", RIM, (x + 0.028, 0.143, m * 0.302), (0.015, 0.015, 0.012), role="detail", near={"e": -m * 0.4})
    if s == 0:
        k.egg("shroud", "chassis", "grass", SHELL, "x", [(-0.236, 0.28, 0.04, 0.2), (-0.21, 0.285, 0.075, 0.26), (-0.13, 0.295, 0.1, 0.292), (0.04, 0.3, 0.105, 0.296), (0.2, 0.29, 0.09, 0.288), (0.28, 0.27, 0.06, 0.25), (0.31, 0.26, 0.03, 0.18)], exponent=2.6)
        k.egg("deck", "chassis", "grass", SHELL, "x", [(0.2, 0.128, 0.02, 0.12), (0.24, 0.126, 0.032, 0.155), (0.5, 0.124, 0.034, 0.16), (0.78, 0.126, 0.034, 0.158), (0.82, 0.13, 0.02, 0.12)], exponent=3)
        k.egg("front-nose", "chassis", "grass", SHELL, "y", [(0.1, 0.93, 0.07, 0.1), (0.12, 0.93, 0.12, 0.16), (0.17, 0.935, 0.15, 0.19), (0.24, 0.94, 0.158, 0.2), (0.31, 0.93, 0.14, 0.185), (0.36, 0.915, 0.1, 0.14), (0.385, 0.905, 0.05, 0.07)])
        k.egg("seat", "chassis", "shade", VINYL, "x", [(-0.14, 0.52, 0.02, 0.16), (-0.11, 0.52, 0.036, 0.215), (-0.02, 0.52, 0.042, 0.24), (0.25, 0.52, 0.042, 0.24), (0.34, 0.52, 0.036, 0.215), (0.37, 0.52, 0.02, 0.16)], exponent=3)
        k.egg("backrest", "chassis", "shade", VINYL, "y", [(0.58, -0.106, 0.03, 0.15), (0.61, -0.112, 0.045, 0.2), (0.7, -0.13, 0.05, 0.225), (0.9, -0.172, 0.05, 0.225), (1.0, -0.192, 0.045, 0.2), (1.03, -0.198, 0.03, 0.15)], exponent=3)
        k.egg("basket", "chassis", "sunflower", WIRE, "y", [(0.495, 0.84, 0.07, 0.11), (0.51, 0.84, 0.1, 0.15), (0.56, 0.84, 0.115, 0.172), (0.66, 0.84, 0.124, 0.184), (0.73, 0.84, 0.124, 0.184), (0.758, 0.84, 0.104, 0.158), (0.77, 0.84, 0.07, 0.11)], exponent=3)
    elif s == 1:
        k.egg("shroud", "chassis", "grass", SHELL, "x", [(-0.236, 0.28, 0.046, 0.21), (-0.19, 0.288, 0.086, 0.276), (0.03, 0.3, 0.105, 0.296), (0.22, 0.288, 0.086, 0.28), (0.31, 0.26, 0.034, 0.19)], exponent=2.6)
        k.egg("deck", "chassis", "grass", SHELL, "x", [(0.2, 0.128, 0.026, 0.125), (0.26, 0.126, 0.04, 0.16), (0.76, 0.126, 0.04, 0.16), (0.82, 0.13, 0.026, 0.125)], exponent=3)
        k.egg("front-nose", "chassis", "grass", SHELL, "y", [(0.1, 0.93, 0.076, 0.11), (0.14, 0.932, 0.136, 0.176), (0.24, 0.94, 0.158, 0.2), (0.33, 0.925, 0.126, 0.168), (0.385, 0.905, 0.05, 0.07)])
        k.egg("seat", "chassis", "shade", VINYL, "x", [(-0.14, 0.52, 0.026, 0.17), (-0.09, 0.52, 0.045, 0.232), (0.32, 0.52, 0.045, 0.232), (0.37, 0.52, 0.026, 0.17)], exponent=3)
        k.egg("backrest", "chassis", "shade", VINYL, "y", [(0.58, -0.106, 0.034, 0.16), (0.64, -0.118, 0.052, 0.22), (0.96, -0.184, 0.052, 0.22), (1.03, -0.198, 0.034, 0.16)], exponent=3)
        k.egg("basket", "chassis", "sunflower", WIRE, "y", [(0.495, 0.84, 0.074, 0.116), (0.53, 0.84, 0.11, 0.166), (0.68, 0.84, 0.124, 0.184), (0.745, 0.84, 0.112, 0.17), (0.77, 0.84, 0.07, 0.11)], exponent=3)
    else:
        k.bead("shroud", "chassis", "grass", SHELL, (0.036, 0.295, 0.0), pick(0, 0, (0.272, 0.108, 0.296), (0.276, 0.116, 0.298)), along="x")
        k.egg("deck", "chassis", "grass", SHELL, "x", [(0.2, 0.128, 0.034, 0.13), (0.28, 0.126, pick(0, 0, 0.06, 0.056), 0.16), (0.74, 0.126, pick(0, 0, 0.06, 0.056), 0.16), (0.82, 0.13, 0.034, 0.13)], exponent=3)
        k.bead("front-nose", "chassis", "grass", SHELL, (0.934, 0.245, 0.0), pick(0, 0, (0.16, 0.148, 0.2), (0.166, 0.152, 0.204)))
        k.egg("seat", "chassis", "shade", VINYL, "x", [(-0.14, 0.52, 0.034, 0.18), (-0.07, 0.52, 0.06, 0.232), (0.3, 0.52, 0.06, 0.232), (0.37, 0.52, 0.034, 0.18)], exponent=3)
        k.egg("backrest", "chassis", "shade", VINYL, "y", [(0.58, -0.106, 0.036, 0.17), (0.66, -0.122, 0.06, 0.22), (0.95, -0.182, 0.06, 0.22), (1.03, -0.198, 0.036, 0.17)], exponent=3)
        k.bead("basket", "chassis", "sunflower", WIRE, (0.84, 0.632, 0.0), pick(0, 0, (0.124, 0.14, 0.184), (0.13, 0.144, 0.188)))
    if s <= 2:
        k.bead("headlight", "chassis", "cream", LENS, (pick(1.078, 1.074, 1.066), pick(0.3, 0.3, 0.29), 0.0), pick((0.03, 0.046, 0.06), (0.04, 0.054, 0.066), (0.06, 0.066, 0.076)), near={"f": 0.2})
    if s <= 1:
        k.bead("headlight-pupil", "chassis", "ink", LENS, (pick(1.104, 1.108), 0.298, 0.0), pick((0.012, 0.02, 0.022), (0.016, 0.024, 0.026)), role="detail", near={"f": 0.3})
        k.rope("seat-post", "chassis", "ink", TUBE, (0.1, 0.36, 0.0), (0.1, 0.47, 0.0), pick(0.035, 0.04))
        for side, m in SIDES:
            k.rope("armrest-" + side, "chassis", "shade", VINYL, (-0.06, 0.672, m * 0.266), (0.25, 0.672, m * 0.266), pick(0.03, 0.04))
        k.bead("console", "chassis", "sunflower", SHELL, (0.648, 0.905, 0.0), pick((0.06, 0.042, 0.11), (0.064, 0.05, 0.114)))
    bar = pick(0.026, 0.03, 0.036, 0.045)
    k.rope("tiller", "chassis", "ink", TUBE, (0.9, 0.37, 0.0), (0.622, 0.868, 0.0), bar)
    k.rope("handlebar", "chassis", "ink", TUBE, (0.612, 0.868, -0.232 + bar - 0.022), (0.612, 0.868, 0.232 - bar + 0.022), bar - 0.004)
    for side, m in SIDES:
        k.noodle("thigh-" + side, "thigh-" + side, "ink", DENIM, 0.02, 0.419, leg)
        k.noodle("shank-" + side, "shank-" + side, "ink", DENIM, 0.0, 0.4226, leg)
        z = m * 0.092
        if s == 0:
            k.egg("shoe-" + side, "foot-" + side, "cherry", SNEAKER, "x", [(0.46, D + 0.05, 0.036, 0.044), (0.484, D + 0.062, 0.062, 0.068), (0.54, D + 0.068, 0.068, 0.078), (0.62, D + 0.064, 0.064, 0.082), (0.7, D + 0.054, 0.054, 0.074), (0.75, D + 0.042, 0.042, 0.056), (0.774, D + 0.032, 0.028, 0.036)], cz=z)
        elif s == 1:
            k.egg("shoe-" + side, "foot-" + side, "cherry", SNEAKER, "x", [(0.462, D + 0.052, 0.042, 0.05), (0.504, D + 0.068, 0.068, 0.078), (0.62, D + 0.066, 0.066, 0.084), (0.728, D + 0.05, 0.05, 0.068), (0.774, D + 0.036, 0.03, 0.04)], cz=z)
        else:
            k.bead("shoe-" + side, "foot-" + side, "cherry", SNEAKER, (0.62, D + pick(0, 0, 0.076, 0.09), m * pick(0, 0, 0.096, 0.104)), pick(0, 0, (0.16, 0.076, 0.088), (0.162, 0.09, 0.096)), along="x")
    if s == 0:
        k.egg("trousers", "pelvis", "sunflower", DENIM, "x", [(-0.09, 0.66, 0.05, 0.07), (-0.07, 0.66, 0.085, 0.12), (-0.02, 0.66, 0.112, 0.158), (0.06, 0.66, 0.12, 0.174), (0.15, 0.662, 0.112, 0.166), (0.21, 0.664, 0.09, 0.138), (0.245, 0.665, 0.06, 0.09), (0.26, 0.665, 0.03, 0.045)], exponent=2.3)
        k.egg("jacket", "torso", "sky", FLEECE, "y", [(0.72, 0.02, 0.06, 0.07), (0.735, 0.018, 0.104, 0.124), (0.76, 0.014, 0.132, 0.158), (0.82, 0.002, 0.148, 0.178), (0.9, -0.014, 0.146, 0.174), (0.97, -0.03, 0.132, 0.156), (1.03, -0.044, 0.11, 0.128), (1.075, -0.054, 0.08, 0.092), (1.1, -0.06, 0.044, 0.05)])
        k.bead("button-top", "torso", "cream", FLEECE, (0.128, 0.93, 0.0), (0.016, 0.03, 0.03), role="detail")
        k.bead("button-low", "torso", "cream", FLEECE, (0.144, 0.84, 0.0), (0.016, 0.03, 0.03), role="detail")
    elif s == 1:
        k.egg("trousers", "pelvis", "sunflower", DENIM, "x", [(-0.09, 0.66, 0.056, 0.08), (-0.05, 0.66, 0.1, 0.142), (0.06, 0.66, 0.12, 0.174), (0.18, 0.663, 0.104, 0.156), (0.24, 0.665, 0.066, 0.1), (0.26, 0.665, 0.032, 0.048)], exponent=2.3)
        k.egg("jacket", "torso", "sky", FLEECE, "y", [(0.72, 0.02, 0.06, 0.07), (0.75, 0.016, 0.126, 0.15), (0.83, 0.0, 0.148, 0.178), (0.95, -0.026, 0.136, 0.16), (1.04, -0.046, 0.104, 0.12), (1.1, -0.06, 0.044, 0.05)])
    else:
        k.bead("trousers", "pelvis", "sunflower", DENIM, (0.085, 0.662, 0.0), pick(0, 0, (0.176, 0.122, 0.176), (0.18, 0.13, 0.19)), along="x")
        k.bead("jacket", "torso", "sky", FLEECE, (-0.02, 0.915, 0.0), pick(0, 0, (0.15, 0.2, 0.178), (0.164, 0.2, 0.2)))
    for side, m in SIDES:
        k.noodle("arm-" + side, "arm-" + side, "ink", FLEECE, 0.0, 0.318, arm, near={"e": -0.3})
        k.noodle("forearm-" + side, "forearm-" + side, "ink", FLEECE, 0.0, 0.25, arm)
    if s == 0:
        k.egg("head", "head", "cream", SKIN, "y", [(1.03, -0.085, 0.05, 0.06), (1.043, -0.085, 0.092, 0.11), (1.068, -0.083, 0.128, 0.152), (1.108, -0.081, 0.152, 0.182), (1.166, -0.079, 0.166, 0.204), (1.232, -0.077, 0.17, 0.212), (1.298, -0.076, 0.166, 0.206), (1.356, -0.076, 0.151, 0.187), (1.403, -0.076, 0.127, 0.156), (1.438, -0.076, 0.096, 0.116), (1.46, -0.076, 0.062, 0.074), (1.47, -0.076, 0.032, 0.038)])
    elif s == 1:
        k.egg("head", "head", "cream", SKIN, "y", [(1.03, -0.085, 0.058, 0.07), (1.056, -0.084, 0.116, 0.138), (1.118, -0.081, 0.156, 0.188), (1.226, -0.077, 0.17, 0.212), (1.324, -0.076, 0.16, 0.198), (1.402, -0.076, 0.128, 0.158), (1.45, -0.076, 0.08, 0.096), (1.47, -0.076, 0.036, 0.044)])
    else:
        k.bead("head", "head", "cream", SKIN, (-0.078, 1.25, 0.0), (0.17, 0.222, 0.212))
    top = {"f": 0.1}
    k.bead("cap", "head", "cherry", WOOL, (-0.082, pick(1.395, 1.395, 1.392, 1.382), 0.0), pick((0.158, 0.085, 0.196), (0.158, 0.085, 0.196), (0.162, 0.09, 0.2), (0.166, 0.1, 0.204)), near=top)
    if s <= 1:
        k.bead("cap-rim", "head", "cherry", WOOL, (-0.078, 1.338, 0.0), pick((0.172, 0.032, 0.214), (0.174, 0.042, 0.216)), near=top)
    k.bead("pompom", "head", "cream", WOOL, (-0.086, pick(1.5, 1.5, 1.502, 1.5), 0.0), pick((0.045, 0.045, 0.045), (0.05, 0.05, 0.05), (0.06, 0.06, 0.06), (0.064, 0.064, 0.064)), near=top)
    if s <= 2:
        eye = pick((0.012, 0.042, 0.022), (0.014, 0.046, 0.027), (0.02, 0.046, 0.04))
        for side, m in SIDES:
            k.bead("eye-" + side, "head", "ink", SKIN, (pick(0.08, 0.08, 0.074), 1.27, m * pick(0.072, 0.076, 0.084)), eye, role="detail")
    k.bead("nose", "head", "cherry", SKIN, (pick(0.094, 0.092, 0.09, 0.084), 1.202, 0.0), pick((0.035, 0.033, 0.038), (0.044, 0.043, 0.046), (0.06, 0.058, 0.062), (0.07, 0.068, 0.074)))
    if s == 0:
        k.bend("smile", "head", "ink", SKIN, [(0.05, 1.166, -0.092, 0.008), (0.063, 1.142, -0.06, 0.015), (0.076, 1.128, 0.0, 0.019), (0.063, 1.142, 0.06, 0.015), (0.05, 1.166, 0.092, 0.008)], role="detail", sagittal=False)
    for side, m in SIDES:
        hand = "hand-" + side
        if s == 0:
            k.noodle("cuff-" + side, hand, "cream", GLOVE, -0.014, 0.01, 0.044)
            k.own("palm-" + side, hand, "cream", GLOVE, [(0.0, 0.0, 0.032, 0.029), (0.028, 0.0, 0.056, 0.046), (0.072, 0.0, 0.064, 0.052), (0.11, 0.0, 0.054, 0.044), (0.13, 0.0, 0.032, 0.029)])
            k.own_rope("thumb-" + side, hand, "cream", GLOVE, (0.038, 0.048, 0.0), (0.074, 0.104, 0.0), 0.024)
            for name, v in (("index", 0.044), ("middle", 0.0), ("little", -0.044)):
                k.noodle(name + "-" + side, hand, "cream", GLOVE, 0.11, 0.162, 0.025, v=v)
        elif s == 1:
            k.own("palm-" + side, hand, "cream", GLOVE, [(-0.01, 0.0, 0.035, 0.033), (0.03, 0.0, 0.061, 0.051), (0.088, 0.0, 0.071, 0.057), (0.146, 0.0, 0.061, 0.049), (0.18, 0.0, 0.033, 0.029)])
            k.own_rope("thumb-" + side, hand, "cream", GLOVE, (0.04, 0.05, 0.0), (0.072, 0.098, 0.0), 0.034)
        else:
            k.own_bead("palm-" + side, hand, "cream", GLOVE, (pick(0, 0, 0.078, 0.073), 0.0, 0.0), pick(0, 0, (0.098, 0.08, 0.07), (0.113, 0.1, 0.09)))
    k.finish()
    essence = pick(
        text("A beaming bobble-headed grandpa under a cherry pompom cap, leaning back in a sky jacket pear on a grass-green bubble scooter with a cyclops headlight, a sunflower basket bun and four fat ink doughnuts.", "Ein strahlender Opa mit Wackelkopf unter kirschroter Bommelmütze, zurückgelehnt in himmelblauer Jackenbirne auf einem grasgrünen Blasen-Elektromobil mit Zyklopenlicht, gelbem Korbbrötchen und vier dicken Tuschekringeln."),
        text("The toy rider: bobble head with cap, rim and pompom, jacket, trouser cushion, hoses, mittens and shoes on a scooter of shroud, deck and nose with headlight eye, seat, backrest, armrests, tiller, bar, console, basket and four wheels with hubs.", "Der Spielzeugfahrer: Wackelkopf mit Mütze, Rand und Bommel, Jacke, Hosenkissen, Schläuche, Fäustlinge und Schuhe auf einem Mobil aus Heckhaube, Trittbrett und Nase mit Lichtauge, Sitz, Lehne, Armlehnen, Lenksäule, Lenker, Konsole, Korb und vier Rädern mit Naben."),
        text("The pictogram rider: a big capped head on a sky ball and a sunflower ball, hoses to a bar and a deck, on three grass blobs with a cream light, a cocoa seat and back, a sunflower basket ball and four ink wheels with cream hubs.", "Der Piktogramm-Fahrer: ein großer Kopf mit Mütze auf blauer und gelber Kugel, Schläuche zu Lenker und Trittbrett, auf drei grünen Klecksen mit cremefarbenem Licht, kakaobraunem Sitz und Lehne, gelber Korbkugel und vier Tuscherädern mit cremefarbenen Naben."),
        text("Confetti: a cream head ball with a cherry top and pompom, a sky and a sunflower ball, fat ink hoses with cream and cherry dots, on grass blobs with a cocoa seat, a sunflower basket and four ink wheels.", "Konfetti: eine cremefarbene Kopfkugel mit Kirschhaube und Bommel, eine blaue und eine gelbe Kugel, dicke Tuscheschläuche mit cremefarbenen und kirschroten Punkten, auf grünen Klecksen mit Kakaositz, gelbem Korb und vier Tuscherädern."))
    proportions = pick(
        text("Head 0.44 m of the 1.48 m seated figure, 0.42 m wide and 0.34 m deep, the cap with pompom 0.07 m higher; jacket 0.36 m, trouser cushion 0.35 m wide. The scooter keeps its 0.92 m wheel base, 0.125 m wheel radius, 0.6 m width, seat at 0.56 m and handlebar at 0.87 m; tyres are 0.09 m fat, hubs 0.12 m, tiller and bar 0.05 m ink hoses, seat and backrest 0.08 to 0.1 m cushions, the basket 0.25 m by 0.37 m and 0.28 m high.", "Kopf 0,44 m der 1,48 m hohen Sitzfigur, 0,42 m breit und 0,34 m tief, die Mütze mit Bommel 0,07 m höher; Jacke 0,36 m, Hosenkissen 0,35 m breit. Das Mobil behält 0,92 m Radstand, 0,125 m Radradius, 0,6 m Breite, Sitz auf 0,56 m und Lenker auf 0,87 m; die Reifen sind 0,09 m dick, die Naben 0,12 m, Lenksäule und Lenker 0,05-m-Tuscheschläuche, Sitz und Lehne 0,08 bis 0,1 m dicke Kissen, der Korb 0,25 m mal 0,37 m und 0,28 m hoch."),
        text("Head as at 1:50; eyes 0.05 m, nose 0.09 m, pompom 0.1 m, headlight 0.11 m with a 0.05 m pupil, armrests 0.08 m, tiller 0.06 m, hubs 0.13 m.", "Kopf wie bei 1:50; Augen 0,05 m, Nase 0,09 m, Bommel 0,1 m, Scheinwerfer 0,11 m mit 0,05-m-Pupille, Armlehnen 0,08 m, Lenksäule 0,06 m, Naben 0,13 m."),
        text("Head as at 1:50; nose swollen to 0.12 m, eye dots 0.08 m, pompom 0.12 m, hoses 1.2 times, hands 0.16 m balls; headlight 0.13 m, deck, seat and backrest 0.12 m thick, tiller 0.07 m, hubs 0.15 m.", "Kopf wie bei 1:50; Nase auf 0,12 m geschwollen, Augenpunkte 0,08 m, Bommel 0,12 m, Schläuche 1,2-fach, Hände 0,16-m-Kugeln; Scheinwerfer 0,13 m, Trittbrett, Sitz und Lehne 0,12 m dick, Lenksäule 0,07 m, Naben 0,15 m."),
        text("Head as at 1:50; nose swollen to 0.14 m (twice), pompom 0.13 m, hoses 1.5 times, hands and shoes 0.2 m balls, tiller and bar 0.09 m; drawn with the 0.04 mm pen of small figures.", "Kopf wie bei 1:50; Nase auf 0,14 m geschwollen (doppelt), Bommel 0,13 m, Schläuche 1,5-fach, Hände und Schuhe 0,2-m-Kugeln, Lenksäule und Lenker 0,09 m; mit dem 0,04-mm-Stift kleiner Figuren gezeichnet."))
    simplified = pick(
        text("Jacket and trousers are a pear on the torso and a lap cushion on the pelvis with two cream buttons; sleeves and legs are ink hoses; the gloved hand is cuff, palm, thumb and three finger bumps; the knitted cap is a dome with a rolled rim and a pompom. The scooter body is three blobs (rear shroud over the wheels, deck, nose) on the chassis; the headlight is one cream eye with an ink pupil; seat and backrest are rounded cushions on an ink post with two armrest hoses; tiller and handlebar are ink hoses with a sunflower console ball; the wire basket is a sunflower bun; each tyre is a fat ink disc with a cream hub and an ink nut on its wheel bone, so the nuts turn with the drive.", "Jacke und Hose sind eine Birne am Rumpf und ein Schoßkissen am Becken mit zwei cremefarbenen Knöpfen; Ärmel und Beine sind Tuscheschläuche; die behandschuhte Hand ist Manschette, Handfläche, Daumen und drei Fingerhöcker; die Strickmütze ist eine Kuppel mit Rollrand und Bommel. Der Mobilkörper besteht aus drei Klecksen (Heckhaube über den Rädern, Trittbrett, Nase) am Fahrgestell; der Scheinwerfer ist ein cremefarbenes Auge mit Tuschepupille; Sitz und Lehne sind runde Kissen auf einer Tuschestütze mit zwei Armlehnenschläuchen; Lenksäule und Lenker sind Tuscheschläuche mit gelber Konsolenkugel; der Drahtkorb ist ein gelbes Brötchen; jeder Reifen ist eine dicke Tuschescheibe mit cremefarbener Nabe und Tuschemutter an seinem Radknochen, sodass die Muttern mit der Fahrt drehen."),
        text("Fingers and cuff merged into a mitten with a thumb, the nuts into the hubs; fewer sections on head, jacket, trousers, shoes and every scooter blob.", "Finger und Manschette sind zum Fäustling mit Daumen, die Muttern mit den Naben verschmolzen; weniger Schnitte an Kopf, Jacke, Hose, Schuhen und jedem Mobilklecks."),
        text("Mitten and thumb merged into one ball per hand; head, jacket, trousers, shroud, nose and basket are balls; the cap rim merged into the cap, the pupil into the headlight, the console into the handlebar, the armrests and the seat post into the seat.", "Fäustling und Daumen sind zu einer Kugel je Hand verschmolzen; Kopf, Jacke, Hose, Heckhaube, Nase und Korb sind Kugeln; der Mützenrand ist in der Mütze, die Pupille im Scheinwerfer, die Konsole im Lenker, Armlehnen und Sitzstütze sind im Sitz aufgegangen."),
        text("The hubs merged into the tyres, the headlight into the nose.", "Die Naben sind in den Reifen, der Scheinwerfer ist in der Nase aufgegangen."))
    omitted = pick(
        text("Neck, ears, the quilting, battery box, motor, axles, bumper, heel rest, fender, grips, armrest posts, finger joints and every hatch.", "Hals, Ohren, die Steppung, Batteriekasten, Motor, Achsen, Stoßfänger, Fersenstütze, Kotflügel, Griffe, Armlehnenstützen, Fingergelenke und jede Schraffur."),
        text("As at 1:50, and the smile, the buttons, the cuffs and the fingers.", "Wie bei 1:50, dazu Lächeln, Knöpfe, Manschetten und Finger."),
        text("As at 1:100, and the thumbs.", "Wie bei 1:100, dazu die Daumen."),
        text("As at 1:200, and the eyes.", "Wie bei 1:200, dazu die Augen."))
    notes = text("Drawn by hand as a rubber-hose character on the rig of rider and scooter, one figure for drawing and body at each of the four scales: every part is one round body in space whose projections are the three views, so driving with turning wheels, waving and reaching into the basket move drawing and model alike.", "Von Hand als Gummischlauch-Figur auf dem Rig von Fahrer und Elektromobil gezeichnet, je Maßstab eine Figur für Zeichnung und Körper: jedes Teil ist ein runder Körper im Raum, dessen Projektionen die drei Ansichten sind, sodass Fahren mit drehenden Rädern, Winken und der Griff in den Korb Zeichnung und Modell gleich bewegen.")
    decisions = {"essence": essence, "proportions": proportions, "simplified": simplified, "omitted": omitted}
    k.write(decisions, decisions, notes)


for value in sys.argv[1:] or ("50", "100", "200", "500"):
    build(int(value))
