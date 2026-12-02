"""🩰️ Manga dancer, drawn and modelled by hand at 1:50, 1:100, 1:200 and 1:500: swept-back spot-black spikes over a white headband, a large eye, a fitted white top with a black collar and sleeve hems, black dance shorts, bare limbs as crisp tapered planes, white socks with a black rib and black jazz shoes with a split white sole."""
import os
import sys

exec(compile(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "c-kit.py")).read(), "c-kit.py", "exec"))

SCALES = ["50", "100", "200", "500"]
NOTES = text(
    "Drawn and modelled by hand for the manga style on the rig of the dancer: every section, vertex and spike typed in rest-pose metres; nothing derived from the realistic shapes. Trunk and limbs are boxy bodies bound to their bones, so the arabesque, every other pose and every clip are projections of one figure.",
    "Von Hand für den Manga-Stil auf dem Rig des Tänzers gezeichnet und modelliert: jeder Schnitt, Punkt und Stachel in Metern der Ruhepose getippt; nichts aus den realistischen Formen abgeleitet. Rumpf und Gliedmaßen sind kantige Körper an ihren Knochen, die Arabeske, jede andere Pose und jeder Clip sind Projektionen einer Figur.",
)

ALL = ("elevation", "front", "plan")
SIDES = (("l", 1), ("r", -1))
AHEAD, LEFT = (1, 1, 0), (2, 1, 2)


def finger_axes(s):
    return ((1, 0, 0), (0, -0.764 * s, 0.645))


def limbs(s, scale):
    """🦵️ The bodies of one side, typed in grounded rest-pose metres: `(id, bone, swatch, along, sections, exponent, material)`; `s` is +1 for the left and -1 for the right."""
    zl, za = 0.092 * s, 0.175 * s
    if scale == "50":
        return [
            ("shorts-leg", "thigh", "black", "y", [(0.004, 0.97, 0.097 * s, 0.108, 0.094), (0.004, 0.80, 0.097 * s, 0.1, 0.09)], 3.5, "nylon-clothing"),
            ("thigh", "thigh", "white", "y", [(0.004, 0.83, 0.096 * s, 0.097, 0.087), (0.006, 0.68, 0.094 * s, 0.084, 0.077), (0.004, 0.5, zl, 0.061, 0.059)], 3, "skin"),
            ("shank", "shank", "white", "y", [(-0.004, 0.545, zl, 0.06, 0.056), (-0.012, 0.4, 0.09 * s, 0.066, 0.058), (-0.005, 0.22, 0.089 * s, 0.045, 0.043), (0.0, 0.1, 0.089 * s, 0.04, 0.039)], 3, "skin"),
            ("sock", "shank", "white", "y", [(0.0, 0.136, 0.09 * s, 0.046, 0.044), (0.0, 0.07, 0.09 * s, 0.044, 0.042)], 3, "cotton-clothing"),
            ("sock-rib", "shank", "black", "y", [(0.0, 0.14, 0.09 * s, 0.048, 0.046), (0.0, 0.12, 0.09 * s, 0.048, 0.046)], 3, "cotton-clothing"),
            ("shoe", "foot", "black", "x", [(-0.077, 0.042, 0.094 * s, 0.042, 0.044), (-0.02, 0.05, 0.094 * s, 0.05, 0.05), (0.06, 0.04, 0.094 * s, 0.04, 0.052), (0.134, 0.029, 0.094 * s, 0.029, 0.053)], 4, "leather-shoe"),
            ("shoe-toe", "toe", "black", "x", [(0.126, 0.029, 0.094 * s, 0.029, 0.053), (0.19, 0.022, 0.094 * s, 0.022, 0.05), (0.226, 0.014, 0.094 * s, 0.014, 0.032)], 4, "leather-shoe"),
            ("sole-heel", "foot", "white", "x", [(-0.079, 0.009, 0.094 * s, 0.009, 0.046), (-0.012, 0.009, 0.094 * s, 0.009, 0.052)], 6, "leather-shoe"),
            ("sole-ball", "foot", "white", "x", [(0.066, 0.008, 0.094 * s, 0.008, 0.054), (0.134, 0.008, 0.094 * s, 0.008, 0.055)], 6, "leather-shoe"),
            ("sole-toe", "toe", "white", "x", [(0.126, 0.008, 0.094 * s, 0.008, 0.055), (0.214, 0.007, 0.094 * s, 0.007, 0.04)], 6, "leather-shoe"),
            ("sleeve", "upper-arm", "white", "y", [(0.003, 1.505, 0.168 * s, 0.038, 0.044), (0.003, 1.47, 0.172 * s, 0.06, 0.057), (0.004, 1.335, za, 0.059, 0.054)], 3, "nylon-clothing"),
            ("sleeve-hem", "upper-arm", "black", "y", [(0.004, 1.35, za, 0.061, 0.056), (0.004, 1.332, za, 0.061, 0.056)], 3, "nylon-clothing"),
            ("upper-arm", "upper-arm", "white", "y", [(0.004, 1.345, za, 0.053, 0.047), (0.005, 1.25, za, 0.052, 0.046), (0.004, 1.13, za, 0.044, 0.04)], 3, "skin"),
            ("forearm", "forearm", "white", "y", [(0.004, 1.178, za, 0.045, 0.041), (0.004, 1.08, za, 0.047, 0.043), (0.002, 0.9, za, 0.032, 0.029)], 3, "skin"),
            ("palm", "hand", "white", "y", [(0.0, 0.908, za, 0.03, 0.018), (0.0, 0.85, za, 0.044, 0.02), (-0.002, 0.788, za, 0.04, 0.02)], 4, "skin"),
            ("fingers", "fingers", "white", finger_axes(s), [(-0.003, 0.797, 0.171 * s, 0.038, 0.012), (-0.003, 0.765, 0.133 * s, 0.035, 0.011), (-0.003, 0.742, 0.106 * s, 0.024, 0.008)], 4, "skin"),
            ("thumb", "hand", "white", "y", [(0.04, 0.868, 0.172 * s, 0.014, 0.012), (0.047, 0.83, 0.172 * s, 0.012, 0.011), (0.044, 0.796, 0.172 * s, 0.007, 0.007)], 3, "skin"),
        ]
    if scale == "100":
        return [
            ("shorts-leg", "thigh", "black", "y", [(0.004, 0.97, 0.097 * s, 0.108, 0.094), (0.004, 0.8, 0.097 * s, 0.1, 0.09)], 4, "nylon-clothing"),
            ("thigh", "thigh", "white", "y", [(0.004, 0.83, 0.096 * s, 0.097, 0.087), (0.004, 0.5, zl, 0.061, 0.059)], 3, "skin"),
            ("shank", "shank", "white", "y", [(-0.004, 0.545, zl, 0.06, 0.056), (-0.012, 0.4, 0.09 * s, 0.066, 0.058), (0.0, 0.1, 0.089 * s, 0.04, 0.039)], 3, "skin"),
            ("sock", "shank", "black", "y", [(0.0, 0.14, 0.09 * s, 0.048, 0.046), (0.0, 0.07, 0.09 * s, 0.045, 0.043)], 3, "cotton-clothing"),
            ("shoe", "foot", "black", "x", [(-0.077, 0.044, 0.094 * s, 0.044, 0.046), (0.03, 0.046, 0.094 * s, 0.046, 0.052), (0.134, 0.03, 0.094 * s, 0.03, 0.053)], 4, "leather-shoe"),
            ("shoe-toe", "toe", "black", "x", [(0.126, 0.03, 0.094 * s, 0.03, 0.053), (0.226, 0.016, 0.094 * s, 0.016, 0.034)], 4, "leather-shoe"),
            ("sole", "foot", "white", "x", [(-0.079, 0.011, 0.094 * s, 0.011, 0.048), (0.134, 0.011, 0.094 * s, 0.011, 0.055)], 6, "leather-shoe"),
            ("sleeve", "upper-arm", "white", "y", [(0.003, 1.505, 0.168 * s, 0.038, 0.044), (0.003, 1.47, 0.172 * s, 0.06, 0.057), (0.004, 1.335, za, 0.059, 0.054)], 3, "nylon-clothing"),
            ("sleeve-hem", "upper-arm", "black", "y", [(0.004, 1.356, za, 0.062, 0.057), (0.004, 1.33, za, 0.062, 0.057)], 3, "nylon-clothing"),
            ("upper-arm", "upper-arm", "white", "y", [(0.004, 1.345, za, 0.053, 0.047), (0.004, 1.13, za, 0.044, 0.04)], 3, "skin"),
            ("forearm", "forearm", "white", "y", [(0.004, 1.178, za, 0.046, 0.042), (0.002, 0.9, za, 0.032, 0.029)], 3, "skin"),
            ("palm", "hand", "white", "y", [(0.0, 0.908, za, 0.032, 0.02), (0.0, 0.85, za, 0.046, 0.022), (-0.002, 0.788, za, 0.04, 0.022)], 4, "skin"),
            ("fingers", "fingers", "white", finger_axes(s), [(-0.003, 0.797, 0.171 * s, 0.038, 0.014), (-0.003, 0.742, 0.106 * s, 0.026, 0.01)], 4, "skin"),
        ]
    if scale == "200":
        return [
            ("thigh", "thigh", "white", "y", [(0.004, 0.86, 0.096 * s, 0.1, 0.088), (0.004, 0.5, zl, 0.062, 0.06)], 3, "skin"),
            ("shorts-leg", "thigh", "black", "y", [(0.004, 0.97, 0.097 * s, 0.108, 0.094), (0.004, 0.8, 0.097 * s, 0.102, 0.091)], 4, "nylon-clothing"),
            ("shank", "shank", "white", "y", [(-0.006, 0.545, zl, 0.062, 0.057), (0.0, 0.1, 0.089 * s, 0.042, 0.04)], 3, "skin"),
            ("shoe", "foot", "black", "x", [(-0.077, 0.048, 0.094 * s, 0.048, 0.048), (0.134, 0.034, 0.094 * s, 0.034, 0.053)], 4, "leather-shoe"),
            ("shoe-toe", "toe", "black", "x", [(0.126, 0.034, 0.094 * s, 0.034, 0.053), (0.226, 0.02, 0.094 * s, 0.02, 0.036)], 4, "leather-shoe"),
            ("sleeve", "upper-arm", "white", "y", [(0.003, 1.5, 0.17 * s, 0.045, 0.05), (0.004, 1.335, za, 0.06, 0.055)], 3, "nylon-clothing"),
            ("upper-arm", "upper-arm", "white", "y", [(0.004, 1.345, za, 0.053, 0.047), (0.004, 1.13, za, 0.045, 0.041)], 3, "skin"),
            ("forearm", "forearm", "white", "y", [(0.004, 1.178, za, 0.046, 0.042), (0.002, 0.9, za, 0.034, 0.031)], 3, "skin"),
            ("hand", "hand", "white", "y", [(0.0, 0.908, za, 0.034, 0.024), (0.0, 0.85, za, 0.046, 0.026), (-0.002, 0.752, 0.165 * s, 0.03, 0.022)], 4, "skin"),
        ]
    return [
        ("thigh", "thigh", "black", "y", [(0.004, 0.97, 0.097 * s, 0.108, 0.094), (0.004, 0.5, zl, 0.068, 0.066)], 3, "nylon-clothing"),
        ("shank", "shank", "white", "y", [(-0.006, 0.545, zl, 0.066, 0.064), (0.0, 0.1, 0.089 * s, 0.05, 0.05)], 3, "skin"),
        ("shoe", "foot", "black", "x", [(-0.077, 0.055, 0.094 * s, 0.055, 0.052), (0.134, 0.045, 0.094 * s, 0.045, 0.055)], 4, "leather-shoe"),
        ("shoe-toe", "toe", "black", "x", [(0.12, 0.045, 0.094 * s, 0.045, 0.055), (0.226, 0.04, 0.094 * s, 0.04, 0.045)], 4, "leather-shoe"),
        ("upper-arm", "upper-arm", "white", "y", [(0.003, 1.5, 0.172 * s, 0.055, 0.056), (0.004, 1.13, za, 0.05, 0.05)], 3, "nylon-clothing"),
        ("forearm", "forearm", "white", "y", [(0.004, 1.178, za, 0.05, 0.05), (0.0, 0.76, 0.17 * s, 0.042, 0.04)], 3, "skin"),
    ]


