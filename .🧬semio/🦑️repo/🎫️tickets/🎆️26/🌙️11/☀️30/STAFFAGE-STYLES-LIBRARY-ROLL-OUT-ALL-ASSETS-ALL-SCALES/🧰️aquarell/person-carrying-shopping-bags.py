"""🛍️ The person carrying shopping bags in aquarell, drawn and modelled by hand at 1:50, 1:100, 1:200 and 1:500: a sap-green wool coat with an alizarin scarf, neutral-tint trousers and sepia shoes, sepia hair, and a yellow-ochre kraft bag in each hand, a burnt-sienna baguette in the left one and a leek in the right one.

Usage: python3 🧰️aquarell/person-carrying-shopping-bags.py (after `<bun> 🧰️aquarell/frames.ts 👤️humans/person-carrying-shopping-bags` and `<bun> 🧰️aquarell/pose-b.ts person-carrying-shopping-bags`)
"""
import os
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "humans-board.py"), encoding="utf-8").read())

f = Figure("👤️humans/person-carrying-shopping-bags")
SKIN, HAIR, COAT_M, SCARF_M, TROUSER_M, SHOE_M, KRAFT, TWIST, BREAD, LEEK_M = "skin", "hair", "wool-coat", "wool-scarf", "wool-trouser", "leather-shoe", "kraft-paper", "paper-twist", "bread-crust", "leek"
COAT, COAT_DEEP, SCARF, SCARF_DEEP, GREY, GREY_DEEP, BAG, BAG_DEEP, FLESH, CRUST, SEPIA = "sap-green-pale", "sap-green", "alizarin-pale", "alizarin", "neutral-tint-pale", "neutral-tint", "yellow-ochre-pale", "yellow-ochre", "burnt-sienna-pale", "burnt-sienna", "sepia"
SIDES = (("l", 1), ("r", -1))
EP = ("elevation", "plan")
TRUNK = [{"bone": "torso", "weight": 0.6}, {"bone": "lumbar", "weight": 0.4}]
LONG = [{"bone": "torso", "weight": 0.5}, {"bone": "pelvis", "weight": 0.5}]

# ── 1:50 ──────────────────────────────────────────────────────────────────────
for side, m in SIDES:
    hem = [{"bone": f"thigh-{side}", "weight": 0.5}, {"bone": "pelvis", "weight": 0.5}]
    f.soft("50", f"thigh-{side}", f"thigh-{side}", TROUSER_M, GREY, [(0.22, 0, 0, 0.092, 0.084), (0.34, 0, 0, 0.08, 0.074), (0.435, 0, 0, 0.07, 0.066)], cap=(0.02, 0.02))
    f.soft("50", f"shank-{side}", f"shank-{side}", TROUSER_M, GREY, [(-0.03, 0, 0, 0.07, 0.062), (0.1, 0, 0, 0.072, 0.062), (0.3, 0, 0, 0.056, 0.052), (0.415, 0, 0, 0.05, 0.048)], cap=(0.02, 0.01))
    f.soft("50", f"shank-shade-{side}", f"shank-{side}", TROUSER_M, GREY_DEEP, [(0.03, 0.03, 0.014, 0.016, 0.014), (0.12, 0.034, 0.016, 0.036, 0.03), (0.28, 0.026, 0.014, 0.026, 0.024), (0.39, 0.02, 0.01, 0.014, 0.013)], role="texture")
    f.soft("50", f"shoe-heel-{side}", f"foot-{side}", SHOE_M, SEPIA, [(-0.015, -0.069, 0, 0.043, 0.046), (0.036, -0.039, 0, 0.05, 0.05), (0.111, -0.012, 0, 0.039, 0.052), (0.158, 0.011, 0, 0.033, 0.052)], cap=(0.011, 0.012))
    f.soft("50", f"shoe-toe-{side}", f"toe-{side}", SHOE_M, SEPIA, [(-0.037, 0.034, 0, 0.032, 0.052), (0.01, 0.03, 0, 0.028, 0.052), (0.045, 0.026, 0, 0.024, 0.046)], cap=(0.012, 0.015))
    f.soft("50", f"coat-skirt-{side}", "pelvis", COAT_M, COAT, [(0.03, 0.0, 0.076 * m, 0.142, 0.13), (-0.12, 0.0, 0.078 * m, 0.15, 0.134), (-0.28, 0.0, 0.08 * m, 0.152, 0.136), (-0.4, 0.0, 0.08 * m, 0.148, 0.134)], cap=(0.012, 0.012), weights=hem)
    f.soft("50", f"sleeve-{side}", f"arm-{side}", COAT_M, COAT, [(-0.02, 0, 0, 0.066, 0.068), (0.12, 0.002, 0, 0.062, 0.064), (0.33, 0, 0, 0.052, 0.054)], cap=(0.03, 0.016))
    f.soft("50", f"sleeve-shade-{side}", f"arm-{side}", COAT_M, COAT_DEEP, [(0.02, 0.03, 0.016, 0.016, 0.016), (0.13, 0.034, 0.018, 0.032, 0.03), (0.3, 0.026, 0.012, 0.016, 0.016)], role="texture")
    f.soft("50", f"forearm-{side}", f"forearm-{side}", COAT_M, COAT, [(0, 0, 0.008 * m, 0.054, 0.056), (0.12, 0, 0.018 * m, 0.05, 0.052), (0.25, 0, 0.028 * m, 0.044, 0.046)], cap=(0.016, 0.008))
    f.soft("50", f"forearm-shade-{side}", f"forearm-{side}", COAT_M, COAT_DEEP, [(0.02, 0.026, 0.022 * m, 0.012, 0.012), (0.11, 0.028, 0.03 * m, 0.026, 0.024), (0.23, 0.022, 0.036 * m, 0.012, 0.012)], role="texture")
    f.soft("50", f"hand-{side}", f"hand-{side}", SKIN, FLESH, [(0, 0, 0, 0.03, 0.026), (0.05, 0.002, 0, 0.04, 0.03), (0.1, 0.004, 0, 0.03, 0.024)], cap=(0.006, 0.014))
    f.soft("50", f"bag-{side}", f"bag-{side}", KRAFT, BAG, [(0.15, 0, 0, 0.13, 0.07, 5), (0.21, 0, 0, 0.156, 0.086, 5), (0.33, 0, 0, 0.16, 0.088, 5), (0.44, 0, 0, 0.156, 0.086, 5)], cap=(0.012, 0.008))
    f.soft("50", f"bag-shade-{side}", f"bag-{side}", KRAFT, BAG_DEEP, [(0.2, 0.07, 0.02, 0.09, 0.07, 4), (0.32, 0.076, 0.022, 0.096, 0.072, 4), (0.43, 0.07, 0.02, 0.09, 0.068, 4)], role="texture", on=f"bag-{side}")
    f.pencil("50", f"bag-handle-front-{side}", f"bag-{side}", TWIST, [(0.14, 0.06, 0.0), (0.04, 0.016, 0.0), (0.0, 0.002, 0.0)], on=f"bag-{side}")
    f.pencil("50", f"bag-handle-back-{side}", f"bag-{side}", TWIST, [(0.14, -0.06, 0.0), (0.04, -0.016, 0.0), (0.0, -0.002, 0.0)], on=f"bag-{side}")
