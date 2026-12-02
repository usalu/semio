"""📦 Goofy courier with a hand truck at 1:50, 1:100, 1:200 and 1:500: every number below is placed by hand in standing rest-pose metres (ahead, up, left) or in the frame of a bone.

Usage: python3 courier-with-hand-truck.py [scale…]
See ./b_more.py, ./board.py and ../🎚️goofy-scale-rules.md
"""
import sys

from b_more import Y, Fig, text

SLUG = "👤️humans/courier-with-hand-truck"
SKIN, SHELL, WORK, BOOT, GLOVE, CAP, TUBE, TYRE, BOARD = "skin", "hivis-softshell", "cotton-workwear", "leather-work-boot", "fabric-glove", "wool-cap", "steel-tube", "tyre-rubber", "cardboard"
ARM = {50: 0.03, 100: 0.03, 200: 0.036, 500: 0.045}
LEG = {50: 0.033, 100: 0.033, 200: 0.04, 500: 0.05}
RAIL = {50: 0.02, 100: 0.02, 200: 0.024, 500: 0.03}
STRUT = {50: 0.016, 100: 0.016, 200: 0.02, 500: 0.024}


def build(d):
    f = Fig(SLUG, d, pen=0.04 if d == 500 else None)
    for s, m in (("l", 1), ("r", -1)):
        f.limb("thigh-" + s, "thigh-" + s, "ink", WORK, 0.02, 0.4437, LEG[d])
        f.limb("shank-" + s, "shank-" + s, "ink", WORK, 0.0, 0.415, LEG[d])
        f.limb("arm-" + s, "arm-" + s, "ink", SHELL, 0.0, 0.3366, ARM[d])
        f.limb("forearm-" + s, "forearm-" + s, "ink", SHELL, 0.0, 0.2652, ARM[d])
        f.own_pill("rail-" + s, "hand-truck", "ink", TUBE, [-0.1, -0.14, m * 0.1465], [0.97, -0.14, m * 0.1465], RAIL[d])
        f.own_pill("strut-" + s, "hand-truck", "ink", TUBE, [-0.1, -0.14, m * 0.1465], [0.0, 0.0, m * 0.17], STRUT[d])
        if d == 50:
            f.lump("shoe-" + s, "foot-" + s, "sunflower", BOOT, "x", [(-0.095, 0.052, 0.032, 0.038), (-0.076, 0.062, 0.058, 0.06), (-0.028, 0.07, 0.07, 0.068), (0.05, 0.075, 0.075, 0.073), (0.14, 0.072, 0.072, 0.085), (0.215, 0.062, 0.062, 0.083), (0.258, 0.045, 0.043, 0.06), (0.27, 0.032, 0.024, 0.032)], cz=m * 0.1)
            f.own_orb("cuff-" + s, "hand-" + s, "cream", GLOVE, [0.0, 0, 0], [0.024, 0.05, 0.05])
            f.own_orb("palm-" + s, "hand-" + s, "cream", GLOVE, [0.078, 0, 0], [0.07, 0.07, 0.054])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", GLOVE, [0.044, 0.054, 0], [0.084, 0.115, 0], 0.027)
            for name, v in (("index", 0.05), ("middle", 0.0), ("little", -0.05)):
                f.own_pill(name + "-" + s, "hand-" + s, "cream", GLOVE, [0.12, v, 0], [0.18, v * 1.08, 0], 0.028)
            f.own_orb("tyre-" + s, "truck-lift", "ink", TYRE, [0, 0, m * 0.25], [0.13, 0.13, 0.05])
            f.own_orb("hub-" + s, "truck-lift", "sunflower", TYRE, [0, 0, m * 0.268], [0.055, 0.055, 0.04])
        elif d == 100:
            f.lump("shoe-" + s, "foot-" + s, "sunflower", BOOT, "x", [(-0.095, 0.052, 0.032, 0.038), (-0.072, 0.064, 0.06, 0.062), (0.0, 0.074, 0.074, 0.07), (0.13, 0.073, 0.073, 0.085), (0.22, 0.06, 0.06, 0.08), (0.268, 0.036, 0.03, 0.04)], cz=m * 0.1)
            f.own_lump("palm-" + s, "hand-" + s, "cream", GLOVE, [(-0.015, 0, 0.028, 0.026), (0.0, 0, 0.05, 0.042), (0.034, 0, 0.066, 0.054), (0.092, 0, 0.074, 0.058), (0.145, 0, 0.068, 0.054), (0.174, 0, 0.05, 0.042), (0.188, 0, 0.028, 0.026)])
            f.own_pill("thumb-" + s, "hand-" + s, "cream", GLOVE, [0.05, 0.058, 0], [0.086, 0.118, 0], 0.03)
            f.own_orb("tyre-" + s, "truck-lift", "ink", TYRE, [0, 0, m * 0.25], [0.13, 0.13, 0.05])
            f.own_orb("hub-" + s, "truck-lift", "sunflower", TYRE, [0, 0, m * 0.268], [0.058, 0.058, 0.042])
        elif d == 200:
            f.worb("shoe-" + s, "foot-" + s, "sunflower", BOOT, (0.08, 0.08, m * 0.1), (0.175, 0.08, 0.085))
            f.own_orb("palm-" + s, "hand-" + s, "cream", GLOVE, [0.08, 0, 0], [0.09, 0.082, 0.074])
            f.own_orb("tyre-" + s, "truck-lift", "ink", TYRE, [0, 0, m * 0.25], [0.13, 0.13, 0.06])
            f.own_orb("hub-" + s, "truck-lift", "sunflower", TYRE, [0, 0, m * 0.275], [0.062, 0.062, 0.05])
        else:
            f.worb("shoe-" + s, "foot-" + s, "sunflower", BOOT, (0.07, 0.1, m * 0.105), (0.17, 0.1, 0.1))
            f.own_orb("palm-" + s, "hand-" + s, "cream", GLOVE, [0.075, 0, 0], [0.105, 0.1, 0.1])
            f.own_orb("tyre-" + s, "truck-lift", "ink", TYRE, [0, 0, m * 0.25], [0.13, 0.13, 0.07])
            f.own_orb("hub-" + s, "truck-lift", "sunflower", TYRE, [0, 0, m * 0.285], [0.1, 0.1, 0.05])
    f.own_pill("handle", "hand-truck", "ink", TUBE, [1.0, -0.14, -0.165], [1.0, -0.14, 0.165], RAIL[d])
    f.own_pill("axle", "truck-lift", "ink", TUBE, [0, 0, -0.25], [0, 0, 0.25], RAIL[d])
    if d == 50:
        f.lump("trousers", "pelvis", "sky", WORK, "y", [(0.66, 0.0, 0.05, 0.062), (0.673, 0.0, 0.092, 0.114), (0.702, 0.0, 0.128, 0.156), (0.755, 0.0, 0.148, 0.18), (0.82, 0.0, 0.156, 0.188), (0.9, -0.002, 0.15, 0.182), (0.98, -0.004, 0.136, 0.164), (1.035, -0.006, 0.11, 0.13), (1.065, -0.006, 0.062, 0.07)], exponent=2.3)
        f.lump("jacket", "torso", "grass", SHELL, "y", [(1.03, 0.0, 0.05, 0.06), (1.042, 0.0, 0.09, 0.108), (1.07, 0.0, 0.126, 0.15), (1.12, 0.0, 0.145, 0.172), (1.18, 0.0, 0.152, 0.18), (1.25, 0.0, 0.148, 0.174), (1.33, 0.0, 0.136, 0.158), (1.4, 0.0, 0.12, 0.136), (1.46, 0.0, 0.094, 0.104), (1.498, 0.0, 0.056, 0.064)])
        f.lump("band", "torso", "cream", SHELL, "y", [(1.198, 0.0, 0.136, 0.16), (1.21, 0.0, 0.156, 0.184), (1.235, 0.0, 0.158, 0.186), (1.26, 0.0, 0.154, 0.18), (1.272, 0.0, 0.134, 0.156)])
        f.lump("head", "head", "cream", SKIN, "y", [(1.29, 0.0, 0.072, 0.088), (1.303, 0.0, 0.118, 0.144), (1.329, 0.001, 0.152, 0.184), (1.369, 0.002, 0.176, 0.212), (1.429, 0.005, 0.191, 0.236), (1.499, 0.006, 0.199, 0.247), (1.569, 0.006, 0.197, 0.245), (1.634, 0.006, 0.186, 0.228), (1.689, 0.004, 0.166, 0.198), (1.729, 0.005, 0.134, 0.16), (1.755, 0.005, 0.098, 0.116), (1.769, 0.005, 0.055, 0.064)], exponent=2.2)
        f.lump("cap", "head", "sunflower", CAP, "y", [(1.655, 0.0, 0.19, 0.238), (1.67, 0.0, 0.2, 0.248), (1.71, -0.002, 0.19, 0.232), (1.76, -0.006, 0.164, 0.196), (1.8, -0.01, 0.124, 0.146), (1.83, -0.012, 0.07, 0.084), (1.842, -0.012, 0.03, 0.036)])
        f.worb("visor", "head", "sunflower", CAP, (0.2, 1.668, 0), (0.105, 0.024, 0.15))
        for s, m in (("l", 1), ("r", -1)):
            f.worb("eye-" + s, "head", "ink", SKIN, (0.19, 1.553, m * 0.08), (0.014, 0.046, 0.024), role="detail", turn=(Y, m * -22), views="f")
        f.ell("e", "eye-r", "head", "ink", 0.138, 1.553, 0.02, 0.044, role="detail")
        f.worb("nose", "head", "cherry", SKIN, (0.204, 1.477, 0), (0.036, 0.036, 0.042))
        f.rope("smile", "head", "ink", SKIN, [(0.166, 1.429, -0.116, 0.007, 0.006), (0.169, 1.415, -0.1, 0.014, 0.01), (0.172, 1.388, -0.06, 0.02, 0.013), (0.176, 1.375, 0.0, 0.023, 0.014), (0.172, 1.388, 0.06, 0.02, 0.013), (0.169, 1.415, 0.1, 0.014, 0.01), (0.166, 1.429, 0.116, 0.007, 0.006)], role="detail", views="f")
        f.blob("e", "smile", "head", "ink", [(0.06, 1.421), (0.115, 1.399), (0.17, 1.419), (0.138, 1.369), (0.09, 1.375)], role="detail")
        f.own_pill("brace", "hand-truck", "ink", TUBE, [0.47, -0.14, -0.1465], [0.47, -0.14, 0.1465], 0.016)
        f.own_orb("plate", "hand-truck", "cherry", TUBE, [-0.118, -0.27, 0], [0.03, 0.15, 0.17])
        f.own_lump("parcel-a", "parcels", "shade", BOARD, [(-0.12, -0.3575, 0.15, 0.172), (-0.1, -0.3575, 0.19, 0.216), (-0.05, -0.3575, 0.204, 0.23), (0.2, -0.3575, 0.204, 0.23), (0.256, -0.3575, 0.19, 0.216), (0.276, -0.3575, 0.15, 0.172)], exponent=3)
        f.own_lump("parcel-b", "parcels", "shade", BOARD, [(0.282, -0.3375, 0.135, 0.15), (0.3, -0.3375, 0.17, 0.188), (0.345, -0.3375, 0.184, 0.2), (0.515, -0.3375, 0.184, 0.2), (0.558, -0.3375, 0.17, 0.188), (0.576, -0.3375, 0.135, 0.15)], exponent=3)
        f.own_lump("parcel-c", "parcels", "shade", BOARD, [(0.582, -0.2994, 0.106, 0.134), (0.598, -0.2994, 0.134, 0.168), (0.635, -0.2994, 0.146, 0.18), (0.76, -0.2994, 0.146, 0.18), (0.796, -0.2994, 0.134, 0.168), (0.812, -0.2994, 0.106, 0.134)], exponent=3)
        f.own_pill("tape-a", "parcels", "cream", BOARD, [-0.07, -0.5615, 0], [0.225, -0.5615, 0], 0.028, role="detail")
        f.own_pill("tape-b", "parcels", "cream", BOARD, [0.33, -0.5215, 0], [0.53, -0.5215, 0], 0.028, role="detail")
        f.own_pill("tape-c", "parcels", "cream", BOARD, [0.625, -0.4454, 0], [0.77, -0.4454, 0], 0.028, role="detail")
    elif d == 100:
        f.lump("trousers", "pelvis", "sky", WORK, "y", [(0.661, 0.0, 0.056, 0.068), (0.684, 0.0, 0.108, 0.134), (0.74, 0.0, 0.144, 0.176), (0.82, 0.0, 0.156, 0.188), (0.93, -0.003, 0.146, 0.176), (1.02, -0.006, 0.118, 0.14), (1.064, -0.006, 0.064, 0.072)], exponent=2.3)
        f.lump("jacket", "torso", "grass", SHELL, "y", [(1.031, 0.0, 0.056, 0.066), (1.054, 0.0, 0.108, 0.128), (1.11, 0.0, 0.142, 0.168), (1.19, 0.0, 0.152, 0.18), (1.32, 0.0, 0.138, 0.16), (1.43, 0.0, 0.108, 0.122), (1.497, 0.0, 0.058, 0.066)])
        f.lump("band", "torso", "cream", SHELL, "y", [(1.194, 0.0, 0.136, 0.16), (1.208, 0.0, 0.158, 0.186), (1.235, 0.0, 0.16, 0.188), (1.262, 0.0, 0.156, 0.182), (1.276, 0.0, 0.134, 0.156)])
        f.lump("head", "head", "cream", SKIN, "y", [(1.291, 0.0, 0.076, 0.092), (1.312, 0.0, 0.134, 0.164), (1.36, 0.002, 0.174, 0.21), (1.44, 0.005, 0.194, 0.24), (1.53, 0.006, 0.2, 0.247), (1.63, 0.006, 0.187, 0.229), (1.705, 0.005, 0.154, 0.184), (1.768, 0.005, 0.064, 0.074)], exponent=2.2)
        f.lump("cap", "head", "sunflower", CAP, "y", [(1.653, 0.0, 0.188, 0.236), (1.675, 0.0, 0.2, 0.248), (1.735, -0.004, 0.18, 0.216), (1.795, -0.01, 0.132, 0.156), (1.832, -0.012, 0.07, 0.084), (1.842, -0.012, 0.032, 0.038)])
        f.worb("visor", "head", "sunflower", CAP, (0.2, 1.672, 0), (0.105, 0.04, 0.15))
        for s, m in (("l", 1), ("r", -1)):
            f.worb("eye-" + s, "head", "ink", SKIN, (0.188, 1.551, m * 0.082), (0.02, 0.046, 0.027), role="detail", turn=(Y, m * -22), views="f")
        f.ell("e", "eye-r", "head", "ink", 0.138, 1.551, 0.024, 0.046, role="detail")
        f.worb("nose", "head", "cherry", SKIN, (0.205, 1.475, 0), (0.042, 0.042, 0.046))
        f.rope("smile", "head", "ink", SKIN, [(0.165, 1.422, -0.105, 0.012, 0.01), (0.172, 1.388, -0.058, 0.026, 0.017), (0.177, 1.373, 0.0, 0.03, 0.019), (0.172, 1.388, 0.058, 0.026, 0.017), (0.165, 1.422, 0.105, 0.012, 0.01)], role="detail", views="f")
        f.blob("e", "smile", "head", "ink", [(0.058, 1.426), (0.115, 1.4), (0.172, 1.422), (0.14, 1.362), (0.088, 1.368)], role="detail")
        f.own_orb("plate", "hand-truck", "cherry", TUBE, [-0.118, -0.27, 0], [0.04, 0.15, 0.17])
        f.own_lump("parcel-a", "parcels", "shade", BOARD, [(-0.12, -0.3575, 0.15, 0.172), (-0.09, -0.3575, 0.196, 0.222), (0.08, -0.3575, 0.204, 0.23), (0.248, -0.3575, 0.196, 0.222), (0.276, -0.3575, 0.15, 0.172)], exponent=3)
        f.own_lump("parcel-b", "parcels", "shade", BOARD, [(0.282, -0.3375, 0.135, 0.15), (0.308, -0.3375, 0.177, 0.193), (0.43, -0.3375, 0.184, 0.2), (0.55, -0.3375, 0.177, 0.193), (0.576, -0.3375, 0.135, 0.15)], exponent=3)
        f.own_lump("parcel-c", "parcels", "shade", BOARD, [(0.582, -0.2994, 0.106, 0.134), (0.604, -0.2994, 0.14, 0.174), (0.697, -0.2994, 0.146, 0.18), (0.79, -0.2994, 0.14, 0.174), (0.812, -0.2994, 0.106, 0.134)], exponent=3)
        f.own_pill("tape-a", "parcels", "cream", BOARD, [-0.06, -0.556, 0], [0.215, -0.556, 0], 0.04, role="detail")
        f.own_pill("tape-b", "parcels", "cream", BOARD, [0.34, -0.516, 0], [0.52, -0.516, 0], 0.04, role="detail")
        f.own_pill("tape-c", "parcels", "cream", BOARD, [0.64, -0.44, 0], [0.755, -0.44, 0], 0.04, role="detail")
    else:
        f.worb("trousers", "pelvis", "sky", WORK, (0.0, 0.865, 0), (0.156, 0.21, 0.188))
        f.worb("jacket", "torso", "grass", SHELL, (0.0, 1.265, 0), (0.152, 0.24, 0.18))
        f.worb("head", "head", "cream", SKIN, (0.005, 1.53, 0), (0.2, 0.24, 0.247))
        if d == 200:
            f.worb("band", "torso", "cream", SHELL, (0.0, 1.235, 0), (0.166, 0.06, 0.196))
            f.worb("cap", "head", "sunflower", CAP, (-0.004, 1.74, 0), (0.2, 0.105, 0.248))
            for s, m in (("l", 1), ("r", -1)):
                f.worb("eye-" + s, "head", "ink", SKIN, (0.186, 1.551, m * 0.085), (0.022, 0.04, 0.032), role="detail", turn=(Y, m * -22), views="f")
            f.ell("e", "eye-r", "head", "ink", 0.138, 1.551, 0.032, 0.04, role="detail")
            f.worb("nose", "head", "cherry", SKIN, (0.2, 1.47, 0), (0.06, 0.06, 0.06))
            f.own_orb("plate", "hand-truck", "cherry", TUBE, [-0.118, -0.27, 0], [0.06, 0.15, 0.17])
            f.own_lump("parcel-a", "parcels", "shade", BOARD, [(-0.12, -0.3575, 0.15, 0.172), (-0.085, -0.3575, 0.198, 0.224), (0.08, -0.3575, 0.204, 0.23), (0.244, -0.3575, 0.198, 0.224), (0.276, -0.3575, 0.15, 0.172)], exponent=3)
            f.own_lump("parcel-b", "parcels", "shade", BOARD, [(0.282, -0.3375, 0.135, 0.15), (0.312, -0.3375, 0.178, 0.194), (0.43, -0.3375, 0.184, 0.2), (0.546, -0.3375, 0.178, 0.194), (0.576, -0.3375, 0.135, 0.15)], exponent=3)
            f.own_lump("parcel-c", "parcels", "shade", BOARD, [(0.582, -0.2994, 0.106, 0.134), (0.608, -0.2994, 0.141, 0.175), (0.697, -0.2994, 0.146, 0.18), (0.786, -0.2994, 0.141, 0.175), (0.812, -0.2994, 0.106, 0.134)], exponent=3)
        else:
            f.worb("cap", "head", "sunflower", CAP, (-0.004, 1.735, 0), (0.205, 0.11, 0.25))
            f.worb("nose", "head", "cherry", SKIN, (0.2, 1.47, 0), (0.07, 0.07, 0.07))
            f.own_lump("parcel-a", "parcels", "shade", BOARD, [(-0.12, -0.35, 0.15, 0.17), (-0.07, -0.355, 0.2, 0.228), (0.25, -0.345, 0.2, 0.226), (0.55, -0.32, 0.17, 0.195), (0.812, -0.3, 0.12, 0.15)], exponent=3)
    hand = lambda s: ["cuff-" + s, "index-" + s, "middle-" + s, "little-" + s, "thumb-" + s, "palm-" + s]
    leg = lambda s: ["thigh-" + s, "shank-" + s, "shoe-" + s]
    parcels, tapes = ["parcel-c", "parcel-b", "parcel-a"], ["tape-c", "tape-b", "tape-a"]
    f.order("e", "tyre-l", "arm-l", "forearm-l", *hand("l"), *leg("l"), "strut-l", "rail-l", "axle", "brace", "handle", "strut-r", "rail-r", "plate", *tapes, *parcels, *leg("r"), "trousers", "jacket", "band", "arm-r", "head", "eye-r", "smile", "nose", "cap", "visor", "forearm-r", *hand("r"), "tyre-r", "hub-r")
    f.order("f", "thigh-l", "shank-l", "thigh-r", "shank-r", "shoe-l", "shoe-r", "trousers", "jacket", "band", "arm-l", "arm-r", "head", "eye-l", "eye-r", "smile", "nose", "cap", "visor", "forearm-l", *hand("l"), "forearm-r", *hand("r"), "handle", "rail-l", "rail-r", "brace", "strut-l", "strut-r", "axle", "hub-l", "hub-r", "tyre-l", "tyre-r", *parcels, "plate", *tapes)
    f.order("p", "hub-l", "hub-r", "tyre-l", "tyre-r", "axle", "strut-l", "strut-r", "plate", "rail-l", "rail-r", "brace", "shoe-l", "shoe-r", "shank-l", "thigh-l", "shank-r", "thigh-r", "parcel-a", "tape-a", "parcel-b", "tape-b", "parcel-c", "tape-c", "handle", *hand("l"), *hand("r"), "forearm-l", "forearm-r", "trousers", "jacket", "band", "arm-l", "arm-r", "nose", "visor", "head", "cap")
    return f


