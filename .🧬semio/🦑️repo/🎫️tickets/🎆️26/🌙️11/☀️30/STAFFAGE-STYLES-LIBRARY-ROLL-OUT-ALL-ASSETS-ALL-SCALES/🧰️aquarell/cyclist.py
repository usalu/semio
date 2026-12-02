"""🚲 The cyclist in aquarell at 1:50, 1:100, 1:200 and 1:500: a rider in an alizarin softshell and grey trousers under an ochre helmet on a city bicycle whose tubes are single ultramarine brush lines.

Every number is placed by hand in the frame of its bone (u along the bone, v its normal, w lateral); the kit lays each placed body into the three views and into the model.
Run: `python3 cyclist.py [50 100 200 500]`.
"""
import sys
from c_kit import *

PATH = "👤️humans/cyclist"
SKIN, HAIR, SHELL, TROUSER, GLOVE, SHOE, HELMET, STEEL, RUBBER, SADDLE = "skin", "hair", "softshell", "stretch-trouser", "leather-glove", "canvas-sneaker", "eps-helmet", "steel", "rubber", "leather-saddle"
NOTES = text(
    "Painted by hand for the aquarell style on the rig of the cyclist; the realistic asset was only read for the wheelbase, the wheel size, the heights of saddle and bar, the joint positions and the extents of each scale.",
    "Von Hand für den Aquarell-Stil auf dem Rig der Radfahrerin gemalt; das realistische Asset wurde nur für Radstand, Radgrösse, Sattel- und Lenkerhöhe, die Gelenklagen und die Ausmasse jedes Massstabs gelesen.",
)


