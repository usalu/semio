"""🛴️ The child on a kick scooter in aquarell, drawn and modelled by hand at 1:50, 1:100, 1:200 and 1:500: a sap-green zip jacket and ultramarine leggings, an alizarin helmet over a blond ponytail, a yellow-ochre backpack, paper sneakers, on a scooter of neutral-tint brush lines with sepia wheels.

Usage: python3 🧰️aquarell/child-on-kick-scooter.py (after `<bun> 🧰️aquarell/frames.ts 👤️humans/child-on-kick-scooter` and `<bun> 🧰️aquarell/pose-b.ts child-on-kick-scooter`)
"""
import os
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "humans-board.py"), encoding="utf-8").read())

f = Figure("👤️humans/child-on-kick-scooter")
SKIN, HAIR, EPS, JACKET, KNIT, SHOE, PACK, DECK, STEM, GRIP, WHEEL = "skin-child", "hair-blond", "helmet-eps", "zip-jacket", "leggings-knit", "sneaker-textile", "nylon-backpack", "alu-deck", "alu-stem", "rubber-grip", "pu-wheel"
GREEN, GREEN_DEEP, BLUE, BLUE_DEEP, RED, RED_DEEP, OCHRE, OCHRE_DEEP, FLESH, GREY, GREY_DEEP, SEPIA = "sap-green-pale", "sap-green", "ultramarine-pale", "ultramarine", "alizarin-pale", "alizarin", "yellow-ochre-pale", "yellow-ochre", "burnt-sienna-pale", "neutral-tint-pale", "neutral-tint", "sepia"
SIDES = (("l", 1), ("r", -1))

# ── 1:50 ──────────────────────────────────────────────────────────────────────
f.soft("50", "seat", "pelvis", KNIT, BLUE, [(-0.075, 0.005, 0, 0.07, 0.1), (0, 0.005, 0, 0.078, 0.108), (0.05, 0.004, 0, 0.074, 0.104)], cap=(0.02, 0.014))
for side, m in SIDES:
    f.soft("50", f"thigh-{side}", f"thigh-{side}", KNIT, BLUE, [(0, -0.004, 0.003 * m, 0.066, 0.055), (0.12, -0.004, 0.003 * m, 0.062, 0.052), (0.24, -0.002, 0, 0.05, 0.045), (0.305, -0.002, 0, 0.044, 0.04)], cap=(0.016, 0.016))
    f.soft("50", f"thigh-shade-{side}", f"thigh-{side}", KNIT, BLUE_DEEP, [(0.03, 0.026, 0.012, 0.016, 0.014), (0.11, 0.032, 0.014, 0.034, 0.028), (0.22, 0.026, 0.012, 0.026, 0.022), (0.29, 0.018, 0.01, 0.014, 0.012)], role="texture")
    f.soft("50", f"shank-{side}", f"shank-{side}", KNIT, BLUE, [(0, -0.002, 0, 0.044, 0.042), (0.1, -0.004, 0, 0.046, 0.042), (0.22, 0, 0, 0.036, 0.034), (0.285, 0.002, 0, 0.032, 0.03)], cap=(0.016, 0.006))
    f.soft("50", f"shank-shade-{side}", f"shank-{side}", KNIT, BLUE_DEEP, [(0.03, 0.016, 0.01, 0.011, 0.01), (0.1, 0.02, 0.012, 0.025, 0.022), (0.2, 0.016, 0.01, 0.018, 0.016), (0.27, 0.012, 0.008, 0.01, 0.009)], role="texture")
    f.soft("50", f"sneaker-{side}", f"toe-{side}", SHOE, "paper", [(-0.145, 0.034, 0, 0.028, 0.034), (-0.09, 0.04, 0, 0.036, 0.038), (-0.02, 0.032, 0, 0.03, 0.04), (0.04, 0.024, 0, 0.022, 0.038)], cap=(0.012, 0.014))
    f.soft("50", f"sole-{side}", f"toe-{side}", SHOE, GREY, [(-0.145, 0.013, 0, 0.012, 0.034), (-0.05, 0.013, 0, 0.012, 0.042), (0.04, 0.011, 0, 0.011, 0.038)], role="texture")
    f.soft("50", f"sleeve-{side}", f"arm-{side}", JACKET, GREEN, [(-0.01, 0, 0, 0.046, 0.045), (0.1, 0.002, 0, 0.044, 0.042), (0.229, 0, 0, 0.038, 0.037)], cap=(0.025, 0.012))
    f.soft("50", f"sleeve-shade-{side}", f"arm-{side}", JACKET, GREEN_DEEP, [(0.02, 0.02, 0.012, 0.012, 0.012), (0.1, 0.024, 0.014, 0.024, 0.022), (0.21, 0.018, 0.01, 0.012, 0.012)], role="texture")
    f.soft("50", f"forearm-{side}", f"forearm-{side}", JACKET, GREEN, [(0, 0, 0, 0.038, 0.037), (0.09, 0.002, 0, 0.036, 0.034), (0.175, 0.002, 0, 0.03, 0.029)], cap=(0.012, 0.008))
    f.soft("50", f"forearm-shade-{side}", f"forearm-{side}", JACKET, GREEN_DEEP, [(0.02, 0.016, 0.01, 0.01, 0.01), (0.08, 0.02, 0.01, 0.02, 0.018), (0.16, 0.014, 0.008, 0.01, 0.01)], role="texture")
    f.soft("50", f"hand-{side}", f"hand-{side}", SKIN, FLESH, [(0, 0, 0, 0.024, 0.02), (0.04, 0.004, 0, 0.032, 0.02), (0.085, 0.008, 0, 0.022, 0.016)], cap=(0.004, 0.012))