f.soft("50", "coat-skirt-shade", "pelvis", COAT_M, COAT_DEEP, [(-0.02, -0.11, 0.07, 0.04, 0.05), (-0.16, -0.116, 0.084, 0.052, 0.08), (-0.3, -0.118, 0.088, 0.05, 0.08), (-0.39, -0.112, 0.08, 0.036, 0.056)], role="texture", on="coat-skirt-l", weights=[{"bone": "thigh-l", "weight": 0.5}, {"bone": "pelvis", "weight": 0.5}])
f.soft("50", "coat-waist", "lumbar", COAT_M, COAT, [(-0.08, 0, 0, 0.134, 0.19), (0.05, 0, 0, 0.132, 0.186), (0.2, 0, 0, 0.136, 0.192)], cap=(0.012, 0.012))
f.pencil("50", "coat-belt", "lumbar", COAT_M, [(-0.03, 0.02, -0.19), (-0.03, -0.1, -0.13), (-0.03, -0.138, 0.0), (-0.03, -0.1, 0.13), (-0.03, 0.02, 0.19)], on="coat-waist", r=0.004)
f.soft("50", "coat", "torso", COAT_M, COAT, [(-0.03, 0.003, 0, 0.136, 0.194), (0.1, 0.004, 0, 0.142, 0.204), (0.2, 0.004, 0, 0.142, 0.212), (0.27, 0.006, 0, 0.124, 0.208), (0.31, 0.008, 0, 0.09, 0.17)], cap=(0.012, 0.02))
f.soft("50", "coat-shade", "torso", COAT_M, COAT_DEEP, [(-0.01, -0.07, 0.08, 0.05, 0.07), (0.1, -0.078, 0.09, 0.07, 0.096), (0.2, -0.076, 0.094, 0.066, 0.094), (0.28, -0.06, 0.08, 0.036, 0.056)], role="texture", on="coat")
f.pencil("50", "coat-front", "pelvis", COAT_M, [(0.0, -0.152, 0.004), (-0.2, -0.158, -0.002), (-0.39, -0.154, 0.004)], lift={"front": 0.2})
for side, m in SIDES:
    f.pencil("50", f"lapel-{side}", "torso", COAT_M, [(0.3, -0.07, 0.06 * m), (0.2, -0.138, 0.034 * m), (0.1, -0.146, 0.004 * m)], on="coat")