NOTES = text(
    "Drawn by hand as a rubber-hose character on the courier's own rig: a cream bobble head under a sunflower peaked cap, a grass pear jacket with a cream reflective roll, sky trousers, ink hose limbs, cream mitten gloves and sunflower bump boots, pushing a hand truck of ink hoses with a cherry toe plate and two ink doughnut wheels with sunflower hubs, loaded with three cocoa pillow parcels taped in cream. Every part is one round body that stands in the drawing and in the model alike, so the three views agree in every pose.",
    "Von Hand als Gummischlauch-Figur auf dem Rig des Kuriers gezeichnet: ein cremefarbener Wackelkopf unter gelber Schirmmütze, eine grasgrüne Birnenjacke mit cremefarbenem Reflexwulst, himmelblaue Hose, Tuscheschlauch-Glieder, cremefarbene Fäustlinge und gelbe Knubbelstiefel, vor sich eine Sackkarre aus Tuscheschläuchen mit kirschroter Schaufel und zwei Tusche-Donut-Rädern mit gelben Naben, beladen mit drei kakaobraunen Kissenpaketen mit cremefarbenem Klebeband. Jedes Teil ist ein runder Körper, der in Zeichnung und Modell gleich steht, die drei Ansichten stimmen daher in jeder Pose überein.")