def trunk(scale):
    """🫁️ The bodies of the trunk, same columns as `limbs`."""
    if scale == "50":
        return [
            ("shorts", "pelvis", "black", "y", [(-0.018, 0.846, 0, 0.116, 0.164), (-0.018, 0.96, 0, 0.124, 0.17), (-0.015, 1.06, 0, 0.12, 0.166)], 4, "nylon-clothing"),
            ("top-hem", "pelvis", "white", "y", [(-0.01, 1.018, 0, 0.12, 0.168), (-0.004, 1.1, 0, 0.123, 0.165)], 4, "nylon-clothing"),
            ("top-waist", "torso", "white", "y", [(0.0, 1.08, 0, 0.123, 0.164), (0.012, 1.17, 0, 0.126, 0.16), (0.015, 1.27, 0, 0.131, 0.172)], 4, "nylon-clothing"),
            ("top-chest", "chest", "white", "y", [(0.015, 1.25, 0, 0.131, 0.172), (0.016, 1.38, 0, 0.134, 0.186), (0.01, 1.48, 0, 0.125, 0.184), (-0.006, 1.556, 0, 0.085, 0.12)], 4, "nylon-clothing"),
            ("collar", "chest", "black", "y", [(-0.008, 1.55, 0, 0.074, 0.09), (-0.01, 1.57, 0, 0.066, 0.078)], 3, "nylon-clothing"),
            ("neck", "neck", "white", "y", [(-0.024, 1.552, 0, 0.052, 0.05), (-0.038, 1.66, 0, 0.05, 0.046)], 2.5, "skin"),
        ]
    if scale == "100":
        return [
            ("shorts", "pelvis", "black", "y", [(-0.018, 0.846, 0, 0.116, 0.164), (-0.016, 1.06, 0, 0.122, 0.168)], 4, "nylon-clothing"),
            ("top-waist", "torso", "white", "y", [(-0.006, 1.03, 0, 0.122, 0.167), (0.012, 1.17, 0, 0.126, 0.16), (0.015, 1.27, 0, 0.131, 0.172)], 4, "nylon-clothing"),
            ("top-chest", "chest", "white", "y", [(0.015, 1.25, 0, 0.131, 0.172), (0.014, 1.44, 0, 0.132, 0.186), (-0.006, 1.556, 0, 0.085, 0.12)], 4, "nylon-clothing"),
            ("collar", "chest", "black", "y", [(-0.008, 1.546, 0, 0.076, 0.094), (-0.01, 1.572, 0, 0.066, 0.078)], 3, "nylon-clothing"),
            ("neck", "neck", "white", "y", [(-0.024, 1.552, 0, 0.052, 0.05), (-0.038, 1.66, 0, 0.05, 0.046)], 2.5, "skin"),
        ]
    if scale == "200":
        return [
            ("shorts", "pelvis", "black", "y", [(-0.018, 0.846, 0, 0.116, 0.164), (-0.016, 1.06, 0, 0.122, 0.168)], 4, "nylon-clothing"),
            ("top-waist", "torso", "white", "y", [(-0.006, 1.03, 0, 0.122, 0.167), (0.015, 1.27, 0, 0.131, 0.172)], 4, "nylon-clothing"),
            ("top-chest", "chest", "white", "y", [(0.015, 1.25, 0, 0.131, 0.174), (0.014, 1.44, 0, 0.132, 0.186), (-0.006, 1.57, 0, 0.08, 0.11)], 4, "nylon-clothing"),
            ("neck", "neck", "white", "y", [(-0.024, 1.552, 0, 0.055, 0.052), (-0.038, 1.66, 0, 0.052, 0.05)], 2.5, "skin"),
        ]
    return [
        ("shorts", "pelvis", "black", "y", [(-0.018, 0.846, 0, 0.118, 0.166), (-0.016, 1.07, 0, 0.124, 0.168)], 4, "nylon-clothing"),
        ("top", "chest", "white", "y", [(0.006, 1.05, 0, 0.126, 0.168), (0.014, 1.42, 0, 0.133, 0.186), (-0.01, 1.66, 0, 0.07, 0.08)], 4, "nylon-clothing"),
    ]