f.soft("50", "neck", "neck", SKIN, FLESH, [(-0.03, 0, 0, 0.062, 0.062), (0.12, 0, 0, 0.056, 0.056)], cap=(0.01, 0.008))
f.soft("50", "scarf", "neck", SCARF_M, SCARF, [(-0.01, 0.0, 0, 0.092, 0.094), (0.05, 0.0, 0, 0.094, 0.096), (0.09, 0.0, 0, 0.08, 0.086)], cap=(0.016, 0.014))
f.soft("50", "scarf-shade", "neck", SCARF_M, SCARF_DEEP, [(0.0, -0.056, 0.03, 0.04, 0.05), (0.045, -0.06, 0.034, 0.042, 0.054), (0.085, -0.05, 0.03, 0.03, 0.04)], role="texture", on="scarf")
f.soft("50", "scarf-end", "torso", SCARF_M, SCARF_DEEP, [(0.3, -0.128, 0.044, 0.02, 0.04), (0.19, -0.152, 0.052, 0.022, 0.045), (0.09, -0.154, 0.05, 0.016, 0.04)], role="texture", on="coat")
f.soft("50", "head", "head", SKIN, FLESH, [(-0.078, -0.012, 0, 0.05, 0.046), (-0.04, -0.008, 0, 0.08, 0.063), (0.01, -0.004, 0, 0.096, 0.072), (0.06, -0.002, 0, 0.098, 0.074), (0.105, 0.002, 0, 0.088, 0.07), (0.132, 0.004, 0, 0.06, 0.054)], cap=(0.02, 0.012))
f.soft("50", "hair", "head", HAIR, SEPIA, [(-0.02, 0.05, 0, 0.05, 0.076), (0.04, 0.04, 0, 0.066, 0.082), (0.1, 0.026, 0, 0.08, 0.084), (0.135, 0.012, 0, 0.074, 0.07), (0.148, 0.008, 0, 0.05, 0.05)], cap=(0.02, 0.014), views=EP)
f.soft("50", "hair-front", "head", HAIR, SEPIA, [(0.095, 0.01, 0, 0.082, 0.082), (0.13, 0.01, 0, 0.074, 0.072), (0.148, 0.008, 0, 0.05, 0.05)], cap=(0.014, 0.014), views=("front",), d3=False)
f.blob("50", "nose", "head", SKIN, FLESH, (0.018, -0.106, 0), (0.022, 0.02, 0.014), on="head")
for side, m in SIDES:
    f.blob("50", f"eye-{side}", "head", SKIN, SEPIA, (0.048, -0.094, 0.03 * m), (0.008, 0.008, 0.008), role="texture", on="head")
f.pencil("50", "mouth", "head", SKIN, [(-0.03, -0.088, -0.014), (-0.033, -0.09, 0.0), (-0.03, -0.088, 0.014)], on="head")
f.soft("50", "baguette", "bag-l", BREAD, FLESH, [(0.05, 0.105, 0, 0.026, 0.026), (0.2, 0.107, 0, 0.03, 0.03), (0.4, 0.105, 0, 0.028, 0.028)], cap=(0.016, 0.01))
f.soft("50", "baguette-shade", "bag-l", BREAD, CRUST, [(0.05, 0.118, 0.01, 0.016, 0.018), (0.1, 0.122, 0.012, 0.02, 0.022), (0.15, 0.118, 0.01, 0.016, 0.018)], role="texture", on="baguette")
f.soft("50", "leek", "bag-r", LEEK_M, "paper", [(0.1, -0.1, 0.01, 0.02, 0.02), (0.42, -0.1, 0.01, 0.022, 0.022)], cap=(0.008, 0.008))
f.soft("50", "leek-leaves", "bag-r", LEEK_M, COAT_DEEP, [(0.02, -0.1, 0.01, 0.02, 0.03), (0.07, -0.102, 0.012, 0.026, 0.034), (0.115, -0.1, 0.01, 0.022, 0.026)], role="texture", cap=(0.012, 0.006))

# ── 1:100 ─────────────────────────────────────────────────────────────────────
for side, m in SIDES:
    hem = [{"bone": f"thigh-{side}", "weight": 0.5}, {"bone": "pelvis", "weight": 0.5}]
    f.soft("100", f"shank-{side}", f"shank-{side}", TROUSER_M, GREY, [(-0.08, 0, 0, 0.074, 0.066), (0.1, 0, 0, 0.072, 0.062), (0.415, 0, 0, 0.05, 0.048)], cap=(0.02, 0.01))
    f.soft("100", f"shank-shade-{side}", f"shank-{side}", TROUSER_M, GREY_DEEP, [(0.03, 0.032, 0.014, 0.018, 0.016), (0.14, 0.036, 0.016, 0.036, 0.032), (0.38, 0.022, 0.01, 0.016, 0.014)], role="texture")
    f.soft("100", f"shoe-heel-{side}", f"foot-{side}", SHOE_M, SEPIA, [(-0.011, -0.065, 0, 0.044, 0.046), (0.057, -0.027, 0, 0.048, 0.051), (0.153, 0.009, 0, 0.034, 0.052)], cap=(0.011, 0.012))
    f.soft("100", f"shoe-toe-{side}", f"toe-{side}", SHOE_M, SEPIA, [(-0.041, 0.035, 0, 0.033, 0.052), (0.045, 0.026, 0, 0.024, 0.046)], cap=(0.012, 0.015))
    f.soft("100", f"coat-skirt-{side}", "pelvis", COAT_M, COAT, [(0.03, 0.0, 0.076 * m, 0.142, 0.13), (-0.2, 0.0, 0.08 * m, 0.152, 0.136), (-0.4, 0.0, 0.08 * m, 0.148, 0.134)], cap=(0.012, 0.012), weights=hem)
    f.soft("100", f"sleeve-{side}", f"arm-{side}", COAT_M, COAT, [(-0.02, 0, 0, 0.066, 0.068), (0.33, 0, 0, 0.052, 0.054)], cap=(0.03, 0.016))
    f.soft("100", f"forearm-{side}", f"forearm-{side}", COAT_M, COAT, [(0, 0, 0.008 * m, 0.054, 0.056), (0.25, 0, 0.028 * m, 0.044, 0.046)], cap=(0.016, 0.008))
    f.soft("100", f"hand-{side}", f"hand-{side}", SKIN, FLESH, [(0, 0, 0, 0.032, 0.028), (0.1, 0.004, 0, 0.032, 0.026)], cap=(0.006, 0.014))
    f.soft("100", f"bag-{side}", f"bag-{side}", KRAFT, BAG, [(0.15, 0, 0, 0.13, 0.07, 5), (0.24, 0, 0, 0.158, 0.088, 5), (0.44, 0, 0, 0.156, 0.086, 5)], cap=(0.012, 0.008))
    f.soft("100", f"bag-shade-{side}", f"bag-{side}", KRAFT, BAG_DEEP, [(0.2, 0.072, 0.02, 0.09, 0.07, 4), (0.43, 0.074, 0.02, 0.092, 0.07, 4)], role="texture", on=f"bag-{side}", cap=(0.01, 0.01))