f.soft("50", "jacket", "torso", JACKET, GREEN, [(-0.07, -0.002, 0, 0.086, 0.12), (0.02, -0.004, 0, 0.088, 0.124), (0.12, -0.006, 0, 0.086, 0.118), (0.22, -0.006, 0, 0.09, 0.122), (0.3, -0.002, 0, 0.082, 0.124), (0.345, 0.004, 0, 0.06, 0.1)], cap=(0.014, 0.02))
f.soft("50", "jacket-shade", "torso", JACKET, GREEN_DEEP, [(-0.04, -0.05, 0.05, 0.03, 0.04), (0.06, -0.056, 0.056, 0.046, 0.06), (0.2, -0.056, 0.058, 0.046, 0.062), (0.3, -0.046, 0.05, 0.026, 0.04)], role="texture", on="jacket")
f.pencil("50", "zip", "torso", JACKET, [(0.3, -0.09, 0.0), (0.15, -0.097, 0.003), (-0.03, -0.094, 0.0)], on="jacket")
for side, m in SIDES:
    f.pencil("50", f"pack-strap-{side}", "torso", PACK, [(0.33, -0.03, 0.07 * m), (0.3, -0.086, 0.084 * m), (0.14, -0.094, 0.09 * m)], on="jacket", r=0.004)
f.soft("50", "backpack", "torso", PACK, OCHRE, [(0.03, 0.13, 0, 0.05, 0.108, 3), (0.12, 0.136, 0, 0.06, 0.118, 3), (0.24, 0.134, 0, 0.058, 0.116, 3), (0.325, 0.126, 0, 0.044, 0.1, 3)], cap=(0.012, 0.014))
f.soft("50", "backpack-shade", "torso", PACK, OCHRE_DEEP, [(0.04, 0.152, 0.03, 0.04, 0.066), (0.12, 0.16, 0.036, 0.05, 0.08), (0.22, 0.152, 0.03, 0.036, 0.06)], role="texture", on="backpack")
f.soft("50", "backpack-pocket", "torso", PACK, OCHRE, [(0.05, 0.196, 0, 0.022, 0.074, 3), (0.11, 0.202, 0, 0.026, 0.082, 3), (0.185, 0.196, 0, 0.02, 0.074, 3)], on="backpack")
f.soft("50", "neck", "neck", SKIN, FLESH, [(-0.01, -0.01, 0, 0.042, 0.042), (0.1, -0.012, 0, 0.04, 0.04)], cap=(0.008, 0.006))
f.soft("50", "head", "head", SKIN, FLESH, [(-0.062, -0.01, 0, 0.04, 0.04), (-0.03, -0.008, 0, 0.07, 0.058), (0.02, -0.005, 0, 0.09, 0.069), (0.07, -0.004, 0, 0.092, 0.07), (0.105, -0.002, 0, 0.08, 0.064)], cap=(0.016, 0.012))
f.soft("50", "hair-nape", "head", HAIR, OCHRE_DEEP, [(-0.012, 0.052, 0, 0.04, 0.062), (0.04, 0.052, 0, 0.046, 0.07)], role="texture", cap=(0.012, 0.01), views=("elevation", "plan"))
f.soft("50", "ponytail", "head", HAIR, OCHRE_DEEP, [(0.03, 0.1, 0, 0.02, 0.02), (-0.03, 0.112, 0, 0.028, 0.022), (-0.09, 0.11, 0, 0.024, 0.02), (-0.135, 0.102, 0, 0.012, 0.012)])
f.soft("50", "helmet", "head", EPS, RED, [(0.036, 0.0, 0, 0.112, 0.094), (0.07, 0.0, 0, 0.117, 0.097), (0.11, 0.002, 0, 0.104, 0.088), (0.14, 0.004, 0, 0.07, 0.06)], cap=(0.008, 0.012))
f.soft("50", "helmet-shade", "head", EPS, RED_DEEP, [(0.048, -0.056, 0.04, 0.05, 0.04), (0.09, -0.056, 0.044, 0.056, 0.046), (0.13, -0.04, 0.034, 0.03, 0.028)], role="texture", on="helmet")
f.pencil("50", "helmet-vent-l", "head", EPS, [(0.11, -0.085, 0.03), (0.142, -0.03, 0.032), (0.146, 0.03, 0.03)], on="helmet")
f.pencil("50", "helmet-vent-r", "head", EPS, [(0.11, -0.085, -0.03), (0.142, -0.03, -0.032), (0.146, 0.03, -0.03)], on="helmet")
f.blob("50", "nose", "head", SKIN, FLESH, (-0.004, -0.094, 0), (0.016, 0.014, 0.01), on="head")
for side, m in SIDES:
    f.blob("50", f"eye-{side}", "head", SKIN, SEPIA, (0.016, -0.086, 0.028 * m), (0.007, 0.007, 0.008), role="texture", on="head")