SPIKES = {
    "50": [((0.086, 1.802, 0.0), 0.02), ((0.07, 1.84, 0.03), 0.03), ((0.066, 1.836, -0.04), 0.03), ((0.026, 1.854, 0.07), 0.034), ((0.022, 1.86, -0.012), 0.036), ((0.02, 1.85, -0.07), 0.034), ((-0.03, 1.858, 0.04), 0.036), ((-0.03, 1.856, -0.04), 0.036),
           ((-0.086, 1.842, 0.0), 0.036), ((-0.07, 1.845, 0.092), 0.03), ((-0.07, 1.845, -0.092), 0.03), ((-0.136, 1.802, 0.035), 0.034), ((-0.136, 1.8, -0.035), 0.034), ((-0.143, 1.704, 0.0), 0.034), ((-0.13, 1.654, 0.03), 0.03), ((-0.13, 1.654, -0.03), 0.03),
           ((-0.088, 1.628, 0.0), 0.026), ((-0.04, 1.8, 0.108), 0.03), ((-0.04, 1.8, -0.108), 0.03), ((-0.012, 1.69, 0.082), 0.016), ((-0.012, 1.69, -0.082), 0.016)],
    "100": [((0.086, 1.802, 0.0), 0.026), ((0.05, 1.848, 0.05), 0.04), ((0.044, 1.852, -0.05), 0.04), ((-0.03, 1.86, 0.0), 0.046), ((-0.09, 1.842, 0.07), 0.04), ((-0.09, 1.842, -0.07), 0.04), ((-0.143, 1.76, 0.0), 0.044), ((-0.132, 1.654, 0.0), 0.04), ((-0.04, 1.8, 0.108), 0.036), ((-0.04, 1.8, -0.108), 0.036)],
    "200": [((0.07, 1.846, 0.0), 0.05), ((-0.03, 1.862, 0.07), 0.052), ((-0.03, 1.862, -0.07), 0.052), ((-0.143, 1.79, 0.0), 0.052), ((-0.134, 1.66, 0.0), 0.046)],
    "500": [((0.05, 1.86, 0.0), 0.066), ((-0.07, 1.86, 0.0), 0.07), ((-0.146, 1.72, 0.0), 0.066)],
}
CROWN = (-0.03, 1.765, 0)