f.soft("100", "coat-skirt-shade", "pelvis", COAT_M, COAT_DEEP, [(-0.02, -0.112, 0.07, 0.042, 0.054), (-0.2, -0.118, 0.086, 0.054, 0.082), (-0.39, -0.114, 0.08, 0.038, 0.058)], role="texture", on="coat-skirt-l", weights=[{"bone": "thigh-l", "weight": 0.5}, {"bone": "pelvis", "weight": 0.5}])
f.soft("100", "coat-waist", "lumbar", COAT_M, COAT, [(-0.08, 0, 0, 0.134, 0.19), (0.2, 0, 0, 0.136, 0.192)], cap=(0.012, 0.012))
f.soft("100", "coat", "torso", COAT_M, COAT, [(-0.03, 0.003, 0, 0.136, 0.194), (0.14, 0.004, 0, 0.142, 0.208), (0.27, 0.006, 0, 0.124, 0.208), (0.31, 0.008, 0, 0.09, 0.17)], cap=(0.012, 0.02))
f.soft("100", "coat-shade", "torso", COAT_M, COAT_DEEP, [(-0.01, -0.072, 0.08, 0.054, 0.074), (0.14, -0.08, 0.092, 0.07, 0.096), (0.28, -0.062, 0.08, 0.04, 0.06)], role="texture", on="coat")
f.pencil("100", "coat-front", "pelvis", COAT_M, [(0.0, -0.154, 0.004), (-0.2, -0.16, -0.002), (-0.39, -0.156, 0.004)], lift={"front": 0.2})
f.pencil("100", "coat-belt", "lumbar", COAT_M, [(-0.03, 0.02, -0.19), (-0.03, -0.14, 0.0), (-0.03, 0.02, 0.19)], on="coat-waist", r=0.004)
f.soft("100", "scarf", "neck", SCARF_M, SCARF_DEEP, [(-0.01, 0.0, 0, 0.092, 0.094), (0.05, 0.0, 0, 0.094, 0.096), (0.09, 0.0, 0, 0.08, 0.086)], cap=(0.016, 0.014))
f.soft("100", "head", "head", SKIN, FLESH, [(-0.078, -0.012, 0, 0.05, 0.046), (-0.01, -0.006, 0, 0.09, 0.07), (0.07, -0.002, 0, 0.098, 0.074), (0.132, 0.004, 0, 0.06, 0.054)], cap=(0.02, 0.012))
f.soft("100", "hair", "head", HAIR, SEPIA, [(-0.02, 0.05, 0, 0.05, 0.076), (0.08, 0.032, 0, 0.076, 0.084), (0.148, 0.008, 0, 0.05, 0.05)], cap=(0.02, 0.014), views=EP)
f.soft("100", "hair-front", "head", HAIR, SEPIA, [(0.095, 0.01, 0, 0.082, 0.082), (0.148, 0.008, 0, 0.05, 0.05)], cap=(0.014, 0.014), views=("front",), d3=False)
for side, m in SIDES:
    f.blob("100", f"eye-{side}", "head", SKIN, SEPIA, (0.046, -0.092, 0.03 * m), (0.009, 0.009, 0.009), role="texture", on="head")
f.soft("100", "baguette", "bag-l", BREAD, CRUST, [(0.05, 0.105, 0, 0.028, 0.028), (0.4, 0.105, 0, 0.03, 0.03)], role="texture", cap=(0.016, 0.01))
f.soft("100", "leek", "bag-r", LEEK_M, COAT_DEEP, [(0.02, -0.1, 0.01, 0.024, 0.03), (0.42, -0.1, 0.01, 0.022, 0.022)], role="texture", cap=(0.012, 0.008))

