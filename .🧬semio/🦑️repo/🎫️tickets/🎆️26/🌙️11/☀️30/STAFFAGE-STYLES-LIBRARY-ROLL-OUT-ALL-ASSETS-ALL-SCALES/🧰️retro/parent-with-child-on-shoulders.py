"""🎠 Retro parent with a child on the shoulders: every number set by hand per scale (world rest metres: x ahead, y up from the hip axis, z left; ground at y = -0.9593; turned limbs in the frame of their bone).

At rest the toddler lies along the parent's shoulder line (its up is +x, its face looks down); the default pose sits it upright astride the neck.
Run: python3 parent-with-child-on-shoulders.py [50 100 200 500]
"""
import sys

from retro_a_fig import Fig, arc, decisions, taper

SLUG, FOLDER = "parent-with-child-on-shoulders", "👤️humans/parent-with-child-on-shoulders"
E, F, P = "elevation", "front", "plan"
NOTES = {"en": "Drawn as a mid-century parade poster: a teal sleeveless coat cut as a wedge over a flared skirt on a brown-black roll-neck with brown-black sleeves, burnt-orange tapered legs in dark boots, a teal beanie with a mustard band; astride the neck a mustard egg of a toddler with burnt-orange limbs, teal mittens and a burnt-orange hat with a mustard pompom.", "de": "Als Umzugsplakat der Jahrhundertmitte gezeichnet: ärmelloser petrolfarbener Mantel als Keil über ausgestelltem Schoss auf braunschwarzem Rollkragen mit braunschwarzen Ärmeln, gebranntorange konische Beine in dunklen Stiefeln, petrolfarbene Mütze mit senfgelbem Band; rittlings im Nacken ein senfgelbes Ei von einem Kleinkind mit gebranntorangen Gliedern, petrolfarbenen Fäustlingen und gebranntoranger Mütze mit senfgelbem Bommel."}
SIDES = (("l", 1, 0), ("r", -1, 1))