DECISIONS = {
    "50": {
        "essence": text(
            "A manga dancer in the first arabesque: swept-back spot-black spikes held by a white headband, one large eye with a white glint under a heavy lash, a nose that is a point, a fitted white top with black collar and sleeve hems whose side away from the upper-left light is 20 % screentone, spot-black dance shorts, bare arms and legs as crisp tapered planes with a 20 % shadow plane, white socks with a black rib and black jazz shoes with a split white sole.",
            "Ein Manga-Tänzer in der ersten Arabeske: zurückgekämmte schwarze Stacheln unter einem weißen Stirnband, ein großes Auge mit weißem Glanzpunkt unter schwerem Lid, die Nase ein Punkt, ein eng anliegendes weißes Oberteil mit schwarzem Kragen und Ärmelsäumen, dessen lichtabgewandte Seite in 20-%-Rasterfolie liegt, schwarze Tanzshorts, nackte Arme und Beine als klare, sich verjüngende Flächen mit 20-%-Schattenfläche, weiße Socken mit schwarzem Bündchen und schwarze Jazzschuhe mit geteilter weißer Sohle.",
        ),
        "proportions": text(
            "Stature, shoulder and hip width, joints and limb lengths are the measured ones, so the arabesque reaches as far back and ahead as the real figure; the hair mass is about 12 % larger than the skull and its spikes rise 3 cm above the crown, the eye is a fifth of the face height.",
            "Körpergröße, Schulter- und Hüftbreite, Gelenke und Gliedmaßenlängen sind die gemessenen, die Arabeske reicht so weit nach hinten und vorn wie die echte Figur; die Haarmasse ist etwa 12 % größer als der Schädel, ihre Stacheln ragen 3 cm über den Scheitel, das Auge misst ein Fünftel der Gesichtshöhe.",
        ),
        "simplified": text(
            "Every limb segment is one boxy tapered body, the same in all three views; the hand is a palm, a mitten of four fingers and a thumb; folds are two tapered strokes at the waist, the knee is one stroke; the armband is a black band with a white pouch.",
            "Jeder Gliedmaßenabschnitt ist ein kantiger, sich verjüngender Körper, derselbe in allen drei Ansichten; die Hand besteht aus Handfläche, Fäustling aus vier Fingern und Daumen; Falten sind zwei auslaufende Striche an der Taille, das Knie ein Strich; die Armbinde ist ein schwarzes Band mit weißer Tasche.",
        ),
        "omitted": text("Single fingers, laces, seams, the stripe of the top, the lower eyelid, nostrils and the inner mouth.", "Einzelne Finger, Schnürsenkel, Nähte, der Streifen des Oberteils, das Unterlid, die Nasenlöcher und das Mundinnere."),
    },
    "100": {
        "essence": text(
            "The arabesque in fewer, bolder shapes: eight big hair spikes over the white headband, the eye a black wedge with one glint, white top with one 20 % shadow plane and a black collar, black shorts, bare limbs as single tapered planes, black socks and shoes on a white sole.",
            "Die Arabeske in weniger, kräftigeren Formen: acht große Haarstacheln über dem weißen Stirnband, das Auge ein schwarzer Keil mit einem Glanzpunkt, weißes Oberteil mit einer 20-%-Schattenfläche und schwarzem Kragen, schwarze Shorts, nackte Gliedmaßen als einzelne, sich verjüngende Flächen, schwarze Socken und Schuhe auf weißer Sohle.",
        ),
        "proportions": text("Measured stature, widths and joints; hair mass 12 % larger than the skull, eye band at 45 % of the face height.", "Gemessene Größe, Breiten und Gelenke; Haarmasse 12 % größer als der Schädel, Augenband auf 45 % der Gesichtshöhe."),
        "simplified": text("One body per limb segment; the hand is a palm with a mitten; sock and rib are one black band; the sole is one white slab; one fold stroke at the waist.", "Ein Körper je Gliedmaßenabschnitt; die Hand ist Handfläche mit Fäustling; Socke und Bündchen sind ein schwarzes Band; die Sohle ist eine weiße Platte; ein Faltenstrich an der Taille."),
        "omitted": text("Thumb, mouth, brow, ear detail, the armband pouch, knee and calf strokes, the split of the sole.", "Daumen, Mund, Braue, Ohrdetail, die Tasche der Armbinde, Knie- und Wadenstrich, die Teilung der Sohle."),
    },
    "200": {
        "essence": text(
            "The dancer as a small bold figure: five hair spikes, the eye one black dash across the white face, white top with one 20 % shadow plane, black shorts, white limbs, black shoes.",
            "Der Tänzer als kleine, kräftige Figur: fünf Haarstacheln, das Auge ein schwarzer Strich quer über das weiße Gesicht, weißes Oberteil mit einer 20-%-Schattenfläche, schwarze Shorts, weiße Gliedmaßen, schwarze Schuhe.",
        ),
        "proportions": text("Measured stature, widths and joints; the reach of the arabesque is the real one.", "Gemessene Größe, Breiten und Gelenke; die Ausladung der Arabeske ist die echte."),
        "simplified": text("One body per limb segment, the hand one wedge, the shoe one wedge with its toe, the hair one black mass with five spikes.", "Ein Körper je Gliedmaßenabschnitt, die Hand ein Keil, der Schuh ein Keil mit Spitze, das Haar eine schwarze Masse mit fünf Stacheln."),
        "omitted": text("Headband, nose, mouth, ears, collar, sleeve hems, socks, soles, armband and every fold.", "Stirnband, Nase, Mund, Ohren, Kragen, Ärmelsäume, Socken, Sohlen, Armbinde und jede Falte."),
    },
    "500": {
        "essence": text(
            "The dancer as a sign: a black hair cap of three spikes on a white face wedge, a white trunk, black shorts running down the thighs, white shanks and arms, black feet; the arabesque reads by the leg stretched back and the arm reaching ahead.",
            "Der Tänzer als Zeichen: eine schwarze Haarkappe aus drei Stacheln auf weißem Gesichtskeil, weißer Rumpf, schwarze Shorts über die Oberschenkel, weiße Unterschenkel und Arme, schwarze Füße; die Arabeske liest sich am nach hinten gestreckten Bein und am nach vorn greifenden Arm.",
        ),
        "proportions": text("Measured stature and reach; limbs at their true section, never thickened beyond the print minimum.", "Gemessene Größe und Ausladung; Gliedmaßen im wahren Querschnitt, nie über das Druckminimum hinaus verdickt."),
        "simplified": text("Head, trunk, shorts and per side upper arm, forearm with hand, thigh, shank and foot: one body each.", "Kopf, Rumpf, Shorts und je Seite Oberarm, Unterarm mit Hand, Oberschenkel, Unterschenkel und Fuß: je ein Körper."),
        "omitted": text("Face, neck as a part of its own, hands, socks, every screentone and every stroke.", "Gesicht, Hals als eigenes Teil, Hände, Socken, jede Rasterfolie und jeder Strich."),
    },
}
VOLUME_DECISIONS = {
    "50": {
        "essence": text(
            "The figure of the drawing as a body: boxy lofts for trunk and limbs, a pointed face with large inset black eyes under heavy lashes and a nose cone, a spot-black hair mass of twenty-one cones around a white headband ring, 20 % shadow planes standing proud on the faces turned ahead and left, black collar, sleeve hems, shorts, sock ribs and shoes on split white soles.",
            "Die Figur der Zeichnung als Körper: kantige Lofts für Rumpf und Gliedmaßen, spitzes Gesicht mit großen eingesetzten schwarzen Augen unter schweren Wimpern und Nasenkegel, schwarze Haarmasse aus einundzwanzig Kegeln um einen weißen Stirnbandring, 20-%-Schattenflächen, die auf den nach vorn und links gewandten Seiten vorstehen, schwarzer Kragen, Ärmelsäume, Shorts, Sockenbündchen und Schuhe auf geteilten weißen Sohlen.",
        ),
        "proportions": text("The measured joints, lengths and widths; hair and eyes as in the drawing.", "Die gemessenen Gelenke, Längen und Breiten; Haar und Augen wie in der Zeichnung."),
        "simplified": text("One loft per segment overlapping at the joints; the hand is a palm slab, a curled mitten and a thumb; folds are tapered spikes.", "Ein Loft je Abschnitt, an den Gelenken überlappend; die Hand ist eine Handflächenscheibe, ein gekrümmter Fäustling und ein Daumen; Falten sind auslaufende Dorne."),
        "omitted": text("Single fingers, laces, seams, the zigzag of the hair highlight and the inner mouth.", "Einzelne Finger, Schnürsenkel, Nähte, das Zickzack des Haarglanzes und das Mundinnere."),
    },
    "100": {
        "essence": text("The 1:100 drawing as a body: boxy lofts, ten hair cones around the white headband, inset black eyes with one glint, one 20 % shadow plane on trunk and near limbs, black shorts, socks and shoes on a white sole slab.", "Die 1:100-Zeichnung als Körper: kantige Lofts, zehn Haarkegel um das weiße Stirnband, eingesetzte schwarze Augen mit einem Glanzpunkt, eine 20-%-Schattenfläche an Rumpf und Gliedmaßen, schwarze Shorts, Socken und Schuhe auf weißer Sohlenplatte."),
        "proportions": text("The measured joints, lengths and widths.", "Die gemessenen Gelenke, Längen und Breiten."),
        "simplified": text("Two or three sections per loft; palm and mitten; no part below 15 mm.", "Zwei oder drei Schnitte je Loft; Handfläche und Fäustling; kein Teil unter 15 mm."),
        "omitted": text("Thumb, mouth, brows, ears, pouch and fold spikes.", "Daumen, Mund, Brauen, Ohren, Tasche und Faltendorne."),
    },
    "200": {
        "essence": text("The 1:200 figure as a body: one boxy loft per part, a black hair mass with five cones, one black eye band across the face, one 20 % shadow plane on the trunk, black shorts and shoes.", "Die 1:200-Figur als Körper: ein kantiger Loft je Teil, schwarze Haarmasse mit fünf Kegeln, ein schwarzes Augenband quer über das Gesicht, eine 20-%-Schattenfläche am Rumpf, schwarze Shorts und Schuhe."),
        "proportions": text("The measured joints, lengths and widths.", "Die gemessenen Gelenke, Längen und Breiten."),
        "simplified": text("Two sections per loft, the hand one wedge, no part below 30 mm.", "Zwei Schnitte je Loft, die Hand ein Keil, kein Teil unter 30 mm."),
        "omitted": text("Headband, nose, ears, collar, hems, socks, soles and armband.", "Stirnband, Nase, Ohren, Kragen, Säume, Socken, Sohlen und Armbinde."),
    },
    "500": {
        "essence": text("The sign as a body: white head wedge under a black cap of three cones, white trunk, black shorts and thighs, white shanks and arms, black feet.", "Das Zeichen als Körper: weißer Kopfkeil unter schwarzer Kappe aus drei Kegeln, weißer Rumpf, schwarze Shorts und Oberschenkel, weiße Unterschenkel und Arme, schwarze Füße."),
        "proportions": text("The measured stature, widths and joints; limbs at their true section.", "Die gemessene Größe, Breiten und Gelenke; Gliedmaßen im wahren Querschnitt."),
        "simplified": text("Fifteen bodies of two or three sections.", "Fünfzehn Körper aus zwei oder drei Schnitten."),
        "omitted": text("Face, hands, socks and every shadow plane.", "Gesicht, Hände, Socken und jede Schattenfläche."),
    },
}

