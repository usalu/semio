"""🌱 Goofy kneeling gardener at 1:50 and 1:100 (drawing and body) and at 1:200 and 1:500 (body only: the asset has no drawing there): every number below is placed by hand in standing rest-pose metres (ahead, up, left; the rig rests standing with its feet 0.377 m below the kneeling pad and is lifted by that) or in the frame of a bone.

Usage: python3 kneeling-gardener.py [scale…]
See ./b_more.py, ./board.py and ../🎚️goofy-scale-rules.md
"""
import sys

from b_more import Y, Fig, text

SLUG = "👤️humans/kneeling-gardener"
G = 0.377
SKIN, STRAW, HAIR, LINEN, CANVAS, GLOVE, CLOG, FOAM, STEEL, TUB = "skin", "straw", "hair", "linen", "canvas", "glove", "rubber-clog", "eva-foam", "steel", "polyethylene"
ARM = {50: 0.028, 100: 0.028, 200: 0.034, 500: 0.042}
LEG = {50: 0.031, 100: 0.031, 200: 0.037, 500: 0.047}
SPINE = [{"bone": "torso", "weight": 0.6}, {"bone": "lumbar", "weight": 0.4}]


def build(d):
    f = Fig(SLUG, d, lift=G, pen=0.04 if d == 500 else None)
    for s, m in (("l", 1), ("r", -1)):
        f.limb("thigh-" + s, "thigh-" + s, "ink", CANVAS, 0.02, 0.4055, LEG[d])
        f.limb("shank-" + s, "shank-" + s, "ink", CANVAS, 0.0, 0.38, LEG[d])
        f.limb("arm-" + s, "upper-arm-" + s, "ink", LINEN, 0.0, 0.2925, ARM[d])
        f.limb("forearm-" + s, "forearm-" + s, "ink", LINEN, 0.0, 0.2546, ARM[d])
        if d == 50:
            f.lump("clog-" + s, "foot-" + s, "cherry", CLOG, "x", [(-0.085, 0.04, 0.028, 0.038), (-0.068, 0.05, 0.05, 0.06), (-0.02, 0.057, 0.057, 0.068), (0.05, 0.06, 0.06, 0.074), (0.13, 0.059, 0.059, 0.084), (0.2, 0.052, 0.052, 0.08), (0.24, 0.04, 0.038, 0.058), (0.252, 0.028, 0.02, 0.03)], cz=m * 0.095)
            f.own_orb("cuff-" + s, "hand-" + s, "cream", GLOVE, [0.0, 0, 0], [0.024, 0.05, 0.05])
            f.own_orb("palm-" + s, "hand-" + s, "cream", GLOVE, [0.076, 0, 0], [0.068, 0.068, 0.052])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", GLOVE, [0.042, 0.052, 0], [0.082, 0.112, 0], 0.026)
            for name, v in (("index", 0.048), ("middle", 0.0), ("little", -0.048)):
                f.own_pill(name + "-" + s, "hand-" + s, "cream", GLOVE, [0.116, v, 0], [0.172, v * 1.08, 0], 0.027)
            f.worb("lug-" + s, "trug", "shade", TUB, (1.02, G + 0.205, m * 0.262), (0.05, 0.03, 0.03))
        elif d == 100:
            f.lump("clog-" + s, "foot-" + s, "cherry", CLOG, "x", [(-0.085, 0.04, 0.028, 0.038), (-0.064, 0.052, 0.052, 0.062), (0.01, 0.059, 0.059, 0.07), (0.12, 0.06, 0.06, 0.084), (0.205, 0.05, 0.05, 0.078), (0.25, 0.03, 0.024, 0.034)], cz=m * 0.095)
            f.own_lump("palm-" + s, "hand-" + s, "cream", GLOVE, [(-0.015, 0, 0.028, 0.026), (0.0, 0, 0.05, 0.042), (0.034, 0, 0.066, 0.054), (0.09, 0, 0.073, 0.057), (0.14, 0, 0.067, 0.053), (0.168, 0, 0.05, 0.042), (0.182, 0, 0.028, 0.026)])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", GLOVE, [0.048, 0.057, 0], [0.084, 0.116, 0], 0.029)
        elif d == 200:
            f.worb("clog-" + s, "foot-" + s, "cherry", CLOG, (0.08, 0.06, m * 0.095), (0.17, 0.06, 0.085))
            f.own_orb("palm-" + s, "hand-" + s, "cream", GLOVE, [0.078, 0, 0], [0.088, 0.08, 0.072])
        else:
            f.worb("clog-" + s, "foot-" + s, "cherry", CLOG, (0.07, 0.07, m * 0.1), (0.165, 0.07, 0.1))
            f.own_orb("palm-" + s, "hand-" + s, "cream", GLOVE, [0.074, 0, 0], [0.104, 0.1, 0.1])
    if d == 50:
        f.lump("trousers", "pelvis", "shade", CANVAS, "y", [(0.6, 0.0, 0.05, 0.06), (0.613, 0.0, 0.09, 0.11), (0.642, 0.0, 0.124, 0.15), (0.695, 0.0, 0.142, 0.172), (0.76, 0.0, 0.149, 0.18), (0.83, 0.0, 0.144, 0.174), (0.9, 0.0, 0.13, 0.156), (0.95, 0.0, 0.106, 0.124), (0.982, 0.0, 0.06, 0.068)], exponent=2.3)
        f.lump("shirt", "torso", "sky", LINEN, "y", [(0.955, 0.0, 0.048, 0.058), (0.967, 0.0, 0.086, 0.104), (0.995, 0.0, 0.118, 0.142), (1.045, 0.0, 0.136, 0.164), (1.105, 0.0, 0.143, 0.172), (1.175, 0.0, 0.14, 0.166), (1.25, 0.0, 0.128, 0.15), (1.32, 0.0, 0.112, 0.128), (1.375, 0.0, 0.088, 0.098), (1.412, 0.0, 0.052, 0.06)], weights=SPINE)
        f.lump("head", "head", "cream", SKIN, "y", [(1.177, -0.022, 0.058, 0.07), (1.19, -0.022, 0.102, 0.124), (1.214, -0.021, 0.138, 0.166), (1.252, -0.02, 0.162, 0.196), (1.308, -0.02, 0.18, 0.222), (1.374, -0.02, 0.189, 0.234), (1.44, -0.02, 0.187, 0.232), (1.5, -0.02, 0.177, 0.216), (1.552, -0.02, 0.157, 0.188), (1.589, -0.02, 0.127, 0.152), (1.612, -0.02, 0.093, 0.11), (1.624, -0.02, 0.051, 0.06)])
        f.worb("bun", "head", "shade", HAIR, (-0.205, 1.35, 0), (0.06, 0.06, 0.06))
        f.worb("brim", "head", "sunflower", STRAW, (-0.02, 1.555, 0), (0.3, 0.024, 0.3))
        f.lump("crown", "head", "sunflower", STRAW, "y", [(1.56, -0.02, 0.17, 0.2), (1.6, -0.02, 0.165, 0.19), (1.64, -0.02, 0.14, 0.16), (1.668, -0.02, 0.1, 0.115), (1.68, -0.02, 0.045, 0.052)])
        f.lump("ribbon", "head", "cherry", STRAW, "y", [(1.566, -0.02, 0.15, 0.176), (1.578, -0.02, 0.18, 0.21), (1.6, -0.02, 0.178, 0.206), (1.612, -0.02, 0.172, 0.198), (1.622, -0.02, 0.148, 0.17)])
        for s, m in (("l", 1), ("r", -1)):
            f.worb("eye-" + s, "head", "ink", SKIN, (0.157, 1.42, m * 0.08), (0.014, 0.044, 0.024), role="detail", turn=(Y, m * -22), views="f")
        f.ell("e", "eye-r", "head", "ink", 0.106, 1.42, 0.02, 0.042, role="detail")
        f.worb("nose", "head", "cherry", SKIN, (0.17, 1.35, 0), (0.036, 0.036, 0.042))
        f.rope("smile", "head", "ink", SKIN, [(0.126, 1.3, -0.1, 0.007, 0.006), (0.129, 1.287, -0.085, 0.013, 0.01), (0.133, 1.264, -0.05, 0.019, 0.013), (0.137, 1.253, 0.0, 0.022, 0.014), (0.133, 1.264, 0.05, 0.019, 0.013), (0.129, 1.287, 0.085, 0.013, 0.01), (0.126, 1.3, 0.1, 0.007, 0.006)], role="detail", views="f")
        f.blob("e", "smile", "head", "ink", [(0.036, 1.296), (0.086, 1.276), (0.136, 1.294), (0.106, 1.248), (0.064, 1.254)], role="detail")
        f.own_pill("trowel", "trowel", "cherry", STEEL, [-0.04, 0, 0], [0.07, 0, 0], 0.028)
        f.own_orb("blade", "trowel", "sky", STEEL, [0.175, -0.012, 0], [0.09, 0.024, 0.046])
        f.own_lump("pad", "pad", "grass", FOAM, [(-0.56, 0.032, 0.02, 0.15), (-0.535, 0.032, 0.03, 0.19), (-0.45, 0.032, 0.032, 0.2), (0.09, 0.032, 0.032, 0.2), (0.175, 0.032, 0.03, 0.19), (0.2, 0.032, 0.02, 0.15)], exponent=3)
        f.lump("tub", "trug", "shade", TUB, "y", [(G + 0.0, 1.02, 0.12, 0.12), (G + 0.012, 1.02, 0.165, 0.165), (G + 0.05, 1.02, 0.188, 0.188), (G + 0.13, 1.02, 0.222, 0.222), (G + 0.2, 1.02, 0.25, 0.25), (G + 0.215, 1.02, 0.245, 0.245)])
        f.worb("weeds", "trug", "grass", TUB, (1.02, G + 0.235, 0), (0.2, 0.085, 0.19))
        for i, (x0, y0, x1, y1, z) in enumerate(((0.93, 0.3, 0.9, 0.4, 0.08), (1.0, 0.31, 1.0, 0.42, -0.09), (1.1, 0.3, 1.13, 0.39, 0.1))):
            f.wpill("stalk-%d" % i, "trug", "ink", TUB, (x0, G + y0, z), (x1, G + y1, z), 0.0125, role="detail")
            f.worb("flower-%d" % i, "trug", "sunflower", TUB, (x1, G + y1 + 0.022, z), (0.03, 0.03, 0.03), role="detail")
    elif d == 100:
        f.lump("trousers", "pelvis", "shade", CANVAS, "y", [(0.601, 0.0, 0.056, 0.066), (0.624, 0.0, 0.106, 0.13), (0.68, 0.0, 0.14, 0.17), (0.76, 0.0, 0.149, 0.18), (0.86, 0.0, 0.138, 0.166), (0.94, 0.0, 0.112, 0.132), (0.981, 0.0, 0.062, 0.07)], exponent=2.3)
        f.lump("shirt", "torso", "sky", LINEN, "y", [(0.956, 0.0, 0.054, 0.064), (0.98, 0.0, 0.102, 0.124), (1.035, 0.0, 0.134, 0.162), (1.115, 0.0, 0.143, 0.172), (1.24, 0.0, 0.13, 0.152), (1.345, 0.0, 0.102, 0.116), (1.411, 0.0, 0.054, 0.062)], weights=SPINE)
        f.lump("head", "head", "cream", SKIN, "y", [(1.178, -0.022, 0.062, 0.076), (1.198, -0.022, 0.12, 0.146), (1.244, -0.02, 0.16, 0.194), (1.316, -0.02, 0.183, 0.226), (1.404, -0.02, 0.189, 0.234), (1.498, -0.02, 0.178, 0.217), (1.57, -0.02, 0.145, 0.174), (1.623, -0.02, 0.06, 0.07)])
        f.worb("bun", "head", "shade", HAIR, (-0.205, 1.35, 0), (0.06, 0.06, 0.06))
        f.worb("brim", "head", "sunflower", STRAW, (-0.02, 1.56, 0), (0.3, 0.04, 0.3))
        f.lump("crown", "head", "sunflower", STRAW, "y", [(1.565, -0.02, 0.17, 0.2), (1.615, -0.02, 0.16, 0.184), (1.656, -0.02, 0.118, 0.136), (1.68, -0.02, 0.048, 0.056)])
        f.lump("ribbon", "head", "cherry", STRAW, "y", [(1.582, -0.02, 0.15, 0.176), (1.596, -0.02, 0.182, 0.212), (1.626, -0.02, 0.176, 0.202), (1.65, -0.02, 0.15, 0.172), (1.662, -0.02, 0.12, 0.138)])
        for s, m in (("l", 1), ("r", -1)):
            f.worb("eye-" + s, "head", "ink", SKIN, (0.155, 1.42, m * 0.082), (0.02, 0.044, 0.027), role="detail", turn=(Y, m * -22), views="f")
        f.ell("e", "eye-r", "head", "ink", 0.106, 1.42, 0.024, 0.044, role="detail")
        f.worb("nose", "head", "cherry", SKIN, (0.171, 1.348, 0), (0.042, 0.042, 0.046))
        f.rope("smile", "head", "ink", SKIN, [(0.125, 1.296, -0.092, 0.011, 0.009), (0.133, 1.264, -0.05, 0.025, 0.016), (0.138, 1.251, 0.0, 0.029, 0.018), (0.133, 1.264, 0.05, 0.025, 0.016), (0.125, 1.296, 0.092, 0.011, 0.009)], role="detail", views="f")
        f.blob("e", "smile", "head", "ink", [(0.034, 1.3), (0.086, 1.277), (0.138, 1.298), (0.108, 1.24), (0.062, 1.246)], role="detail")
        f.own_pill("trowel", "trowel", "cherry", STEEL, [-0.03, 0, 0], [0.06, 0, 0], 0.04)
        f.own_orb("blade", "trowel", "sky", STEEL, [0.175, -0.012, 0], [0.09, 0.04, 0.05])
        f.own_lump("pad", "pad", "grass", FOAM, [(-0.56, 0.04, 0.026, 0.15), (-0.53, 0.04, 0.038, 0.19), (-0.18, 0.04, 0.04, 0.2), (0.17, 0.04, 0.038, 0.19), (0.2, 0.04, 0.026, 0.15)], exponent=3)
        f.lump("tub", "trug", "shade", TUB, "y", [(G + 0.0, 1.02, 0.124, 0.124), (G + 0.016, 1.02, 0.172, 0.172), (G + 0.09, 1.02, 0.206, 0.206), (G + 0.2, 1.02, 0.25, 0.25), (G + 0.215, 1.02, 0.245, 0.245)])
        f.worb("weeds", "trug", "grass", TUB, (1.02, G + 0.235, 0), (0.2, 0.085, 0.19))
        for i, (x0, y0, x1, y1, z) in enumerate(((0.93, 0.3, 0.9, 0.4, 0.08), (1.1, 0.3, 1.13, 0.39, -0.08))):
            f.wpill("stalk-%d" % i, "trug", "ink", TUB, (x0, G + y0, z), (x1, G + y1, z), 0.02, role="detail")
            f.worb("flower-%d" % i, "trug", "sunflower", TUB, (x1, G + y1 + 0.03, z), (0.04, 0.04, 0.04), role="detail")
    else:
        f.worb("trousers", "pelvis", "shade", CANVAS, (0.0, 0.79, 0), (0.149, 0.195, 0.18))
        f.worb("shirt", "torso", "sky", LINEN, (0.0, 1.185, 0), (0.143, 0.23, 0.172), weights=SPINE)
        f.worb("head", "head", "cream", SKIN, (-0.02, 1.4, 0), (0.189, 0.225, 0.234))
        f.worb("weeds", "trug", "grass", TUB, (1.02, G + 0.25, 0), (0.2, 0.1, 0.19))
        if d == 200:
            f.worb("bun", "head", "shade", HAIR, (-0.205, 1.35, 0), (0.06, 0.06, 0.06))
            f.worb("brim", "head", "sunflower", STRAW, (-0.02, 1.6, 0), (0.3, 0.08, 0.3))
            for s, m in (("l", 1), ("r", -1)):
                f.worb("eye-" + s, "head", "ink", SKIN, (0.152, 1.42, m * 0.084), (0.022, 0.04, 0.032), role="detail", turn=(Y, m * -22))
            f.worb("nose", "head", "cherry", SKIN, (0.158, 1.345, 0), (0.06, 0.06, 0.06))
            f.own_orb("blade", "trowel", "sky", STEEL, [0.17, -0.012, 0], [0.09, 0.06, 0.06])
            f.own_lump("pad", "pad", "grass", FOAM, [(-0.56, 0.06, 0.04, 0.15), (-0.52, 0.06, 0.058, 0.19), (-0.18, 0.06, 0.06, 0.2), (0.16, 0.06, 0.058, 0.19), (0.2, 0.06, 0.04, 0.15)], exponent=3)
            f.lump("tub", "trug", "shade", TUB, "y", [(G + 0.0, 1.02, 0.124, 0.124), (G + 0.02, 1.02, 0.176, 0.176), (G + 0.1, 1.02, 0.21, 0.21), (G + 0.2, 1.02, 0.25, 0.25), (G + 0.215, 1.02, 0.245, 0.245)])
            f.wpill("stalk-0", "trug", "ink", TUB, (1.0, G + 0.3, 0.0), (1.0, G + 0.4, 0.0), 0.03, role="detail")
            f.worb("flower-0", "trug", "sunflower", TUB, (1.0, G + 0.45, 0.0), (0.06, 0.06, 0.06), role="detail")
        else:
            f.worb("bun", "head", "shade", HAIR, (-0.21, 1.35, 0), (0.1, 0.1, 0.1))
            f.worb("brim", "head", "sunflower", STRAW, (-0.02, 1.6, 0), (0.3, 0.1, 0.3))
            f.worb("nose", "head", "cherry", SKIN, (0.156, 1.345, 0), (0.07, 0.07, 0.07))
            f.own_lump("pad", "pad", "grass", FOAM, [(-0.56, 0.065, 0.045, 0.15), (-0.5, 0.065, 0.064, 0.2), (-0.18, 0.065, 0.065, 0.21), (0.14, 0.065, 0.064, 0.2), (0.2, 0.065, 0.045, 0.15)], exponent=3)
            f.worb("tub", "trug", "shade", TUB, (1.02, G + 0.12, 0), (0.25, 0.12, 0.25))
    hand = lambda s: ["cuff-" + s, "index-" + s, "middle-" + s, "little-" + s, "thumb-" + s, "palm-" + s]
    leg = lambda s: ["thigh-" + s, "shank-" + s, "clog-" + s]
    hat = ["brim", "crown", "ribbon"]
    trug = ["tub", "weeds", "stalk-0", "flower-0", "stalk-1", "flower-1", "stalk-2", "flower-2"]
    f.order("e", "lug-l", "arm-l", "forearm-l", *hand("l"), *leg("l"), *leg("r"), "pad", "trousers", "shirt", "bun", "arm-r", "head", "eye-r", "smile", "nose", *hat, *trug, "lug-r", "forearm-r", "blade", "trowel", *hand("r"))
    f.order("f", "pad", "thigh-l", "shank-l", "thigh-r", "shank-r", "clog-l", "clog-r", "trousers", "shirt", "arm-l", "arm-r", "bun", "head", "eye-l", "eye-r", "smile", "nose", *hat, "forearm-l", *hand("l"), "forearm-r", "blade", "trowel", *hand("r"), "lug-l", "lug-r", *trug)
    f.order("p", "pad", "clog-l", "clog-r", "shank-l", "thigh-l", "shank-r", "thigh-r", "blade", "trowel", *hand("l"), *hand("r"), "forearm-l", "forearm-r", "lug-l", "lug-r", *trug, "trousers", "shirt", "arm-l", "arm-r", "bun", "nose", "head", "brim", "crown")
    return f