f.pencil("50", "mouth", "head", SKIN, [(-0.036, -0.084, -0.012), (-0.039, -0.086, 0.0), (-0.036, -0.084, 0.012)], on="head", r=0.0025)
f.soft("50", "deck", "frame", DECK, GREY, [(0.09, 0.071, 0, 0.014, 0.056, 4), (0.25, 0.071, 0, 0.015, 0.06, 4), (0.41, 0.072, 0, 0.014, 0.05, 4)], cap=(0.01, 0.01))
f.soft("50", "griptape", "frame", DECK, SEPIA, [(0.1, 0.087, 0, 0.004, 0.048, 4), (0.4, 0.087, 0, 0.004, 0.046, 4)], role="texture", cap=(0.004, 0.004), on="deck")
f.soft("50", "fender", "frame", DECK, GREY, [(0.1, 0.085, 0, 0.008, 0.02), (0.02, 0.142, 0, 0.008, 0.022), (-0.055, 0.152, 0, 0.006, 0.02)], rot=None)
f.soft("50", "neck-arm", "frame", STEM, GREY_DEEP, [(0.4, 0.08, 0, 0.012, 0.018), (0.48, 0.15, 0, 0.012, 0.018), (0.535, 0.22, 0, 0.012, 0.018)], rot=None, role="texture")
f.soft("50", "fork", "frame", STEM, GREY_DEEP, [(0.538, 0.2, 0, 0.01, 0.026), (0.56, 0.075, 0, 0.01, 0.026)], rot=None, role="texture")
f.soft("50", "stem", "frame", STEM, GREY_DEEP, [(0.538, 0.18, 0, 0.016, 0.016), (0.5, 0.4, 0, 0.016, 0.016), (0.468, 0.6, 0, 0.015, 0.015), (0.436, 0.78, 0, 0.014, 0.014)], rot=None, role="texture")
f.blob("50", "clamp", "frame", STEM, GREY_DEEP, (0.48, 0.53, 0), (0.022, 0.022, 0.022), role="texture")
f.soft("50", "handlebar", "frame", STEM, GREY_DEEP, [(0.436, 0.78, -0.168, 0.012, 0.012), (0.436, 0.782, 0, 0.012, 0.012), (0.436, 0.78, 0.168, 0.012, 0.012)], rot=SIDE, role="texture")
for side, m in SIDES:
    f.soft("50", f"grip-{side}", "frame", GRIP, SEPIA, [(0.436, 0.78, 0.07 * m, 0.018, 0.018), (0.436, 0.78, 0.166 * m, 0.018, 0.018)], rot=SIDE, role="texture", cap=(0.004, 0.006))
for wheel in ("rear", "front"):
    f.soft("50", f"wheel-{wheel}", f"wheel-{wheel}", WHEEL, SEPIA, [(0, 0, -0.012, 0.07, 0.07), (0, 0, 0.012, 0.07, 0.07)], rot=SIDE, cap=(0.004, 0.004))
    f.blob("50", f"hub-{wheel}", f"wheel-{wheel}", WHEEL, GREY, (0, 0, 0), (0.024, 0.024, 0.019), role="texture")

# ── 1:100 ─────────────────────────────────────────────────────────────────────
f.soft("100", "seat", "pelvis", KNIT, BLUE, [(-0.075, 0.005, 0, 0.07, 0.1), (0.05, 0.004, 0, 0.076, 0.106)], cap=(0.02, 0.014))
for side, m in SIDES:
    f.soft("100", f"thigh-{side}", f"thigh-{side}", KNIT, BLUE, [(0, -0.004, 0.003 * m, 0.066, 0.055), (0.15, -0.004, 0.002 * m, 0.06, 0.05), (0.305, -0.002, 0, 0.044, 0.04)], cap=(0.016, 0.016))
    f.soft("100", f"thigh-shade-{side}", f"thigh-{side}", KNIT, BLUE_DEEP, [(0.03, 0.028, 0.012, 0.018, 0.016), (0.13, 0.034, 0.014, 0.034, 0.03), (0.28, 0.02, 0.01, 0.016, 0.014)], role="texture")
    f.soft("100", f"shank-{side}", f"shank-{side}", KNIT, BLUE, [(0, -0.002, 0, 0.044, 0.042), (0.1, -0.004, 0, 0.046, 0.042), (0.285, 0.002, 0, 0.032, 0.03)], cap=(0.016, 0.006))
    f.soft("100", f"sneaker-{side}", f"toe-{side}", SHOE, "paper", [(-0.142, 0.036, 0, 0.032, 0.036), (-0.06, 0.038, 0, 0.036, 0.04), (0.04, 0.026, 0, 0.024, 0.038)], cap=(0.012, 0.014))
    f.soft("100", f"sleeve-{side}", f"arm-{side}", JACKET, GREEN, [(-0.01, 0, 0, 0.046, 0.045), (0.229, 0, 0, 0.038, 0.037)], cap=(0.025, 0.012))
    f.soft("100", f"forearm-{side}", f"forearm-{side}", JACKET, GREEN, [(0, 0, 0, 0.038, 0.037), (0.175, 0.002, 0, 0.03, 0.029)], cap=(0.012, 0.008))
    f.soft("100", f"hand-{side}", f"hand-{side}", SKIN, FLESH, [(0, 0, 0, 0.026, 0.022), (0.085, 0.008, 0, 0.024, 0.018)], cap=(0.004, 0.012))