TOP = {"top-hem", "top-waist", "top-chest", "top"}
SHADED = {"50": ("top-hem", "top-waist", "top-chest", "thigh", "shank", "sleeve", "upper-arm", "forearm"), "100": ("top-waist", "top-chest", "thigh", "shank", "upper-arm", "forearm"), "200": ("top-waist", "top-chest"), "500": ()}


def draw(a, scale):
    k = Kit(a.slug)
    for id, bone, swatch, along, sections, e, _ in trunk(scale):
        k.flat(a, ALL, id, bone, swatch, along, sections, e, region="top" if id in TOP else None, dz=0.002 if id == "collar" else 0)
        if id in SHADED[scale]:
            k.flat(a, ("elevation",), id + "-shade", bone, "tone-light", along, strip(sections, AHEAD, 0.5 if scale == "200" else 0.26), e, region="top", dz=0.001)
            k.flat(a, ("front",), id + "-shade", bone, "tone-light", along, strip(sections, LEFT, 0.45 if scale == "200" else 0.22), e, region="top", dz=0.001)
            if id == "top-chest":
                k.flat(a, ("plan",), id + "-shade", bone, "tone-light", along, strip(sections[:-1], AHEAD, 0.3), e, region="top", dz=0.001)
    for sfx, s in SIDES:
        for id, bone, swatch, along, sections, e, _ in limbs(s, scale):
            skin = id in ("thigh", "shank", "upper-arm", "forearm", "palm", "fingers", "thumb", "hand") and swatch == "white"
            far = "tone-light" if skin and s > 0 and scale in ("50", "100") else swatch
            region = (("leg-" if id in ("thigh", "shank") else "arm-") + sfx) if skin else f"{id}-{sfx}"
            lift = {"sock": 0.03, "sock-rib": 0.032}.get(id, 0.003 if id in ("sleeve-hem", "sole-heel", "sole-ball", "sole-toe", "sole", "shorts-leg") else 0)
            k.flat(a, ("elevation",), f"{id}-{sfx}", f"{bone}-{sfx}", far, along, sections, e, region=region, dz=lift)
            k.flat(a, ("front", "plan"), f"{id}-{sfx}", f"{bone}-{sfx}", swatch, along, sections, e, region=region, dz=lift)
            if id in SHADED[scale]:
                if s < 0:
                    k.flat(a, ("elevation",), f"{id}-shade-{sfx}", f"{bone}-{sfx}", "tone-light", along, strip(sections, AHEAD, 0.3), e, region=region, dz=0.001)
                k.flat(a, ("front",), f"{id}-shade-{sfx}", f"{bone}-{sfx}", "tone-light", along, strip(sections, LEFT, 0.3), e, region=region, dz=0.001)
    {"50": head50, "100": head100, "200": head200, "500": head500}[scale](a, k)
    if scale == "50":
        detail50(a, k)
    if scale == "100":
        k.flat(a, ALL, "waist-fold", "torso", "black", "x", ribbon(FOLD_SIDE, 0.012, 0.005), 2, role="texture", dz=0.001)
        k.flat(a, ALL, "armband-l", "upper-arm-l", "black", "y", [(0.005, 1.295, 0.175, 0.056, 0.05), (0.005, 1.235, 0.175, 0.055, 0.049)], 3, dz=0.004)


FOLD_SIDE = [(0.1, 1.215, -0.168), (0.05, 1.165, -0.166), (-0.03, 1.15, -0.165)]
FOLD_FRONT = [(0.138, 1.21, 0.08), (0.14, 1.168, 0.03), (0.14, 1.155, -0.04)]


def detail50(a, k):
    k.flat(a, ALL, "armband-l", "upper-arm-l", "black", "y", [(0.005, 1.295, 0.175, 0.056, 0.05), (0.005, 1.235, 0.175, 0.055, 0.049)], 3, dz=0.004)
    k.flat(a, ALL, "armband-pouch-l", "upper-arm-l", "white", "y", [(0.004, 1.325, 0.226, 0.036, 0.007), (0.004, 1.205, 0.226, 0.036, 0.007)], 8, dz=0.006)
    k.flat(a, ALL, "waist-fold-a", "torso", "black", "x", ribbon(FOLD_SIDE, 0.007, 0.005), 2, role="texture", dz=0.001)
    k.flat(a, ALL, "waist-fold-b", "torso", "black", "z", ribbon(FOLD_FRONT, 0.004, 0.006), 2, role="texture", dz=0.001)
    for sfx, s in SIDES:
        z = 0.09 * s
        k.flat(a, ALL, f"knee-{sfx}", f"shank-{sfx}", "black", "z", ribbon([(0.062, 0.512, z - 0.045), (0.066, 0.5, z), (0.062, 0.508, z + 0.045)], 0.004, 0.005), 2, role="texture", dz=0.001)
        k.flat(a, ("elevation",), f"shoe-glint-{sfx}", f"foot-{sfx}", "white", "x", ribbon([(0.02, 0.07, 0.094 * s - 0.05), (0.07, 0.056, 0.094 * s - 0.053), (0.12, 0.044, 0.094 * s - 0.054)], 0.005, 0.003), 2, role="texture", dz=0.001)