def build(k):
    f = Fig(SLUG, FOLDER, k, pen={50: None, 100: None, 200: 0.1, 500: 0.07}[k])
    teal, orange, mustard = ("teal", "burnt-orange", "mustard") if k == 50 else ("teal-flat", "burnt-orange-flat", "mustard-flat")
    n = {50: 4, 100: 3, 200: 2, 500: 2}[k]
    thigh = {50: taper(0.424, 0.08, 0.058, head=False), 100: taper(0.424, 0.08, 0.058, head=False), 200: [(0, 0), (0, 0.08), (0.424, 0.058), (0.424, 0)], 500: [(0, 0), (0, 0.082), (0.424, 0.058), (0.424, 0)]}[k]
    shank = {50: taper(0.36, 0.058, 0.042, n=n), 100: taper(0.36, 0.058, 0.042, n=n), 200: [(-0.04, 0), (0, 0.058), (0.443, 0.044), (0.443, 0)], 500: [(-0.04, 0), (0, 0.058), (0.443, 0.046), (0.443, 0)]}[k]
    shaft = {50: [(0.33, 0), (0.33, 0.058), (0.345, 0.061), (0.443, 0.05), (0.443, 0)], 100: [(0.33, 0), (0.33, 0.061), (0.443, 0.05), (0.443, 0)]}.get(k)
    boot = {
        50: [(-0.075, -0.9153, 0.044, 0.04, 3), (-0.02, -0.9053, 0.054, 0.05, 4), (0.06, -0.9203, 0.039, 0.052, 4), (0.14, -0.9333, 0.026, 0.048, 4)],
        100: [(-0.075, -0.9153, 0.044, 0.042, 3), (0.0, -0.9053, 0.054, 0.052, 4), (0.14, -0.9333, 0.026, 0.048, 4)],
        200: [(-0.075, -0.9093, 0.05, 0.046, 3), (0.0, -0.8993, 0.06, 0.054, 4), (0.12, -0.9293, 0.03, 0.05, 4), (0.229, -0.9493, 0.01, 0.016, 3)],
        500: [(-0.075, -0.9043, 0.055, 0.05, 4), (0.03, -0.8993, 0.06, 0.056, 4), (0.229, -0.9443, 0.015, 0.022, 3)],
    }[k]
    tip = {50: [(0.136, -0.9333, 0.026, 0.048, 4), (0.19, -0.9433, 0.016, 0.036, 3.5), (0.229, -0.9513, 0.008, 0.012, 3)], 100: [(0.136, -0.9333, 0.026, 0.048, 4), (0.229, -0.9513, 0.008, 0.014, 3)]}.get(k)
    sleeve = {50: taper(0.335, 0.064, 0.05, n=n), 100: taper(0.335, 0.064, 0.05, n=n), 200: [(-0.04, 0), (0, 0.064), (0.335, 0.05), (0.335, 0)], 500: [(-0.04, 0), (0, 0.064), (0.335, 0.05), (0.335, 0)]}[k]
    forearm = {50: taper(0.263, 0.05, 0.038, n=n), 100: taper(0.263, 0.05, 0.038, n=n), 200: [(-0.03, 0), (0, 0.05), (0.263, 0.04), (0.263, 0)], 500: [(-0.03, 0), (0, 0.05), (0.3, 0.044), (0.345, 0)]}[k]
    glove = {50: [(-0.025, 0), (-0.025, 0.03), (0.0, 0.034), (0.06, 0.044), (0.12, 0.038), (0.16, 0.0)], 100: [(-0.025, 0), (-0.025, 0.034), (0.06, 0.046), (0.12, 0.04), (0.16, 0.0)], 200: [(-0.01, 0), (0.0, 0.036), (0.08, 0.044), (0.15, 0.0)]}.get(k)
    t_sleeve = {50: taper(0.143, 0.045, 0.037, n=n), 100: taper(0.143, 0.045, 0.037, n=n), 200: [(-0.03, 0), (0, 0.045), (0.143, 0.038), (0.143, 0)], 500: [(-0.03, 0), (0, 0.046), (0.143, 0.04), (0.143, 0)]}[k]
    t_forearm = {50: taper(0.116, 0.037, 0.03, n=n), 100: taper(0.116, 0.037, 0.03, n=n), 200: [(-0.025, 0), (0, 0.038), (0.116, 0.032), (0.116, 0)], 500: [(-0.025, 0), (0, 0.04), (0.15, 0.04), (0.19, 0)]}[k]
    t_mitten = {50: [(-0.012, 0), (-0.012, 0.027), (0.025, 0.035), (0.06, 0.032), (0.085, 0.0)], 100: [(-0.012, 0), (-0.012, 0.03), (0.03, 0.036), (0.085, 0.0)], 200: [(-0.01, 0), (0.0, 0.032), (0.04, 0.036), (0.085, 0.0)]}.get(k)
    t_thigh = {50: taper(0.191, 0.06, 0.05, head=False), 100: taper(0.191, 0.06, 0.05, head=False), 200: [(0, 0), (0, 0.06), (0.191, 0.05), (0.191, 0)], 500: [(0, 0), (0, 0.062), (0.191, 0.05), (0.191, 0)]}[k]
    t_shank = {50: taper(0.18, 0.05, 0.04, n=n), 100: taper(0.18, 0.05, 0.04, n=n), 200: [(-0.03, 0), (0, 0.05), (0.18, 0.042), (0.18, 0)], 500: [(-0.03, 0), (0, 0.05), (0.18, 0.042), (0.18, 0)]}[k]
    t_shaft = [(0.095, 0), (0.095, 0.049), (0.19, 0.046), (0.19, 0)] if k <= 100 else None
    t_boot = {
        50: [(-0.046, -0.004, 0.038, 0.034, 3.5), (0.0, -0.004, 0.04, 0.04, 4), (0.07, -0.014, 0.03, 0.04, 4), (0.12, -0.024, 0.02, 0.03, 3.5)],
        100: [(-0.046, -0.004, 0.038, 0.036, 3.5), (0.02, -0.004, 0.04, 0.04, 4), (0.12, -0.024, 0.02, 0.03, 3.5)],
        200: [(-0.046, 0.0, 0.044, 0.04, 3.5), (0.02, 0.0, 0.044, 0.042, 4), (0.12, -0.022, 0.022, 0.032, 3.5)],
        500: [(-0.046, 0.0, 0.044, 0.042, 4), (0.12, -0.02, 0.026, 0.036, 4)],
    }[k]
    for side, s, d in SIDES:
        zc = s * 0.096
        f.turned(f"thigh-{side}", f"thigh-{side}", thigh, orange, "denim", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", shank, orange, "denim", 1.1 + d)
        if shaft:
            f.turned(f"boot-shaft-{side}", f"shank-{side}", shaft, "brown-black", "leather", 1.15 + d)
        f.run(f"boot-{side}", f"foot-{side}", boot, "brown-black", "leather", (1.2 + d, 2.5, 0.8), zc=zc)
        if tip:
            f.run(f"boot-tip-{side}", f"toe-{side}", tip, "brown-black", "leather", (1.21 + d, 2.6, 0.81), zc=zc)
        f.turned(f"sleeve-{side}", f"upper-arm-{side}", sleeve, "brown-black", "wool", (6 if d else 0.5, 5, 5))
        f.turned(f"forearm-{side}", f"forearm-{side}", forearm, "brown-black", "wool", (6.1 if d else 0.51, 7.2, 5.1))
        if glove:
            f.turned(f"glove-{side}", f"hand-{side}", glove, "mustard-flat", "leather-glove", (6.9 if d else 0.56, 7.4, 6.6), flat=0.5 if k < 200 else 0.6)
        f.turned(f"toddler-thigh-{side}", f"toddler-thigh-{side}", t_thigh, "burnt-orange-flat", "padded-suit", (6.5 if d else 0.4, 6.9, 7.5))
        f.turned(f"toddler-shank-{side}", f"toddler-shank-{side}", t_shank, "burnt-orange-flat", "padded-suit", (6.6 if d else 0.41, 7.0, 6.2))
        if t_shaft:
            f.turned(f"toddler-boot-shaft-{side}", f"toddler-shank-{side}", t_shaft, "brown-black", "rubber", (6.65 if d else 0.42, 7.05, 6.25))
        f.limb(f"toddler-boot-{side}", f"toddler-foot-{side}", t_boot, "brown-black", "rubber", (6.7 if d else 0.43, 7.1, 6.3))
        f.turned(f"toddler-sleeve-{side}", f"toddler-arm-{side}", t_sleeve, "burnt-orange-flat", "padded-suit", (7.5 if d else 4.4, 6.6, 8.5))
        f.turned(f"toddler-forearm-{side}", f"toddler-forearm-{side}", t_forearm, "burnt-orange-flat", "padded-suit", (7.6 if d else 4.41, 6.7, 8.6))
        if t_mitten:
            f.turned(f"toddler-mitten-{side}", f"toddler-hand-{side}", t_mitten, "teal-flat", "knit-hat", (7.7 if d else 4.42, 6.8, 8.7))
        if k <= 100:
            f.flat(F, f"eye-{side}", "head", arc(s * 0.031, 0.738, 0.009 if k == 50 else 0.011, 0.012 if k == 50 else 0.013, n=10 if k == 50 else 8), "brown-black", 6.2)
            f.ball(f"eye-{side}", "head", (0.084, 0.738, s * 0.031), (0.006, 0.012, 0.009) if k == 50 else (0.008, 0.014, 0.012), "brown-black", "hair")
            f.orb(f"toddler-eye-{side}", "toddler-head", (0.262, 0.5265, s * 0.028), (0.011, 0.005, 0.009) if k == 50 else (0.013, 0.006, 0.011), "brown-black", "hair", (7.1, 3.2, 9.05), role="detail", steps=3)
    skirt = {
        50: [(-0.3176, -0.012, 0.158, 0.222, 4), (-0.1, -0.012, 0.14, 0.2, 4), (0.08, -0.014, 0.118, 0.17, 4), (0.15, -0.016, 0.1, 0.14, 4)],
        100: [(-0.3176, -0.012, 0.158, 0.222, 4), (-0.1, -0.012, 0.14, 0.2, 4), (0.15, -0.016, 0.1, 0.142, 4)],
        200: [(-0.3176, -0.012, 0.158, 0.222, 4), (0.15, -0.016, 0.1, 0.144, 4)],
        500: [(-0.3176, -0.012, 0.158, 0.222, 4), (0.15, -0.016, 0.1, 0.144, 4)],
    }[k]
    coat = {
        50: [(0.1, -0.012, 0.096, 0.134, 3.5), (0.3, 0.0, 0.118, 0.168, 3.5), (0.5, 0.008, 0.142, 0.204, 3.5), (0.555, 0.008, 0.136, 0.21, 3.5), (0.6, 0.004, 0.105, 0.192, 3.5), (0.628, 0.0, 0.055, 0.085, 3)],
        100: [(0.1, -0.012, 0.096, 0.134, 3.5), (0.5, 0.008, 0.142, 0.204, 3.5), (0.585, 0.006, 0.118, 0.205, 3.5), (0.628, 0.0, 0.055, 0.085, 3)],
        200: [(0.1, -0.012, 0.096, 0.134, 3.5), (0.52, 0.008, 0.142, 0.208, 3.5), (0.63, 0.0, 0.075, 0.14, 3.5)],
        500: [(0.1, -0.012, 0.098, 0.136, 3.5), (0.53, 0.008, 0.142, 0.21, 3.5), (0.64, 0.0, 0.065, 0.12, 3.5)],
    }[k]
    f.stack("coat-skirt", "pelvis", skirt, teal, "wool", 3)
    f.stack("coat", "thorax", coat, teal, "wool", 4)
    if k <= 200:
        roll = {50: [(-0.04, 0), (-0.04, 0.086), (0.0, 0.102), (0.05, 0.1), (0.08, 0.078), (0.08, 0)], 100: [(-0.04, 0), (-0.04, 0.088), (0.02, 0.102), (0.08, 0.08), (0.08, 0)], 200: [(-0.04, 0), (-0.04, 0.09), (0.03, 0.102), (0.08, 0)]}[k]
        f.turned("roll-neck", "neck", roll, "brown-black", "knit-hat", (4.4, 4.05, 4.6))
    if k == 50:
        for i, (y, x, bone) in enumerate(((0.38, 0.126, "thorax"), (0.26, 0.108, "thorax"), (-0.05, 0.119, "pelvis"))):
            f.flat(F, f"button-{i + 1}", bone, arc(0.0, y, 0.016, 0.016, n=10), "mustard-flat", 4.35)
            f.ball(f"button-{i + 1}", bone, (x, y, 0.0), (0.008, 0.016, 0.016), "mustard-flat", "wool")
    head = {50: ((-0.004, 0.742, 0.0), (0.096, 0.12, 0.078), 9), 100: ((-0.004, 0.742, 0.0), (0.096, 0.12, 0.078), 7), 200: ((-0.004, 0.74, 0.0), (0.097, 0.122, 0.079), 5), 500: ((-0.004, 0.74, 0.0), (0.098, 0.123, 0.08), 5)}[k]
    f.orb("head", "head", head[0], head[1], "cream", "skin", (5, 6, 7), role="detail", steps=head[2])
    if k <= 200:
        nose = {50: ([(0.088, 0.756), (0.12, 0.708), (0.086, 0.7)], 0.013), 100: ([(0.088, 0.758), (0.12, 0.708), (0.084, 0.697)], 0.015), 200: ([(0.086, 0.762), (0.12, 0.708), (0.08, 0.692)], 0.02)}[k]
        f.slab("nose", "head", nose[0], -nose[1], nose[1], "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
        f.flat(F, "nose", "head", [(0.0, 0.75), (0.013, 0.706), (-0.009, 0.706)], "cream", 6.15)
    if k <= 100:
        f.stack("beanie-band", "head", [(0.772, -0.008, 0.108, 0.09, 2), (0.82, -0.008, 0.108, 0.09, 2)], "mustard-flat", "knit-hat", (5.3, 6.3, 7.3))
    dome = {
        50: [(0.815, -0.008, 0.104, 0.087, 2), (0.85, -0.008, 0.092, 0.077, 2), (0.875, -0.008, 0.066, 0.055, 2), (0.888, -0.008, 0.03, 0.025, 2)],
        100: [(0.815, -0.008, 0.104, 0.087, 2), (0.86, -0.008, 0.084, 0.07, 2), (0.888, -0.008, 0.03, 0.025, 2)],
        200: [(0.772, -0.008, 0.108, 0.09, 2), (0.84, -0.008, 0.1, 0.084, 2), (0.888, -0.008, 0.035, 0.03, 2)],
        500: [(0.775, -0.008, 0.11, 0.092, 2), (0.84, -0.008, 0.1, 0.086, 2), (0.888, -0.008, 0.04, 0.035, 2)],
    }[k]
    f.stack("beanie", "head", dome, "teal-flat", "knit-hat", (5.35, 6.35, 7.35))
    if k <= 100:
        f.flat(E, "eye", "head", arc(0.076, 0.738, 0.009 if k == 50 else 0.011, 0.012 if k == 50 else 0.013, n=10 if k == 50 else 8), "brown-black", 5.2)
    if k == 50:
        f.flat(E, "mouth", "head", [(0.068, 0.668), (0.09, 0.673)], "brown-black", 5.2, closed=False, pen=0.13)
        f.flat(F, "mouth", "head", [(-0.022, 0.672), (0.0, 0.663), (0.022, 0.672)], "brown-black", 6.2, closed=False, pen=0.13)
        f.rod("mouth", "head", (0.074, 0.668, -0.02), (0.074, 0.668, 0.02), 0.005, 0.005, "brown-black", "skin")
    egg = {
        50: [(-0.058, -0.012, 0.07, 0.074, 3), (0.0, -0.015, 0.104, 0.11, 3.5), (0.1, -0.016, 0.106, 0.112, 3.5), (0.2, -0.012, 0.09, 0.096, 3.5), (0.27, -0.01, 0.066, 0.07, 3.5), (0.3, -0.008, 0.04, 0.045, 3)],
        100: [(-0.058, -0.012, 0.07, 0.074, 3), (0.0, -0.015, 0.104, 0.11, 3.5), (0.1, -0.016, 0.106, 0.112, 3.5), (0.22, -0.012, 0.086, 0.092, 3.5), (0.3, -0.008, 0.04, 0.045, 3)],
        200: [(-0.058, -0.012, 0.075, 0.08, 3), (0.05, -0.016, 0.106, 0.112, 3.5), (0.3, -0.008, 0.05, 0.056, 3)],
        500: [(-0.058, -0.012, 0.08, 0.085, 3.5), (0.05, -0.016, 0.107, 0.113, 3.5), (0.3, -0.008, 0.055, 0.06, 3)],
    }[k]
    f.limb("toddler-suit", "toddler-torso", egg, mustard, "padded-suit", (4.5, 2.9, 8))
    f.orb("toddler-head", "toddler-head", (0.272, 0.607, 0.0), (0.108, 0.088, 0.072), "cream", "skin", (7, 3.1, 9), role="detail", steps={50: 7, 100: 7, 200: 5, 500: 5}[k])
    if k == 50:
        f.orb("toddler-nose", "toddler-head", (0.24, 0.519, 0.0), (0.012, 0.011, 0.011), "cream", "skin", (7.05, 3.15, 9.02), role="detail", steps=3)
    hat = {
        50: [(0.3, 0.607, 0.095, 0.078, 2), (0.34, 0.607, 0.089, 0.073, 2), (0.375, 0.607, 0.062, 0.052, 2), (0.392, 0.607, 0.03, 0.026, 2)],
        100: [(0.3, 0.607, 0.095, 0.078, 2), (0.35, 0.607, 0.084, 0.07, 2), (0.392, 0.607, 0.03, 0.026, 2)],
        200: [(0.3, 0.607, 0.095, 0.079, 2), (0.35, 0.607, 0.085, 0.071, 2), (0.392, 0.607, 0.034, 0.03, 2)],
        500: [(0.3, 0.607, 0.096, 0.08, 2), (0.392, 0.607, 0.045, 0.04, 2)],
    }[k]
    f.run("toddler-hat", "toddler-head", hat, "burnt-orange-flat", "knit-hat", (7.2, 3.3, 9.2))
    pom = 0.03 if k <= 200 else 0.04
    f.orb("toddler-pompom", "toddler-head", (0.411, 0.607, 0.0), (pom, pom, pom), "mustard-flat", "knit-hat", (7.3, 3.4, 9.3), steps=5 if k <= 100 else 3)
    scale = f"1:{k}"
    drawn = {
        50: decisions(
            ("A parade poster of two: the parent a teal wedge on a flared skirt over a dark roll-neck with dark sleeves, burnt-orange legs turned like table legs in dark boots; astride the neck a mustard egg of a toddler with burnt-orange limbs, its boots held in mustard gloves, its teal mittens on the parent's banded beanie.", "Ein Umzugsplakat zu zweit: das Elternteil ein petrolfarbener Keil auf ausgestelltem Schoss über dunklem Rollkragen mit dunklen Ärmeln, gebranntorange Beine wie gedrechselte Tischbeine in dunklen Stiefeln; rittlings im Nacken ein senfgelbes Ei von einem Kleinkind mit gebranntorangen Gliedern, die Stiefel in senfgelben Handschuhen gehalten, die petrolfarbenen Fäustlinge auf der Mütze mit Band."),
            ("Parent 1.85 m with the beanie, the pair 2.14 m in the carry; joints and limb lengths of both figures as measured; coat hem 0.32 m below the hip axis, toddler trunk 0.36 m, head 0.22 m.", "Elternteil 1,85 m mit Mütze, das Paar 2,14 m in der Tragehaltung; Gelenke und Gliederlängen beider Figuren wie gemessen; Mantelsaum 0,32 m unter der Hüftachse, Rumpf des Kleinkinds 0,36 m, Kopf 0,22 m."),
            ("Coat, skirt, roll-neck, limbs, gloves, boots, heads, beanie with its band, the toddler's egg, hat, pompom, mittens and boots are one body each in all three views and every pose; sleeves and roll-neck are cut in brown-black and the toddler's limbs in burnt orange so that no limb lies on a body of its own colour; faces are eyes, a nose and the parent's mouth stroke.", "Mantel, Schoss, Rollkragen, Glieder, Handschuhe, Stiefel, Köpfe, Mütze mit Band, das Ei des Kleinkinds, Mütze, Bommel, Fäustlinge und Stiefel sind je ein Körper in allen drei Ansichten und jeder Pose; Ärmel und Rollkragen sind braunschwarz, die Glieder des Kleinkinds gebranntorange geschnitten, damit kein Glied auf einem Körper der eigenen Farbe liegt; Gesichter bestehen aus Augen, Nase und dem Mundstrich des Elternteils."),
            ("Scarf end, lapels, pockets, yoke, hair under the beanie, fingers and thumbs, soles, ears, the toddler's collar, zip and mitten thumbs.", "Schalende, Revers, Taschen, Passe, Haar unter der Mütze, Finger und Daumen, Sohlen, Ohren, Kragen, Reissverschluss und Fäustlingsdaumen des Kleinkinds."),
        ),
        100: decisions(
            ("The pair as a poster cut-out: teal wedge and skirt with dark sleeves and roll-neck on burnt-orange legs, the mustard toddler with burnt-orange limbs and hat on top.", "Das Paar als Plakatschnitt: petrolfarbener Keil und Schoss mit dunklen Ärmeln und Rollkragen auf gebranntorangen Beinen, obenauf das senfgelbe Kleinkind mit gebranntorangen Gliedern und Mütze."),
            ("Parent 1.85 m, the pair 2.14 m, joints as measured; nothing is thinner than 30 mm.", "Elternteil 1,85 m, das Paar 2,14 m, Gelenke wie gemessen; nichts ist dünner als 30 mm."),
            ("Against 1:50: coat, skirt, egg, boots and hats of fewer stations, larger eye dots, the boot cuff a plain cone; every ink solid.", "Gegenüber 1:50: Mantel, Schoss, Ei, Stiefel und Mützen aus weniger Spanten, grössere Augenpunkte, der Stiefelschaft ein einfacher Kegel; jede Farbe im Vollton."),
            ("Mouth, coat buttons, the toddler's nose; everything finer.", "Mund, Mantelknöpfe, Nase des Kleinkinds; alles Feinere."),
        ),
        200: decisions(
            ("The pair as a stencil of 11 mm: a teal wedge on a skirt with dark arms on burnt-orange legs, a mustard egg with a burnt-orange hat riding on top.", "Das Paar als Schablone von 11 mm: petrolfarbener Keil auf Schoss mit dunklen Armen auf gebranntorangen Beinen, obenauf reitet ein senfgelbes Ei mit gebranntoranger Mütze."),
            ("Parent 1.85 m, the pair 2.14 m, joints as measured; the toddler's limbs are at least 64 mm thick, the pompom 60 mm.", "Elternteil 1,85 m, das Paar 2,14 m, Gelenke wie gemessen; die Glieder des Kleinkinds sind mindestens 64 mm dick, der Bommel 60 mm."),
            ("Against 1:100: boot, cuff and toe are one wedge on the foot, the beanie band is merged into the beanie, the toddler's boot cuffs into the shanks; limbs are four-point tapers; the mustard gloves and the pompom are the accents.", "Gegenüber 1:100: Stiefel, Schaft und Spitze sind ein Keil am Fuss, das Mützenband ist in der Mütze aufgegangen, die Stiefelschäfte des Kleinkinds in den Unterschenkeln; die Glieder sind Kegel aus vier Punkten; die senfgelben Handschuhe und der Bommel sind die Akzente."),
            ("Eyes of both figures; everything finer.", "Augen beider Figuren; alles Feinere."),
        ),
        500: decisions(
            ("The pair as a pictogram of 4 mm: a teal wedge and skirt with dark arms on two burnt-orange tapers, a mustard egg with a cream head and a burnt-orange hat on top.", "Das Paar als Piktogramm von 4 mm: petrolfarbener Keil und Schoss mit dunklen Armen auf zwei gebranntorangen Kegeln, obenauf ein senfgelbes Ei mit cremefarbenem Kopf und gebranntoranger Mütze."),
            ("Parent 1.85 m, the pair 2.14 m, joints as measured; no limb thinner than 80 mm, the pompom enlarged to 80 mm.", "Elternteil 1,85 m, das Paar 2,14 m, Gelenke wie gemessen; kein Glied dünner als 80 mm, der Bommel auf 80 mm vergrössert."),
            ("Against 1:200: gloves and mittens are the rounded ends of the forearms, the roll-neck is merged into the coat, the nose into the head; the pompom is the one mustard accent.", "Gegenüber 1:200: Handschuhe und Fäustlinge sind die gerundeten Enden der Unterarme, der Rollkragen ist im Mantel aufgegangen, die Nase im Kopf; der Bommel ist der eine senfgelbe Akzent."),
            ("Roll-neck, gloves, mittens, faces.", "Rollkragen, Handschuhe, Fäustlinge, Gesichter."),
        ),
    }[k]
    modelled = decisions(
        (f"The pair of {scale} in the round: coat and skirt as boxy lofts, limbs as turned tapers, heads as ellipsoids, beanie and hat as stacked domes, the toddler's trunk an egg-shaped loft on its own bone.", f"Das Paar von {scale} als Körper: Mantel und Schoss als kantige Lofts, Glieder als gedrechselte Kegel, Köpfe als Ellipsoide, Mütze und Kindermütze als geschichtete Kuppeln, der Rumpf des Kleinkinds ein eiförmiger Loft an seinem eigenen Knochen."),
        ("Parent 1.85 m, the pair 2.14 m, joints of the rig; the bodies are those of the drawing, number for number.", "Elternteil 1,85 m, das Paar 2,14 m, Gelenke des Rigs; die Körper sind Zahl für Zahl die der Zeichnung."),
        ("Sleeves and roll-neck in brown-black on the teal coat, burnt-orange limbs on the mustard toddler: touching bodies never share a spot colour, so the unlit look separates them without an outline." if k <= 200 else "Dark arms on the teal coat, burnt-orange limbs on the mustard toddler: touching bodies never share a spot colour; fewer stations than the next finer scale.", "Ärmel und Rollkragen braunschwarz auf dem petrolfarbenen Mantel, gebranntorange Glieder am senfgelben Kleinkind: sich berührende Körper teilen nie eine Schmuckfarbe, so trennt sie die unbeleuchtete Darstellung ohne Kontur." if k <= 200 else "Dunkle Arme auf dem petrolfarbenen Mantel, gebranntorange Glieder am senfgelben Kleinkind: sich berührende Körper teilen nie eine Schmuckfarbe; weniger Spanten als im nächstfeineren Massstab."),
        ("Fingers, thumbs, soles, ears, hair, folds, zip.", "Finger, Daumen, Sohlen, Ohren, Haar, Falten, Reissverschluss."),
    )
    f.write(drawn, modelled, NOTES)


if __name__ == "__main__":
    for name in sys.argv[1:] or ["50", "100", "200", "500"]:
        build(int(name))