def scale50():
    k = Kit(PATH, 50)
    s = k.s
    # the rider: one loaded brush stroke per limb segment, far side first
    for side, m, leg, arm in (("l", 1, (1.0, 3.8, 2.2), (1.3, 5.0, 4.3)), ("r", -1, (6.4, 3.8, 2.2), (7.0, 5.0, 4.3))):
        k.soft(f"sneaker-{side}", f"toe-{side}", [(-0.185, 0.0, 0, 0.03, 0.036), (-0.13, 0.012, 0, 0.044, 0.043), (-0.05, 0.004, 0, 0.036, 0.046), (0.02, -0.008, 0, 0.026, 0.046), (0.06, -0.014, 0, 0.02, 0.04)], "paper", SHOE, 0.95, (leg[0] - 0.2, leg[1] - 0.1, leg[2] - 0.2))
        k.soft(f"sole-{side}", f"toe-{side}", [(-0.16, -0.02, 0.003, 0.011, 0.03), (-0.03, -0.021, 0.003, 0.011, 0.036), (0.06, -0.024, 0.003, 0.008, 0.03)], "neutral-tint-pale", SHOE, 0.75, (leg[0] - 0.15, leg[1] - 0.05, leg[2] - 0.15), line=False, proud=(-0.006, 0))
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.004, 0, 0.054, 0.05), (0.11, -0.014, 0, 0.057, 0.051), (0.28, -0.008, 0, 0.043, 0.04), (0.4, -0.002, 0, 0.038, 0.036)], "neutral-tint-pale", TROUSER, 0.75, leg, cap=(0.02, 0.01))
        k.soft(f"shank-shade-{side}", f"shank-{side}", [(0.03, 0.008, 0.012, 0.013, 0.012), (0.12, 0.004, 0.012, 0.03, 0.026), (0.27, 0.006, 0.01, 0.022, 0.02), (0.38, 0.008, 0.008, 0.011, 0.01)], "neutral-tint", TROUSER, 0.45, (leg[0] + 0.05, leg[1] + 0.05, leg[2] + 0.05), line=False, views=(E_, F_), proud=(0.012, 0.004))
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.0, 0.008, 0.008 * m, 0.085, 0.076), (0.14, 0.01, 0.008 * m, 0.08, 0.07), (0.3, 0.004, 0.004 * m, 0.064, 0.058), (0.404, 0.0, 0, 0.054, 0.05)], "neutral-tint-pale", TROUSER, 0.75, (leg[0] + 0.1, leg[1] + 0.2, leg[2] + 0.8), cap=(0.03, 0.02))
        k.soft(f"thigh-shade-{side}", f"thigh-{side}", [(0.03, -0.022, 0.015, 0.018, 0.02), (0.12, -0.026, 0.016, 0.04, 0.04), (0.26, -0.022, 0.014, 0.034, 0.032), (0.39, -0.018, 0.01, 0.016, 0.016)], "neutral-tint", TROUSER, 0.45, (leg[0] + 0.15, leg[1] + 0.25, leg[2] + 0.85), line=False, views=(E_, F_), proud=(-0.014, 0.004))
        k.soft(f"glove-{side}", f"hand-{side}", [(0.0, 0.0, 0, 0.022, 0.034), (0.05, 0.004, 0, 0.024, 0.042), (0.1, 0.008, 0, 0.024, 0.04), (0.125, 0.012, 0, 0.018, 0.03)], "burnt-sienna", GLOVE, 0.45, (arm[0], arm[1] + 0.5, arm[2] - 0.7), cap=(0.006, 0.01))
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.044, 0.043), (0.12, 0.002, 0, 0.041, 0.04), (0.24, 0.002, 0, 0.036, 0.036)], "alizarin-pale", SHELL, 0.8, (arm[0] + 0.1, arm[1] + 0.1, arm[2] - 0.6), cap=(0.015, 0.008))
        k.soft(f"forearm-shade-{side}", f"forearm-{side}", [(0.01, 0.012, 0.01, 0.011, 0.011), (0.1, 0.012, 0.01, 0.022, 0.02), (0.22, 0.01, 0.008, 0.011, 0.011)], "alizarin", SHELL, 0.5, (arm[0] + 0.15, arm[1] + 0.15, arm[2] - 0.55), line=False, views=(E_, F_), proud=(0.01, 0.003))
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.052, 0.052), (0.12, 0.002, 0, 0.05, 0.048), (0.3188, 0, 0, 0.043, 0.043)], "alizarin-pale", SHELL, 0.8, (arm[0] + 0.2, arm[1], arm[2]), cap=(0.03, 0.015))
        k.soft(f"sleeve-shade-{side}", f"arm-{side}", [(0.03, 0.014, 0.012, 0.013, 0.013), (0.12, 0.014, 0.014, 0.028, 0.026), (0.3, 0.012, 0.01, 0.015, 0.015)], "alizarin", SHELL, 0.5, (arm[0] + 0.25, arm[1] + 0.05, arm[2] + 0.05), line=False, views=(E_, F_), proud=(0.012, 0.004))
    k.soft("seat", "pelvis", [(-0.09, 0.02, 0, 0.085, 0.14), (0.0, 0.022, 0, 0.098, 0.162), (0.08, 0.02, 0, 0.09, 0.15)], "neutral-tint-pale", TROUSER, 0.75, (4.0, 2.0, 3.2), cap=(0.025, 0.02))
    k.soft("seat-shade", "pelvis", [(-0.08, -0.016, 0.05, 0.02, 0.04), (-0.01, -0.018, 0.05, 0.048, 0.085), (0.06, -0.016, 0.05, 0.028, 0.055)], "neutral-tint", TROUSER, 0.45, (4.05, 2.05, 3.25), line=False, views=(E_, F_), proud=(-0.016, 0.004))
    k.soft("jacket", "torso", [(-0.15, 0.0, 0, 0.098, 0.155), (-0.05, -0.002, 0, 0.1, 0.152), (0.08, -0.004, 0, 0.1, 0.15), (0.2, -0.006, 0, 0.108, 0.165), (0.32, -0.002, 0, 0.11, 0.182), (0.4, 0.006, 0, 0.098, 0.18), (0.45, 0.01, 0, 0.07, 0.14)], "alizarin-pale", SHELL, 0.8, (4.2, 2.5, 4.0), cap=(0.02, 0.03))
    k.soft("jacket-shade", "torso", [(-0.13, -0.036, 0.05, 0.03, 0.05), (-0.03, -0.04, 0.052, 0.05, 0.086), (0.1, -0.042, 0.052, 0.052, 0.088), (0.24, -0.046, 0.056, 0.05, 0.09), (0.36, -0.036, 0.054, 0.034, 0.068)], "alizarin", SHELL, 0.5, (4.3, 2.6, 4.1), line=False, flip_plan=True, proud=(-0.016, 0.004))
    k.soft("jacket-glaze", "torso", [(-0.12, -0.044, 0.07, 0.016, 0.028), (-0.04, -0.05, 0.072, 0.028, 0.048), (0.05, -0.048, 0.07, 0.018, 0.034)], "shadow-blue", SHELL, 0.6, (4.35, 2.65, 4.15), line=False, flip_plan=True, proud=(-0.03, 0.01))
    k.soft("neck", "neck", [(0, 0, 0, 0.046, 0.046), (0.08, 0, 0, 0.042, 0.042)], "burnt-sienna-pale", SKIN, 0.82, (4.4, 2.8, 4.4), cap=(0.01, 0.008))
    k.soft("collar", "neck", [(-0.015, 0.002, 0, 0.062, 0.068), (0.04, 0.002, 0, 0.055, 0.06)], "alizarin", SHELL, 0.5, (4.5, 2.9, 4.5), cap=(0.02, 0.012))
    k.soft("hair-tail", "neck", [(-0.045, 0.06, 0, 0.016, 0.014), (0.02, 0.075, 0, 0.03, 0.024), (0.09, 0.095, 0, 0.034, 0.028), (0.135, 0.105, 0, 0.03, 0.03)], "sepia", HAIR, 0.3, (4.6, 1.2, 4.6), cap=(0.012, 0.015))
    k.soft("head", "head", [(-0.055, -0.014, 0, 0.05, 0.044), (-0.03, -0.01, 0, 0.074, 0.06), (0.0, -0.006, 0, 0.088, 0.068), (0.045, -0.002, 0, 0.095, 0.074), (0.085, 0.002, 0, 0.094, 0.074), (0.12, 0.006, 0, 0.082, 0.068)], "burnt-sienna-pale", SKIN, 0.82, (5.0, 3.2, 5.0), cap=(0.02, 0.02))
    k.soft("hair-nape", "head", [(0.0, 0.058, 0, 0.036, 0.062), (0.06, 0.054, 0, 0.042, 0.07)], "sepia", HAIR, 0.3, (5.05, 1.3, 5.02), cap=(0.02, 0.01), views=(E_, P_))
    k.soft("nose", "head", [(-0.005, -0.098, 0, 0.016, 0.011), (0.03, -0.094, 0, 0.012, 0.009)], "burnt-sienna-pale", SKIN, 0.82, (5.1, 3.3, 5.05), views=(E_, P_))
    for side, m in (("l", 1), ("r", -1)):
        k.dot(f"eye-{side}", "head", (0.044, -0.088, 0.03 * m), 0.007, "sepia", SKIN, 0.3, (5.2 if m < 0 else 4.9, 3.4, 5.06), views=(E_, F_) if m < 0 else (F_,))
    k.pencil("nose-line", "head", [(0.05, -0.098, 0.002), (0.012, -0.108, -0.008), (0.0, -0.1, 0.006)], 3.4, views=(F_,))
    k.pencil("mouth", "head", [(-0.03, -0.086, -0.018), (-0.034, -0.09, 0.0), (-0.03, -0.086, 0.018)], 3.4, views=(F_,), material=SKIN)
    k.pencil("mouth-side", "head", [(-0.029, -0.07, -0.03), (-0.032, -0.086, -0.02)], 5.2, views=(E_,))
    k.soft("helmet", "head", [(0.06, 0.02, 0, 0.125, 0.1), (0.1, 0.018, 0, 0.132, 0.105), (0.14, 0.016, 0, 0.118, 0.096), (0.17, 0.014, 0, 0.08, 0.066)], "yellow-ochre-pale", HELMET, 0.85, (5.5, 3.6, 5.5), cap=(0.01, 0.018))
    k.soft("helmet-shade", "head", [(0.075, -0.04, 0.03, 0.05, 0.05), (0.105, -0.036, 0.032, 0.066, 0.06), (0.135, -0.03, 0.03, 0.058, 0.05), (0.158, -0.024, 0.026, 0.034, 0.032)], "yellow-ochre", HELMET, 0.65, (5.55, 3.65, 5.55), line=False, flip_plan=True, proud=(-0.008, 0.004))
    k.pencil("vent-c", "head", [(0.085, -0.1, 0), (0.16, -0.05, 0), (0.183, 0.02, 0), (0.16, 0.1, 0)], 5.6, views=(F_, P_))
    k.pencil("vent-r", "head", [(0.09, -0.09, -0.05), (0.15, -0.04, -0.056), (0.168, 0.03, -0.056), (0.148, 0.1, -0.05)], 5.6)
    k.pencil("vent-l", "head", [(0.09, -0.09, 0.05), (0.15, -0.04, 0.056), (0.168, 0.03, 0.056), (0.148, 0.1, 0.05)], 5.6, views=(F_, P_))
    k.pencil("strap", "head", [(0.065, -0.03, -0.076), (0.0, -0.046, -0.07), (-0.05, -0.05, -0.044)], 5.3, views=(E_,))
    k.pencil("zip", "torso", [(0.42, -0.084, 0.004), (0.2, -0.112, -0.004), (-0.14, -0.097, 0.003)], 2.7, views=(F_,), material=SHELL)
    k.pencil("pocket", "torso", [(0.0, -0.03, -0.153), (-0.06, -0.058, -0.15), (-0.1, -0.068, -0.148)], 4.4, views=(E_,))

    # the bicycle: every tube one brush line in the frame of the bicycle (u ahead, v up, w left), origin under the rear hub
    for side, m, z in (("l", 1, (1.7, 0.7, 0.8)), ("r", -1, (3.2, 0.7, 0.8))):
        k.tube(f"chainstay-{side}", "frame", [(0.0, 0.34, 0.066 * m, 0.011, 0.011), (0.22, 0.315, 0.05 * m, 0.011, 0.011), (0.44, 0.3, 0.03 * m, 0.011, 0.011)], "ultramarine", STEEL, 0.4, z)
        k.tube(f"seatstay-{side}", "frame", [(0.0, 0.345, 0.066 * m, 0.009, 0.009), (0.15, 0.55, 0.045 * m, 0.009, 0.009), (0.3, 0.74, 0.02 * m, 0.009, 0.009)], "ultramarine", STEEL, 0.4, z)
        k.tube(f"carrier-leg-{side}", "frame", [(0.0, 0.35, 0.072 * m, 0.007, 0.007), (-0.028, 0.55, 0.072 * m, 0.007, 0.007), (-0.055, 0.73, 0.072 * m, 0.007, 0.007)], "neutral-tint", STEEL, 0.45, (z[0], 0.6, 1.55))
        k.tube(f"fork-{side}", "frame", [(0.886, 0.7, 0.05 * m, 0.013, 0.013), (0.93, 0.565, 0.05 * m, 0.013, 0.013), (0.995, 0.425, 0.05 * m, 0.012, 0.012), (1.05, 0.34, 0.05 * m, 0.012, 0.012)], "ultramarine", STEEL, 0.4, (z[0], 4.5, 1.45))
        k.tube(f"grip-{side}", "frame", [(0.795, 0.992, 0.2 * m, 0.019, 0.019), (0.775, 0.99, 0.31 * m, 0.019, 0.019)], "sepia", RUBBER, 0.25, (5.9 if m < 0 else 1.25, 5.4, 3.5))
    k.tube("rear-fender", "frame", [(x, y, 0, 0.008, 0.028) for x, y in arc(0, 0.34, [(14, 0.362), (30, 0.365), (46, 0.366), (62, 0.368), (78, 0.368), (94, 0.366), (110, 0.364), (126, 0.366), (142, 0.367), (159, 0.367), (176, 0.366), (191, 0.364), (205, 0.363), (216, 0.364), (226, 0.365)])], "ultramarine-pale", STEEL, 0.75, (1.6, 0.4, 1.1))
    k.tube("front-fender", "frame", [(x, y, 0, 0.008, 0.028) for x, y in arc(1.05, 0.34, [(168, 0.364), (154, 0.366), (140, 0.367), (124, 0.366), (108, 0.365), (92, 0.367), (75, 0.368), (58, 0.366), (42, 0.364), (26, 0.365), (10, 0.366), (-4, 0.365), (-18, 0.364), (-28, 0.365), (-38, 0.366)])], "ultramarine-pale", STEEL, 0.75, (1.6, 4.6, 1.1))
    k.tube("carrier-rail", "frame", [(-0.115, 0.736, 0, 0.007, 0.07), (0.05, 0.739, 0, 0.007, 0.07), (0.215, 0.735, 0, 0.007, 0.068)], "neutral-tint-pale", STEEL, 0.7, (2.1, 0.6, 1.6))
    k.tube("seat-tube", "frame", [(0.45, 0.3, 0, 0.016, 0.016), (0.385, 0.53, 0, 0.016, 0.016), (0.308, 0.775, 0, 0.015, 0.015)], "ultramarine", STEEL, 0.4, (2.3, 1.1, 1.5))
    k.tube("seatpost", "frame", [(0.308, 0.76, 0, 0.011, 0.011), (0.276, 0.87, 0, 0.011, 0.011)], "neutral-tint", STEEL, 0.45, (2.25, 1.05, 1.52))
    k.tube("down-tube", "frame", [(0.46, 0.335, 0, 0.02, 0.02), (0.6, 0.415, 0, 0.02, 0.02), (0.75, 0.575, 0, 0.02, 0.02), (0.872, 0.755, 0, 0.02, 0.02)], "ultramarine", STEEL, 0.4, (2.4, 4.2, 1.4))
    k.tube("head-tube", "frame", [(0.893, 0.7, 0, 0.022, 0.022), (0.868, 0.78, 0, 0.022, 0.022), (0.847, 0.852, 0, 0.02, 0.02)], "ultramarine", STEEL, 0.4, (2.5, 4.4, 1.7))
    k.tube("stem", "frame", [(0.847, 0.85, 0, 0.014, 0.014), (0.822, 0.925, 0, 0.013, 0.013), (0.838, 0.985, 0, 0.013, 0.013), (0.868, 1.0, 0, 0.013, 0.013)], "neutral-tint", STEEL, 0.45, (2.6, 5.2, 3.3))
    k.tube("handlebar", "frame", [(0.775, 0.99, -0.31, 0.012, 0.012), (0.795, 0.992, -0.2, 0.012, 0.012), (0.85, 0.998, -0.09, 0.012, 0.012), (0.868, 1.0, 0, 0.012, 0.012), (0.85, 0.998, 0.09, 0.012, 0.012), (0.795, 0.992, 0.2, 0.012, 0.012), (0.775, 0.99, 0.31, 0.012, 0.012)], "neutral-tint", STEEL, 0.45, (5.8, 5.3, 3.4))
    k.tube("saddle", "frame", [(0.165, 0.893, 0, 0.026, 0.075), (0.25, 0.897, 0, 0.03, 0.1), (0.34, 0.894, 0, 0.027, 0.062), (0.42, 0.89, 0, 0.02, 0.03)], "burnt-sienna", SADDLE, 0.4, (2.8, 1.0, 2.4))
    k.dot("saddle-shade", "frame", (0.3, 0.884, 0.02), 0.022, "sepia", SADDLE, 0.25, (2.85, 1.02, 2.45), squash=(0.6, 1.6), views=(E_, F_))
    k.tube("chain-guard", "frame", [(0.06, 0.4, -0.066, 0.034, 0.004), (0.3, 0.36, -0.066, 0.052, 0.004), (0.54, 0.335, -0.066, 0.066, 0.004)], "ultramarine-pale", STEEL, 0.75, (3.0, 3.4, 1.25))
    k.dot("headlamp", "frame", (0.922, 0.716, 0), 0.026, "yellow-ochre", STEEL, 0.7, (2.7, 4.9, 1.8), line=True)
    k.dot("tail-lamp", "frame", (-0.13, 0.713, 0), 0.02, "alizarin", STEEL, 0.5, (2.15, 0.3, 1.7), line=True)
    for side, m, z in (("l", 1, (0.6, 3.5, 1.2)), ("r", -1, (6.0, 3.5, 1.2))):
        k.tube(f"crank-{side}", f"crank-{side}", [(0, 0, 0.078 * m, 0.012, 0.012), (0.17, 0, 0.078 * m, 0.011, 0.011)], "neutral-tint", STEEL, 0.45, z)
        k.tube(f"pedal-{side}", f"pedal-{side}", [(0, 0, 0.092 * m, 0.045, 0.012), (0, 0, 0.176 * m, 0.045, 0.012)], "neutral-tint", STEEL, 0.45, (z[0] + 0.1, z[1] + 0.1, z[2] + 0.1), tips=False)
    k.disc("chainring", "crank-r", (0, 0), -0.058, -0.046, (0.085, 0.085), "neutral-tint-pale", STEEL, 0.7, (3.1, 3.45, 1.22))
    for wheel, radii, inner, spokes in (
        ("rear", [0.34, 0.337, 0.342, 0.339, 0.341, 0.336, 0.34, 0.343, 0.338, 0.341, 0.337, 0.342], [0.303, 0.3, 0.305, 0.302, 0.299, 0.304, 0.301, 0.305, 0.3, 0.303, 0.304, 0.3], [(20, 0.295), (78, 0.3), (141, 0.296), (203, 0.298), (262, 0.3), (318, 0.294)]),
        ("front", [0.339, 0.342, 0.337, 0.341, 0.34, 0.343, 0.337, 0.339, 0.342, 0.338, 0.34, 0.336], [0.302, 0.305, 0.3, 0.303, 0.304, 0.299, 0.303, 0.301, 0.305, 0.3, 0.302, 0.304], [(5, 0.296), (64, 0.298), (127, 0.3), (186, 0.295), (244, 0.299), (301, 0.297)]),
    ):
        bone = f"{wheel}-wheel"
        z = (1.8, 0.5 if wheel == "rear" else 4.7, 1.0)
        s.wash(E_, f"{wheel}-tyre", bone, [(x + s.bones[bone]["frame"]["o"][0], y + 0.34) for x, y in ring(0, 0, radii)], "neutral-tint", 0.45, z[0], holes=([(x + s.bones[bone]["frame"]["o"][0], y + 0.34) for x, y in ring(0, 0, inner, turn=11)],))
        k.disc(f"{wheel}-tyre", bone, (0, 0), -0.02, 0.02, (0.34, 0.34), "neutral-tint", RUBBER, 0.45, z, views=(F_, P_), solid=False)
        k.add(lathe(f"{wheel}-tyre", bone, RUBBER, "neutral-tint", [(-0.022, 0.322), (-0.012, 0.34), (0.012, 0.34), (0.022, 0.322), (0.012, 0.303), (-0.012, 0.303), (-0.022, 0.322)], [0, 0, 1], [0, 0, 0], tone=0.3))
        for i, (a, q) in enumerate(spokes):
            x, y = arc(0, 0, [(a, q)])[0]
            k.flat(f"{wheel}-spoke-{i}", bone, [(0.012 * math.cos(math.radians(a)), 0.012 * math.sin(math.radians(a)), 0), (x * 0.55 + 0.004, y * 0.55 - 0.003, 0), (x, y, 0)], "graphite", 0.35, 1.85, views=(E_,))
        for i, (a, q) in enumerate(spokes[:3]):
            x, y = arc(0, 0, [(a, q)])[0]
            k.add(stroke(f"{wheel}-spoke-{i}", bone, STEEL, "graphite", (-x, -y, 0.004 * (i - 1)), (x, y, -0.004 * (i - 1)), 0.003, 0.003, role="detail", tone=0.3))
        k.disc(f"{wheel}-hub", bone, (0, 0), -0.05, 0.05, (0.026, 0.026), "paper", STEEL, 0.95, (1.9, z[1] + 0.05, 1.05), role="detail")
    k.flat("rear-tyre-core", "frame", [(0.02, 0.012, 0), (0.14, 0.04, 0), (0.26, 0.13, 0), (0.325, 0.27, 0), (0.33, 0.37, 0), (0.305, 0.3, 0), (0.24, 0.16, 0), (0.13, 0.07, 0), (0.03, 0.04, 0)], "sepia", 0.25, 1.82, role="texture", filled=True, closed=True, views=(E_,))
    k.flat("front-tyre-core", "frame", [(1.07, 0.012, 0), (1.19, 0.04, 0), (1.31, 0.13, 0), (1.375, 0.27, 0), (1.38, 0.37, 0), (1.355, 0.3, 0), (1.29, 0.16, 0), (1.18, 0.07, 0), (1.08, 0.04, 0)], "sepia", 0.25, 1.82, role="texture", filled=True, closed=True, views=(E_,))

    # the ultramarine stroke on the ground
    s.ground(E_, "ground-wash", "frame", [(-0.3, 0.004), (0.2, 0.012), (0.8, 0.008), (1.35, 0.01), (1.62, -0.004), (1.2, -0.022), (0.5, -0.026), (-0.1, -0.02), (-0.34, -0.008)])
    s.ground(F_, "ground-wash", "frame", [(-0.12, 0.004), (0.05, 0.01), (0.3, 0.004), (0.42, -0.006), (0.2, -0.02), (-0.05, -0.022), (-0.14, -0.01)])
    s.ground(P_, "ground-wash", "frame", [(-0.1, -0.06), (0.5, -0.1), (1.1, -0.08), (1.5, -0.04), (1.66, -0.12), (1.3, -0.22), (0.6, -0.26), (0.0, -0.2)])

    k.write(
        {
            "essence": text(
                "A loosely washed rider on a city bicycle: a pale alizarin softshell with a stronger second wash on the shadow side and a cool glaze in its deepest fold, grey trousers, burnt-sienna gloves, paper sneakers, a pale ochre helmet over a sepia ponytail. Every tube of the bicycle is one ultramarine brush line, the fenders two pale arcs, the tyres freehand neutral-tint rings with a pooled sepia core low right and a few graphite spokes, the lamp an ochre touch.",
                "Eine locker lavierte Fahrerin auf einem Stadtrad: helle Alizarin-Softshelljacke mit kräftigerer Zweitlavierung auf der Schattenseite und kühler Lasur in der tiefsten Falte, graue Hose, Handschuhe in gebrannter Siena, papierweisse Turnschuhe, ein hell ockerfarbener Helm über einem Sepia-Pferdeschwanz. Jedes Rohr des Rads ist ein ultramariner Pinselstrich, die Schutzbleche zwei helle Bögen, die Reifen freihändige Neutraltinte-Ringe mit einem gesammelten Sepia-Kern unten rechts und wenigen Graphitspeichen, die Lampe ein Ockertupfer.",
            ),
            "proportions": text(
                "Wheelbase 1.05 m, wheels 0.68 m, saddle at 0.90 m, bar at 1.00 m and 0.62 m wide; the rider keeps the bone lengths of the rig (thigh 0.40 m, shank 0.42 m, torso 0.45 m), head ratio about 1:7.5. All bodies sit on their bones, so pedalling, braking and dismounting keep the anatomy.",
                "Radstand 1,05 m, Räder 0,68 m, Sattel auf 0,90 m, Lenker auf 1,00 m und 0,62 m breit; die Fahrerin behält die Knochenlängen des Rigs (Oberschenkel 0,40 m, Unterschenkel 0,42 m, Rumpf 0,45 m), Kopfverhältnis etwa 1:7,5. Alle Körper sitzen auf ihren Knochen, so dass Treten, Bremsen und Absteigen die Anatomie behalten.",
            ),
            "simplified": text(
                "Each limb segment is one soft body, the same in the three views; the glove is a mitten on the grip, the sneaker one body with a grey sole touch; the step-through frame is five strokes (seat tube, down tube, head tube, stays, fork), the carrier one pale board on two legs, the chain guard one pale wash, the wheel six spokes and a paper hub.",
                "Jedes Gliedsegment ist ein weicher Körper, derselbe in den drei Ansichten; der Handschuh ist ein Fäustling am Griff, der Turnschuh ein Körper mit grauem Sohlentupfer; der Tiefeinsteiger-Rahmen besteht aus fünf Strichen (Sitzrohr, Unterrohr, Steuerrohr, Streben, Gabel), der Gepäckträger aus einem hellen Brett auf zwei Beinen, der Kettenschutz aus einer hellen Lavierung, das Rad aus sechs Speichen und einer Papiernabe.",
            ),
            "omitted": text(
                "Fingers, ears, brows, the reflective band, trouser clips, laces; chain, cogs, brakes and levers, cables, bell, kickstand, saddle rails and springs, fender stays, rims and most spokes.",
                "Finger, Ohren, Brauen, das Reflexband, Hosenklammern, Schnürsenkel; Kette, Ritzel, Bremsen und Hebel, Züge, Klingel, Ständer, Sattelgestell und Federn, Schutzblechstreben, Felgen und die meisten Speichen.",
            ),
        },
        {
            "essence": text(
                "The rider is the soft bodies of the drawing, one loaded brush stroke per limb segment in the pale first wash; the stronger second washes are smaller bodies that swell out of the first on the shadow side, the cool glaze a third. The bicycle is modelled as it is painted: round strokes for the tubes, two thin arcs for the fenders, tyres as soft rings.",
                "Die Fahrerin besteht aus den weichen Körpern der Zeichnung, ein Strich mit vollem Pinsel je Gliedsegment in der hellen Erstlavierung; die kräftigeren Zweitlavierungen sind kleinere Körper, die auf der Schattenseite aus der ersten quellen, die kühle Lasur ein dritter. Das Rad ist modelliert, wie es gemalt ist: runde Striche für die Rohre, zwei dünne Bögen für die Schutzbleche, Reifen als weiche Ringe.",
            ),
            "proportions": text(
                "As the drawing: 1.78 m long, 0.63 m across the grips, 1.78 m to the helmet at rest; wheels 0.68 m, tubes 22 to 44 mm thick.",
                "Wie die Zeichnung: 1,78 m lang, 0,63 m über die Griffe, 1,78 m bis zum Helm in Ruhe; Räder 0,68 m, Rohre 22 bis 44 mm stark.",
            ),
            "simplified": text(
                "One body per limb segment, mitten gloves, sneakers with a sole touch; frame tubes, stays, fork, bar and cranks are single strokes, the carrier a thin board, each wheel a ring with three through spokes and a paper hub.",
                "Ein Körper je Gliedsegment, Fäustlinge, Turnschuhe mit Sohlentupfer; Rahmenrohre, Streben, Gabel, Lenker und Kurbeln sind einzelne Striche, der Gepäckträger ein dünnes Brett, jedes Rad ein Ring mit drei durchgehenden Speichen und einer Papiernabe.",
            ),
            "omitted": text(
                "Fingers, ears, helmet vents and strap, chain and cogs, brakes, cables, bell, kickstand, saddle rails, fender stays, rims; the ground stroke of the drawing (paint on the paper).",
                "Finger, Ohren, Helmschlitze und Riemen, Kette und Ritzel, Bremsen, Züge, Klingel, Ständer, Sattelgestell, Schutzblechstreben, Felgen; der Bodenstrich der Zeichnung (Farbe auf dem Papier).",
            ),
        },
        NOTES,
    )