# ── 1:200 ─────────────────────────────────────────────────────────────────────
for side, m in SIDES:
    f.soft("200", f"shank-{side}", f"shank-{side}", TROUSER_M, GREY, [(-0.08, 0, 0, 0.076, 0.068), (0.415, 0, 0, 0.052, 0.05)], cap=(0.02, 0.01))
    f.soft("200", f"shoe-heel-{side}", f"foot-{side}", SHOE_M, SEPIA, [(-0.007, -0.063, 0, 0.048, 0.048), (0.146, 0.008, 0, 0.04, 0.052)], cap=(0.011, 0.012))
    f.soft("200", f"shoe-toe-{side}", f"toe-{side}", SHOE_M, SEPIA, [(-0.04, 0.037, 0, 0.035, 0.051), (0.045, 0.028, 0, 0.026, 0.046)], cap=(0.012, 0.015))
    f.soft("200", f"sleeve-{side}", f"arm-{side}", COAT_M, COAT, [(-0.02, 0, 0, 0.068, 0.07), (0.33, 0, 0, 0.054, 0.056)], cap=(0.03, 0.016))
    f.soft("200", f"forearm-{side}", f"forearm-{side}", COAT_M, COAT, [(0, 0, 0.008 * m, 0.056, 0.058), (0.26, 0, 0.03 * m, 0.046, 0.048), (0.37, 0.002, 0.034 * m, 0.034, 0.03)], cap=(0.016, 0.016))
    f.soft("200", f"bag-{side}", f"bag-{side}", KRAFT, BAG, [(0.15, 0, 0, 0.14, 0.076, 5), (0.44, 0, 0, 0.158, 0.088, 5)], cap=(0.012, 0.008))
f.soft("200", "leg-shade", "shank-l", TROUSER_M, GREY_DEEP, [(0.03, 0.036, 0.014, 0.022, 0.02), (0.16, 0.04, 0.016, 0.038, 0.034), (0.38, 0.026, 0.01, 0.02, 0.018)], role="texture")
f.soft("200", "coat-skirt", "pelvis", COAT_M, COAT, [(0.03, 0.0, 0, 0.144, 0.2), (-0.2, 0.0, 0, 0.152, 0.212), (-0.4, 0.0, 0, 0.148, 0.212)], cap=(0.012, 0.012))
f.soft("200", "coat", "torso", COAT_M, COAT, [(-0.26, 0.0, 0, 0.134, 0.19), (0.0, 0.002, 0, 0.138, 0.196), (0.24, 0.006, 0, 0.134, 0.21), (0.31, 0.008, 0, 0.09, 0.17)], cap=(0.012, 0.02), weights=TRUNK)
f.soft("200", "coat-shade", "torso", COAT_M, COAT_DEEP, [(-0.22, -0.07, 0.08, 0.05, 0.07), (0.02, -0.078, 0.09, 0.07, 0.096), (0.26, -0.064, 0.08, 0.042, 0.06)], role="texture", on="coat", weights=TRUNK)
f.soft("200", "scarf", "neck", SCARF_M, SCARF_DEEP, [(-0.01, 0.0, 0, 0.094, 0.096), (0.09, 0.0, 0, 0.084, 0.09)], role="texture", cap=(0.016, 0.014))
f.soft("200", "head", "head", SKIN, FLESH, [(-0.08, -0.012, 0, 0.054, 0.05), (0.03, -0.004, 0, 0.098, 0.074), (0.13, 0.004, 0, 0.064, 0.058)], cap=(0.02, 0.014))
f.soft("200", "hair", "head", HAIR, SEPIA, [(-0.01, 0.05, 0, 0.054, 0.078), (0.09, 0.03, 0, 0.08, 0.085), (0.148, 0.008, 0, 0.052, 0.052)], role="texture", cap=(0.02, 0.014), views=EP)
f.soft("200", "hair-front", "head", HAIR, SEPIA, [(0.09, 0.01, 0, 0.084, 0.084), (0.148, 0.008, 0, 0.052, 0.052)], role="texture", cap=(0.014, 0.014), views=("front",), d3=False)
f.soft("200", "baguette", "bag-l", BREAD, CRUST, [(0.04, 0.105, 0, 0.03, 0.03), (0.4, 0.105, 0, 0.032, 0.032)], role="texture", cap=(0.016, 0.01))

# ── 1:500 ─────────────────────────────────────────────────────────────────────
for side, m in SIDES:
    f.soft("500", f"leg-{side}", f"thigh-{side}", TROUSER_M, GREY, [(0.3, 0, 0, 0.09, 0.082), (0.52, 0, 0, 0.072, 0.066), (0.85, 0, 0, 0.056, 0.054)], cap=(0.02, 0.01))
    f.soft("500", f"shoe-heel-{side}", f"foot-{side}", SHOE_M, SEPIA, [(-0.004, -0.06, 0, 0.05, 0.05), (0.141, 0.007, 0, 0.042, 0.053)], role="texture", cap=(0.011, 0.012))
    f.soft("500", f"shoe-toe-{side}", f"toe-{side}", SHOE_M, SEPIA, [(-0.044, 0.039, 0, 0.038, 0.052), (0.045, 0.032, 0, 0.03, 0.048)], role="texture", cap=(0.012, 0.015))
    f.soft("500", f"forearm-{side}", f"forearm-{side}", COAT_M, COAT, [(-0.02, 0, 0.006 * m, 0.058, 0.06), (0.37, 0.002, 0.034 * m, 0.04, 0.038)], role="texture", cap=(0.016, 0.016))
    f.soft("500", f"bag-{side}", f"bag-{side}", KRAFT, BAG, [(0.15, 0, 0, 0.14, 0.078, 5), (0.44, 0, 0, 0.158, 0.088, 5)], cap=(0.012, 0.008))
