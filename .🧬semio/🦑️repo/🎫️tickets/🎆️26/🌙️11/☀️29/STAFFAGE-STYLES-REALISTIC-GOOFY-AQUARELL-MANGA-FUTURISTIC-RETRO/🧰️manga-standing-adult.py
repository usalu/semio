"""🧍️ Manga standing adult, drawn by hand: spiky spot-black hair with a zigzag highlight, large eyes, a pointed nose, a white hoodie with black ribbing and a few sharp folds, screentone jeans, black sneakers."""

NOTES = text(
    "Drawn by hand for the manga style on the rig of the standing adult: every vertex typed in rest-pose metres; nothing derived from the realistic shapes. Limbs are split at the joints of the rig, so every pose and clip moves the figure.",
    "Von Hand für den Manga-Stil auf dem Rig des stehenden Erwachsenen gezeichnet: jeder Punkt in Metern der Ruhepose getippt; nichts aus den realistischen Formen abgeleitet. Die Gliedmaßen sind an den Gelenken des Rigs geteilt, jede Pose und jeder Clip bewegt die Figur.",
)
DECISIONS = {
    "essence": text(
        "A manga protagonist at rest: a spiky hair mass in pure black with a white zigzag highlight, large eyes with a white glint under a heavy upper lash, a nose reduced to a point and a small shadow, a white hoodie whose ribbing is black and whose side away from the upper-left light is 20 % screentone, jeans in 50 % screentone with a black shadow plane, black sneakers with a white sole.",
        "Ein Manga-Protagonist in Ruhe: eine stachelige Haarmasse in reinem Schwarz mit weißem Zickzack-Glanz, große Augen mit weißem Glanzpunkt unter schwerem Oberlid, eine auf eine Spitze und einen kleinen Schatten reduzierte Nase, ein weißer Kapuzenpullover mit schwarzen Bündchen, dessen vom Licht oben links abgewandte Seite in 20-%-Rasterfolie liegt, Jeans in 50-%-Rasterfolie mit schwarzer Schattenfläche, schwarze Turnschuhe mit weißer Sohle.",
    ),
    "proportions": text(
        "Standing height, shoulder width, joint positions and limb lengths are the measured ones; the head is drawn slightly larger with eyes about a fifth of the face height, the chin is pointed, the hair spikes rise 2 cm above the crown, hands and feet are kept at true size.",
        "Standhöhe, Schulterbreite, Gelenkpositionen und Gliedmaßenlängen sind die gemessenen; der Kopf ist etwas größer gezeichnet mit Augen von etwa einem Fünftel der Gesichtshöhe, das Kinn ist spitz, die Haarstacheln ragen 2 cm über den Scheitel, Hände und Füße haben ihre wahre Größe.",
    ),
    "simplified": text(
        "Each limb segment is one tapered plane; cloth folds are single tapered pen strokes at elbow, waist and knee; the hand is one mitten-like plane with a thumb and two finger lines; the face is eye, brow, nose point and mouth stroke.",
        "Jeder Gliedmaßenabschnitt ist eine verjüngte Fläche; Stofffalten sind einzelne auslaufende Federstriche an Ellbogen, Taille und Knie; die Hand ist eine fäustlingsartige Fläche mit Daumen und zwei Fingerlinien; das Gesicht besteht aus Auge, Braue, Nasenspitze und Mundstrich.",
    ),
    "omitted": text("The two outer fingers as single digits and all finger joints, shoelaces, seams, the kangaroo pocket stitching, the lower eyelid and nostrils.", "Einzelne Finger und ihre Gelenke, Schnürsenkel, Nähte, die Steppung der Kängurutasche, das Unterlid und die Nasenlöcher."),
}


def side(points, s):
    return points if s > 0 else mx(points)