def scale100():
    k = Kit(PATH, 100)
    s = k.s
    for side, m, leg, arm in (("l", 1, (1.0, 3.8, 2.2), (1.3, 5.0, 4.3)), ("r", -1, (6.4, 3.8, 2.2), (7.0, 5.0, 4.3))):
        k.soft(f"sneaker-{side}", f"toe-{side}", [(-0.18, 0.0, 0, 0.032, 0.038), (-0.09, 0.01, 0, 0.042, 0.046), (0.05, -0.012, 0, 0.022, 0.042)], "paper", SHOE, 0.95, (leg[0] - 0.2, leg[1] - 0.1, leg[2] - 0.2), flow=2)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.006, 0, 0.055, 0.05), (0.13, -0.014, 0, 0.056, 0.05), (0.4, -0.002, 0, 0.038, 0.036)], "neutral-tint-pale", TROUSER, 0.75, leg, cap=(0.02, 0.01), flow=2)
        k.soft(f"shank-shade-{side}", f"shank-{side}", [(0.04, -0.002, 0.012, 0.016, 0.015), (0.14, -0.002, 0.012, 0.03, 0.026), (0.36, 0.004, 0.008, 0.015, 0.015)], "neutral-tint", TROUSER, 0.45, (leg[0] + 0.05, leg[1] + 0.05, leg[2] + 0.05), line=False, views=(E_, F_), proud=(0.02, 0.004), flow=2)
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.0, 0.008, 0.008 * m, 0.085, 0.076), (0.2, 0.008, 0.006 * m, 0.074, 0.066), (0.404, 0.0, 0, 0.054, 0.05)], "neutral-tint-pale", TROUSER, 0.75, (leg[0] + 0.1, leg[1] + 0.2, leg[2] + 0.8), cap=(0.03, 0.02), flow=2)
        k.soft(f"thigh-shade-{side}", f"thigh-{side}", [(0.04, -0.012, 0.015, 0.02, 0.022), (0.15, -0.014, 0.016, 0.04, 0.04), (0.37, -0.012, 0.01, 0.018, 0.018)], "neutral-tint", TROUSER, 0.45, (leg[0] + 0.15, leg[1] + 0.25, leg[2] + 0.85), line=False, views=(E_, F_), proud=(-0.024, 0.004), flow=2)
        k.soft(f"glove-{side}", f"hand-{side}", [(0.0, 0.0, 0, 0.022, 0.036), (0.06, 0.005, 0, 0.025, 0.042), (0.125, 0.012, 0, 0.018, 0.03)], "burnt-sienna", GLOVE, 0.45, (arm[0], arm[1] + 0.5, arm[2] - 0.7), cap=(0.006, 0.01), flow=2)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.044, 0.043), (0.24, 0.002, 0, 0.036, 0.036)], "alizarin-pale", SHELL, 0.8, (arm[0] + 0.1, arm[1] + 0.1, arm[2] - 0.6), cap=(0.015, 0.008), flow=2)
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.052, 0.052), (0.3188, 0, 0, 0.043, 0.043)], "alizarin-pale", SHELL, 0.8, (arm[0] + 0.2, arm[1], arm[2]), cap=(0.03, 0.015), flow=2)
    k.soft("seat", "pelvis", [(-0.09, 0.02, 0, 0.086, 0.142), (0.0, 0.022, 0, 0.098, 0.162), (0.08, 0.02, 0, 0.09, 0.15)], "neutral-tint-pale", TROUSER, 0.75, (4.0, 2.0, 3.2), cap=(0.025, 0.02), flow=2)
    k.soft("jacket", "torso", [(-0.15, 0.0, 0, 0.098, 0.155), (0.08, -0.004, 0, 0.1, 0.15), (0.32, -0.002, 0, 0.11, 0.182), (0.45, 0.01, 0, 0.07, 0.14)], "alizarin-pale", SHELL, 0.8, (4.2, 2.5, 4.0), cap=(0.02, 0.03), flow=2)
    k.soft("jacket-shade", "torso", [(-0.12, -0.03, 0.05, 0.032, 0.052), (0.05, -0.034, 0.052, 0.05, 0.086), (0.26, -0.036, 0.056, 0.05, 0.088), (0.37, -0.03, 0.054, 0.03, 0.06)], "alizarin", SHELL, 0.5, (4.3, 2.6, 4.1), line=False, flip_plan=True, proud=(-0.026, 0.006), flow=2)
    k.soft("jacket-glaze", "torso", [(-0.11, -0.04, 0.07, 0.018, 0.03), (-0.02, -0.044, 0.072, 0.028, 0.048), (0.07, -0.042, 0.07, 0.018, 0.032)], "shadow-blue", SHELL, 0.6, (4.35, 2.65, 4.15), line=False, flip_plan=True, proud=(-0.04, 0.01), flow=2)
    k.soft("neck", "neck", [(0, 0, 0, 0.047, 0.047), (0.08, 0, 0, 0.043, 0.043)], "burnt-sienna-pale", SKIN, 0.82, (4.4, 2.8, 4.4), cap=(0.01, 0.008), flow=0)
    k.soft("hair-tail", "neck", [(-0.04, 0.062, 0, 0.018, 0.016), (0.05, 0.082, 0, 0.032, 0.026), (0.135, 0.105, 0, 0.03, 0.03)], "sepia", HAIR, 0.3, (4.6, 1.2, 4.6), cap=(0.012, 0.015), flow=2)
    k.soft("head", "head", [(-0.055, -0.014, 0, 0.05, 0.044), (-0.01, -0.008, 0, 0.084, 0.066), (0.06, 0.0, 0, 0.096, 0.074), (0.12, 0.006, 0, 0.082, 0.068)], "burnt-sienna-pale", SKIN, 0.82, (5.0, 3.2, 5.0), cap=(0.02, 0.02), flow=2)
    for side, m in (("l", 1), ("r", -1)):
        k.dot(f"eye-{side}", "head", (0.044, -0.082, 0.03 * m), 0.013, "sepia", SKIN, 0.3, (5.2 if m < 0 else 4.9, 3.4, 5.06), views=(E_, F_) if m < 0 else (F_,))
    k.soft("helmet", "head", [(0.06, 0.02, 0, 0.125, 0.1), (0.11, 0.018, 0, 0.132, 0.105), (0.17, 0.014, 0, 0.08, 0.066)], "yellow-ochre-pale", HELMET, 0.85, (5.5, 3.6, 5.5), cap=(0.01, 0.018), flow=2)
    k.pencil("vent-r", "head", [(0.09, -0.09, -0.05), (0.168, 0.02, -0.056), (0.148, 0.1, -0.05)], 5.6)
    k.pencil("zip", "torso", [(0.42, -0.084, 0.004), (0.2, -0.112, -0.004), (-0.14, -0.097, 0.003)], 2.7, views=(F_,))

    k.tube("chainstay", "frame", [(0.0, 0.34, 0, 0.015, 0.05), (0.22, 0.315, 0, 0.015, 0.045), (0.44, 0.3, 0, 0.015, 0.03)], "ultramarine", STEEL, 0.4, (1.7, 0.7, 0.8))
    k.tube("seatstay", "frame", [(0.0, 0.345, 0, 0.015, 0.05), (0.15, 0.55, 0, 0.015, 0.04), (0.3, 0.74, 0, 0.015, 0.02)], "ultramarine", STEEL, 0.4, (1.7, 0.7, 0.8))
    k.tube("carrier-leg", "frame", [(0.0, 0.35, 0, 0.015, 0.072), (-0.055, 0.73, 0, 0.015, 0.072)], "neutral-tint", STEEL, 0.45, (1.7, 0.6, 1.55))
    k.tube("fork", "frame", [(0.886, 0.7, 0, 0.016, 0.05), (0.93, 0.565, 0, 0.016, 0.05), (0.995, 0.425, 0, 0.015, 0.05), (1.05, 0.34, 0, 0.015, 0.05)], "ultramarine", STEEL, 0.4, (1.7, 4.5, 1.45))
    k.tube("rear-fender", "frame", [(x, y, 0, 0.013, 0.03) for x, y in arc(0, 0.34, [(14, 0.364), (38, 0.366), (62, 0.368), (86, 0.366), (110, 0.364), (134, 0.367), (158, 0.366), (182, 0.365), (204, 0.363), (226, 0.365)])], "ultramarine-pale", STEEL, 0.75, (1.6, 0.4, 1.1))
    k.tube("front-fender", "frame", [(x, y, 0, 0.013, 0.03) for x, y in arc(1.05, 0.34, [(168, 0.364), (144, 0.366), (120, 0.367), (96, 0.365), (72, 0.368), (48, 0.365), (24, 0.366), (0, 0.366), (-20, 0.364), (-38, 0.366)])], "ultramarine-pale", STEEL, 0.75, (1.6, 4.6, 1.1))
    k.tube("carrier-rail", "frame", [(-0.115, 0.736, 0, 0.015, 0.07), (0.215, 0.735, 0, 0.015, 0.068)], "neutral-tint-pale", STEEL, 0.7, (2.1, 0.6, 1.6))
    k.tube("seat-tube", "frame", [(0.45, 0.3, 0, 0.017, 0.017), (0.385, 0.53, 0, 0.017, 0.017), (0.276, 0.87, 0, 0.015, 0.015)], "ultramarine", STEEL, 0.4, (2.3, 1.1, 1.5))
    k.tube("down-tube", "frame", [(0.46, 0.335, 0, 0.021, 0.021), (0.62, 0.43, 0, 0.021, 0.021), (0.872, 0.755, 0, 0.021, 0.021)], "ultramarine", STEEL, 0.4, (2.4, 4.2, 1.4))
    k.tube("head-tube", "frame", [(0.893, 0.7, 0, 0.022, 0.022), (0.847, 0.852, 0, 0.02, 0.02), (0.826, 0.94, 0, 0.016, 0.016), (0.868, 1.0, 0, 0.016, 0.016)], "ultramarine", STEEL, 0.4, (2.5, 4.4, 1.7))
    k.tube("handlebar", "frame", [(0.775, 0.99, -0.31, 0.016, 0.016), (0.85, 0.998, -0.1, 0.016, 0.016), (0.868, 1.0, 0, 0.016, 0.016), (0.85, 0.998, 0.1, 0.016, 0.016), (0.775, 0.99, 0.31, 0.016, 0.016)], "neutral-tint", STEEL, 0.45, (5.8, 5.3, 3.4))
    k.tube("saddle", "frame", [(0.165, 0.893, 0, 0.027, 0.078), (0.25, 0.897, 0, 0.03, 0.1), (0.42, 0.89, 0, 0.02, 0.03)], "burnt-sienna", SADDLE, 0.4, (2.8, 1.0, 2.4))
    k.tube("chain-guard", "frame", [(0.06, 0.4, -0.066, 0.036, 0.015), (0.54, 0.335, -0.066, 0.066, 0.015)], "ultramarine-pale", STEEL, 0.75, (3.0, 3.4, 1.25))
    k.dot("headlamp", "frame", (0.924, 0.716, 0), 0.03, "yellow-ochre", STEEL, 0.7, (2.7, 4.9, 1.8), line=True)
    for side, m, z in (("l", 1, (0.6, 3.5, 1.2)), ("r", -1, (6.0, 3.5, 1.2))):
        k.tube(f"crank-{side}", f"crank-{side}", [(0, 0, 0.078 * m, 0.015, 0.015), (0.17, 0, 0.078 * m, 0.015, 0.015)], "neutral-tint", STEEL, 0.45, z)
        k.tube(f"pedal-{side}", f"pedal-{side}", [(0, 0, 0.092 * m, 0.045, 0.015), (0, 0, 0.176 * m, 0.045, 0.015)], "neutral-tint", STEEL, 0.45, (z[0] + 0.1, z[1] + 0.1, z[2] + 0.1), tips=False)
    for wheel, radii, inner, spokes in (
        ("rear", [0.34, 0.337, 0.342, 0.338, 0.341, 0.336, 0.34, 0.338, 0.339, 0.337], [0.297, 0.294, 0.299, 0.295, 0.298, 0.293, 0.297, 0.299, 0.294, 0.296], [(32, 0.292), (118, 0.295)]),
        ("front", [0.338, 0.341, 0.336, 0.34, 0.337, 0.342, 0.338, 0.336, 0.339, 0.339], [0.296, 0.299, 0.294, 0.297, 0.298, 0.293, 0.297, 0.295, 0.299, 0.294], [(12, 0.294), (101, 0.292)]),
    ):
        bone = f"{wheel}-wheel"
        z = (1.8, 0.5 if wheel == "rear" else 4.7, 1.0)
        ox = s.bones[bone]["frame"]["o"][0]
        s.wash(E_, f"{wheel}-tyre", bone, [(x + ox, y + 0.34) for x, y in ring(0, 0, radii)], "neutral-tint", 0.45, z[0], holes=([(x + ox, y + 0.34) for x, y in ring(0, 0, inner, turn=14)],))
        k.disc(f"{wheel}-tyre", bone, (0, 0), -0.022, 0.022, (0.339, 0.339), "neutral-tint", RUBBER, 0.45, z, views=(F_, P_), solid=False)
        k.add(lathe(f"{wheel}-tyre", bone, RUBBER, "neutral-tint", [(-0.024, 0.318), (-0.013, 0.34), (0.013, 0.34), (0.024, 0.318), (0.013, 0.296), (-0.013, 0.296), (-0.024, 0.318)], [0, 0, 1], [0, 0, 0], tone=0.3))
        for i, (a, q) in enumerate(spokes):
            x, y = arc(0, 0, [(a, q)])[0]
            k.flat(f"{wheel}-spoke-{i}", bone, [(-x, -y, 0), (0.006, -0.004, 0), (x, y, 0)], "graphite", 0.35, 1.85, views=(E_,))
            k.add(stroke(f"{wheel}-spoke-{i}", bone, STEEL, "graphite", (-x, -y, 0.004 * i), (x, y, -0.004 * i), 0.004, 0.004, role="detail", tone=0.3))
        k.disc(f"{wheel}-hub", bone, (0, 0), -0.05, 0.05, (0.03, 0.03), "paper", STEEL, 0.95, (1.9, z[1] + 0.05, 1.05), role="detail")
    k.flat("rear-tyre-core", "frame", [(0.03, 0.014, 0), (0.17, 0.055, 0), (0.29, 0.17, 0), (0.33, 0.36, 0), (0.29, 0.25, 0), (0.2, 0.12, 0), (0.06, 0.045, 0)], "sepia", 0.25, 1.82, role="texture", filled=True, closed=True, views=(E_,))
    s.ground(E_, "ground-wash", "frame", [(-0.3, 0.004), (0.5, 0.012), (1.35, 0.01), (1.62, -0.006), (0.9, -0.026), (0.1, -0.024), (-0.34, -0.008)])
    s.ground(F_, "ground-wash", "frame", [(-0.12, 0.004), (0.1, 0.01), (0.42, -0.006), (0.15, -0.022), (-0.14, -0.012)])
    s.ground(P_, "ground-wash", "frame", [(-0.1, -0.06), (0.7, -0.1), (1.5, -0.04), (1.66, -0.12), (1.0, -0.25), (0.0, -0.2)])
    k.write(
        {
            "essence": text(
                "The same rider with a bigger brush: pale alizarin jacket with one stronger wash and one cool touch on the shadow side, grey legs with one spindle each on thigh and shank, sienna mittens, paper sneakers, ochre helmet, sepia ponytail; the bicycle is seven ultramarine strokes, two pale fender arcs and two neutral-tint rings, the rear one with a pooled sepia core.",
                "Dieselbe Fahrerin mit grösserem Pinsel: helle Alizarin-Jacke mit einer kräftigeren Lavierung und einem kühlen Tupfer auf der Schattenseite, graue Beine mit je einer Spindel auf Ober- und Unterschenkel, Siena-Fäustlinge, papierweisse Turnschuhe, Ockerhelm, Sepia-Pferdeschwanz; das Rad besteht aus sieben Ultramarinstrichen, zwei hellen Schutzblechbögen und zwei Neutraltinte-Ringen, der hintere mit gesammeltem Sepia-Kern.",
            ),
            "proportions": text(
                "Unchanged: wheelbase 1.05 m, wheels 0.68 m, saddle 0.90 m, bar 1.00 m high and 0.62 m wide, rider on the bone lengths of the rig. No stroke is thinner than 30 mm, so stays, fork and fenders are a little heavier than at 1:50.",
                "Unverändert: Radstand 1,05 m, Räder 0,68 m, Sattel 0,90 m, Lenker 1,00 m hoch und 0,62 m breit, Fahrerin auf den Knochenlängen des Rigs. Kein Strich ist dünner als 30 mm, Streben, Gabel und Schutzbleche sind daher etwas kräftiger als bei 1:50.",
            ),
            "simplified": text(
                "Soft bodies of three placed sections; the pairs of stays, the fork blades and the carrier legs are one stroke each, seat post and seat tube one stroke, stem and head tube one stroke, the chain guard swallows the chainring; the face is two sepia dots, the wheel two through spokes and a paper hub; one helmet vent and the zip are the only graphite on the rider.",
                "Weiche Körper aus drei gesetzten Schnitten; die Strebenpaare, die Gabelscheiden und die Trägerbeine sind je ein Strich, Sattelstütze und Sitzrohr ein Strich, Vorbau und Steuerrohr ein Strich, der Kettenschutz schluckt das Kettenblatt; das Gesicht besteht aus zwei Sepia-Punkten, das Rad aus zwei durchgehenden Speichen und einer Papiernabe; ein Helmschlitz und der Reissverschluss sind der einzige Graphit an der Fahrerin.",
            ),
            "omitted": text(
                "Second washes on arms, seat and helmet, collar, nose, mouth, sole touch, pocket and strap lines; grips, tail lamp, saddle shade, the front tyre core and everything already left out at 1:50.",
                "Zweitlavierungen an Armen, Gesäss und Helm, Kragen, Nase, Mund, Sohlentupfer, Taschen- und Riemenlinie; Griffe, Rücklicht, Sattelschatten, der Kern des Vorderreifens und alles, was schon bei 1:50 fehlt.",
            ),
        },
        {
            "essence": text(
                "The soft bodies of the 1:100 drawing: one stroke per limb segment, a proud spindle of full pigment on torso, thighs and shanks, a cool third body low on the jacket; the bicycle in merged strokes, tyres as soft rings.",
                "Die weichen Körper der Zeichnung 1:100: ein Strich je Gliedsegment, eine vorstehende Spindel vollen Pigments an Rumpf, Ober- und Unterschenkeln, ein kühler dritter Körper tief an der Jacke; das Rad in zusammengefassten Strichen, Reifen als weiche Ringe.",
            ),
            "proportions": text("As the drawing of this scale; strokes at least 30 mm thick, second washes proud by 20 to 40 mm.", "Wie die Zeichnung dieses Massstabs; Striche mindestens 30 mm stark, Zweitlavierungen stehen 20 bis 40 mm vor."),
            "simplified": text(
                "Stays, fork and carrier legs are single flat strokes on the centre plane, seat tube with post and head tube with stem one stroke each; two through spokes and a paper hub per wheel.",
                "Streben, Gabel und Trägerbeine sind einzelne flache Striche in der Mittelebene, Sitzrohr mit Stütze und Steuerrohr mit Vorbau je ein Strich; zwei durchgehende Speichen und eine Papiernabe je Rad.",
            ),
            "omitted": text("Collar, nose, mouth, sole, grips, chainring, tail lamp, the graphite strokes, the ground stroke.", "Kragen, Nase, Mund, Sohle, Griffe, Kettenblatt, Rücklicht, die Graphitstriche, der Bodenstrich."),
        },
        NOTES,
    )