f.soft("500", "coat", "lumbar", COAT_M, COAT, [(-0.5, 0.0, 0, 0.148, 0.214), (-0.2, 0.0, 0, 0.146, 0.2), (0.2, 0.0, 0, 0.136, 0.2), (0.42, 0.006, 0, 0.13, 0.25), (0.495, 0.008, 0, 0.09, 0.17)], cap=(0.012, 0.02), weights=LONG)
f.soft("500", "drop", "lumbar", COAT_M, COAT_DEEP, [(-0.48, -0.09, 0.08, 0.056, 0.09), (-0.28, -0.098, 0.09, 0.066, 0.106), (-0.06, -0.09, 0.08, 0.05, 0.08)], role="texture", on="coat", weights=LONG)
f.soft("500", "scarf", "neck", SCARF_M, SCARF_DEEP, [(-0.01, 0.0, 0, 0.094, 0.096), (0.09, 0.0, 0, 0.084, 0.09)], role="texture", cap=(0.016, 0.014))
f.soft("500", "head", "head", SKIN, FLESH, [(-0.08, -0.012, 0, 0.056, 0.052), (0.03, -0.004, 0, 0.098, 0.076), (0.13, 0.004, 0, 0.066, 0.06)], cap=(0.02, 0.014))
f.soft("500", "hair", "head", HAIR, SEPIA, [(0.0, 0.05, 0, 0.058, 0.078), (0.1, 0.03, 0, 0.082, 0.085), (0.148, 0.01, 0, 0.056, 0.056)], role="texture", cap=(0.02, 0.014), views=EP)
f.soft("500", "hair-front", "head", HAIR, SEPIA, [(0.085, 0.012, 0, 0.084, 0.084), (0.148, 0.01, 0, 0.056, 0.056)], role="texture", cap=(0.014, 0.014), views=("front",), d3=False)

# ── the ultramarine stroke on the ground ──────────────────────────────────────
f.ground("50", "toe-r", [(-0.2, 0.004), (-0.02, 0.011), (0.2, 0.006), (0.38, -0.003), (0.22, -0.018), (0.02, -0.021), (-0.18, -0.011)], [(-0.3, 0.004), (0.0, 0.011), (0.28, 0.007), (0.42, -0.004), (0.2, -0.019), (-0.14, -0.022), (-0.3, -0.011)], [(-0.1, -0.3), (0.1, -0.38), (0.3, -0.3), (0.34, -0.08), (0.28, 0.02), (0.22, -0.14), (0.05, -0.24)])
f.ground("100", "toe-r", [(-0.2, 0.004), (0.1, 0.012), (0.38, -0.003), (0.2, -0.02), (-0.02, -0.022), (-0.18, -0.011)], [(-0.3, 0.004), (0.06, 0.012), (0.42, -0.004), (0.16, -0.021), (-0.16, -0.023), (-0.3, -0.011)], [(-0.1, -0.3), (0.12, -0.39), (0.34, -0.2), (0.28, 0.02), (0.2, -0.14), (0.04, -0.24)])
f.ground("200", "toe-r", [(-0.21, 0.004), (0.1, 0.014), (0.4, -0.004), (0.12, -0.026), (-0.19, -0.014)], [(-0.32, 0.004), (0.06, 0.015), (0.44, -0.004), (0.06, -0.028), (-0.3, -0.015)], [(-0.1, -0.3), (0.14, -0.4), (0.36, -0.18), (0.26, 0.0), (0.1, -0.2)])
f.ground("500", "toe-r", [(-0.22, 0.0), (0.1, 0.02), (0.42, 0.0), (0.1, -0.04)], [(-0.34, 0.0), (0.06, 0.022), (0.46, 0.0), (0.06, -0.042)], [(-0.1, -0.3), (0.16, -0.42), (0.38, -0.16), (0.12, -0.14)])

f.notes = ("Drawn and modelled by hand for the aquarell style on the rig of the person carrying shopping bags, every scale on its own; the realistic asset was only read for the body height, the widths, the joint positions and where the bags hang.", "Von Hand für den Aquarell-Stil auf dem Rig der Person mit Einkaufstaschen gezeichnet und modelliert, jeder Massstab für sich; das realistische Asset wurde nur für Körperhöhe, Breiten, Gelenklagen und die Lage der Taschen gelesen.")
f.says("50", "rep",
       ("A loosely washed shopper: a sap-green wool coat in chest, waist and two skirt halves, each a pale first wash inside the pencil with a spindle of full green on the shadow side, an alizarin scarf with a hanging end, neutral-tint trousers below the hem, sepia shoes and hair; in each hand a yellow-ochre kraft bag with a full ochre shade and two graphite handle loops, a burnt-sienna baguette in the left bag and a paper-white leek with green leaves in the right one.", "Eine locker lavierte Person beim Einkauf: ein saftgrüner Wollmantel aus Brust, Taille und zwei Schosshälften, je eine helle Erstlavierung im Bleistift mit einer Spindel vollen Grüns auf der Schattenseite, ein alizarinroter Schal mit hängendem Ende, Hosen in Neutraltinte unter dem Saum, Schuhe und Haar in Sepia; in jeder Hand eine ockergelbe Papiertasche mit vollem Ockerschatten und zwei Graphit-Henkelschlaufen, ein Baguette in gebrannter Siena in der linken Tasche und ein papierweisser Lauch mit grünen Blättern in der rechten."),
       ("Height 1.80 m, 0.57 m across the bags at rest, 0.39 m deep; realistic head ratio of about 1:7.5; the coat ends above the knee; bags 0.32 m wide and 0.32 m tall. Joints sit on the bones, so the walk cycle keeps the anatomy and the bags hang from the hands.", "Höhe 1,80 m, 0,57 m über die Taschen in Ruhe, 0,39 m tief; realistisches Kopfverhältnis von etwa 1:7,5; der Mantel endet über dem Knie; Taschen 0,32 m breit und 0,32 m hoch. Die Gelenke liegen auf den Knochen, so dass der Gehzyklus die Anatomie behält und die Taschen an den Händen hängen."),
       ("Every limb segment is one soft body, the same in the three views; the hand is a mitten; each skirt half follows its thigh by half; the bag is a soft box; belt, coat front, lapels, handles and mouth are graphite strokes; the face is two sepia dots and a nose.", "Jedes Gliedsegment ist ein weicher Körper, derselbe in den drei Ansichten; die Hand ist ein Fäustling; jede Schosshälfte folgt ihrem Oberschenkel zur Hälfte; die Tasche ist eine weiche Schachtel; Gürtel, Mantelkante, Revers, Henkel und Mund sind Graphitstriche; das Gesicht besteht aus zwei Sepia-Punkten und einer Nase."),
       ("Fingers, ears, brows, buttons, pockets, the trouser seat under the coat, socks, soles, the folds of the bags.", "Finger, Ohren, Brauen, Knöpfe, Taschen, das Hosengesäss unter dem Mantel, Socken, Sohlen, die Falten der Taschen."))