def head50(a, k):
    ze, zf, zp = 3.078, 3.3, 4.82
    a.el("chin-shadow", "neck", P([(-0.034, 1.618), (0.046, 1.592), (0.028, 1.568), (-0.022, 1.586)]), "black", role="texture", z=ze - 0.001)
    a.el("face", "head", G([(0.046, 1.588), (-0.03, 1.615), (-0.075, 1.65, "s"), (-0.118, 1.72, "s"), (-0.06, 1.812, "s"), (0.0, 1.82, "s"), (0.058, 1.775, "s"), (0.07, 1.735), (0.072, 1.715), (0.092, 1.683), (0.073, 1.673), (0.077, 1.655), (0.07, 1.645), (0.074, 1.632), (0.068, 1.605, "s")]), "white", z=ze)
    a.el("mouth", "head", K([(0.048, 1.644), (0.06, 1.6425), (0.071, 1.646)], 0.005, peak=0.7), "black", role="texture", z=ze + 0.001)
    a.el("lash", "head", K([(0.022, 1.713), (0.045, 1.725), (0.067, 1.714)], 0.011, peak=0.45), "black", role="texture", z=ze + 0.001)
    a.el("iris", "head", E(0.05, 1.7, 0.011, 0.018), "black", role="texture", z=ze + 0.001)
    a.el("eye-glint", "head", E(0.047, 1.708, 0.0042, 0.005), "white", role="texture", z=ze + 0.002)
    a.el("brow", "head", K([(0.028, 1.74), (0.05, 1.747), (0.07, 1.738)], 0.006, peak=0.4), "black", role="texture", z=ze + 0.001)
    a.el("hair-nape", "head", P([(-0.124, 1.729), (-0.143, 1.704), (-0.112, 1.692), (-0.13, 1.654), (-0.092, 1.664), (-0.088, 1.628), (-0.06, 1.668), (-0.052, 1.722), (-0.03, 1.735), (-0.012, 1.69), (0.004, 1.746), (0.02, 1.728), (0.03, 1.751), (0.046, 1.734), (0.052, 1.755), (0.066, 1.757)]), "black", z=ze + 0.004)
    a.el("hair", "head", P([(0.064, 1.785), (0.086, 1.802), (0.055, 1.806), (0.07, 1.84), (0.03, 1.824), (0.024, 1.856), (-0.012, 1.83), (-0.03, 1.858), (-0.055, 1.826), (-0.086, 1.842), (-0.095, 1.806), (-0.136, 1.802), (-0.118, 1.77), (-0.126, 1.757)]), "black", z=ze + 0.004)
    a.el("hair-glint", "head", P([(-0.06, 1.8), (-0.04, 1.818), (-0.02, 1.802), (0.0, 1.82), (0.02, 1.804), (0.04, 1.816), (0.022, 1.796), (0.0, 1.81), (-0.02, 1.792), (-0.04, 1.808)]), "white", role="texture", z=ze + 0.005)
    a.el("headband", "head", P([(0.066, 1.757), (0.064, 1.785), (-0.126, 1.757), (-0.124, 1.729)]), "white", z=ze + 0.006)
    a.el("ear", "head", G([(-0.05, 1.722), (-0.034, 1.732, "s"), (-0.024, 1.712, "s"), (-0.034, 1.686), (-0.048, 1.696)]), "white", role="detail", z=ze + 0.007)

    a.fr("chin-shadow", "neck", G([(-0.044, 1.622), (0, 1.59), (0.044, 1.622), (0.044, 1.582), (0, 1.568, "s"), (-0.028, 1.59)]), "black", role="texture", z=zf - 0.001)
    for sfx, s in SIDES:
        a.fr(f"ear-{sfx}", "head", G([(s * 0.074, 1.722), (s * 0.092, 1.73, "s"), (s * 0.096, 1.704, "s"), (s * 0.078, 1.68)]), "white", role="detail", z=zf - 0.0005)
    a.fr("face", "head", G([(0, 1.588), (0.046, 1.616), (0.074, 1.672, "s"), (0.08, 1.735, "s"), (0.06, 1.8, "s"), (0, 1.82, "s"), (-0.06, 1.8, "s"), (-0.08, 1.735, "s"), (-0.074, 1.672, "s"), (-0.046, 1.616)]), "white", z=zf)
    for sfx, s in SIDES:
        a.fr(f"lash-{sfx}", "head", K([(s * 0.062, 1.708), (s * 0.037, 1.725), (s * 0.012, 1.71)], 0.011, peak=0.5), "black", role="texture", z=zf + 0.001)
        a.fr(f"iris-{sfx}", "head", E(s * 0.037, 1.698, 0.0135, 0.02), "black", role="texture", z=zf + 0.001)
        a.fr(f"eye-glint-{sfx}", "head", E(s * 0.037 - 0.005, 1.706, 0.005, 0.006), "white", role="texture", z=zf + 0.002)
        a.fr(f"brow-{sfx}", "head", K([(s * 0.064, 1.737), (s * 0.04, 1.747), (s * 0.014, 1.739)], 0.006, peak=0.5), "black", role="texture", z=zf + 0.001)
    a.fr("nose", "head", P([(0.0, 1.674), (0.009, 1.657), (-0.001, 1.66)]), "black", role="texture", z=zf + 0.001)
    a.fr("mouth", "head", K([(-0.019, 1.637), (0, 1.6325), (0.019, 1.638)], 0.005, peak=0.5), "black", role="texture", z=zf + 0.001)
    a.fr("hair", "head", P([(-0.084, 1.782), (-0.108, 1.8), (-0.08, 1.815), (-0.092, 1.845), (-0.055, 1.83), (-0.04, 1.858), (-0.012, 1.832), (0.015, 1.86), (0.04, 1.83), (0.07, 1.85), (0.078, 1.815), (0.108, 1.8), (0.084, 1.782)]), "black", z=zf + 0.004)
    a.fr("fringe", "head", P([(-0.082, 1.752), (-0.082, 1.69), (-0.07, 1.728), (-0.055, 1.75), (-0.04, 1.73), (-0.02, 1.752), (0.0, 1.732), (0.02, 1.752), (0.04, 1.728), (0.056, 1.75), (0.072, 1.726), (0.082, 1.69), (0.082, 1.752)]), "black", z=zf + 0.004)
    a.fr("hair-glint", "head", P([(-0.062, 1.806), (-0.04, 1.824), (-0.02, 1.806), (0.0, 1.826), (0.02, 1.806), (0.04, 1.824), (0.062, 1.808), (0.04, 1.804), (0.02, 1.79), (0.0, 1.808), (-0.02, 1.79), (-0.04, 1.806)]), "white", role="texture", z=zf + 0.005)
    a.fr("headband", "head", P([(-0.083, 1.752), (0.083, 1.752), (0.085, 1.782), (-0.085, 1.782)]), "white", z=zf + 0.006)

    a.pl("face", "head", G([(0.03, -0.074), (0.062, -0.046, "s"), (0.073, -0.012), (0.092, 0), (0.073, 0.012), (0.062, 0.046, "s"), (0.03, 0.074)]), "white", z=zp)
    for sfx, s in SIDES:
        a.pl(f"ear-{sfx}", "head", G([(-0.05, s * 0.076), (-0.036, s * 0.094, "s"), (-0.024, s * 0.076)]), "white", role="detail", z=zp + 0.001)
    a.pl("hair", "head", P([(0.03, 0.0), (0.05, -0.02), (0.026, -0.036), (0.046, -0.058), (0.016, -0.062), (0.022, -0.09), (-0.002, -0.078), (-0.004, -0.108), (-0.03, -0.086), (-0.07, -0.1), (-0.08, -0.07), (-0.126, -0.062), (-0.11, -0.03), (-0.143, 0.0), (-0.11, 0.03), (-0.126, 0.062), (-0.08, 0.07), (-0.07, 0.1), (-0.03, 0.086), (-0.004, 0.108), (-0.002, 0.078), (0.022, 0.09), (0.016, 0.062), (0.046, 0.058), (0.026, 0.036), (0.05, 0.02)]), "black", z=zp + 0.004)
    a.pl("hair-glint", "head", P([(-0.05, 0.056), (-0.036, 0.038), (-0.052, 0.018), (-0.036, 0.0), (-0.052, -0.018), (-0.036, -0.038), (-0.05, -0.056), (-0.064, -0.056), (-0.05, -0.038), (-0.066, -0.018), (-0.05, 0.0), (-0.066, 0.018), (-0.05, 0.038), (-0.064, 0.056)]), "white", role="texture", z=zp + 0.005)