def scale200():
    k = Kit(PATH, 200)
    s = k.s
    for side, m, leg, arm in (("l", 1, (1.0, 3.8, 2.2), (1.3, 5.0, 4.3)), ("r", -1, (6.4, 3.8, 2.2), (7.0, 5.0, 4.3))):
        k.soft(f"sneaker-{side}", f"toe-{side}", [(-0.17, 0.002, 0, 0.036, 0.04), (0.05, -0.01, 0, 0.026, 0.042)], "paper", SHOE, 0.95, (leg[0] - 0.2, leg[1] - 0.1, leg[2] - 0.2), flow=1)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.008, 0, 0.056, 0.05), (0.4, -0.002, 0, 0.04, 0.038)], "neutral-tint-pale", TROUSER, 0.75, leg, cap=(0.02, 0.01), flow=1)
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.0, 0.008, 0.008 * m, 0.088, 0.08), (0.404, 0.0, 0, 0.056, 0.052)], "neutral-tint-pale", TROUSER, 0.75, (leg[0] + 0.1, leg[1] + 0.2, leg[2] + 0.8), cap=(0.04, 0.02), flow=1)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.044, 0.043), (0.24, 0.004, 0, 0.036, 0.04), (0.35, 0.01, 0, 0.028, 0.036)], "alizarin-pale", SHELL, 0.8, (arm[0] + 0.1, arm[1] + 0.1, arm[2] - 0.6), cap=(0.015, 0.012), flow=1)
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.052, 0.052), (0.3188, 0, 0, 0.044, 0.044)], "alizarin-pale", SHELL, 0.8, (arm[0] + 0.2, arm[1], arm[2]), cap=(0.03, 0.015), flow=1)
    k.soft("thigh-shade-r", "thigh-r", [(0.06, -0.012, 0.012, 0.03, 0.03), (0.34, -0.01, 0.008, 0.03, 0.03)], "neutral-tint", TROUSER, 0.45, (6.55, 4.05, 3.05), line=False, views=(E_, F_), proud=(-0.03, 0.008), flow=1)
    k.soft("shank-shade-r", "shank-r", [(0.05, -0.002, 0.008, 0.03, 0.028), (0.34, 0.002, 0.004, 0.03, 0.03)], "neutral-tint", TROUSER, 0.45, (6.45, 3.85, 2.25), line=False, views=(E_, F_), proud=(0.024, 0.006), flow=1)
    k.soft("jacket", "torso", [(-0.19, 0.01, 0, 0.094, 0.152), (0.08, -0.004, 0, 0.1, 0.152), (0.32, -0.002, 0, 0.11, 0.182), (0.45, 0.01, 0, 0.07, 0.14)], "alizarin-pale", SHELL, 0.8, (4.2, 2.5, 4.0), cap=(0.03, 0.03), flow=1)
    k.soft("jacket-shade", "torso", [(-0.1, -0.03, 0.05, 0.04, 0.06), (0.12, -0.032, 0.054, 0.052, 0.09), (0.34, -0.03, 0.054, 0.036, 0.07)], "alizarin", SHELL, 0.5, (4.3, 2.6, 4.1), line=False, flip_plan=True, proud=(-0.04, 0.01), flow=1)
    k.soft("neck", "neck", [(-0.01, 0, 0, 0.047, 0.047), (0.1, 0, 0, 0.044, 0.044)], "burnt-sienna-pale", SKIN, 0.82, (4.4, 2.8, 4.4), cap=(0.01, 0.008), flow=0)
    k.soft("hair-tail", "neck", [(-0.03, 0.066, 0, 0.03, 0.03), (0.12, 0.1, 0, 0.032, 0.032)], "sepia", HAIR, 0.3, (4.6, 1.2, 4.6), flow=0)
    k.soft("head", "head", [(-0.05, -0.012, 0, 0.056, 0.05), (0.03, -0.004, 0, 0.094, 0.073), (0.12, 0.006, 0, 0.082, 0.068)], "burnt-sienna-pale", SKIN, 0.82, (5.0, 3.2, 5.0), cap=(0.02, 0.02), flow=1)
    k.soft("helmet", "head", [(0.06, 0.02, 0, 0.125, 0.1), (0.11, 0.018, 0, 0.132, 0.105), (0.17, 0.014, 0, 0.08, 0.066)], "yellow-ochre-pale", HELMET, 0.85, (5.5, 3.6, 5.5), cap=(0.01, 0.018), flow=1)

    k.tube("chainstay", "frame", [(0.0, 0.34, 0, 0.03, 0.04), (0.44, 0.3, 0, 0.03, 0.03)], "ultramarine", STEEL, 0.4, (1.7, 0.7, 0.8))
    k.tube("carrier", "frame", [(-0.115, 0.736, 0, 0.03, 0.07), (0.215, 0.735, 0, 0.03, 0.068)], "neutral-tint-pale", STEEL, 0.7, (2.1, 0.6, 1.6))
    k.tube("seat-tube", "frame", [(0.45, 0.3, 0, 0.03, 0.03), (0.38, 0.54, 0, 0.03, 0.03), (0.28, 0.86, 0, 0.03, 0.03)], "ultramarine", STEEL, 0.4, (2.3, 1.1, 1.5))
    k.tube("down-tube", "frame", [(0.46, 0.335, 0, 0.03, 0.03), (0.63, 0.44, 0, 0.03, 0.03), (0.872, 0.755, 0, 0.03, 0.03)], "ultramarine", STEEL, 0.4, (2.4, 4.2, 1.4))
    k.tube("fork", "frame", [(0.868, 0.99, 0, 0.03, 0.03), (0.84, 0.88, 0, 0.03, 0.03), (0.893, 0.7, 0, 0.03, 0.04), (0.96, 0.5, 0, 0.03, 0.04), (1.05, 0.34, 0, 0.03, 0.04)], "ultramarine", STEEL, 0.4, (2.5, 4.5, 1.45))
    k.tube("handlebar", "frame", [(0.775, 0.99, -0.3, 0.03, 0.03), (0.868, 1.0, 0, 0.03, 0.03), (0.775, 0.99, 0.3, 0.03, 0.03)], "neutral-tint", STEEL, 0.45, (5.8, 5.3, 3.4))
    k.tube("saddle", "frame", [(0.165, 0.893, 0, 0.03, 0.08), (0.42, 0.89, 0, 0.03, 0.04)], "burnt-sienna", SADDLE, 0.4, (2.8, 1.0, 2.4))
    k.dot("headlamp", "frame", (0.93, 0.716, 0), 0.032, "yellow-ochre", STEEL, 0.7, (2.7, 4.9, 1.8), line=True)
    for side, m, z in (("l", 1, (0.7, 3.6, 1.3)), ("r", -1, (6.1, 3.6, 1.3))):
        k.tube(f"pedal-{side}", f"pedal-{side}", [(0, 0, 0.09 * m, 0.05, 0.03), (0, 0, 0.176 * m, 0.05, 0.03)], "neutral-tint", STEEL, 0.45, z, tips=False)
    for wheel, radii, inner, spoke in (
        ("rear", [0.341, 0.337, 0.343, 0.339, 0.342, 0.338, 0.339], [0.276, 0.272, 0.278, 0.274, 0.277, 0.273, 0.275], (40, 0.27)),
        ("front", [0.339, 0.343, 0.338, 0.341, 0.337, 0.34, 0.34], [0.274, 0.278, 0.273, 0.276, 0.272, 0.277, 0.275], (108, 0.271)),
    ):
        bone = f"{wheel}-wheel"
        z = (1.8, 0.5 if wheel == "rear" else 4.7, 1.0)
        ox = s.bones[bone]["frame"]["o"][0]
        s.wash(E_, f"{wheel}-tyre", bone, [(x + ox, y + 0.34) for x, y in ring(0, 0, radii)], "neutral-tint", 0.45, z[0], holes=([(x + ox, y + 0.34) for x, y in ring(0, 0, inner, turn=20)],))
        k.disc(f"{wheel}-tyre", bone, (0, 0), -0.03, 0.03, (0.34, 0.34), "neutral-tint", RUBBER, 0.45, z, views=(F_, P_), solid=False)
        k.add(lathe(f"{wheel}-tyre", bone, RUBBER, "neutral-tint", [(-0.032, 0.308), (-0.016, 0.34), (0.016, 0.34), (0.032, 0.308), (0.016, 0.276), (-0.016, 0.276), (-0.032, 0.308)], [0, 0, 1], [0, 0, 0], tone=0.3))
        x, y = arc(0, 0, [spoke])[0]
        k.flat(f"{wheel}-spoke", bone, [(-x, -y, 0), (0.008, -0.006, 0), (x, y, 0)], "graphite", 0.35, 1.85, views=(E_,))
        k.add(stroke(f"{wheel}-spoke", bone, STEEL, "graphite", (-x, -y, 0), (x, y, 0), 0.006, 0.006, role="detail", tone=0.3))
    s.ground(E_, "ground-wash", "frame", [(-0.3, 0.004), (0.5, 0.014), (1.4, 0.008), (1.62, -0.008), (0.6, -0.03), (-0.34, -0.01)])
    s.ground(F_, "ground-wash", "frame", [(-0.12, 0.004), (0.1, 0.012), (0.42, -0.006), (0.15, -0.024), (-0.14, -0.012)])
    s.ground(P_, "ground-wash", "frame", [(-0.1, -0.06), (0.7, -0.1), (1.6, -0.06), (1.2, -0.25), (0.0, -0.2)])
    k.write(
        {
            "essence": text(
                "A rider in a few wet touches: an alizarin torso with one stronger wash down its front, an arm stroke in two parts, grey legs with one loose dark touch down the near one, a pale head under an ochre helmet with a sepia touch of hair; the bicycle is four ultramarine strokes between two neutral-tint rings, a sienna saddle and an ochre dot for the lamp.",
                "Eine Fahrerin in wenigen nassen Tupfern: ein Alizarin-Rumpf mit einer kräftigeren Lavierung an der Vorderseite, ein Armstrich in zwei Teilen, graue Beine mit einem lockeren dunklen Tupfer am nahen, ein heller Kopf unter einem Ockerhelm mit einem Sepia-Tupfer Haar; das Rad besteht aus vier Ultramarinstrichen zwischen zwei Neutraltinte-Ringen, einem Siena-Sattel und einem Ockerpunkt für die Lampe.",
            ),
            "proportions": text(
                "Wheelbase, wheel size, saddle and bar heights as measured; every stroke of the bicycle is 60 mm thick (0.3 mm on paper), the tyres 65 mm, so the machine is heavier than built while the rider keeps the bone lengths of the rig.",
                "Radstand, Radgrösse, Sattel- und Lenkerhöhe wie gemessen; jeder Strich des Rads ist 60 mm stark (0,3 mm auf dem Papier), die Reifen 65 mm, das Rad ist also kräftiger als gebaut, während die Fahrerin die Knochenlängen des Rigs behält.",
            ),
            "simplified": text(
                "Soft bodies of two placed sections; the hand is part of the forearm, the seat part of thighs and jacket hem; fork, head tube and stem are one stroke, the stays one, the carrier one; one graphite spoke per wheel.",
                "Weiche Körper aus zwei gesetzten Schnitten; die Hand ist Teil des Unterarms, das Gesäss Teil der Oberschenkel und des Jackensaums; Gabel, Steuerrohr und Vorbau sind ein Strich, die Streben einer, der Träger einer; eine Graphitspeiche je Rad.",
            ),
            "omitted": text(
                "Face, gloves, seat, the cool glaze, second washes on the far leg; fenders, seat stays, carrier legs, cranks, chain guard, hubs, tyre cores.",
                "Gesicht, Handschuhe, Gesäss, die kühle Lasur, Zweitlavierungen am fernen Bein; Schutzbleche, Sitzstreben, Trägerbeine, Kurbeln, Kettenschutz, Naben, Reifenkerne.",
            ),
        },
        {
            "essence": text(
                "One soft body per mass: torso, two arm parts and two leg parts a side so elbows and knees bend, head, helmet, hair touch; one proud second wash down the torso and one down the near leg; the bicycle as four thick strokes and two soft rings.",
                "Ein weicher Körper je Masse: Rumpf, zwei Armteile und zwei Beinteile je Seite, damit Ellbogen und Knie sich beugen, Kopf, Helm, Haartupfer; eine vorstehende Zweitlavierung am Rumpf und eine am nahen Bein; das Rad als vier kräftige Striche und zwei weiche Ringe.",
            ),
            "proportions": text("As the drawing of this scale; strokes 60 mm, second washes proud by 25 to 40 mm.", "Wie die Zeichnung dieses Massstabs; Striche 60 mm, Zweitlavierungen stehen 25 bis 40 mm vor."),
            "simplified": text("Hands merged into the forearms, seat into thighs and hem; frame, fork, bar, carrier and stays are one stroke each; one spoke per wheel.", "Hände in den Unterarmen, Gesäss in Oberschenkeln und Saum aufgegangen; Rahmen, Gabel, Lenker, Träger und Streben sind je ein Strich; eine Speiche je Rad."),
            "omitted": text("Face, fenders, cranks, chain guard, hubs, the ground stroke.", "Gesicht, Schutzbleche, Kurbeln, Kettenschutz, Naben, der Bodenstrich."),
        },
        NOTES,
    )


