"""👶 Goofy parent pushing a stroller, handcrafted at 1:50, 1:100, 1:200 and 1:500: a cream bobble head with a cocoa bob and ponytail, a grass puffer bell with collar and hem rolls over sky bloomers, ink hose limbs, cream mittens and sunflower shoes; the stroller is a sky tub on an ink hose chassis with ink doughnut wheels, sunflower hubs, a cocoa basket and a hood of two fat sunflower bows; in it sits a cherry toddler with a bobble head, a cherry cap with a cream pompom, ink hose limbs and cherry booties.

Every number is placed by hand in standing rest-pose metres (ahead, up, left; the floor lies at 0, the rig is lifted by 0.9252 m) or in the frame of the bone (stroller, hood and child: along is ahead, normal is up, the stroller's middle lies at lateral 0.1925; child head: along is up, normal is backwards); each part is one round body that is the solid and its drawing (`e_kit.py`).

Usage: python3 parent-with-stroller.py [50 100 200 500]
"""
import sys

from e_kit import Carry, text

SLUG = "👤️humans/parent-with-stroller"
SKIN, HAIR, JACKET, DENIM, SHOE, RUBBER, ALU, TEXTILE, SUIT = "skin", "hair", "winter-jacket", "denim", "leather-shoe", "rubber", "aluminium", "stroller-textile", "snowsuit"
SIDES = (("l", 1), ("r", -1))
MID = 0.1925
RAILS = (("l", 0.385), ("r", 0.0))
REAR = (("l", 0.47), ("r", -0.085))
FRONT = (("l", 0.41), ("r", -0.025))