def head100(a, k):
    ze, zf, zp = 3.078, 3.3, 4.82
    a.el("face", "head", G([(0.046, 1.588), (-0.03, 1.615), (-0.075, 1.65, "s"), (-0.118, 1.72, "s"), (-0.06, 1.812, "s"), (0.0, 1.82, "s"), (0.058, 1.775, "s"), (0.072, 1.72), (0.092, 1.683), (0.073, 1.668), (0.068, 1.605, "s")]), "white", z=ze)
    a.el("eye", "head", P([(0.02, 1.722), (0.066, 1.716), (0.058, 1.684), (0.04, 1.686)]), "black", role="texture", z=ze + 0.001)
    a.el("eye-glint", "head", E(0.046, 1.708, 0.006, 0.006), "white", role="texture", z=ze + 0.002)
    a.el("hair-nape", "head", P([(-0.124, 1.729), (-0.143, 1.7), (-0.108, 1.69), (-0.132, 1.654), (-0.07, 1.652), (-0.05, 1.725), (-0.012, 1.69), (0.008, 1.748), (0.03, 1.724), (0.05, 1.755), (0.066, 1.757)]), "black", z=ze + 0.004)
    a.el("hair", "head", P([(0.064, 1.785), (0.086, 1.802), (0.05, 1.806), (0.05, 1.85), (-0.004, 1.826), (-0.03, 1.86), (-0.062, 1.828), (-0.09, 1.842), (-0.1, 1.804), (-0.143, 1.79), (-0.126, 1.757)]), "black", z=ze + 0.004)
    a.el("hair-glint", "head", P([(-0.05, 1.802), (-0.026, 1.822), (0.0, 1.802), (0.026, 1.818), (0.0, 1.79), (-0.026, 1.808)]), "white", role="texture", z=ze + 0.005)
    a.el("headband", "head", P([(0.066, 1.757), (0.064, 1.785), (-0.126, 1.757), (-0.124, 1.729)]), "white", z=ze + 0.006)
    a.fr("face", "head", G([(0, 1.588), (0.046, 1.616), (0.074, 1.672, "s"), (0.08, 1.735, "s"), (0.06, 1.8, "s"), (0, 1.82, "s"), (-0.06, 1.8, "s"), (-0.08, 1.735, "s"), (-0.074, 1.672, "s"), (-0.046, 1.616)]), "white", z=zf)
    for sfx, s in SIDES:
        a.fr(f"eye-{sfx}", "head", P([(s * 0.064, 1.72), (s * 0.012, 1.716), (s * 0.02, 1.682), (s * 0.05, 1.68)]), "black", role="texture", z=zf + 0.001)
        a.fr(f"eye-glint-{sfx}", "head", E(s * 0.037 - 0.006, 1.706, 0.006, 0.006), "white", role="texture", z=zf + 0.002)
    a.fr("nose", "head", P([(0.0, 1.676), (0.011, 1.654), (-0.002, 1.658)]), "black", role="texture", z=zf + 0.001)
    a.fr("hair", "head", P([(-0.084, 1.782), (-0.11, 1.8), (-0.08, 1.816), (-0.07, 1.848), (-0.03, 1.83), (0.0, 1.86), (0.03, 1.83), (0.07, 1.848), (0.08, 1.816), (0.11, 1.8), (0.084, 1.782)]), "black", z=zf + 0.004)
    a.fr("fringe", "head", P([(-0.082, 1.752), (-0.082, 1.69), (-0.06, 1.75), (-0.03, 1.724), (0.0, 1.752), (0.03, 1.724), (0.06, 1.75), (0.082, 1.69), (0.082, 1.752)]), "black", z=zf + 0.004)
    a.fr("hair-glint", "head", P([(-0.05, 1.806), (-0.026, 1.826), (0.0, 1.806), (0.026, 1.826), (0.05, 1.808), (0.026, 1.802), (0.0, 1.788), (-0.026, 1.804)]), "white", role="texture", z=zf + 0.005)
    a.fr("headband", "head", P([(-0.083, 1.752), (0.083, 1.752), (0.085, 1.782), (-0.085, 1.782)]), "white", z=zf + 0.006)
    a.pl("face", "head", G([(0.03, -0.074), (0.062, -0.046, "s"), (0.073, -0.012), (0.092, 0), (0.073, 0.012), (0.062, 0.046, "s"), (0.03, 0.074)]), "white", z=zp)
    a.pl("hair", "head", P([(0.028, 0.0), (0.05, -0.03), (0.02, -0.05), (0.03, -0.088), (0.0, -0.08), (-0.04, -0.108), (-0.08, -0.07), (-0.126, -0.06), (-0.112, -0.03), (-0.143, 0.0), (-0.112, 0.03), (-0.126, 0.06), (-0.08, 0.07), (-0.04, 0.108), (0.0, 0.08), (0.03, 0.088), (0.02, 0.05), (0.05, 0.03)]), "black", z=zp + 0.004)


def head200(a, k):
    ze, zf, zp = 3.078, 3.3, 4.82
    a.el("face", "head", P([(0.046, 1.588), (-0.03, 1.612), (-0.1, 1.66), (-0.118, 1.74), (-0.05, 1.816), (0.03, 1.81), (0.07, 1.75), (0.09, 1.683), (0.066, 1.61)]), "white", z=ze)
    a.el("eye", "head", P([(0.01, 1.722), (0.074, 1.72), (0.078, 1.694), (0.012, 1.692)]), "black", role="texture", z=ze + 0.001)
    a.el("hair", "head", P([(0.064, 1.76), (0.07, 1.846), (0.014, 1.822), (-0.03, 1.862), (-0.07, 1.826), (-0.143, 1.79), (-0.112, 1.72), (-0.134, 1.66), (-0.07, 1.662), (-0.05, 1.735), (0.0, 1.74)]), "black", z=ze + 0.004)
    a.fr("face", "head", P([(0, 1.588), (0.05, 1.618), (0.08, 1.7), (0.074, 1.78), (0.0, 1.82), (-0.074, 1.78), (-0.08, 1.7), (-0.05, 1.618)]), "white", z=zf)
    a.fr("eye", "head", P([(-0.076, 1.722), (0.076, 1.722), (0.07, 1.692), (-0.07, 1.692)]), "black", role="texture", z=zf + 0.001)
    a.fr("hair", "head", P([(-0.084, 1.7), (-0.108, 1.79), (-0.07, 1.862), (-0.03, 1.828), (0.0, 1.85), (0.03, 1.828), (0.07, 1.862), (0.108, 1.79), (0.084, 1.7), (0.07, 1.756), (0.0, 1.74), (-0.07, 1.756)]), "black", z=zf + 0.004)
    a.pl("face", "head", P([(0.03, -0.074), (0.07, -0.04), (0.09, 0), (0.07, 0.04), (0.03, 0.074)]), "white", z=zp)
    a.pl("hair", "head", P([(0.03, 0.0), (0.04, -0.086), (-0.03, -0.108), (-0.09, -0.07), (-0.143, 0.0), (-0.09, 0.07), (-0.03, 0.108), (0.04, 0.086)]), "black", z=zp + 0.004)