f.soft("100", "jacket", "torso", JACKET, GREEN, [(-0.07, -0.002, 0, 0.086, 0.12), (0.07, -0.006, 0, 0.087, 0.12), (0.24, -0.006, 0, 0.09, 0.124), (0.345, 0.004, 0, 0.06, 0.1)], cap=(0.014, 0.02))
f.soft("100", "jacket-shade", "torso", JACKET, GREEN_DEEP, [(-0.04, -0.052, 0.05, 0.032, 0.044), (0.12, -0.058, 0.058, 0.05, 0.066), (0.3, -0.046, 0.05, 0.028, 0.042)], role="texture", on="jacket")
f.pencil("100", "zip", "torso", JACKET, [(0.3, -0.092, 0.0), (0.15, -0.099, 0.003), (-0.03, -0.096, 0.0)], on="jacket")
f.soft("100", "backpack", "torso", PACK, OCHRE, [(0.03, 0.134, 0, 0.054, 0.108, 3), (0.14, 0.146, 0, 0.072, 0.118, 3), (0.325, 0.128, 0, 0.046, 0.1, 3)], cap=(0.012, 0.014))
f.soft("100", "backpack-shade", "torso", PACK, OCHRE_DEEP, [(0.04, 0.166, 0.03, 0.044, 0.07), (0.13, 0.176, 0.036, 0.05, 0.084), (0.23, 0.16, 0.03, 0.036, 0.06)], role="texture", on="backpack")
f.soft("100", "neck", "neck", SKIN, FLESH, [(-0.01, -0.01, 0, 0.042, 0.042), (0.1, -0.012, 0, 0.04, 0.04)], cap=(0.008, 0.006))
f.soft("100", "head", "head", SKIN, FLESH, [(-0.062, -0.01, 0, 0.04, 0.04), (-0.01, -0.006, 0, 0.082, 0.064), (0.07, -0.004, 0, 0.092, 0.07), (0.105, -0.002, 0, 0.08, 0.064)], cap=(0.016, 0.012))
f.soft("100", "ponytail", "head", HAIR, OCHRE_DEEP, [(0.03, 0.1, 0, 0.022, 0.022), (-0.05, 0.114, 0, 0.03, 0.024), (-0.135, 0.102, 0, 0.014, 0.014)])
f.soft("100", "helmet", "head", EPS, RED, [(0.036, 0.0, 0, 0.112, 0.094), (0.08, 0.0, 0, 0.116, 0.096), (0.14, 0.004, 0, 0.07, 0.06)], cap=(0.008, 0.012))
f.soft("100", "helmet-shade", "head", EPS, RED_DEEP, [(0.048, -0.058, 0.04, 0.052, 0.042), (0.09, -0.058, 0.044, 0.058, 0.048), (0.13, -0.04, 0.034, 0.032, 0.03)], role="texture", on="helmet")
for side, m in SIDES:
    f.blob("100", f"eye-{side}", "head", SKIN, SEPIA, (0.014, -0.084, 0.028 * m), (0.008, 0.008, 0.009), role="texture", on="head")
f.soft("100", "deck", "frame", DECK, GREY, [(0.09, 0.071, 0, 0.015, 0.056, 4), (0.41, 0.072, 0, 0.015, 0.052, 4)], cap=(0.01, 0.01))
f.soft("100", "fender", "frame", DECK, GREY, [(0.1, 0.085, 0, 0.01, 0.022), (0.02, 0.142, 0, 0.01, 0.024), (-0.055, 0.152, 0, 0.008, 0.022)], rot=None)
f.soft("100", "neck-arm", "frame", STEM, GREY_DEEP, [(0.4, 0.08, 0, 0.015, 0.02), (0.535, 0.22, 0, 0.015, 0.02)], rot=None, role="texture")
f.soft("100", "fork", "frame", STEM, GREY_DEEP, [(0.538, 0.2, 0, 0.013, 0.028), (0.56, 0.075, 0, 0.013, 0.028)], rot=None, role="texture")
f.soft("100", "stem", "frame", STEM, GREY_DEEP, [(0.538, 0.18, 0, 0.017, 0.017), (0.486, 0.5, 0, 0.017, 0.017), (0.436, 0.78, 0, 0.016, 0.016)], rot=None, role="texture")
f.soft("100", "handlebar", "frame", GRIP, SEPIA, [(0.436, 0.78, -0.168, 0.016, 0.016), (0.436, 0.782, 0, 0.015, 0.015), (0.436, 0.78, 0.168, 0.016, 0.016)], rot=SIDE, role="texture")
for wheel in ("rear", "front"):
    f.soft("100", f"wheel-{wheel}", f"wheel-{wheel}", WHEEL, SEPIA, [(0, 0, -0.015, 0.07, 0.07), (0, 0, 0.015, 0.07, 0.07)], rot=SIDE, cap=(0.004, 0.004))
    f.blob("100", f"hub-{wheel}", f"wheel-{wheel}", WHEEL, GREY, (0, 0, 0), (0.03, 0.03, 0.022), role="texture")

# ── 1:200 ─────────────────────────────────────────────────────────────────────
for side, m in SIDES:
    f.soft("200", f"thigh-{side}", f"thigh-{side}", KNIT, BLUE, [(-0.02, -0.004, 0.003 * m, 0.068, 0.057), (0.305, -0.002, 0, 0.046, 0.042)], cap=(0.016, 0.016))
    f.soft("200", f"shank-{side}", f"shank-{side}", KNIT, BLUE, [(0, -0.002, 0, 0.046, 0.044), (0.285, 0.002, 0, 0.034, 0.032)], cap=(0.016, 0.006))
    f.soft("200", f"sneaker-{side}", f"toe-{side}", SHOE, "paper", [(-0.14, 0.038, 0, 0.034, 0.038), (0.04, 0.03, 0, 0.028, 0.04)], cap=(0.012, 0.014))
    f.soft("200", f"sleeve-{side}", f"arm-{side}", JACKET, GREEN, [(-0.01, 0, 0, 0.048, 0.047), (0.229, 0, 0, 0.04, 0.039)], cap=(0.025, 0.012))
    f.soft("200", f"forearm-{side}", f"forearm-{side}", JACKET, GREEN, [(0, 0, 0, 0.04, 0.039), (0.18, 0.002, 0, 0.034, 0.032), (0.26, 0.008, 0, 0.026, 0.022)], cap=(0.012, 0.012))