DECISIONS = {
    50: (
        {"essence": text("A bobble-headed courier behind a tower of pillow parcels: the parcels are as much the figure as he is, the truck is a ladder of hoses on two doughnuts.", "Ein Kurier mit Wackelkopf hinter einem Turm aus Kissenpaketen: die Pakete sind so sehr die Figur wie er, die Karre ist eine Schlauchleiter auf zwei Donuts."),
         "proportions": text("Head 0.48 m of 1.84 m, 0.40 m deep and 0.49 m wide, the cap a dome to 1.84 m with a 0.21 m visor; jacket 0.36 m and trousers 0.38 m wide; the parcels keep their 0.46, 0.40 and 0.36 m widths with corners rounded to pillows; rails 0.04 m instead of 0.027 m, tyres 0.26 m and 0.10 m wide instead of 0.085 m, hubs 0.11 m, toe plate 0.06 m thick instead of 0.008 m. Hand, foot, handle and axle positions are those of the realistic asset.", "Kopf 0,48 m von 1,84 m, 0,40 m tief und 0,49 m breit, die Mütze eine Kuppel bis 1,84 m mit 0,21-m-Schirm; Jacke 0,36 m und Hose 0,38 m breit; die Pakete behalten ihre Breiten von 0,46, 0,40 und 0,36 m mit zu Kissen gerundeten Ecken; Holme 0,04 m statt 0,027 m, Reifen 0,26 m und 0,10 m breit statt 0,085 m, Naben 0,11 m, Schaufel 0,06 m dick statt 0,008 m. Hand-, Fuß-, Griff- und Achslage sind die des realistischen Assets."),
         "simplified": text("Limbs are uniform ink hoses, one per bone; each hand is a cuff, a palm, a thumb and three finger bumps on the hand bone; the face is two pie eyes, a ball nose and one smile; the truck is two rails, two struts, one brace, a handle and an axle; each parcel is one pillow with one tape sausage on its outer face.", "Glieder sind gleichmäßige Tuscheschläuche, einer je Knochen; jede Hand ist Bündchen, Handballen, Daumen und drei Fingerhöcker am Handknochen; das Gesicht sind zwei Pie-Augen, eine Kugelnase und ein Lächeln; die Karre sind zwei Holme, zwei Streben, eine Quersprosse, ein Griff und eine Achse; jedes Paket ist ein Kissen mit einer Klebebandwurst auf der Außenseite."),
         "omitted": text("Neck, ears, the finger bones' own motion, jacket zip and second band, knee pocket, laces, handle bows, two of three braces, rims, snap rings, the top tape and every hatch.", "Hals, Ohren, die Eigenbewegung der Fingerknochen, Jackenreißverschluss und zweites Band, Knietasche, Schnürung, Griffbögen, zwei von drei Sprossen, Felgen, Sicherungsringe, das obere Klebeband und jede Schraffur.")},
        {"essence": text("A bobble head on a pear behind three pillows on a hose ladder: every solid is a ball, a hose or a stack of round sections.", "Ein Wackelkopf auf einer Birne hinter drei Kissen auf einer Schlauchleiter: jeder Körper ist eine Kugel, ein Schlauch oder ein Stapel runder Schnitte."),
         "proportions": text("Head a stack of twelve sections, cap a dome of seven with a flat ellipsoid visor; each parcel a stack of six super-elliptic sections (exponent 3) along the parcel bone; tyres 0.26 m ellipsoids that stand on the ground.", "Kopf ein Stapel aus zwölf Schnitten, Mütze eine Kuppel aus sieben mit flachem Ellipsoidschirm; jedes Paket ein Stapel aus sechs superelliptischen Schnitten (Exponent 3) entlang des Paketknochens; Reifen 0,26-m-Ellipsoide, die auf dem Boden stehen."),
         "simplified": text("One ink capsule per limb bone, rail, strut, brace, handle and axle; glove of cuff ball, palm ball, thumb and three finger capsules; boot one stack of eight sections on the foot bone; tyres, hubs and axle on the floating bone of the truck, frame and plate on the tilting bone.", "Eine Tuschekapsel je Gliedknochen, Holm, Strebe, Sprosse, Griff und Achse; Handschuh aus Bündchenkugel, Ballenkugel, Daumen und drei Fingerkapseln; Stiefel ein Stapel aus acht Schnitten am Fußknochen; Reifen, Naben und Achse am schwimmenden Knochen der Karre, Rahmen und Schaufel am kippenden."),
         "omitted": text("Neck, ears, zip, pocket, laces, bows, rims and snap rings.", "Hals, Ohren, Reißverschluss, Tasche, Schnürung, Bögen, Felgen und Sicherungsringe.")}),
    100: (
        {"essence": text("The toy courier: bobble head with peaked cap, banded jacket, mittens on a truck of three taped pillows.", "Der Spielzeug-Kurier: Wackelkopf mit Schirmmütze, Jacke mit Band, Fäustlinge an einer Karre mit drei beklebten Kissen."),
         "proportions": text("Head and cap keep their 1:50 size; nose swollen to 0.09 m, eyes to 0.05 m across, visor, band, toe plate and tapes to 0.08 m; hoses keep their radius.", "Kopf und Mütze behalten ihre 1:50-Größe; Nase auf 0,09 m, Augen auf 0,05 m Breite, Schirm, Band, Schaufel und Klebebänder auf 0,08 m geschwollen; Schläuche behalten ihren Radius."),
         "simplified": text("Cuff and fingers merged into one mitten with a thumb; blobs with five to eight sections.", "Bündchen und Finger zu einem Fäustling mit Daumen verschmolzen; Kleckse mit fünf bis acht Schnitten."),
         "omitted": text("The brace of the truck.", "Die Quersprosse der Karre.")},
        {"essence": text("The toy body: stacks of five to eight sections, mittens, blob boots, pillow parcels.", "Der Spielzeugkörper: Stapel aus fünf bis acht Schnitten, Fäustlinge, Klecksstiefel, Kissenpakete."),
         "proportions": text("As the drawing: big top unchanged, small parts swollen to the 0.4 mm contour.", "Wie die Zeichnung: großer Kopf unverändert, kleine Teile auf die 0,4-mm-Kontur geschwollen."),
         "simplified": text("Mitten as one stack and a thumb capsule; boot a stack of six sections; parcels stacks of five.", "Fäustling als ein Stapel und eine Daumenkapsel; Stiefel ein Stapel aus sechs Schnitten; Pakete Stapel aus fünf."),
         "omitted": text("Brace.", "Quersprosse.")}),
    200: (
        {"essence": text("The pictogram courier: balls on hoses behind three brown pillows on two ink wheels.", "Der Piktogramm-Kurier: Kugeln auf Schläuchen hinter drei braunen Kissen auf zwei Tuscherädern."),
         "proportions": text("Hoses, rails and struts 1.2 times thicker; nose swollen to 0.12 m, eye dots to 0.06 m, band, toe plate and hubs to 0.12 m; hands 0.16 m balls, boots 0.16 m high.", "Schläuche, Holme und Streben 1,2-mal dicker; Nase auf 0,12 m, Augenpunkte auf 0,06 m, Band, Schaufel und Naben auf 0,12 m geschwollen; Hände 0,16-m-Kugeln, Stiefel 0,16 m hoch."),
         "simplified": text("Every blob is one ball; the visor merged into the cap ball; parcels stay pillows of five sections.", "Jeder Klecks ist eine Kugel; der Schirm in die Mützenkugel verschmolzen; Pakete bleiben Kissen aus fünf Schnitten."),
         "omitted": text("Smile, thumbs, visor and tapes.", "Lächeln, Daumen, Schirm und Klebebänder.")},
        {"essence": text("The pictogram body: ellipsoids, capsules and three pillow stacks.", "Der Piktogrammkörper: Ellipsoide, Kapseln und drei Kissenstapel."),
         "proportions": text("As the drawing; every ball is typed once and stands in body and views.", "Wie die Zeichnung; jede Kugel ist einmal gesetzt und steht in Körper und Ansichten."),
         "simplified": text("Head, cap, jacket, band and trousers one ellipsoid each.", "Kopf, Mütze, Jacke, Band und Hose je ein Ellipsoid."),
         "omitted": text("Smile, thumbs, visor, tapes.", "Lächeln, Daumen, Schirm, Klebebänder.")}),
    500: (
        {"essence": text("The confetti courier: a big cream head in a yellow cap over a green and a blue ball, pushing one long brown pillow on two wheels with yellow dots.", "Der Konfetti-Kurier: ein großer cremefarbener Kopf mit gelber Kappe über einer grünen und einer blauen Kugel, der ein langes braunes Kissen auf zwei Rädern mit gelben Punkten schiebt."),
         "proportions": text("Hoses, rails and struts 1.5 times thicker; hands and boots swollen to 0.2 m, nose to 0.14 m, hubs to 0.2 m.", "Schläuche, Holme und Streben 1,5-mal dicker; Hände und Stiefel auf 0,2 m, Nase auf 0,14 m, Naben auf 0,2 m geschwollen."),
         "simplified": text("The three parcels merged into one tapering pillow.", "Die drei Pakete sind zu einem sich verjüngenden Kissen verschmolzen."),
         "omitted": text("Eyes, band, toe plate and everything smaller.", "Augen, Band, Schaufel und alles Kleinere.")},
        {"essence": text("The confetti body: twenty-six balls, capsules and one pillow stack.", "Der Konfettikörper: sechsundzwanzig Kugeln, Kapseln und ein Kissenstapel."),
         "proportions": text("As the drawing.", "Wie die Zeichnung."),
         "simplified": text("One parcel pillow of five sections.", "Ein Paketkissen aus fünf Schnitten."),
         "omitted": text("Eyes, band, toe plate.", "Augen, Band, Schaufel.")}),
}

for scale in [int(a) for a in sys.argv[1:]] or [50, 100, 200, 500]:
    build(scale).write(*DECISIONS[scale], notes=NOTES)