def head500(a, k):
    ze, zf, zp = 3.078, 3.3, 4.82
    a.el("face", "head", P([(0.04, 1.6), (-0.06, 1.63), (-0.1, 1.74), (0.0, 1.81), (0.07, 1.75), (0.092, 1.69)]), "white", z=ze)
    a.el("hair", "head", P([(0.07, 1.75), (0.05, 1.86), (-0.01, 1.815), (-0.07, 1.86), (-0.146, 1.72), (-0.09, 1.64), (-0.05, 1.73)]), "black", z=ze + 0.004)
    a.fr("face", "head", P([(0, 1.6), (0.07, 1.65), (0.076, 1.76), (-0.076, 1.76), (-0.07, 1.65)]), "white", z=zf)
    a.fr("hair", "head", P([(-0.09, 1.7), (-0.1, 1.8), (-0.05, 1.86), (0.0, 1.82), (0.05, 1.86), (0.1, 1.8), (0.09, 1.7), (0.06, 1.756), (-0.06, 1.756)]), "black", z=zf + 0.004)
    a.pl("face", "head", P([(0.03, -0.07), (0.092, 0), (0.03, 0.07)]), "white", z=zp)
    a.pl("hair", "head", P([(0.03, 0.0), (0.03, -0.09), (-0.07, -0.1), (-0.146, 0.0), (-0.07, 0.1), (0.03, 0.09)]), "black", z=zp + 0.004)


PROUD = {"50": 0.13, "100": 0.15, "200": 0.2}


def model(m, scale):
    k = Kit(m.slug)
    for id, bone, swatch, along, sections, e, material in trunk(scale):
        k.solid(m, id, bone, swatch, along, sections, e, material=material)
        if id in SHADED[scale]:
            k.solid(m, id + "-shade", bone, "tone-light", along, corner(sections[: 3 if id == "top-chest" else 9], PROUD[scale], 0.88), 12, material=material, role="texture")
    for sfx, s in SIDES:
        for id, bone, swatch, along, sections, e, material in limbs(s, scale):
            k.solid(m, f"{id}-{sfx}", f"{bone}-{sfx}", swatch, along, sections, e, material=material, role="detail" if id.startswith("sole") or id in ("sock-rib", "sleeve-hem") else "body")
            if id in SHADED[scale]:
                k.solid(m, f"{id}-shade-{sfx}", f"{bone}-{sfx}", "tone-light", along, corner(sections[1:] if id == "sleeve" else sections, PROUD[scale] + 0.04, 0.8), 8, material=material, role="texture")
    m.material = "skin"
    if scale == "500":
        m.loft("face", "head", "white", "y", [(0.0, 1.6, 0, 0.045, 0.04), (-0.005, 1.7, 0, 0.09, 0.076), (-0.02, 1.8, 0, 0.07, 0.06)], exponent=2.5)
    else:
        m.loft("face", "head", "white", "y", [(0.04, 1.59, 0, 0.02, 0.016), (0.012, 1.62, 0, 0.056, 0.05), (-0.014, 1.68, 0, 0.086, 0.076), (-0.022, 1.74, 0, 0.09, 0.08), (-0.03, 1.8, 0, 0.066, 0.06), (-0.03, 1.82, 0, 0.03, 0.03)], exponent=2.3)
    if scale in ("50", "100"):
        m.cap("nose", "head", "white", (0.066, 1.69, 0), (0.092, 1.683, 0), 0.012, 0, role="detail")
        for sfx, s in SIDES:
            m.ball(f"iris-{sfx}", "head", "black", (0.062, 1.699, 0.037 * s), (0.008, 0.02, 0.0135) if scale == "50" else (0.01, 0.02, 0.022), rot=[("y", -22 * s)], role="detail")
            m.ball(f"eye-glint-{sfx}", "head", "white", (0.069, 1.707, 0.037 * s - 0.005), (0.004, 0.006, 0.005) if scale == "50" else (0.005, 0.007, 0.007), role="texture")
            if scale == "50":
                m.ball(f"lash-{sfx}", "head", "black", (0.062, 1.72, 0.037 * s), (0.011, 0.006, 0.027), rot=[("y", -22 * s)], role="texture")
                m.cap(f"brow-{sfx}", "head", "black", (0.07, 1.745, 0.014 * s), (0.056, 1.739, 0.064 * s), 0.004, 0.001, role="texture")
                m.ball(f"ear-{sfx}", "head", "white", (-0.037, 1.708, 0.082 * s), (0.014, 0.024, 0.01), role="detail")
        if scale == "50":
            m.ball("mouth", "head", "black", (0.062, 1.636, 0), (0.007, 0.003, 0.019), role="texture")
            m.ball("chin-shadow", "neck", "black", (0.0, 1.598, 0), (0.036, 0.016, 0.036), role="texture")
    if scale == "200":
        m.loft("eye", "head", "black", "y", [(0.03, 1.694, 0, 0.05, 0.07), (0.03, 1.722, 0, 0.05, 0.072)], exponent=3, role="texture")
    m.material = "hair"
    if scale == "500":
        m.ball("hair", "head", "black", (-0.04, 1.76, 0), (0.1, 0.07, 0.09))
    else:
        m.ball("hair", "head", "black", (-0.036, 1.772, 0), (0.1, 0.062, 0.088))
        m.ball("hair-nape", "head", "black", (-0.07, 1.7, 0), (0.062, 0.062, 0.082))
    if scale in ("50", "100"):
        m.loft("headband", "head", "white", "y", [(-0.03, 1.742, 0, 0.1, 0.087), (-0.03, 1.775, 0, 0.1, 0.087)], exponent=2.2, material="nylon-clothing", role="detail")
    for i, (tip, r) in enumerate(SPIKES[scale]):
        base = tuple(CROWN[j] + (tip[j] - CROWN[j]) * 0.45 for j in range(3))
        m.cap(f"hair-spike-{i + 1}", "head", "black", base, tip, r, 0)
    if scale in ("50", "100"):
        m.material = "nylon-clothing"
        k.solid(m, "armband-l", "upper-arm-l", "black", "y", [(0.005, 1.295, 0.175, 0.056, 0.05), (0.005, 1.235, 0.175, 0.055, 0.049)], 3, role="detail")
    if scale == "50":
        m.box("armband-pouch-l", "upper-arm-l", "white", (0.004, 1.265, 0.226), (0.072, 0.12, 0.014), role="detail")
        k.solid(m, "waist-fold-a", "torso", "black", "x", ribbon(FOLD_SIDE, 0.007, 0.005), 2, role="texture")
        k.solid(m, "waist-fold-b", "torso", "black", "z", ribbon(FOLD_FRONT, 0.004, 0.006), 2, role="texture")
        for sfx, s in SIDES:
            z = 0.09 * s
            k.solid(m, f"knee-{sfx}", f"shank-{sfx}", "black", "z", ribbon([(0.062, 0.512, z - 0.045), (0.066, 0.5, z), (0.062, 0.508, z + 0.045)], 0.004, 0.005), 2, material="skin", role="texture")
    if scale == "100":
        k.solid(m, "waist-fold", "torso", "black", "x", ribbon(FOLD_SIDE, 0.012, 0.005), 2, material="nylon-clothing", role="texture")