f.soft("200", "leg-shade", "thigh-l", KNIT, BLUE_DEEP, [(0.02, 0.034, 0.012, 0.022, 0.02), (0.14, 0.038, 0.014, 0.036, 0.032), (0.28, 0.024, 0.01, 0.02, 0.018)], role="texture")
f.soft("200", "jacket", "torso", JACKET, GREEN, [(-0.13, 0.0, 0, 0.076, 0.108), (0.04, -0.006, 0, 0.088, 0.122), (0.26, -0.004, 0, 0.09, 0.126), (0.39, -0.006, 0, 0.044, 0.05)], cap=(0.014, 0.02))
f.soft("200", "jacket-shade", "torso", JACKET, GREEN_DEEP, [(-0.08, -0.05, 0.048, 0.034, 0.044), (0.1, -0.06, 0.058, 0.052, 0.068), (0.3, -0.048, 0.05, 0.03, 0.044)], role="texture", on="jacket")
f.soft("200", "backpack", "torso", PACK, OCHRE, [(0.03, 0.136, 0, 0.056, 0.108, 3), (0.14, 0.148, 0, 0.072, 0.118, 3), (0.325, 0.13, 0, 0.048, 0.1, 3)], cap=(0.012, 0.014))
f.soft("200", "head", "head", SKIN, FLESH, [(-0.068, -0.01, 0, 0.044, 0.044), (0.02, -0.005, 0, 0.09, 0.07), (0.105, -0.002, 0, 0.082, 0.066)], cap=(0.016, 0.012))
f.soft("200", "ponytail", "head", HAIR, OCHRE_DEEP, [(0.03, 0.1, 0, 0.024, 0.024), (-0.13, 0.108, 0, 0.02, 0.02)], role="texture")
f.soft("200", "helmet", "head", EPS, RED, [(0.036, 0.0, 0, 0.113, 0.095), (0.085, 0.0, 0, 0.116, 0.096), (0.14, 0.004, 0, 0.072, 0.062)], cap=(0.008, 0.012))
f.soft("200", "deck", "frame", DECK, GREY, [(0.06, 0.072, 0, 0.018, 0.056, 4), (0.42, 0.074, 0, 0.018, 0.052, 4)], cap=(0.012, 0.012))
f.soft("200", "stem", "frame", STEM, GREY_DEEP, [(0.42, 0.09, 0, 0.02, 0.02), (0.538, 0.2, 0, 0.02, 0.02), (0.49, 0.5, 0, 0.02, 0.02), (0.436, 0.78, 0, 0.02, 0.02)], rot=None, role="texture")
f.soft("200", "handlebar", "frame", GRIP, SEPIA, [(0.436, 0.78, -0.168, 0.02, 0.02), (0.436, 0.78, 0.168, 0.02, 0.02)], rot=SIDE, role="texture", cap=(0.006, 0.006))
for wheel in ("rear", "front"):
    f.soft("200", f"wheel-{wheel}", f"wheel-{wheel}", WHEEL, SEPIA, [(0, 0, -0.02, 0.07, 0.07), (0, 0, 0.02, 0.07, 0.07)], rot=SIDE, cap=(0.006, 0.006))

# ── 1:500 ─────────────────────────────────────────────────────────────────────
for side, m in SIDES:
    f.soft("500", f"thigh-{side}", f"thigh-{side}", KNIT, BLUE, [(-0.02, -0.004, 0.003 * m, 0.07, 0.06), (0.305, -0.002, 0, 0.05, 0.046)], cap=(0.016, 0.016))
    f.soft("500", f"shank-{side}", f"shank-{side}", KNIT, BLUE, [(0, -0.002, 0, 0.05, 0.046), (0.3, 0.02, 0, 0.04, 0.04)], cap=(0.016, 0.03))
    f.soft("500", f"forearm-{side}", f"forearm-{side}", JACKET, GREEN, [(-0.02, 0, 0, 0.044, 0.042), (0.26, 0.006, 0, 0.032, 0.03)], role="texture", cap=(0.016, 0.014))
f.soft("500", "jacket", "torso", JACKET, GREEN, [(-0.13, 0.0, 0, 0.08, 0.112), (0.06, -0.006, 0, 0.09, 0.14), (0.28, -0.004, 0, 0.09, 0.158), (0.39, -0.006, 0, 0.044, 0.06)], cap=(0.014, 0.02))
f.soft("500", "drop", "torso", JACKET, GREEN_DEEP, [(-0.1, -0.05, 0.05, 0.04, 0.056), (0.04, -0.062, 0.062, 0.056, 0.08), (0.2, -0.054, 0.056, 0.04, 0.06)], role="texture", on="jacket")
f.soft("500", "backpack", "torso", PACK, OCHRE_DEEP, [(0.03, 0.136, 0, 0.056, 0.108, 3), (0.325, 0.136, 0, 0.056, 0.104, 3)], role="texture", cap=(0.012, 0.014))
f.soft("500", "head", "head", SKIN, FLESH, [(-0.068, -0.01, 0, 0.046, 0.046), (0.02, -0.005, 0, 0.09, 0.072), (0.105, -0.002, 0, 0.082, 0.068)], cap=(0.016, 0.012))
f.soft("500", "helmet", "head", EPS, RED_DEEP, [(0.04, 0.0, 0, 0.113, 0.095), (0.14, 0.004, 0, 0.074, 0.064)], role="texture", cap=(0.008, 0.012))
f.soft("500", "deck", "frame", DECK, GREY_DEEP, [(0.06, 0.072, 0, 0.022, 0.056, 4), (0.42, 0.074, 0, 0.022, 0.052, 4)], role="texture", cap=(0.012, 0.012))
f.soft("500", "stem", "frame", STEM, GREY_DEEP, [(0.42, 0.09, 0, 0.024, 0.024), (0.538, 0.2, 0, 0.024, 0.024), (0.436, 0.78, 0, 0.024, 0.024)], rot=None, role="texture")
for wheel in ("rear", "front"):
    f.soft("500", f"wheel-{wheel}", f"wheel-{wheel}", WHEEL, SEPIA, [(0, 0, -0.03, 0.07, 0.07), (0, 0, 0.03, 0.07, 0.07)], rot=SIDE, cap=(0.006, 0.006))