NOTES = text(
    "Drawn by hand as a rubber-hose character on the gardener's own rig: a cream bobble head with a cocoa bun under a sunflower straw hat with a cherry ribbon, a sky pear shirt, cocoa trousers, ink hose limbs, cream mitten gloves and cherry bump clogs, a trowel with a cherry handle and a sky spoon on its bone, a grass pillow of a kneeling pad and a cocoa tub of grass weeds with sunflower blooms. Every part is one round body that stands in the drawing and in the model alike, so the three views agree in every pose.",
    "Von Hand als Gummischlauch-Figur auf dem Rig der Gärtnerin gezeichnet: ein cremefarbener Wackelkopf mit kakaobraunem Dutt unter gelbem Strohhut mit kirschrotem Band, ein himmelblaues Birnenhemd, kakaobraune Hose, Tuscheschlauch-Glieder, cremefarbene Fäustlinge und kirschrote Knubbel-Clogs, eine Pflanzkelle mit kirschrotem Griff und himmelblauem Löffel an ihrem Knochen, ein grasgrünes Kniekissen und eine kakaobraune Wanne voll grasgrünem Unkraut mit gelben Blüten. Jedes Teil ist ein runder Körper, der in Zeichnung und Modell gleich steht, die drei Ansichten stimmen daher in jeder Pose überein.")