f.says("50", "vol",
       ("The body of the drawing: one loaded brush stroke per limb segment, the coat in four soft bodies with proud spindles of full green, a scarf ring with a proud deeper side and a hanging end, two soft boxes of bags with proud shades, baguette and leek as strokes that stand out of the bags.", "Der Körper der Zeichnung: ein Strich mit vollem Pinsel je Gliedsegment, der Mantel in vier weichen Körpern mit vorstehenden Spindeln vollen Grüns, ein Schalring mit vorstehender tieferer Seite und hängendem Ende, zwei weiche Taschenschachteln mit vorstehenden Schatten, Baguette und Lauch als Striche, die aus den Taschen ragen."),
       ("1.80 m tall, 0.57 m across the bags, 0.39 m deep at rest.", "1,80 m gross, 0,57 m über die Taschen, 0,39 m tief in Ruhe."),
       ("Each limb segment is one body; the skirt halves are skinned to thigh and pelvis; the bags ride on their own bones under the hands; only the lower thigh is modelled, the rest lies under the coat.", "Jedes Gliedsegment ist ein Körper; die Schosshälften sind an Oberschenkel und Becken gebunden; die Taschen sitzen an ihren eigenen Knochen unter den Händen; nur der untere Oberschenkel ist modelliert, der Rest liegt unter dem Mantel."),
       ("Fingers, ears, skeleton, underlayers, seat; the ground stroke of the drawing (paint on the paper).", "Finger, Ohren, Skelett, Unterschichten, Gesäss; der Bodenstrich der Zeichnung (Farbe auf dem Papier)."))
f.says("100", "rep",
       ("The same shopper with a bigger brush: coat in chest, waist and skirt halves with one spindle of full green on chest and skirt, a full alizarin scarf, grey shanks with a deeper touch, sepia shoes and hair, two ochre bags with their shades, a sienna baguette stroke and a green leek stroke.", "Dieselbe Person mit grösserem Pinsel: Mantel aus Brust, Taille und Schosshälften mit je einer Spindel vollen Grüns auf Brust und Schoss, ein voller alizarinroter Schal, graue Unterschenkel mit tieferem Tupfer, Schuhe und Haar in Sepia, zwei ockerfarbene Taschen mit ihren Schatten, ein Siena-Baguettestrich und ein grüner Lauchstrich."),
       ("As at 1:50; the bodies are laid through two to four placed sections.", "Wie bei 1:50; die Körper sind durch zwei bis vier gesetzte Schnitte gelegt."),
       ("The face is two sepia dots; the thigh below the hem is the top of the shank stroke; leek and leaves are one stroke; two graphite strokes remain (belt, coat front).", "Das Gesicht besteht aus zwei Sepia-Punkten; der Oberschenkel unter dem Saum ist der Anfang des Unterschenkelstrichs; Lauch und Blätter sind ein Strich; zwei Graphitstriche bleiben (Gürtel, Mantelkante)."),
       ("Nose, mouth, neck, lapels, handles, scarf end, the shades of the arms.", "Nase, Mund, Hals, Revers, Henkel, Schalende, die Schatten der Arme."))
f.says("100", "vol",
       ("The bodies of the 1:100 drawing: one soft body per form, proud spindles on coat chest, left skirt half and shanks, eyes as two sepia drops, two bags with proud shades, baguette and leek.", "Die Körper der Zeichnung 1:100: ein weicher Körper je Form, vorstehende Spindeln auf Mantelbrust, linker Schosshälfte und Unterschenkeln, die Augen als zwei Sepia-Tropfen, zwei Taschen mit vorstehenden Schatten, Baguette und Lauch."),
       ("1.80 m tall, 0.57 m across the bags, 0.39 m deep at rest.", "1,80 m gross, 0,57 m über die Taschen, 0,39 m tief in Ruhe."),
       ("The neck lies inside the scarf; the shank body starts above the knee.", "Der Hals liegt im Schal; der Unterschenkelkörper beginnt über dem Knie."),
       ("Nose, mouth, lapels, handles, scarf end; the ground stroke.", "Nase, Mund, Revers, Henkel, Schalende; der Bodenstrich."))