# ── the ultramarine stroke on the ground, carried by the scooter ──────────────
f.ground("50", "frame", [(-0.25, 0.004), (0.05, 0.012), (0.35, 0.006), (0.58, -0.004), (0.35, -0.02), (0.05, -0.024), (-0.22, -0.012)], [(-0.2, 0.004), (0.0, 0.01), (0.18, 0.006), (0.28, -0.004), (0.12, -0.018), (-0.1, -0.021), (-0.2, -0.01)], [(-0.1, -0.14), (0.2, -0.22), (0.5, -0.18), (0.6, -0.04), (0.5, 0.02), (0.3, -0.08), (0.05, -0.1)])
f.ground("100", "frame", [(-0.25, 0.004), (0.15, 0.013), (0.58, -0.004), (0.32, -0.021), (0.0, -0.024), (-0.22, -0.012)], [(-0.2, 0.004), (0.04, 0.011), (0.28, -0.004), (0.1, -0.02), (-0.12, -0.021), (-0.2, -0.01)], [(-0.1, -0.14), (0.24, -0.23), (0.6, -0.1), (0.5, 0.02), (0.28, -0.08), (0.04, -0.1)])
f.ground("200", "frame", [(-0.26, 0.004), (0.15, 0.016), (0.6, -0.004), (0.2, -0.03), (-0.22, -0.016)], [(-0.2, 0.004), (0.04, 0.014), (0.28, -0.004), (0.04, -0.026), (-0.2, -0.014)], [(-0.1, -0.14), (0.26, -0.24), (0.62, -0.08), (0.48, 0.02), (0.2, -0.08)])
f.ground("500", "frame", [(-0.28, 0.0), (0.15, 0.022), (0.62, 0.0), (0.15, -0.04)], [(-0.22, 0.0), (0.04, 0.02), (0.3, 0.0), (0.04, -0.04)], [(-0.1, -0.14), (0.3, -0.26), (0.64, -0.06), (0.26, -0.04)])

f.notes = ("Drawn and modelled by hand for the aquarell style on the rig of the child on a kick scooter, every scale on its own; the realistic asset was only read for the body height, the widths, the joint positions and where deck, stem, handlebar and wheels sit.", "Von Hand für den Aquarell-Stil auf dem Rig des Kindes auf dem Tretroller gezeichnet und modelliert, jeder Massstab für sich; das realistische Asset wurde nur für Körperhöhe, Breiten, Gelenklagen und die Lage von Trittbrett, Lenkstange, Lenker und Rädern gelesen.")
f.says("50", "rep",
       ("A loosely washed child gliding on a scooter: a sap-green zip jacket and ultramarine leggings, each a pale first wash inside the pencil with a spindle of full pigment on the shadow side, an alizarin helmet with a deeper cap of pigment and two vent strokes, a blond ponytail in yellow ochre, an ochre backpack with a pocket, paper sneakers; the scooter is a pale grey deck with a sepia grip tape, neutral-tint brush lines for stem, fork and handlebar, sepia grips and two sepia wheels with a pale hub.", "Ein locker laviertes Kind, das auf einem Tretroller gleitet: saftgrüne Reissverschlussjacke und ultramarine Leggings, je eine helle Erstlavierung im Bleistift mit einer Spindel vollen Pigments auf der Schattenseite, ein alizarinroter Helm mit tieferer Pigmentkappe und zwei Lüftungsstrichen, ein blonder Pferdeschwanz in Ockergelb, ein ockerfarbener Rucksack mit Tasche, papierweisse Turnschuhe; der Roller ist ein hellgraues Trittbrett mit Sepia-Griptape, Neutraltinte-Pinsellinien für Lenkstange, Gabel und Lenker, Sepia-Griffe und zwei Sepia-Räder mit heller Nabe."),
       ("Child 1.32 m tall with the helmet, 0.33 m across the hanging arms; childlike head ratio of about 1:6; scooter 0.72 m long, handlebar 0.34 m wide at 0.78 m, wheels 0.14 m. Joints sit on the bones, so pushing off, braking and the kick cycle keep the anatomy.", "Kind 1,32 m gross mit Helm, 0,33 m über die hängenden Arme; kindliches Kopfverhältnis von etwa 1:6; Roller 0,72 m lang, Lenker 0,34 m breit auf 0,78 m, Räder 0,14 m. Die Gelenke liegen auf den Knochen, so dass Abstossen, Bremsen und der Tretzyklus die Anatomie behalten."),
       ("Every limb segment is one soft body, the same in the three views; the hand is a mitten; helmet and backpack are single soft bodies; each tube of the scooter is one brush line, the wheels are freehand discs; zip, straps, vents and mouth are graphite strokes; the face is two sepia dots and a nose.", "Jedes Gliedsegment ist ein weicher Körper, derselbe in den drei Ansichten; die Hand ist ein Fäustling; Helm und Rucksack sind einzelne weiche Körper; jedes Rohr des Rollers ist eine Pinsellinie, die Räder sind freihändige Scheiben; Reissverschluss, Träger, Lüftungen und Mund sind Graphitstriche; das Gesicht besteht aus zwei Sepia-Punkten und einer Nase."),
       ("Fingers, ears, helmet straps and buckle, collar, buttons, sternum strap, hinge, clamp lever, brake pad, axles, spokes and bolts.", "Finger, Ohren, Helmriemen und Schnalle, Kragen, Knöpfe, Brustgurt, Scharnier, Klemmhebel, Bremsklotz, Achsen, Speichen und Schrauben."))