def build(scale):
    k = Carry(SLUG, scale, lift=0.9252, pen=0.04 if scale == 500 else None)
    s = {50: 0, 100: 1, 200: 2, 500: 3}[scale]
    pick = lambda *values: values[s]
    arm, leg, tube = pick(0.027, 0.029, 0.033, 0.041), pick(0.032, 0.034, 0.038, 0.048), pick(0.018, 0.02, 0.03, 0.03)
    under = {"e": -0.3}
    for side, m in SIDES:
        k.noodle("thigh-" + side, "thigh-" + side, "ink", DENIM, 0.02, 0.43, leg, near=under)
        k.noodle("shank-" + side, "shank-" + side, "ink", DENIM, 0.0, 0.415, leg, near=under)
        z, foot, toe = m * 0.094, "foot-" + side, "toe-" + side
        if s == 0:
            k.egg("shoe-" + side, foot, "sunflower", SHOE, "x", [(-0.09, 0.05, 0.034, 0.04), (-0.068, 0.06, 0.06, 0.064), (-0.016, 0.068, 0.068, 0.074), (0.05, 0.07, 0.07, 0.08), (0.105, 0.062, 0.062, 0.08), (0.15, 0.044, 0.042, 0.056)], cz=z)
            k.egg("shoe-toe-" + side, toe, "sunflower", SHOE, "x", [(0.094, 0.046, 0.042, 0.058), (0.12, 0.06, 0.06, 0.08), (0.17, 0.066, 0.066, 0.088), (0.22, 0.058, 0.058, 0.078), (0.252, 0.044, 0.04, 0.054), (0.264, 0.032, 0.024, 0.032)], cz=z)
        elif s == 1:
            k.egg("shoe-" + side, foot, "sunflower", SHOE, "x", [(-0.088, 0.052, 0.04, 0.048), (-0.04, 0.068, 0.068, 0.074), (0.06, 0.07, 0.07, 0.082), (0.15, 0.044, 0.042, 0.056)], cz=z)
            k.egg("shoe-toe-" + side, toe, "sunflower", SHOE, "x", [(0.094, 0.046, 0.042, 0.058), (0.16, 0.066, 0.066, 0.088), (0.264, 0.036, 0.03, 0.04)], cz=z)
        elif s == 2:
            k.bead("shoe-" + side, foot, "sunflower", SHOE, (0.014, 0.08, m * 0.1), (0.118, 0.08, 0.086), along="x")
            k.bead("shoe-toe-" + side, toe, "sunflower", SHOE, (0.17, 0.068, m * 0.1), (0.09, 0.068, 0.09), along="x")
        else:
            k.bead("shoe-" + side, foot, "sunflower", SHOE, (0.004, 0.1, m * 0.11), (0.112, 0.1, 0.1), along="x")
            k.bead("shoe-toe-" + side, toe, "sunflower", SHOE, (0.16, 0.084, m * 0.11), (0.094, 0.084, 0.1), along="x")
    if s == 0:
        k.egg("bloomers", "pelvis", "sky", DENIM, "y", [(0.752, 0.0, 0.056, 0.068), (0.766, 0.0, 0.104, 0.126), (0.8, 0.0, 0.138, 0.164), (0.86, 0.0, 0.15, 0.18), (0.93, 0.0, 0.148, 0.176), (0.99, 0.0, 0.132, 0.154), (1.03, 0.0, 0.1, 0.116), (1.05, 0.0, 0.054, 0.062)], exponent=2.3)
        k.egg("puffer", "torso", "grass", JACKET, "y", [(0.93, 0.0, 0.07, 0.086), (0.944, 0.0, 0.124, 0.148), (0.98, 0.0, 0.154, 0.184), (1.04, 0.0, 0.162, 0.192), (1.12, 0.0, 0.154, 0.182), (1.2, 0.0, 0.134, 0.156), (1.262, 0.0, 0.104, 0.12), (1.296, 0.0, 0.06, 0.068)])
        k.bead("hem-roll", "torso", "grass", JACKET, (0.0, 0.966, 0.0), (0.17, 0.046, 0.2), near={"e": 0.02, "f": 0.02})
        k.bead("collar-roll", "torso", "grass", JACKET, (0.004, 1.274, 0.0), (0.134, 0.046, 0.158), near={"e": 0.04, "f": 0.04})
    elif s == 1:
        k.egg("bloomers", "pelvis", "sky", DENIM, "y", [(0.752, 0.0, 0.064, 0.078), (0.784, 0.0, 0.128, 0.152), (0.87, 0.0, 0.15, 0.18), (0.97, 0.0, 0.138, 0.162), (1.03, 0.0, 0.1, 0.116), (1.05, 0.0, 0.054, 0.062)], exponent=2.3)
        k.egg("puffer", "torso", "grass", JACKET, "y", [(0.93, 0.0, 0.076, 0.092), (0.96, 0.0, 0.144, 0.172), (1.04, 0.0, 0.162, 0.192), (1.17, 0.0, 0.142, 0.166), (1.262, 0.0, 0.104, 0.12), (1.296, 0.0, 0.06, 0.068)])
        k.bead("hem-roll", "torso", "grass", JACKET, (0.0, 0.966, 0.0), (0.172, 0.05, 0.202), near={"e": 0.02, "f": 0.02})
        k.bead("collar-roll", "torso", "grass", JACKET, (0.004, 1.274, 0.0), (0.136, 0.05, 0.16), near={"e": 0.04, "f": 0.04})
    elif s == 2:
        k.bead("bloomers", "pelvis", "sky", DENIM, (0.0, 0.9, 0.0), (0.152, 0.15, 0.182))
        k.bead("puffer", "torso", "grass", JACKET, (0.0, 1.12, 0.0), (0.164, 0.2, 0.194))
    else:
        k.bead("bloomers", "pelvis", "sky", DENIM, (0.0, 0.89, 0.0), (0.166, 0.17, 0.2))
        k.bead("puffer", "torso", "grass", JACKET, (0.0, 1.12, 0.0), (0.17, 0.2, 0.205))
    for side, m in SIDES:
        k.noodle("arm-" + side, "upper-arm-" + side, "ink", JACKET, 0.0, 0.31, arm, near=under)
        k.noodle("forearm-" + side, "forearm-" + side, "ink", JACKET, 0.0, 0.27, arm)
    if s == 0:
        k.egg("head", "head", "cream", SKIN, "y", [(1.214, 0.0, 0.054, 0.066), (1.228, 0.0, 0.104, 0.124), (1.26, 0.002, 0.146, 0.174), (1.31, 0.004, 0.176, 0.21), (1.38, 0.006, 0.193, 0.238), (1.46, 0.006, 0.198, 0.247), (1.54, 0.006, 0.193, 0.241), (1.608, 0.004, 0.176, 0.218), (1.662, 0.002, 0.148, 0.182), (1.704, 0.0, 0.11, 0.136), (1.728, 0.0, 0.07, 0.086), (1.74, 0.0, 0.036, 0.044)])
    elif s == 1:
        k.egg("head", "head", "cream", SKIN, "y", [(1.214, 0.0, 0.064, 0.08), (1.244, 0.0, 0.132, 0.158), (1.32, 0.004, 0.181, 0.216), (1.45, 0.006, 0.198, 0.247), (1.57, 0.006, 0.187, 0.232), (1.662, 0.002, 0.148, 0.182), (1.718, 0.0, 0.09, 0.11), (1.74, 0.0, 0.042, 0.05)])
    else:
        k.bead("head", "head", "cream", SKIN, (0.006, 1.477, 0.0), (0.198, 0.263, 0.247))
    top = {"f": 0.1}
    k.bead("bob", "head", "shade", HAIR, (-0.046, pick(1.652, 1.652, 1.65, 1.64), 0.0), pick((0.164, 0.1, 0.214), (0.164, 0.1, 0.214), (0.166, 0.104, 0.216), (0.172, 0.118, 0.22)), near=top)
    if s <= 2:
        k.rope("ponytail", "head", "shade", HAIR, (-0.18, 1.66, 0.0), (pick(-0.262, -0.26, -0.25), pick(1.52, 1.53, 1.56), 0.0), pick(0.042, 0.046, 0.062), near={"f": -0.2})
        eye = pick((0.014, 0.048, 0.026), (0.016, 0.05, 0.03), (0.02, 0.048, 0.042))
        for side, m in SIDES:
            k.bead("eye-" + side, "head", "ink", SKIN, (pick(0.184, 0.184, 0.178), 1.51, m * pick(0.082, 0.086, 0.094)), eye, role="detail")
    k.bead("nose", "head", "cherry", SKIN, (pick(0.198, 0.196, 0.194, 0.188), 1.432, 0.0), pick((0.038, 0.036, 0.042), (0.046, 0.045, 0.048), (0.06, 0.058, 0.062), (0.072, 0.07, 0.076)))
    if s == 0:
        k.bend("smile", "head", "ink", SKIN, [(0.156, 1.384, -0.104, 0.008), (0.17, 1.356, -0.066, 0.016), (0.184, 1.34, 0.0, 0.02), (0.17, 1.356, 0.066, 0.016), (0.156, 1.384, 0.104, 0.008)], role="detail", sagittal=False)
    for side, m in SIDES:
        hand = "hand-" + side
        if s == 0:
            k.noodle("cuff-" + side, hand, "cream", SKIN, -0.012, 0.012, 0.044)
            k.own("palm-" + side, hand, "cream", SKIN, [(0.002, 0.0, 0.032, 0.03), (0.03, 0.0, 0.056, 0.046), (0.074, 0.0, 0.064, 0.052), (0.114, 0.0, 0.054, 0.044), (0.134, 0.0, 0.032, 0.03)])
            k.own_rope("thumb-" + side, hand, "cream", SKIN, (0.04, 0.05, 0.0), (0.076, 0.104, 0.0), 0.025)
            for name, v in (("index", 0.044), ("middle", 0.0), ("little", -0.044)):
                k.noodle(name + "-" + side, hand, "cream", SKIN, 0.114, 0.164, 0.026, v=v)
        elif s == 1:
            k.own("palm-" + side, hand, "cream", SKIN, [(-0.01, 0.0, 0.036, 0.034), (0.03, 0.0, 0.062, 0.052), (0.09, 0.0, 0.072, 0.058), (0.146, 0.0, 0.062, 0.05), (0.182, 0.0, 0.034, 0.03)])
            k.own_rope("thumb-" + side, hand, "cream", SKIN, (0.04, 0.05, 0.0), (0.074, 0.1, 0.0), 0.034)
        else:
            k.own_bead("palm-" + side, hand, "cream", SKIN, (pick(0, 0, 0.076, 0.072), 0.0, 0.0), pick(0, 0, (0.098, 0.08, 0.07), (0.11, 0.1, 0.09)))
    k.own_rope("handle", "stroller", "ink", RUBBER, (0.0, 0.0, -0.03), (0.0, 0.0, 0.415), pick(0.02, 0.022, 0.03, 0.03))
    for side, z in RAILS:
        k.own_rope("push-bar-" + side, "stroller", "ink", ALU, (0.0, 0.0, z), (0.36, -0.5, z), tube)
    if s <= 2:
        for (side, z), (_, zr), (_, zf) in zip(RAILS, REAR, FRONT):
            k.own_rope("rear-leg-" + side, "stroller", "ink", ALU, (0.36, -0.5, z), (0.28, -0.841, zr), tube)
            k.own_rope("front-leg-" + side, "stroller", "ink", ALU, (0.36, -0.5, z), (0.8, -0.92, zf), tube)
        k.own_rope("axle", "stroller", "ink", ALU, (0.28, -0.841, -0.085), (0.28, -0.841, 0.47), tube)
    else:
        for (side, z), (_, zr), (_, zf) in zip(RAILS, REAR, FRONT):
            k.own_rope("chassis-" + side, "stroller", "ink", ALU, (0.28, -0.841, zr), (0.8, -0.92, zf), tube)
    if s == 0:
        k.own("basket", "stroller", "shade", TEXTILE, [(0.3, -0.785, 0.024, 0.06), (0.315, -0.785, 0.045, 0.11), (0.345, -0.785, 0.064, 0.15), (0.4, -0.785, 0.076, 0.172), (0.51, -0.785, 0.08, 0.178), (0.62, -0.785, 0.076, 0.172), (0.675, -0.785, 0.064, 0.15), (0.705, -0.785, 0.045, 0.11), (0.72, -0.785, 0.024, 0.06)], w=MID, exponent=2.4)
        k.own("tub", "stroller", "sky", TEXTILE, [(0.118, -0.49, 0.04, 0.07), (0.13, -0.486, 0.085, 0.12), (0.155, -0.48, 0.125, 0.16), (0.2, -0.476, 0.16, 0.19), (0.27, -0.478, 0.18, 0.204), (0.35, -0.492, 0.176, 0.208), (0.43, -0.512, 0.158, 0.204), (0.5, -0.538, 0.13, 0.19), (0.55, -0.56, 0.1, 0.165), (0.58, -0.576, 0.07, 0.125), (0.594, -0.586, 0.035, 0.07)], w=MID, exponent=2.4, near={"e": 0.01})
    elif s == 1:
        k.own("basket", "stroller", "shade", TEXTILE, [(0.3, -0.785, 0.03, 0.07), (0.325, -0.785, 0.058, 0.13), (0.39, -0.785, 0.078, 0.172), (0.51, -0.785, 0.082, 0.18), (0.63, -0.785, 0.078, 0.172), (0.695, -0.785, 0.058, 0.13), (0.72, -0.785, 0.03, 0.07)], w=MID, exponent=2.4)
        k.own("tub", "stroller", "sky", TEXTILE, [(0.118, -0.49, 0.046, 0.08), (0.14, -0.484, 0.11, 0.146), (0.2, -0.476, 0.16, 0.19), (0.31, -0.484, 0.182, 0.208), (0.43, -0.512, 0.158, 0.204), (0.53, -0.552, 0.112, 0.176), (0.594, -0.586, 0.04, 0.08)], w=MID, exponent=2.4, near={"e": 0.01})
    else:
        if s == 2:
            k.own_bead("basket", "stroller", "shade", TEXTILE, (0.51, -0.78, MID), (0.2, 0.076, 0.176))
        k.own_bead("tub", "stroller", "sky", TEXTILE, (0.35, pick(0, 0, -0.5, -0.52), MID), pick(0, 0, (0.24, 0.18, 0.206), (0.26, 0.2, 0.215)), near={"e": 0.01})
    bow, tip = pick(0.07, 0.072, 0.076, 0.08), pick(0.056, 0.058, 0.06, 0.064)
    k.own_bend("bow-rear", "stroller", "sunflower", TEXTILE, [(0.19, -0.225, -0.0075, tip), (0.153, -0.133, 0.0075, bow), (0.121, -0.054, 0.0515, bow), (0.1, -0.003, 0.1155, bow), (0.093, 0.016, MID, bow), (0.1, -0.003, 0.2695, bow), (0.121, -0.054, 0.3335, bow), (0.153, -0.133, 0.3775, bow), (0.19, -0.225, 0.3925, tip)], near={"e": -0.02})
    k.own_bend("bow-front", "stroller-hood", "sunflower", TEXTILE, [(0.0, 0.0, -0.0075, tip), (0.021, 0.121, 0.0075, bow), (0.039, 0.223, 0.0515, bow), (0.052, 0.292, 0.1155, bow), (0.056, 0.315, MID, bow), (0.052, 0.292, 0.2695, bow), (0.039, 0.223, 0.3335, bow), (0.021, 0.121, 0.3775, bow), (0.0, 0.0, 0.3925, tip)], near={"e": -0.01})
    for (side, zr), (_, zf) in zip(REAR, FRONT):
        k.own_wheel("tyre-rear-" + side, "wheel-rear", "ink", RUBBER, (0.0, 0.0, zr), 0.158, pick(0.034, 0.036, 0.042, 0.05))
        k.own_wheel("tyre-front-" + side, "wheel-front", "ink", RUBBER, (0.0, 0.0, zf), 0.079, pick(0.03, 0.032, 0.04, 0.05))
        out = 1 if side == "l" else -1
        k.own_bead("hub-rear-" + side, "wheel-rear", "sunflower", RUBBER, (0.0, 0.0, zr + out * pick(0.02, 0.022, 0.026, 0.03)), pick((0.06, 0.06, 0.034), (0.066, 0.066, 0.036), (0.076, 0.076, 0.04), (0.08, 0.08, 0.046)), role="detail", near={"e": 0.05 * -out, "f": -0.01, "p": 0.01})
        if s <= 1:
            k.own_bead("hub-front-" + side, "wheel-front", "sunflower", RUBBER, (0.0, 0.0, zf + out * pick(0.02, 0.022)), pick((0.034, 0.034, 0.026), (0.042, 0.042, 0.03)), role="detail", near={"e": 0.05 * -out, "f": -0.01, "p": 0.01})
    k.own_bead("romper", "child", "cherry", SUIT, (-0.02, pick(0.1, 0.1, 0.1, 0.09), 0.0), pick((0.086, 0.136, 0.1), (0.088, 0.138, 0.102), (0.094, 0.14, 0.108), (0.105, 0.145, 0.12)))
    limb, hose = pick(0.016, 0.02, 0.03, 0.028), pick(0.018, 0.02, 0.03, 0.028)
    for side, m in SIDES:
        k.noodle("child-arm-" + side, "child-upper-arm-" + side, "ink", SUIT, 0.0, 0.106, limb)
        k.noodle("child-forearm-" + side, "child-forearm-" + side, "ink", SUIT, 0.0, pick(0.1, 0.1, 0.1, 0.13), limb)
        if s <= 2:
            k.own_bead("child-mitt-" + side, "child-hand-" + side, "cream", SKIN, (0.022, 0.0, 0.0), pick((0.036, 0.03, 0.03), (0.044, 0.04, 0.04), (0.06, 0.058, 0.058)))
        k.noodle("child-thigh-" + side, "child-thigh-" + side, "ink", SUIT, 0.0, 0.17, hose)
        k.noodle("child-shin-" + side, "child-shin-" + side, "ink", SUIT, 0.0, 0.148, hose)
        k.own_bead("bootie-" + side, "child-foot-" + side, "cherry", SUIT, (0.03, 0.0, 0.0), pick((0.056, 0.04, 0.04), (0.06, 0.046, 0.046), (0.07, 0.06, 0.06), (0.07, 0.06, 0.06)))
    k.own_bead("child-head", "child-head", "cream", SKIN, (0.085, 0.0, 0.0), pick((0.104, 0.1, 0.108), (0.104, 0.1, 0.108), (0.108, 0.104, 0.112), (0.115, 0.11, 0.12)))
    k.own_bead("child-cap", "child-head", "cherry", SUIT, (pick(0.158, 0.156, 0.15, 0.146), 0.012, 0.0), pick((0.05, 0.086, 0.096), (0.054, 0.088, 0.098), (0.064, 0.092, 0.102), (0.074, 0.1, 0.11)), near={"f": 0.05})
    if s <= 1:
        k.own_bead("child-pompom", "child-head", "cream", SUIT, (pick(0.222, 0.228), 0.02, 0.0), pick((0.03, 0.03, 0.03), (0.04, 0.04, 0.04)), near={"f": 0.05})
        k.own_bead("child-nose", "child-head", "cherry", SKIN, (0.06, pick(-0.098, -0.096), 0.0), pick((0.026, 0.026, 0.027), (0.04, 0.036, 0.04)))
        for side, m in SIDES:
            k.own_bead("child-eye-" + side, "child-head", "ink", SKIN, (0.1, pick(-0.092, -0.09), m * pick(0.04, 0.046)), pick((0.022, 0.01, 0.014), (0.026, 0.012, 0.02)), role="detail")
    k.carried()
    k.finish()
    essence = pick(
        text("A bobble-headed parent leaning into a pram: ponytail, a grass puffer bell, sky bloomers and sunflower shoes behind a sky tub on ink hoses and doughnut wheels, with a hood of two fat sunflower bows and a cherry toddler with a pompom cap dangling its booties.", "Ein Elternteil mit Wackelkopf, das sich in den Kinderwagen stemmt: Pferdeschwanz, grüne Daunenglocke, himmelblaue Pluderhose und gelbe Schuhe hinter einer himmelblauen Wanne auf Tuscheschläuchen und Krapfenrädern, mit einem Verdeck aus zwei dicken gelben Bögen und einem kirschroten Kleinkind mit Bommelmütze, das die Stiefelchen baumeln lässt."),
        text("The toy parent with stroller: bobble head with bob and ponytail, puffer with rolls, bloomers, hoses, mittens, shoes; tub, basket, hose chassis, four wheels with hubs, two hood bows and the toddler with cap, pompom, eyes and nose.", "Das Spielzeug-Elternteil mit Kinderwagen: Wackelkopf mit Bob und Pferdeschwanz, Daunenjacke mit Wülsten, Pluderhose, Schläuche, Fäustlinge, Schuhe; Wanne, Korb, Schlauchgestell, vier Räder mit Naben, zwei Verdeckbögen und das Kleinkind mit Mütze, Bommel, Augen und Nase."),
        text("The pictogram: a big head with a ponytail on a grass and a sky ball pushing a sky ball on fat ink hoses and ink wheels, two sunflower bows above a cherry ball with a cream head.", "Das Piktogramm: ein großer Kopf mit Pferdeschwanz auf einer grünen und einer himmelblauen Kugel schiebt eine himmelblaue Kugel auf dicken Tuscheschläuchen und Tuscherädern, zwei gelbe Bögen über einer Kirschkugel mit cremefarbenem Kopf."),
        text("Confetti: a cream head ball with a cocoa top and cherry nose on a grass and a sky ball, fat ink hoses, and in front a sky ball on four ink wheels with two sunflower bows and a cherry and cream dot.", "Konfetti: eine cremefarbene Kopfkugel mit Kakaohaube und Kirschnase auf einer grünen und einer himmelblauen Kugel, dicke Tuscheschläuche und davor eine himmelblaue Kugel auf vier Tuscherädern mit zwei gelben Bögen und einem kirschroten und einem cremefarbenen Punkt."))
    proportions = pick(
        text("Parent head 0.53 m of 1.74 m, 0.49 m wide and 0.40 m deep; tub 0.47 m long, 0.36 m high and 0.41 m wide; hood bows 0.14 m thick, reaching 0.16 m above the handle (higher than the real canopy, so the toddler's head stays free); rear wheels 0.32 m, front wheels 0.16 m; toddler head 0.21 m on a 0.27 m romper; wheel, hood, hand and child pivots are those of the rig.", "Elternkopf 0,53 m von 1,74 m, 0,49 m breit und 0,40 m tief; Wanne 0,47 m lang, 0,36 m hoch und 0,41 m breit; Verdeckbögen 0,14 m dick, bis 0,16 m über dem Griff (höher als das echte Verdeck, damit der Kinderkopf frei bleibt); Hinterräder 0,32 m, Vorderräder 0,16 m; Kinderkopf 0,21 m auf einem 0,27-m-Strampler; Rad-, Verdeck-, Hand- und Kinderdrehpunkte sind die des Rigs."),
        text("Heads as at 1:50; parent eyes 0.06 m wide, nose 0.09 m; toddler nose swollen to 0.08 m, eyes to 0.04 m, pompom to 0.08 m, mitts to 0.08 m; chassis hoses 0.04 m.", "Köpfe wie bei 1:50; Elternaugen 0,06 m breit, Nase 0,09 m; Kindernase auf 0,08 m, Augen auf 0,04 m, Bommel auf 0,08 m, Fäustlinge auf 0,08 m geschwollen; Gestellschläuche 0,04 m."),
        text("Heads as at 1:50; parent nose swollen to 0.12 m, eye dots 0.08 m, hoses 1.2 times, hands 0.15 m balls; toddler mitts and booties swollen to 0.12 m (twice), its hoses and the chassis 0.06 m.", "Köpfe wie bei 1:50; Elternnase auf 0,12 m geschwollen, Augenpunkte 0,08 m, Schläuche 1,2-fach, Hände 0,15-m-Kugeln; Kinderfäustlinge und Stiefelchen auf 0,12 m geschwollen (doppelt), seine Schläuche und das Gestell 0,06 m."),
        text("Heads as at 1:50, the toddler's swollen to 0.23 m; parent nose 0.15 m (twice), hoses 1.5 times, hands and shoe halves 0.2 m balls; drawn with the 0.04 mm pen of small figures.", "Köpfe wie bei 1:50, der des Kindes auf 0,23 m geschwollen; Elternnase 0,15 m (doppelt), Schläuche 1,5-fach, Hände und Schuhhälften 0,2-m-Kugeln; mit dem 0,04-mm-Stift kleiner Figuren gezeichnet."))
    simplified = pick(
        text("The puffer is a bell with a hem roll and a collar roll, the jeans bloomers; sleeves and legs are ink hoses; each shoe is a heel blob on the foot and a toe blob on the toe bone; the stroller frame is seven ink hoses and a handle, the seat a soft tub, the basket a cushion, the canopy two fat bows (the front one on the hood bone); each wheel is an ink doughnut with a hub ball; the toddler is a romper ball, a head ball with a cap, hose limbs, ball mitts and booties.", "Die Daunenjacke ist eine Glocke mit Saum- und Kragenwulst, die Jeans eine Pluderhose; Ärmel und Beine sind Tuscheschläuche; jeder Schuh ist ein Fersenklecks am Fuß und ein Zehenklecks am Zehenknochen; das Gestell besteht aus sieben Tuscheschläuchen und einem Griff, der Sitz ist eine weiche Wanne, der Korb ein Kissen, das Verdeck zwei dicke Bögen (der vordere am Verdeckknochen); jedes Rad ist ein Tuschekrapfen mit Nabenkugel; das Kleinkind ist eine Stramplerkugel, eine Kopfkugel mit Mütze, Schlauchglieder, Kugelfäustlinge und Stiefelchen."),
        text("Fingers and cuff merged into a mitten with a thumb; fewer sections on head, puffer, bloomers, shoes, tub and basket.", "Finger und Manschette sind zum Fäustling mit Daumen verschmolzen; weniger Schnitte an Kopf, Daunenjacke, Pluderhose, Schuhen, Wanne und Korb."),
        text("Mitten and thumb merged into one ball per hand; head, puffer, bloomers, tub and basket are balls, each shoe a heel ball and a toe ball; the rolls merged into the puffer, the front hubs into the front wheels, the pompom into the cap.", "Fäustling und Daumen sind zu einer Kugel je Hand verschmolzen; Kopf, Daunenjacke, Pluderhose, Wanne und Korb sind Kugeln, jeder Schuh eine Fersen- und eine Zehenkugel; die Wülste sind in der Jacke, die Vordernaben in den Vorderrädern, der Bommel ist in der Mütze aufgegangen."),
        text("The ponytail merged into the hair cap; rear and front legs of each side merged into one chassis hose, the basket into the tub, the toddler's mitts into its forearm hoses.", "Der Pferdeschwanz ist in der Haarkappe aufgegangen; Hinter- und Vorderbein jeder Seite sind zu einem Gestellschlauch verschmolzen, der Korb ist in der Wanne, die Kinderfäustlinge sind in den Unterarmschläuchen aufgegangen."))
    omitted = pick(
        text("Neck, ears, scarf, the footrest, bumper bar, swivel forks, clamps and straps of the stroller, spokes, finger joints and every hatch.", "Hals, Ohren, Schal, Fußstütze, Schutzbügel, Lenkgabeln, Klemmen und Gurte des Kinderwagens, Speichen, Fingergelenke und jede Schraffur."),
        text("As at 1:50, and the smile, the cuffs and the fingers.", "Wie bei 1:50, dazu Lächeln, Manschetten und Finger."),
        text("As at 1:100, and the thumbs, the toddler's eyes and nose.", "Wie bei 1:100, dazu die Daumen sowie Augen und Nase des Kindes."),
        text("As at 1:200, and the parent's eyes and the rear axle.", "Wie bei 1:200, dazu die Augen des Elternteils und die Hinterachse."))
    notes = text("Drawn by hand as rubber-hose characters on the rig of parent, stroller and child, one figure for drawing and body at each of the four scales: every part is one round body in space whose projections are the three views, so the push-walk, the kerb tilt and the folding hood move drawing and model alike.", "Von Hand als Gummischlauch-Figuren auf dem Rig von Elternteil, Kinderwagen und Kind gezeichnet, je Maßstab eine Figur für Zeichnung und Körper: jedes Teil ist ein runder Körper im Raum, dessen Projektionen die drei Ansichten sind, sodass Schiebegang, Bordsteinkippen und Klappverdeck Zeichnung und Modell gleich bewegen.")
    decisions = {"essence": essence, "proportions": proportions, "simplified": simplified, "omitted": omitted}
    k.write(decisions, decisions, notes)


for value in sys.argv[1:] or ("50", "100", "200", "500"):
    build(int(value))