f.says("200", "rep",
       ("A few wet touches: a head with a sepia hair touch over a full alizarin scarf touch, one green coat wash with a loose second wash and a skirt wash below it, grey shanks with one deep touch, sepia shoes, two ochre bags and the sienna stroke of the baguette.", "Wenige nasse Tupfer: ein Kopf mit Sepia-Haartupfer über einem vollen alizarinroten Schaltupfer, eine grüne Mantellavierung mit lockerer Zweitlavierung und eine Schosslavierung darunter, graue Unterschenkel mit einem tiefen Tupfer, Sepia-Schuhe, zwei ockerfarbene Taschen und der Sienastrich des Baguettes."),
       ("1.80 m tall, 0.57 m across the bags; every body through two to four placed sections.", "1,80 m gross, 0,57 m über die Taschen; jeder Körper durch zwei bis vier gesetzte Schnitte."),
       ("Chest and waist are one coat wash skinned to torso and lumbar, the skirt is one wash on the pelvis, the hand is the end of the forearm stroke.", "Brust und Taille sind eine an Torso und Lende gebundene Mantellavierung, der Schoss ist eine Lavierung am Becken, die Hand ist das Ende des Unterarmstrichs."),
       ("The face, every graphite stroke, leek, the shades of the bags.", "Das Gesicht, jeder Graphitstrich, Lauch, die Schatten der Taschen."))
f.says("200", "vol",
       ("One soft body per mass of the 1:200 drawing, two proud second-wash bodies (coat, left shank), two bags and the baguette.", "Ein weicher Körper je Masse der Zeichnung 1:200, zwei vorstehende Zweitlavierungskörper (Mantel, linker Unterschenkel), zwei Taschen und das Baguette."),
       ("1.80 m tall, 0.57 m across the bags, 0.39 m deep at rest.", "1,80 m gross, 0,57 m über die Taschen, 0,39 m tief in Ruhe."),
       ("Forearm and hand are one body on the forearm bone; the skirt is rigid on the pelvis.", "Unterarm und Hand sind ein Körper am Unterarmknochen; der Schoss ist starr am Becken."),
       ("Face, graphite, leek, neck; the ground stroke.", "Gesicht, Graphit, Lauch, Hals; der Bodenstrich."))
f.says("500", "rep",
       ("A blot that is still a watercolour shopper: a skin dot with a sepia touch over one alizarin dot of scarf, one green coat wash from shoulder to hem with a deep drop on its lower left, a grey leg stroke per side, unlined green forearm strokes and an ochre bag at the end of each.", "Ein Fleck, der noch eine Aquarell-Person beim Einkauf ist: ein Hautpunkt mit Sepia-Tupfer über einem alizarinroten Schalpunkt, eine grüne Mantellavierung von der Schulter bis zum Saum mit einem tiefen Tropfen links unten, ein grauer Beinstrich je Seite, linienlose grüne Unterarmstriche und eine ockerfarbene Tasche am Ende von jedem."),
       ("1.80 m tall, 0.50 m across the shoulders of the coat wash; two to five placed sections per body.", "1,80 m gross, 0,50 m über die Schultern der Mantellavierung; zwei bis fünf gesetzte Schnitte je Körper."),
       ("Head, coat, legs and bags carry a pencil contour, the rest none; upper arms, waist and skirt are part of the coat wash skinned to torso and pelvis; thigh and shank are one leg stroke.", "Kopf, Mantel, Beine und Taschen tragen eine Bleistiftkontur, der Rest keine; Oberarme, Taille und Schoss sind Teil der an Torso und Becken gebundenen Mantellavierung; Ober- und Unterschenkel sind ein Beinstrich."),
       ("Face, graphite, baguette and leek, hands, every second wash but the one drop.", "Gesicht, Graphit, Baguette und Lauch, Hände, jede Zweitlavierung ausser dem einen Tropfen."))
f.says("500", "vol",
       ("The few bodies of the 1:500 blot: head with hair touch, scarf, coat with its proud drop, a leg stroke and a shoe touch per side, two forearm strokes and two bags.", "Die wenigen Körper des Flecks 1:500: Kopf mit Haartupfer, Schal, Mantel mit vorstehendem Tropfen, je Seite ein Beinstrich und ein Schuhtupfer, zwei Unterarmstriche und zwei Taschen."),
       ("1.80 m tall, 0.57 m across the bags, 0.39 m deep at rest.", "1,80 m gross, 0,57 m über die Taschen, 0,39 m tief in Ruhe."),
       ("The legs are rigid strokes on the thigh bones; the forearm strokes stay on their bones because the bags hang from them.", "Die Beine sind starre Striche an den Oberschenkelknochen; die Unterarmstriche bleiben an ihren Knochen, weil die Taschen an ihnen hängen."),
       ("Upper arms, hands, neck as bodies of their own; the ground stroke.", "Oberarme, Hände, Hals als eigene Körper; der Bodenstrich."))
f.write()