f.says("50", "vol",
       ("The body of the drawing: one loaded brush stroke per limb segment in the pale first wash with proud spindles of full pigment on jacket, sleeves, thighs and shanks, a helmet dome with a proud deeper cap, the backpack a soft slab with pocket; the scooter is a soft plank, round brush-line tubes and two rounded discs.", "Der Körper der Zeichnung: ein Strich mit vollem Pinsel je Gliedsegment in der hellen Erstlavierung mit vorstehenden Spindeln vollen Pigments auf Jacke, Ärmeln, Ober- und Unterschenkeln, eine Helmkuppel mit vorstehender tieferer Kappe, der Rucksack eine weiche Platte mit Tasche; der Roller ist eine weiche Planke, runde Pinsellinien-Rohre und zwei gerundete Scheiben."),
       ("1.32 m tall, 0.33 m across the arms, 0.72 m long with the scooter; handlebar 0.34 m, wheels 0.14 m.", "1,32 m gross, 0,33 m über die Arme, 0,72 m lang mit Roller; Lenker 0,34 m, Räder 0,14 m."),
       ("Each limb segment is one body; the sneaker is one body on the toe bone with a grey sole; deck, fender, neck, fork, stem, clamp, handlebar and grips ride on the frame bone, the wheels on their own bones.", "Jedes Gliedsegment ist ein Körper; der Turnschuh ist ein Körper am Zehenknochen mit grauer Sohle; Trittbrett, Schutzblech, Hals, Gabel, Lenkstange, Klemme, Lenker und Griffe sitzen am Rahmenknochen, die Räder an ihren eigenen Knochen."),
       ("Fingers, ears, skeleton, straps of the helmet, small hardware of the scooter; the ground stroke of the drawing (paint on the paper).", "Finger, Ohren, Skelett, Helmriemen, Kleinteile des Rollers; der Bodenstrich der Zeichnung (Farbe auf dem Papier)."))
f.says("100", "rep",
       ("The same child with a bigger brush: jacket, leggings, helmet, ponytail, backpack and paper sneakers as first washes, one spindle of full pigment on jacket, helmet, backpack and each thigh; the scooter keeps deck, fender, neck, fork, stem, a sepia handlebar and two wheels with a pale hub.", "Dasselbe Kind mit grösserem Pinsel: Jacke, Leggings, Helm, Pferdeschwanz, Rucksack und papierweisse Turnschuhe als Erstlavierungen, je eine Spindel vollen Pigments auf Jacke, Helm, Rucksack und jedem Oberschenkel; der Roller behält Trittbrett, Schutzblech, Hals, Gabel, Lenkstange, einen Sepia-Lenker und zwei Räder mit heller Nabe."),
       ("As at 1:50; the bodies are laid through two to four placed sections.", "Wie bei 1:50; die Körper sind durch zwei bis vier gesetzte Schnitte gelegt."),
       ("Sole merged into the sneaker, pocket into the backpack, grips into the handlebar; the face is two sepia dots; one graphite stroke remains, the zip.", "Sohle im Turnschuh aufgegangen, Tasche im Rucksack, Griffe im Lenker; das Gesicht besteht aus zwei Sepia-Punkten; ein Graphitstrich bleibt, der Reissverschluss."),
       ("Nose, mouth, vents, straps, hair at the nape, grip tape, clamp, the shades of sleeves and shanks.", "Nase, Mund, Lüftungen, Träger, Nackenhaar, Griptape, Klemme, die Schatten von Ärmeln und Unterschenkeln."))
f.says("100", "vol",
       ("The bodies of the 1:100 drawing: one soft body per form, proud spindles on jacket, helmet, backpack and thighs, eyes as two sepia drops, the scooter in seven bodies and two wheels.", "Die Körper der Zeichnung 1:100: ein weicher Körper je Form, vorstehende Spindeln auf Jacke, Helm, Rucksack und Oberschenkeln, die Augen als zwei Sepia-Tropfen, der Roller in sieben Körpern und zwei Rädern."),
       ("1.32 m tall, 0.33 m across the arms, 0.72 m long with the scooter.", "1,32 m gross, 0,33 m über die Arme, 0,72 m lang mit Roller."),
       ("Sneaker and sole are one body; handlebar and grips one body.", "Turnschuh und Sohle sind ein Körper; Lenker und Griffe ein Körper."),
       ("Nose, mouth, vents, straps, grip tape, clamp; the ground stroke.", "Nase, Mund, Lüftungen, Träger, Griptape, Klemme; der Bodenstrich."))