def scale500():
    k = Kit(PATH, 500)
    s = k.s
    for side, m, z in (("l", 1, (1.0, 3.8, 2.2)), ("r", -1, (6.4, 3.8, 2.2))):
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.006, 0, 0.075, 0.075), (0.45, 0.004, 0, 0.075, 0.075)], "neutral-tint-pale", TROUSER, 0.75, z, cap=(0.03, 0.04), flow=0)
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.0, 0.006, 0.004 * m, 0.086, 0.08), (0.404, 0.0, 0, 0.075, 0.075)], "neutral-tint-pale", TROUSER, 0.75, (z[0] + 0.1, z[1] + 0.2, z[2] + 0.8), cap=(0.04, 0.03), flow=0)
    k.soft("torso", "torso", [(-0.22, 0.012, 0, 0.095, 0.15), (0.1, -0.002, 0, 0.105, 0.165), (0.4, 0.004, 0, 0.1, 0.178), (0.5, -0.012, 0, 0.055, 0.075)], "alizarin-pale", SHELL, 0.8, (4.2, 2.5, 4.0), cap=(0.04, 0.02), flow=1)
    for side, layer in (("l", 1.3), ("r", 7.0)):
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, .058, .056), (.315, -.003, 0, .046, .044)], "alizarin-pale", SHELL, .8, (layer, 5, 4.3), cap=(.022, .017), flow=1)
        k.soft(f"cuff-{side}", f"forearm-{side}", [(0, 0, 0, .049, .045), (.248, .004, 0, .036, .039)], "alizarin-pale", SHELL, .8, (layer+.1, 5.1, 4.4), cap=(.012, .008), flow=1)
        k.soft(f"glove-{side}", f"hand-{side}", [(-.002, 0, 0, .03, .033), (.077, .006, 0, .033, .041), (.147, .012, 0, .021, .03)], "burnt-sienna", GLOVE, .46, (layer+.2, 5.4, 4.5), cap=(.006, .012), flow=1)
    k.soft("drop", "torso", [(-0.16, -0.03, 0.04, 0.06, 0.09), (0.12, -0.03, 0.05, 0.07, 0.1)], "alizarin", SHELL, 0.5, (4.3, 2.6, 4.1), line=False, flip_plan=True, proud=(-0.06, 0.02), flow=0)
    k.soft("head", "head", [(-0.04, -0.01, 0, 0.076, 0.075), (0.11, 0.006, 0, 0.086, 0.075)], "burnt-sienna-pale", SKIN, 0.82, (5.0, 3.2, 5.0), flow=0)
    k.soft("helmet", "head", [(0.07, 0.02, 0, 0.122, 0.102), (0.16, 0.014, 0, 0.09, 0.08)], "yellow-ochre-pale", HELMET, 0.85, (5.5, 3.6, 5.5), cap=(0.02, 0.03), flow=0)

    k.tube("frame", "frame", [(0.0, 0.34, 0, 0.065, 0.065), (0.45, 0.31, 0, 0.065, 0.065), (0.66, 0.5, 0, 0.065, 0.065), (0.87, 0.78, 0, 0.065, 0.065), (0.85, 0.97, 0, 0.065, 0.065)], "ultramarine", STEEL, 0.4, (2.4, 4.2, 1.4))
    k.tube("handlebar", "frame", [(0.779, 0.991, -0.307, 0.031, 0.031), (0.866, 1.0, 0, 0.034, 0.034), (0.779, 0.991, 0.307, 0.031, 0.031)], "neutral-tint", STEEL, 0.45, (5.8, 5.3, 3.4))
    k.tube("seat-tube", "frame", [(0.45, 0.31, 0, 0.065, 0.065), (0.28, 0.87, 0, 0.065, 0.08)], "ultramarine", STEEL, 0.4, (2.3, 1.1, 1.5))
    k.tube("fork", "frame", [(0.88, 0.75, 0, 0.065, 0.065), (1.05, 0.34, 0, 0.065, 0.065)], "ultramarine", STEEL, 0.4, (2.5, 4.5, 1.45))
    for wheel, radii, inner in (("rear", [0.344, 0.338, 0.346, 0.341, 0.34, 0.338], [0.19, 0.184, 0.194, 0.188, 0.193, 0.186]), ("front", [0.341, 0.345, 0.338, 0.344, 0.339, 0.34], [0.188, 0.194, 0.185, 0.192, 0.187, 0.193])):
        bone = f"{wheel}-wheel"
        z = (1.8, 0.5 if wheel == "rear" else 4.7, 1.0)
        ox = s.bones[bone]["frame"]["o"][0]
        s.wash(E_, f"{wheel}-tyre", bone, [(x + ox, y + 0.34) for x, y in ring(0, 0, radii)], "neutral-tint", 0.45, z[0], holes=([(x + ox, y + 0.34) for x, y in ring(0, 0, inner, turn=25)],))
        k.disc(f"{wheel}-tyre", bone, (0, 0), -0.04, 0.04, (0.34, 0.34), "neutral-tint", RUBBER, 0.45, z, views=(F_, P_), solid=False)
        k.add(lathe(f"{wheel}-tyre", bone, RUBBER, "neutral-tint", [(-0.04, 0.265), (-0.02, 0.34), (0.02, 0.34), (0.04, 0.265), (0.02, 0.19), (-0.02, 0.19), (-0.04, 0.265)], [0, 0, 1], [0, 0, 0], tone=0.3))
    s.ground(E_, "ground-wash", "frame", [(-0.3, 0.006), (0.5, 0.016), (1.3, 0.012), (1.62, -0.008), (1.0, -0.034), (0.1, -0.03), (-0.34, -0.012)])
    s.ground(F_, "ground-wash", "frame", [(-0.14, 0.006), (0.15, 0.016), (0.44, -0.008), (0.1, -0.034)])
    s.ground(P_, "ground-wash", "frame", [(-0.1, -0.08), (0.8, -0.12), (1.6, -0.08), (1.0, -0.3), (0.0, -0.24)])
    k.write(
        {
            "essence": text(
                "A blot on two rings: a pale alizarin torso wash that runs out into the arms, one drop of full alizarin low on its front, grey leg strokes, a pale head dot under an ochre touch; the bicycle is one bent ultramarine brush line with a seat stroke and a fork stroke between two neutral-tint rings, on a blue dash.",
                "Ein Klecks auf zwei Ringen: eine helle Alizarin-Rumpflavierung, die in die Arme ausläuft, ein Tropfen volles Alizarin tief an ihrer Vorderseite, graue Beinstriche, ein heller Kopfpunkt unter einem Ockertupfer; das Rad ist ein geknickter ultramariner Pinselstrich mit Sitz- und Gabelstrich zwischen zwei Neutraltinte-Ringen, auf einem blauen Strich.",
            ),
            "proportions": text(
                "Length 1.76 m, height 1.79 m, 0.60 m across the hands; wheels 0.70 m. No touch is thinner than 130 to 150 mm (0.3 mm on paper), so legs, frame and tyres are far heavier than built.",
                "Länge 1,76 m, Höhe 1,79 m, 0,60 m über die Hände; Räder 0,70 m. Kein Tupfer ist dünner als 130 bis 150 mm (0,3 mm auf dem Papier), Beine, Rahmen und Reifen sind daher viel kräftiger als gebaut.",
            ),
            "simplified": text(
                "Sleeves, forearms and gloves follow each joint to the bar; thigh and shank stay two strokes a side so the legs still pedal, the foot is the end of the shank; the frame is three strokes, each wheel a thick freehand ring of six radii.",
                "Ärmel, Unterarme und Handschuhe folgen ihren Gelenken bis zum Lenker; Ober- und Unterschenkel bleiben zwei Striche je Seite, damit die Beine weiter treten, der Fuss ist das Ende des Unterschenkels; der Rahmen besteht aus drei Strichen, jedes Rad aus einem dicken freihändigen Ring aus sechs Radien.",
            ),
            "omitted": text(
                "Neck, hair, face, fingers, feet, every graphite stroke and paper light; saddle, carrier, lamp, pedals, spokes.",
                "Hals, Haar, Gesicht, Finger, Füsse, jeder Graphitstrich und jedes Papierlicht; Sattel, Träger, Lampe, Pedale, Speichen.",
            ),
        },
        {
            "essence": text(
                "The blot as bodies: a soft torso with a jointed sleeves and gloves reaching the bar, a proud drop on its front, two strokes per leg, a head and a helmet cap; three thick strokes and two fat rings for the bicycle.",
                "Der Klecks als Körper: ein weicher Rumpf mit beweglichen Ärmeln und Handschuhen bis zum Lenker, ein vorstehender Tropfen an seiner Vorderseite, zwei Striche je Bein, Kopf und Helmkappe; drei kräftige Striche und zwei dicke Ringe für das Rad.",
            ),
            "proportions": text("As the drawing of this scale; strokes 130 to 150 mm, the drop proud by 60 mm.", "Wie die Zeichnung dieses Massstabs; Striche 130 bis 150 mm, der Tropfen steht 60 mm vor."),
            "simplified": text("Three brushstrokes per side follow shoulder, elbow and wrist; frame, seat and fork are one stroke each.", "Drei Pinselstriche je Seite folgen Schulter, Ellbogen und Handgelenk; Rahmen, Sitz und Gabel sind je ein Strich."),
            "omitted": text("Neck, hair, fingers, feet, saddle, carrier, lamp, pedals, spokes, the ground stroke.", "Hals, Haar, Finger, Füsse, Sattel, Träger, Lampe, Pedale, Speichen, der Bodenstrich."),
        },
        NOTES,
    )


SCALES = {"50": scale50, "100": scale100, "200": scale200, "500": scale500}
for name in sys.argv[1:] or SCALES:
    SCALES[name]()