def draw(a):
    # side elevation, facing right; the right limbs (suffix r) are nearest
    spin = lambda bone: {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0, "axisZ": 0, "mirror": True}
    half = lambda bone: {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0, "axisZ": 0}
    upper_arm = R([(-0.03, 0), (-0.03, 0.044), (0.0, 0.062), (0.08, 0.064), (0.335, 0.052), (0.335, 0)])
    forearm = R([(-0.02, 0), (-0.02, 0.052), (0.03, 0.054), (0.236, 0.043), (0.236, 0)])
    cuff = R([(0.206, 0), (0.206, 0.047), (0.252, 0.045), (0.252, 0)])
    for sfx, s, z, zf, near in (("l", 1, 0.5, 4.5, False), ("r", -1, 6.0, 4.5, True)):
        sleeve = "white" if near else "tone-light"
        thick = {"kind": "extruded", "sweep": "w", "z0": min(s * 0.137, s * 0.169), "z1": max(s * 0.137, s * 0.169)}
        for view, base, cloth in (("elevation", z, sleeve), ("front", zf, "white"), ("plan", 1.0, "white")):
            a.add(view, f"upper-arm-{sfx}", f"arm-{sfx}", upper_arm, cloth, z=base + (0.4 if view == "plan" else 0), region="hoodie", solid=spin(f"arm-{sfx}"))
            a.add(view, f"forearm-{sfx}", f"forearm-{sfx}", forearm, cloth, z=base + (0.2 if view == "plan" else 0.01), region="hoodie", solid=spin(f"forearm-{sfx}"))
            if view != "plan":
                a.add(view, f"cuff-{sfx}", f"forearm-{sfx}", cuff, "black", z=base + (0.25 if view == "plan" else 0.3), solid=spin(f"forearm-{sfx}"))
            low = base - (0.2 if view == "plan" else 0)
            a.add(view, f"palm-{sfx}", f"hand-{sfx}", G([(-0.034, 0.843), (0.036, 0.843), (0.042, 0.79, "s"), (0.038, 0.738), (-0.034, 0.738), (-0.04, 0.79, "s")]), "white", z=low + 0.2, region="hand-skin", solid=thick)
            a.add(view, f"fingers-{sfx}", f"middle-proximal-{sfx}", G([(-0.034, 0.75), (0.016, 0.75), (0.018, 0.664, "s"), (0.0, 0.656, "s"), (-0.016, 0.668), (-0.03, 0.692, "s")]), "white", z=low + 0.21, region="hand-skin", solid=thick)
            a.add(view, f"index-{sfx}", f"index-proximal-{sfx}", G([(0.014, 0.752), (0.038, 0.752), (0.037, 0.676, "s"), (0.027, 0.667, "s"), (0.017, 0.676, "s")]), "white", z=low + 0.22, region="hand-skin", solid=thick)
            if view != "plan":
                a.add(view, f"thumb-{sfx}", f"thumb-metacarpal-{sfx}", G([(0.026, 0.83), (0.054, 0.802, "s"), (0.058, 0.768), (0.046, 0.748, "s"), (0.034, 0.776)]), "white", z=low + 0.23, region="hand-skin", solid=thick)
        if near:
            a.el(f"upper-arm-shade-{sfx}", f"arm-{sfx}", R([(0.03, 0.03), (0.03, 0.0635), (0.08, 0.064), (0.335, 0.052), (0.335, 0.022)]), "tone-light", role="texture", z=z + 0.1, solid=half(f"arm-{sfx}"))
            a.el(f"forearm-shade-{sfx}", f"forearm-{sfx}", R([(-0.02, 0.022), (-0.02, 0.052), (0.03, 0.054), (0.236, 0.043), (0.236, 0.018)]), "tone-light", role="texture", z=z + 0.11, solid=half(f"forearm-{sfx}"))
            a.el(f"elbow-fold-a-{sfx}", f"forearm-{sfx}", KL([(-0.021, -0.048), (-0.001, -0.01), (-0.016, 0.03)], 0.012, peak=0.3), "black", role="texture", z=z + 0.15, solid=half(f"forearm-{sfx}"))
            a.el(f"elbow-fold-b-{sfx}", f"arm-{sfx}", KL([(0.238, 0.06), (0.268, 0.03), (0.273, 0.0)], 0.01, peak=0.3), "black", role="texture", z=z + 0.15, solid=half(f"arm-{sfx}"))
            a.el(f"shoulder-fold-{sfx}", f"arm-{sfx}", KL([(0.008, -0.05), (0.048, -0.02), (0.108, -0.012)], 0.01, peak=0.3), "black", role="texture", z=z + 0.15, solid=half(f"arm-{sfx}"))
            a.el(f"finger-line-{sfx}", f"middle-proximal-{sfx}", P([(-0.008, 0.745), (-0.006, 0.675)], closed=False), "black", role="detail", z=z + 0.4)
        else:
            a.fr(f"upper-arm-shade-{sfx}", f"arm-{sfx}", R([(0.03, 0.03), (0.03, 0.0635), (0.08, 0.064), (0.335, 0.052), (0.335, 0.022)]), "tone-light", role="texture", z=zf + 0.1, solid=half(f"arm-{sfx}"))
            a.fr(f"forearm-shade-{sfx}", f"forearm-{sfx}", R([(-0.02, 0.022), (-0.02, 0.052), (0.03, 0.054), (0.236, 0.043), (0.236, 0.018)]), "tone-light", role="texture", z=zf + 0.11, solid=half(f"forearm-{sfx}"))

    for sfx, z, near in (("l", 1.0, False), ("r", 3.0, True)):
        cloth = "tone-dark" if near else "black"
        a.el(f"thigh-{sfx}", f"thigh-{sfx}", P([(-0.092, 0.965), (0.09, 0.965), (0.064, 0.47), (-0.058, 0.47)]), cloth, z=z, region="jeans")
        a.el(f"shank-{sfx}", f"shank-{sfx}", P([(-0.058, 0.51), (0.064, 0.51), (0.05, 0.068), (-0.05, 0.068)]), cloth, z=z + 0.01, region="jeans")
        if near:
            a.el(f"thigh-shade-{sfx}", f"thigh-{sfx}", P([(0.045, 0.965), (0.09, 0.965), (0.064, 0.47), (0.03, 0.47)]), "black", role="texture", z=z + 0.1)
            a.el(f"shank-shade-{sfx}", f"shank-{sfx}", P([(0.03, 0.51), (0.064, 0.51), (0.05, 0.068), (0.024, 0.068)]), "black", role="texture", z=z + 0.11)
            a.el(f"knee-fold-a-{sfx}", f"shank-{sfx}", K([(-0.056, 0.5), (-0.02, 0.482), (0.02, 0.492)], 0.012, peak=0.3), "black", role="texture", z=z + 0.15)
            a.el(f"knee-fold-b-{sfx}", f"thigh-{sfx}", K([(-0.066, 0.56), (-0.035, 0.535), (-0.005, 0.532)], 0.01, peak=0.3), "black", role="texture", z=z + 0.15)
            a.el(f"hem-fold-{sfx}", f"shank-{sfx}", K([(-0.048, 0.12), (-0.015, 0.1), (0.02, 0.105)], 0.01, peak=0.3), "black", role="texture", z=z + 0.15)
        a.el(f"shoe-{sfx}", f"foot-{sfx}", G([(-0.062, 0.0), (0.2, 0.0), (0.213, 0.02, "s"), (0.19, 0.052, "s"), (0.09, 0.088), (0.052, 0.118), (-0.046, 0.118), (-0.066, 0.06, "s")]), "black", z=z + 0.2, region="sneakers")
        a.el(f"sole-{sfx}", f"foot-{sfx}", P([(-0.06, 0.004), (0.203, 0.004), (0.208, 0.022), (-0.063, 0.022)]), "white", role="texture", z=z + 0.25)
        a.el(f"shoe-glint-{sfx}", f"foot-{sfx}", K([(0.1, 0.07), (0.15, 0.052), (0.185, 0.038)], 0.01, peak=0.4), "white", role="texture", z=z + 0.25)

    a.el("hips", "pelvis", P([(-0.1, 0.86), (0.095, 0.86), (0.098, 0.97), (-0.105, 0.97)]), "tone-dark", z=2)
    a.el("neck", "neck", P([(-0.052, 1.45), (0.04, 1.45), (0.058, 1.5), (-0.03, 1.545)]), "white", z=3.8, region="face-skin")
    a.el("hood", "torso", G([(-0.075, 1.455), (-0.025, 1.495, "s"), (-0.06, 1.525, "s"), (-0.125, 1.5, "s"), (-0.154, 1.44, "s"), (-0.135, 1.38)]), "white", z=3.9)
    a.el("hood-inside", "torso", G([(-0.07, 1.47), (-0.035, 1.495, "s"), (-0.062, 1.512, "s"), (-0.1, 1.49)]), "black", role="texture", z=3.95)
    a.el("hem", "pelvis", P([(-0.116, 0.925), (0.106, 0.925), (0.106, 1.02), (-0.116, 1.02)]), "white", z=4.0, region="hoodie")
    a.el("belly", "lumbar", P([(-0.116, 0.99), (0.106, 0.99), (0.104, 1.19), (-0.118, 1.19)]), "white", z=4.01, region="hoodie")
    a.el("chest", "torso", G([(-0.118, 1.16), (0.104, 1.16), (0.116, 1.3, "s"), (0.098, 1.42), (0.05, 1.468), (-0.065, 1.475), (-0.12, 1.42, "s"), (-0.132, 1.3, "s")]), "white", z=4.02, region="hoodie")
    a.el("chest-shade", "torso", G([(0.06, 1.16), (0.104, 1.16), (0.116, 1.3, "s"), (0.098, 1.42), (0.062, 1.45), (0.078, 1.3, "s")]), "tone-light", role="texture", z=4.1)
    a.el("belly-shade", "lumbar", P([(0.06, 0.99), (0.106, 0.99), (0.104, 1.19), (0.06, 1.19)]), "tone-light", role="texture", z=4.1)
    a.el("hem-band", "pelvis", P([(-0.116, 0.925), (0.106, 0.925), (0.106, 0.958), (-0.116, 0.958)]), "black", z=4.2)
    a.el("waist-fold-a", "lumbar", K([(0.1, 1.14), (0.06, 1.09), (0.01, 1.07)], 0.012, peak=0.3), "black", role="texture", z=4.3)
    a.el("waist-fold-b", "lumbar", K([(-0.112, 1.1), (-0.07, 1.055), (-0.02, 1.04)], 0.012, peak=0.3), "black", role="texture", z=4.3)
    a.el("chin-shadow", "neck", P([(-0.005, 1.505), (0.07, 1.482), (0.052, 1.456), (0.0, 1.47)]), "black", role="texture", z=4.4)
    a.el("face", "head", G([(0.074, 1.478), (0.0, 1.502), (-0.03, 1.53), (-0.085, 1.6, "s"), (-0.05, 1.688, "s"), (0.02, 1.705, "s"), (0.09, 1.66, "s"), (0.104, 1.616), (0.108, 1.596), (0.128, 1.564), (0.108, 1.554), (0.112, 1.536), (0.103, 1.526), (0.108, 1.512), (0.1, 1.49, "s")]), "white", z=5, region="face-skin")
    a.el("mouth", "head", K([(0.08, 1.524), (0.093, 1.5225), (0.104, 1.526)], 0.005, peak=0.7), "black", role="texture", z=5.2)
    a.el("lash", "head", K([(0.054, 1.594), (0.078, 1.606), (0.101, 1.594)], 0.011, peak=0.45), "black", role="texture", z=5.2)
    a.el("iris", "head", E(0.084, 1.58, 0.0115, 0.019), "black", role="texture", z=5.2)
    a.el("eye-glint", "head", E(0.081, 1.588, 0.0045, 0.0055), "white", role="texture", z=5.3)
    a.el("brow", "head", K([(0.06, 1.62), (0.082, 1.626), (0.102, 1.616)], 0.006, peak=0.4), "black", role="texture", z=5.2)
    a.el("hair", "head", P([(0.102, 1.64), (0.092, 1.618), (0.076, 1.648), (0.058, 1.614), (0.038, 1.642), (0.008, 1.568), (-0.008, 1.604), (-0.05, 1.532), (-0.06, 1.576), (-0.106, 1.548), (-0.096, 1.6), (-0.136, 1.598), (-0.106, 1.646), (-0.14, 1.68), (-0.086, 1.69), (-0.092, 1.732), (-0.04, 1.706), (-0.02, 1.744), (0.02, 1.712), (0.055, 1.74), (0.075, 1.696), (0.116, 1.7), (0.1, 1.662)]), "black", z=5.5, region="hair")
    a.el("hair-glint", "head", P([(-0.07, 1.668), (-0.045, 1.69), (-0.022, 1.674), (0.005, 1.696), (0.03, 1.68), (0.05, 1.692), (0.03, 1.666), (0.006, 1.682), (-0.02, 1.658), (-0.043, 1.676)]), "white", role="texture", z=5.6)
    a.el("ear", "head", G([(-0.016, 1.602), (0.0, 1.612, "s"), (0.01, 1.592, "s"), (0.0, 1.566), (-0.014, 1.576)]), "white", role="detail", z=5.7)

    # front elevation: the left of the figure is on the right of the paper
    a.fr("hips", "pelvis", P([(-0.14, 0.86), (0.14, 0.86), (0.142, 0.97), (-0.142, 0.97)]), "tone-dark", z=0.9)
    for sfx, s in (("l", 1), ("r", -1)):
        for view, base in (("front", 1.0), ("plan", 0.7)):
            a.add(view, f"thigh-{sfx}", f"thigh-{sfx}", R([(-0.06, 0), (-0.06, 0.07), (0.05, 0.078), (0.25, 0.066), (0.4133, 0.057), (0.4133, 0)]), "tone-dark", z=base + (0.1 if view == "plan" else 0), region="jeans", solid=spin(f"thigh-{sfx}"))
            a.add(view, f"shank-{sfx}", f"shank-{sfx}", R([(-0.03, 0), (-0.03, 0.055), (0.05, 0.057), (0.2, 0.05), (0.42, 0.042), (0.42, 0)]), "tone-dark", z=base + 0.01, region="jeans", solid=spin(f"shank-{sfx}"))
        a.fr(f"shoe-{sfx}", f"foot-{sfx}", G(side([(0.04, 0.0), (0.134, 0.0), (0.142, 0.035, "s"), (0.126, 0.088), (0.05, 0.088), (0.033, 0.035, "s")], s)), "black", z=1.2, region="sneakers")
        a.fr(f"sole-{sfx}", f"foot-{sfx}", P(side([(0.04, 0.004), (0.135, 0.004), (0.137, 0.02), (0.038, 0.02)], s)), "white", role="texture", z=1.25)
        a.fr(f"toe-cap-{sfx}", f"foot-{sfx}", G(side([(0.054, 0.03), (0.122, 0.03), (0.114, 0.052, "s"), (0.088, 0.06, "s"), (0.062, 0.052, "s")], s)), "white", role="texture", z=1.25)
        a.fr(f"ear-{sfx}", "head", G(side([(0.08, 1.6), (0.096, 1.606, "s"), (0.1, 1.58, "s"), (0.084, 1.556)], s)), "white", role="detail", z=4.95)
        a.fr(f"lash-{sfx}", "head", K([(s * 0.066, 1.586), (s * 0.04, 1.603), (s * 0.014, 1.588)], 0.011, peak=0.5), "black", role="texture", z=5.2)
        a.fr(f"iris-{sfx}", "head", E(s * 0.04, 1.576, 0.0145, 0.021), "black", role="texture", z=5.2)
        a.fr(f"eye-glint-{sfx}", "head", E(s * 0.04 - 0.005, 1.585, 0.0055, 0.0065), "white", role="texture", z=5.3)
        a.fr(f"drawstring-{sfx}", "torso", K([(s * 0.024, 1.445), (s * 0.03, 1.37), (s * 0.022, 1.3)], 0.008, peak=0.2), "black", role="texture", z=4.3)
    # shadow planes on the side away from the upper-left light: the paper-right side of every limb
    for sfx in ("l", "r"):
        a.fr(f"thigh-shade-{sfx}", f"thigh-{sfx}", R([(-0.06, 0.03), (-0.06, 0.07), (0.05, 0.078), (0.25, 0.066), (0.4133, 0.057), (0.4133, 0.024)]), "black", role="texture", z=1.1, solid=half(f"thigh-{sfx}"))
        a.fr(f"shank-shade-{sfx}", f"shank-{sfx}", R([(-0.03, 0.024), (-0.03, 0.055), (0.05, 0.057), (0.2, 0.05), (0.42, 0.042), (0.42, 0.016)]), "black", role="texture", z=1.11, solid=half(f"shank-{sfx}"))
    a.fr("knee-fold-l", "shank-l", K([(0.042, 0.5), (0.078, 0.484), (0.112, 0.494)], 0.011, peak=0.3), "black", role="texture", z=1.15)
    a.fr("knee-fold-r", "shank-r", K([(-0.128, 0.5), (-0.092, 0.484), (-0.058, 0.494)], 0.011, peak=0.3), "black", role="texture", z=1.15)
    for sfx in ("l", "r"):
        a.fr(f"elbow-fold-{sfx}", f"forearm-{sfx}", KL([(-0.021, -0.048), (-0.001, -0.01), (-0.016, 0.03)], 0.012, peak=0.3), "black", role="texture", z=4.65, solid=half(f"forearm-{sfx}"))
    a.fr("hood", "torso", G([(-0.105, 1.43), (-0.08, 1.5, "s"), (0, 1.522, "s"), (0.08, 1.5, "s"), (0.105, 1.43)]), "white", z=3.5)
    a.fr("hood-inside", "torso", G([(-0.072, 1.44), (-0.058, 1.49, "s"), (0, 1.505, "s"), (0.058, 1.49, "s"), (0.072, 1.44)]), "black", role="texture", z=3.6)
    a.fr("neck", "neck", P([(-0.04, 1.43), (0.04, 1.43), (0.038, 1.505), (-0.038, 1.505)]), "white", z=3.8, region="face-skin")
    a.fr("chin-shadow", "neck", G([(-0.038, 1.505), (0, 1.478), (0.038, 1.505), (0.039, 1.462), (0, 1.45, "s"), (-0.024, 1.47)]), "black", role="texture", z=3.85)
    a.fr("hem", "pelvis", P([(-0.142, 0.925), (0.142, 0.925), (0.14, 1.02), (-0.14, 1.02)]), "white", z=4.0, region="hoodie")
    a.fr("belly", "lumbar", P([(-0.14, 0.99), (0.14, 0.99), (0.142, 1.19), (-0.142, 1.19)]), "white", z=4.01, region="hoodie")
    a.fr("chest", "torso", G([(-0.142, 1.16), (0.142, 1.16), (0.152, 1.41), (0.07, 1.458), (0, 1.445, "s"), (-0.07, 1.458), (-0.152, 1.41)]), "white", z=4.02, region="hoodie")
    a.fr("body-shade", "torso", P([(0.075, 1.455), (0.152, 1.41), (0.142, 1.16), (0.092, 1.16), (0.104, 1.34)]), "tone-light", role="texture", z=4.1)
    a.fr("belly-shade", "lumbar", P([(0.092, 0.99), (0.14, 0.99), (0.142, 1.19), (0.092, 1.19)]), "tone-light", role="texture", z=4.1)
    a.fr("hem-band", "pelvis", P([(-0.142, 0.925), (0.142, 0.925), (0.141, 0.958), (-0.141, 0.958)]), "black", z=4.2)
    a.fr("pocket", "lumbar", P([(-0.085, 0.975), (-0.06, 1.1), (0.06, 1.1), (0.085, 0.975)], closed=False), "black", role="detail", z=4.3)
    a.fr("waist-fold-a", "lumbar", K([(-0.136, 1.15), (-0.1, 1.12), (-0.06, 1.115)], 0.011, peak=0.3), "black", role="texture", z=4.3)
    a.fr("waist-fold-b", "lumbar", K([(0.136, 1.13), (0.105, 1.1), (0.07, 1.098)], 0.011, peak=0.3), "black", role="texture", z=4.3)
    a.fr("face", "head", G([(0, 1.478), (0.052, 1.508), (0.08, 1.565, "s"), (0.086, 1.63, "s"), (0.06, 1.69, "s"), (0, 1.705, "s"), (-0.06, 1.69, "s"), (-0.086, 1.63, "s"), (-0.08, 1.565, "s"), (-0.052, 1.508)]), "white", z=5, region="face-skin")
    a.fr("nose", "head", P([(0.0, 1.55), (0.009, 1.533), (-0.001, 1.536)]), "black", role="texture", z=5.2)
    a.fr("mouth", "head", K([(-0.02, 1.513), (0, 1.5085), (0.02, 1.514)], 0.005, peak=0.5), "black", role="texture", z=5.2)
    a.fr("hair", "head", P([(-0.088, 1.558), (-0.08, 1.6), (-0.116, 1.598), (-0.095, 1.645), (-0.13, 1.675), (-0.09, 1.69), (-0.1, 1.734), (-0.055, 1.71), (-0.04, 1.744), (-0.01, 1.715), (0.02, 1.745), (0.045, 1.712), (0.086, 1.738), (0.085, 1.695), (0.128, 1.685), (0.097, 1.65), (0.118, 1.605), (0.082, 1.6), (0.088, 1.558), (0.07, 1.612), (0.06, 1.648), (0.045, 1.62), (0.03, 1.652), (0.012, 1.614), (-0.005, 1.654), (-0.028, 1.62), (-0.04, 1.652), (-0.062, 1.618), (-0.07, 1.644)]), "black", z=5.5, region="hair")
    a.fr("hair-glint", "head", P([(-0.072, 1.674), (-0.046, 1.692), (-0.02, 1.674), (0.005, 1.694), (0.03, 1.674), (0.055, 1.692), (0.072, 1.676), (0.054, 1.674), (0.03, 1.658), (0.005, 1.678), (-0.02, 1.658), (-0.046, 1.676)]), "white", role="texture", z=5.6)

    # plan, seen from above: ahead is on the right of the paper, the left of the figure up the page
    for sfx, s in (("l", 1), ("r", -1)):
        foot = [(-0.062, 0.045), (0.16, 0.04), (0.2, 0.058, "s"), (0.213, 0.09, "s"), (0.195, 0.125, "s"), (0.15, 0.136), (-0.05, 0.128), (-0.066, 0.09, "s")]
        a.pl(f"shoe-{sfx}", f"foot-{sfx}", G(foot if s > 0 else my(foot)), "black", z=0.5, region="sneakers")
        a.pl(f"toe-cap-{sfx}", f"foot-{sfx}", G([(0.15, s * 0.06), (0.19, s * 0.07, "s"), (0.2, s * 0.09, "s"), (0.186, s * 0.114, "s"), (0.15, s * 0.118)]), "white", role="texture", z=0.6)
    a.pl("shoulders", "torso", G([(-0.118, 0, "s"), (-0.1, 0.11, "s"), (-0.03, 0.165, "s"), (0.05, 0.16, "s"), (0.108, 0.09, "s"), (0.116, 0, "s"), (0.108, -0.09, "s"), (0.05, -0.16, "s"), (-0.03, -0.165, "s"), (-0.1, -0.11, "s")]), "white", z=2, region="hoodie")
    a.pl("shoulders-shade", "torso", G([(0.116, 0, "s"), (0.108, -0.09, "s"), (0.05, -0.16, "s"), (-0.03, -0.165, "s"), (-0.1, -0.11, "s"), (-0.04, -0.105, "s"), (0.03, -0.1, "s"), (0.07, -0.05, "s")]), "tone-light", role="texture", z=2.1)
    a.pl("hood", "torso", G([(-0.06, -0.1), (-0.12, -0.085, "s"), (-0.154, 0, "s"), (-0.12, 0.085, "s"), (-0.06, 0.1), (-0.08, 0, "s")]), "tone-light", z=2.2)
    a.pl("shoulder-seam-l", "torso", K([(-0.02, 0.095), (-0.012, 0.13), (-0.016, 0.16)], 0.008, peak=0.3), "black", role="texture", z=2.3)
    a.pl("shoulder-seam-r", "torso", K([(-0.02, -0.095), (-0.012, -0.13), (-0.016, -0.16)], 0.008, peak=0.3), "black", role="texture", z=2.3)
    a.pl("face", "head", G([(0.04, -0.078), (0.098, -0.05, "s"), (0.11, -0.014), (0.128, 0), (0.11, 0.014), (0.098, 0.05, "s"), (0.04, 0.078)]), "white", z=3, region="face-skin")
    for sfx, s in (("l", 1), ("r", -1)):
        a.pl(f"ear-{sfx}", "head", G([(-0.012, s * 0.08), (0.0, s * 0.098, "s"), (0.012, s * 0.08)]), "white", role="detail", z=3.1)
    a.pl("hair", "head", P([(0.07, 0.0), (0.05, 0.026), (0.082, 0.05), (0.045, 0.06), (0.058, 0.098), (0.022, 0.085), (0.015, 0.126), (-0.02, 0.092), (-0.055, 0.118), (-0.06, 0.075), (-0.108, 0.07), (-0.085, 0.03), (-0.122, 0.0), (-0.085, -0.03), (-0.108, -0.07), (-0.06, -0.075), (-0.055, -0.118), (-0.02, -0.092), (0.015, -0.126), (0.022, -0.085), (0.058, -0.098), (0.045, -0.06), (0.082, -0.05), (0.05, -0.026)]), "black", z=3.5, region="hair")
    a.pl("hair-glint", "head", P([(-0.034, 0.06), (-0.02, 0.04), (-0.036, 0.02), (-0.02, 0.0), (-0.036, -0.02), (-0.02, -0.04), (-0.034, -0.06), (-0.044, -0.04), (-0.03, -0.02), (-0.046, 0.0), (-0.03, 0.02), (-0.044, 0.04)]), "white", role="texture", z=3.6)