f.says("200", "rep",
       ("A few wet touches: a head under the alizarin helmet with an ochre ponytail touch, a green jacket wash with one loose second wash, the ochre backpack, blue legs with one deep touch on the left thigh, paper shoes; the scooter is a grey deck, one neutral-tint line from deck to handlebar, a sepia bar and two sepia wheels.", "Wenige nasse Tupfer: ein Kopf unter dem alizarinroten Helm mit ockerfarbenem Pferdeschwanztupfer, eine grüne Jackenlavierung mit einer lockeren Zweitlavierung, der ockerfarbene Rucksack, blaue Beine mit einem tiefen Tupfer am linken Oberschenkel, papierweisse Schuhe; der Roller ist ein graues Trittbrett, eine Neutraltinte-Linie vom Brett zum Lenker, ein Sepia-Lenker und zwei Sepia-Räder."),
       ("1.32 m tall, 0.34 m across the handlebar; every body through two to four placed sections.", "1,32 m gross, 0,34 m über den Lenker; jeder Körper durch zwei bis vier gesetzte Schnitte."),
       ("Neck and seat are part of the jacket wash, the hand is the end of the forearm stroke, neck arm, fork and stem are one line, the fender is part of the deck.", "Hals und Gesäss sind Teil der Jackenlavierung, die Hand ist das Ende des Unterarmstrichs, Hals, Gabel und Lenkstange sind eine Linie, das Schutzblech ist Teil des Trittbretts."),
       ("The face, every graphite stroke, hubs, the shades of helmet and backpack.", "Das Gesicht, jeder Graphitstrich, Naben, die Schatten von Helm und Rucksack."))
f.says("200", "vol",
       ("One soft body per mass of the 1:200 drawing, two proud second-wash bodies (jacket, left thigh), the scooter in three bodies and two wheels.", "Ein weicher Körper je Masse der Zeichnung 1:200, zwei vorstehende Zweitlavierungskörper (Jacke, linker Oberschenkel), der Roller in drei Körpern und zwei Rädern."),
       ("1.32 m tall, 0.34 m across the handlebar, 0.72 m long with the scooter.", "1,32 m gross, 0,34 m über den Lenker, 0,72 m lang mit Roller."),
       ("Forearm and hand are one body on the forearm bone, the jacket carries neck and seat.", "Unterarm und Hand sind ein Körper am Unterarmknochen, die Jacke trägt Hals und Gesäss."),
       ("Face, graphite, hubs, fork as a body of its own; the ground stroke.", "Gesicht, Graphit, Naben, Gabel als eigener Körper; der Bodenstrich."))
f.says("500", "rep",
       ("A blot that is still a watercolour child on a scooter: a skin dot under a full alizarin helmet touch, a green jacket wash with one deep drop, an ochre backpack touch, blue leg strokes and unlined green forearm strokes that reach a neutral-tint line of stem over a grey deck dash and two sepia wheel dots.", "Ein Fleck, der noch ein Aquarell-Kind auf dem Roller ist: ein Hautpunkt unter einem vollen alizarinroten Helmtupfer, eine grüne Jackenlavierung mit einem tiefen Tropfen, ein ockerfarbener Rucksacktupfer, blaue Beinstriche und linienlose grüne Unterarmstriche, die zu einer Neutraltinte-Linie der Lenkstange über einem grauen Brettstrich und zwei Sepia-Radpunkten reichen."),
       ("1.32 m tall, 0.32 m across the jacket wash, 0.72 m long; two to four placed sections per body.", "1,32 m gross, 0,32 m über die Jackenlavierung, 0,72 m lang; zwei bis vier gesetzte Schnitte je Körper."),
       ("Head, jacket, legs and wheels carry a pencil contour, the rest none; upper arms, neck and seat are part of the jacket wash; shank and shoe are one stroke; the handlebar is the end of the stem line.", "Kopf, Jacke, Beine und Räder tragen eine Bleistiftkontur, der Rest keine; Oberarme, Hals und Gesäss sind Teil der Jackenlavierung; Unterschenkel und Schuh sind ein Strich; der Lenker ist das Ende der Lenkstangenlinie."),
       ("Face, ponytail, graphite, handlebar, shoes, every second wash but the one drop.", "Gesicht, Pferdeschwanz, Graphit, Lenker, Schuhe, jede Zweitlavierung ausser dem einen Tropfen."))
f.says("500", "vol",
       ("The few bodies of the 1:500 blot: head with helmet touch, jacket with its proud drop, backpack, a stroke per leg segment, two forearm strokes, deck, stem and two wheels.", "Die wenigen Körper des Flecks 1:500: Kopf mit Helmtupfer, Jacke mit vorstehendem Tropfen, Rucksack, ein Strich je Beinsegment, zwei Unterarmstriche, Trittbrett, Lenkstange und zwei Räder."),
       ("1.32 m tall, 0.32 m across the jacket, 0.72 m long with the scooter.", "1,32 m gross, 0,32 m über die Jacke, 0,72 m lang mit Roller."),
       ("Thigh and shank stay two strokes so the knee bends in the kick; the forearm strokes stay on their bones because they hold the bar.", "Ober- und Unterschenkel bleiben zwei Striche, damit das Knie beim Treten beugt; die Unterarmstriche bleiben an ihren Knochen, weil sie den Lenker halten."),
       ("Upper arms, hands, neck, shoes, handlebar as bodies of their own; the ground stroke.", "Oberarme, Hände, Hals, Schuhe, Lenker als eigene Körper; der Bodenstrich."))
f.write()