DECISIONS = {
    50: (
        {"essence": text("A bobble-headed gardener on her knees: the straw hat is a flying saucer over the head, the tub of weeds a bowl of green pudding with three flowers.", "Eine Gärtnerin mit Wackelkopf auf den Knien: der Strohhut ist eine fliegende Untertasse über dem Kopf, die Unkrautwanne eine Schüssel grüner Pudding mit drei Blumen."),
         "proportions": text("Head 0.45 m of the 1.63 m she would stand, 0.38 m deep and 0.47 m wide; hat brim 0.6 m across instead of 0.4 m, crown to 1.68 m; shirt 0.34 m and trousers 0.36 m wide; trowel handle 0.056 m and blade 0.18 by 0.09 m; pad 0.064 m thick instead of 0.04 m; the tub keeps its 0.5 m, its weeds stand 0.1 m above the rim and the blooms 0.47 m above the ground. Hand, knee, pad and tub positions are those of the realistic asset.", "Kopf 0,45 m der 1,63 m, die sie stehend mäße, 0,38 m tief und 0,47 m breit; Hutkrempe 0,6 m statt 0,4 m, Hutkopf bis 1,68 m; Hemd 0,34 m und Hose 0,36 m breit; Kellengriff 0,056 m und Blatt 0,18 mal 0,09 m; Kissen 0,064 m dick statt 0,04 m; die Wanne behält ihre 0,5 m, ihr Unkraut steht 0,1 m über dem Rand und die Blüten 0,47 m über dem Boden. Hand-, Knie-, Kissen- und Wannenlage sind die des realistischen Assets."),
         "simplified": text("Limbs are uniform ink hoses, one per bone; each hand is a cuff, a palm, a thumb and three finger bumps; the face is two pie eyes, a ball nose and one smile; the hat is a flat ellipsoid, a dome and a ribbon roll; the weeds are one heap with three ink stalks and bloom balls; the tub has two lug balls.", "Glieder sind gleichmäßige Tuscheschläuche, einer je Knochen; jede Hand ist Bündchen, Handballen, Daumen und drei Fingerhöcker; das Gesicht sind zwei Pie-Augen, eine Kugelnase und ein Lächeln; der Hut ist ein flaches Ellipsoid, eine Kuppel und eine Bandrolle; das Unkraut ist ein Haufen mit drei Tuschestielen und Blütenkugeln; die Wanne hat zwei Griffkugeln."),
         "omitted": text("Neck, ears, shirt cuffs and seams, belt, straw weave, weed leaves, tub rim and rope handles, trowel neck and every hatch.", "Hals, Ohren, Hemdbündchen und Nähte, Gürtel, Strohgeflecht, Unkrautblätter, Wannenrand und Seilgriffe, Kellenhals und jede Schraffur.")},
        {"essence": text("A bobble head under a saucer on a pear, a pillow and a bowl: every solid is a ball, a hose or a stack of round sections.", "Ein Wackelkopf unter einer Untertasse auf einer Birne, ein Kissen und eine Schüssel: jeder Körper ist eine Kugel, ein Schlauch oder ein Stapel runder Schnitte."),
         "proportions": text("Head a stack of twelve sections, hat a flat ellipsoid brim with a dome of five and a ribbon roll of five; the shirt is blended over torso and lumbar bone so that it bends with the back; pad a stack of six super-elliptic sections (exponent 3); tub a stack of six round sections.", "Kopf ein Stapel aus zwölf Schnitten, Hut eine flache Ellipsoidkrempe mit Kuppel aus fünf und Bandrolle aus fünf; das Hemd ist über Rumpf- und Lendenknochen gemischt, damit es sich mit dem Rücken beugt; Kissen ein Stapel aus sechs superelliptischen Schnitten (Exponent 3); Wanne ein Stapel aus sechs runden Schnitten."),
         "simplified": text("One ink capsule per limb bone; glove of cuff ball, palm ball, thumb and three finger capsules; clog one stack of eight sections on the foot bone.", "Eine Tuschekapsel je Gliedknochen; Handschuh aus Bündchenkugel, Ballenkugel, Daumen und drei Fingerkapseln; Clog ein Stapel aus acht Schnitten am Fußknochen."),
         "omitted": text("Neck, ears, cuffs, belt, leaves, rim and trowel neck.", "Hals, Ohren, Bündchen, Gürtel, Blätter, Rand und Kellenhals.")}),
    100: (
        {"essence": text("The toy gardener: bobble head under a saucer hat, mittens, a spoon trowel, a pillow and a bowl of green with two flowers.", "Die Spielzeug-Gärtnerin: Wackelkopf unter Untertassenhut, Fäustlinge, Löffelkelle, ein Kissen und eine Schüssel Grün mit zwei Blumen."),
         "proportions": text("Head and hat keep their 1:50 size; nose swollen to 0.09 m, eyes to 0.05 m across, brim, ribbon, trowel, pad and blooms to 0.08 m, the stalks to 0.04 m; hoses keep their radius.", "Kopf und Hut behalten ihre 1:50-Größe; Nase auf 0,09 m, Augen auf 0,05 m Breite, Krempe, Band, Kelle, Kissen und Blüten auf 0,08 m, die Stiele auf 0,04 m geschwollen; Schläuche behalten ihren Radius."),
         "simplified": text("Cuff and fingers merged into one mitten with a thumb; blobs with four to eight sections; two flowers instead of three.", "Bündchen und Finger zu einem Fäustling mit Daumen verschmolzen; Kleckse mit vier bis acht Schnitten; zwei Blumen statt drei."),
         "omitted": text("The lug balls of the tub and one flower.", "Die Griffkugeln der Wanne und eine Blume.")},
        {"essence": text("The toy body: stacks of four to eight sections, mittens, blob clogs.", "Der Spielzeugkörper: Stapel aus vier bis acht Schnitten, Fäustlinge, Klecks-Clogs."),
         "proportions": text("As the drawing: big top unchanged, small parts swollen to the 0.4 mm contour.", "Wie die Zeichnung: großer Kopf unverändert, kleine Teile auf die 0,4-mm-Kontur geschwollen."),
         "simplified": text("Mitten as one stack and a thumb capsule; clog a stack of six sections; pad and tub stacks of five.", "Fäustling als ein Stapel und eine Daumenkapsel; Clog ein Stapel aus sechs Schnitten; Kissen und Wanne Stapel aus fünf."),
         "omitted": text("Lugs, one flower.", "Griffe, eine Blume.")}),
}
BODY = {
    200: {"essence": text("The pictogram body (the asset has no drawing at this scale): ellipsoids and capsules, a lens of a hat, a pillow and a bowl with one flower.", "Der Piktogrammkörper (das Asset hat in diesem Maßstab keine Zeichnung): Ellipsoide und Kapseln, eine Hutlinse, ein Kissen und eine Schüssel mit einer Blume."),
          "proportions": text("Hoses 1.2 times thicker; nose swollen to 0.12 m, eye dots to 0.06 m, the hat one lens 0.16 m thick, pad 0.12 m thick, blade 0.12 m, one bloom of 0.12 m.", "Schläuche 1,2-mal dicker; Nase auf 0,12 m, Augenpunkte auf 0,06 m, der Hut eine 0,16 m dicke Linse, Kissen 0,12 m dick, Blatt 0,12 m, eine Blüte von 0,12 m."),
          "simplified": text("Brim, crown and ribbon merged into one lens; the trowel handle is inside the hand ball; hands and clogs one ball each.", "Krempe, Hutkopf und Band zu einer Linse verschmolzen; der Kellengriff liegt in der Handkugel; Hände und Clogs je eine Kugel."),
          "omitted": text("Smile, thumbs, ribbon, trowel handle and two flowers.", "Lächeln, Daumen, Band, Kellengriff und zwei Blumen.")},
    500: {"essence": text("The confetti body (the asset has no drawing at this scale): a head under a yellow lens over a blue and a brown ball on fat hoses, a green pillow, a brown bowl with a green ball.", "Der Konfettikörper (das Asset hat in diesem Maßstab keine Zeichnung): ein Kopf unter gelber Linse über einer blauen und einer braunen Kugel auf dicken Schläuchen, ein grünes Kissen, eine braune Schüssel mit grüner Kugel."),
          "proportions": text("Hoses 1.5 times thicker; hands swollen to 0.2 m, clogs to 0.2 m wide and 0.14 m high (they lie on their backs under the kneeling figure), nose to 0.14 m, bun to 0.2 m, the hat lens to 0.2 m thick, pad to 0.13 m.", "Schläuche 1,5-mal dicker; Hände auf 0,2 m, Clogs auf 0,2 m Breite und 0,14 m Höhe (sie liegen unter der knienden Figur auf dem Rücken), Nase auf 0,14 m, Dutt auf 0,2 m, die Hutlinse auf 0,2 m Dicke, Kissen auf 0,13 m geschwollen."),
          "simplified": text("The tub is one ellipsoid; the trowel is gone into the hand ball.", "Die Wanne ist ein Ellipsoid; die Kelle ist in der Handkugel aufgegangen."),
          "omitted": text("Eyes, trowel, flowers and everything smaller.", "Augen, Kelle, Blumen und alles Kleinere.")},
}

for scale in [int(a) for a in sys.argv[1:]] or [50, 100, 200, 500]:
    if scale in DECISIONS:
        build(scale).write(*DECISIONS[scale], notes=NOTES)
    else:
        build(scale).write_body(BODY[scale])
