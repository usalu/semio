"""☕️ The barista in aquarell, drawn and modelled by hand at 1:50, 1:100, 1:200 and 1:500: a woman in an alizarin jersey top and ultramarine jeans behind a yellow-ochre waxed apron, sepia hair in a bun, a paper-white cup in the left hand and a steel milk jug in the right.

Usage: python3 🧰️aquarell/barista.py (after `<bun> 🧰️aquarell/frames.ts 👤️humans/barista`)
"""
import os
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "humans-board.py"), encoding="utf-8").read())

f = Figure("👤️humans/barista")
SKIN, HAIR, JERSEY, CANVAS, DENIM, SHOE, STEEL, CHINA = "skin", "hair", "cotton-jersey", "waxed-canvas", "denim", "canvas-sneaker", "stainless-steel", "porcelain"
TOP, TOP_DEEP, APRON, APRON_DEEP, JEANS, JEANS_DEEP, FLESH, SEPIA = "alizarin-pale", "alizarin", "yellow-ochre-pale", "yellow-ochre", "ultramarine-pale", "ultramarine", "burnt-sienna-pale", "sepia"
SIDES = (("l", 1), ("r", -1))
BIB = [{"bone": "torso", "weight": 0.7}, {"bone": "lumbar", "weight": 0.3}]
SKIRT = [{"bone": "pelvis", "weight": 1}]
EP = ("elevation", "plan")
TOPW = [{"bone": "torso", "weight": 0.6}, {"bone": "lumbar", "weight": 0.4}]

# ── 1:50: one soft body per form ──────────────────────────────────────────────
f.soft("50", "seat", "pelvis", DENIM, JEANS, [(-0.095, 0.012, 0, 0.092, 0.15), (0, 0.014, 0, 0.106, 0.166), (0.085, 0.012, 0, 0.098, 0.156)], cap=(0.03, 0.02))
for side, m in SIDES:
    f.soft("50", f"thigh-{side}", f"thigh-{side}", DENIM, JEANS, [(0, -0.004, 0.004 * m, 0.086, 0.079), (0.14, 0.002, 0.004 * m, 0.08, 0.073), (0.29, 0, 0, 0.063, 0.058), (0.416, -0.004, 0, 0.054, 0.05)], cap=(0.02, 0.02))
    f.soft("50", f"shank-{side}", f"shank-{side}", DENIM, JEANS, [(0, -0.004, 0, 0.054, 0.05), (0.12, -0.012, 0, 0.057, 0.051), (0.3, -0.006, 0, 0.043, 0.04), (0.395, 0, 0, 0.039, 0.037)], cap=(0.02, 0.006))
    f.soft("50", f"shank-shade-{side}", f"shank-{side}", DENIM, JEANS_DEEP, [(0.04, 0.022, 0.014, 0.013, 0.012), (0.13, 0.026, 0.014, 0.031, 0.027), (0.26, 0.022, 0.012, 0.023, 0.021), (0.37, 0.014, 0.01, 0.011, 0.01)], role="texture")
    f.soft("50", f"sneaker-{side}", f"toe-{side}", SHOE, "paper", [(-0.193, 0.037, 0, 0.03, 0.039), (-0.13, 0.047, 0, 0.043, 0.045), (-0.04, 0.04, 0, 0.037, 0.049), (0.02, 0.03, 0, 0.027, 0.049), (0.05, 0.024, 0, 0.021, 0.043)])
    f.soft("50", f"sole-{side}", f"toe-{side}", SHOE, "neutral-tint-pale", [(-0.193, 0.015, 0, 0.014, 0.039), (-0.13, 0.016, 0, 0.016, 0.049), (-0.03, 0.015, 0, 0.015, 0.053), (0.045, 0.013, 0, 0.013, 0.046)], role="texture")
    f.pencil("50", f"lace-{side}", f"toe-{side}", SHOE, [(-0.095, 0.088, -0.014), (-0.075, 0.086, 0.0), (-0.058, 0.079, 0.014)])
    f.soft("50", f"sleeve-{side}", f"arm-{side}", JERSEY, TOP, [(0, 0, 0, 0.052, 0.052), (0.12, 0.002, 0, 0.048, 0.047), (0.315, 0, 0, 0.041, 0.041)], cap=(0.03, 0.015))
    f.soft("50", f"sleeve-shade-{side}", f"arm-{side}", JERSEY, TOP_DEEP, [(0.03, 0.022, 0.014, 0.013, 0.013), (0.13, 0.028, 0.015, 0.027, 0.025), (0.3, 0.02, 0.011, 0.014, 0.014)], role="texture")
    f.soft("50", f"forearm-{side}", f"forearm-{side}", JERSEY, TOP, [(0, 0, 0, 0.042, 0.041), (0.12, 0.002, 0, 0.039, 0.037), (0.225, 0.003, 0, 0.033, 0.031)], cap=(0.015, 0.008))
    f.soft("50", f"forearm-shade-{side}", f"forearm-{side}", JERSEY, TOP_DEEP, [(0.02, 0.018, 0.011, 0.011, 0.011), (0.1, 0.024, 0.012, 0.022, 0.02), (0.2, 0.016, 0.009, 0.011, 0.011)], role="texture")
    f.pencil("50", f"cuff-{side}", f"forearm-{side}", JERSEY, [(0.218, 0.03, -0.02), (0.221, 0.038, 0.0), (0.218, 0.03, 0.02)])
    f.soft("50", f"hand-{side}", f"hand-{side}", SKIN, FLESH, [(0, 0, 0, 0.029, 0.022), (0.045, 0.008, 0, 0.04, 0.022), (0.095, 0.014, 0, 0.036, 0.02), (0.138, 0.018, 0, 0.024, 0.016)], cap=(0.005, 0.014))
f.soft("50", "top", "torso", JERSEY, TOP, [(-0.2, -0.002, 0, 0.1, 0.158), (-0.1, -0.006, 0, 0.096, 0.148), (0, -0.008, 0, 0.1, 0.146), (0.1, -0.012, 0, 0.108, 0.158), (0.19, -0.012, 0, 0.102, 0.176), (0.255, -0.002, 0, 0.09, 0.176), (0.297, 0.008, 0, 0.07, 0.14)], cap=(0.02, 0.03), weights=TOPW)
f.soft("50", "top-shade", "torso", JERSEY, TOP_DEEP, [(-0.17, -0.036, 0.09, 0.03, 0.04), (-0.07, -0.04, 0.094, 0.05, 0.062), (0.08, -0.046, 0.1, 0.056, 0.066), (0.2, -0.04, 0.104, 0.044, 0.06), (0.26, -0.03, 0.09, 0.022, 0.04)], role="texture", weights=TOPW)
f.soft("50", "neck", "neck", SKIN, FLESH, [(0, 0, 0, 0.048, 0.047), (0.07, 0, 0, 0.043, 0.043)], cap=(0.01, 0.008))
f.soft("50", "apron-skirt", "lumbar", CANVAS, APRON, [(-0.52, -0.076, 0, 0.04, 0.15, 3), (-0.396, -0.082, 0.002, 0.045, 0.156, 3), (-0.246, -0.089, 0, 0.05, 0.158, 3), (-0.116, -0.097, -0.002, 0.052, 0.156, 3), (-0.04, -0.103, 0, 0.042, 0.15, 3)], cap=(0.012, 0.012), weights=SKIRT)
f.soft("50", "apron-skirt-shade", "lumbar", CANVAS, APRON_DEEP, [(-0.495, -0.106, 0.06, 0.02, 0.06), (-0.345, -0.117, 0.07, 0.028, 0.08), (-0.175, -0.127, 0.07, 0.026, 0.07), (-0.07, -0.132, 0.06, 0.016, 0.04)], role="texture", on="apron-skirt", weights=SKIRT)
f.soft("50", "apron-hem-glaze", "lumbar", CANVAS, "shadow-blue", [(-0.52, -0.1, 0.05, 0.012, 0.03), (-0.5, -0.106, 0.085, 0.016, 0.055), (-0.475, -0.104, 0.11, 0.012, 0.03)], role="texture", on="apron-skirt", weights=SKIRT)
f.pencil("50", "apron-fold", "pelvis", CANVAS, [(-0.4, -0.103, -0.03), (-0.2, -0.114, -0.022), (-0.04, -0.122, -0.028)], on="apron-skirt")
f.pencil("50", "apron-tie", "pelvis", CANVAS, [(0.05, -0.112, -0.14), (0.058, -0.118, 0.0), (0.05, -0.112, 0.14)], on="apron-skirt")
f.soft("50", "apron-bib", "lumbar", CANVAS, APRON, [(-0.02, -0.1, 0, 0.03, 0.124, 3), (0.1, -0.097, 0.002, 0.032, 0.122, 3), (0.22, -0.104, 0, 0.034, 0.118, 3), (0.33, -0.11, -0.002, 0.03, 0.1, 3), (0.375, -0.108, 0, 0.024, 0.085, 3)], cap=(0.01, 0.01), weights=BIB)
f.soft("50", "apron-bib-shade", "lumbar", CANVAS, APRON_DEEP, [(0.0, -0.118, 0.05, 0.016, 0.04), (0.12, -0.12, 0.058, 0.02, 0.055), (0.26, -0.126, 0.05, 0.016, 0.04)], role="texture", on="apron-bib", weights=BIB)
f.pencil("50", "bib-pocket", "torso", CANVAS, [(0.13, -0.118, -0.04), (0.06, -0.112, -0.036), (0.04, -0.11, 0.0), (0.06, -0.112, 0.036), (0.13, -0.118, 0.04)], on="apron-bib")
for side, m in SIDES:
    f.pencil("50", f"bib-strap-{side}", "torso", CANVAS, [(0.2, -0.116, 0.08 * m), (0.26, -0.092, 0.062 * m), (0.3, -0.05, 0.05 * m)])
f.soft("50", "head", "head", SKIN, FLESH, [(-0.052, -0.014, 0, 0.05, 0.044), (-0.02, -0.01, 0, 0.079, 0.062), (0.03, -0.004, 0, 0.094, 0.074), (0.08, 0.002, 0, 0.095, 0.076), (0.12, 0.006, 0, 0.084, 0.07), (0.142, 0.008, 0, 0.058, 0.052)], cap=(0.02, 0.012))
f.soft("50", "hair", "head", HAIR, SEPIA, [(0.01, 0.05, 0, 0.045, 0.07), (0.06, 0.04, 0, 0.064, 0.08), (0.105, 0.028, 0, 0.076, 0.082), (0.135, 0.014, 0, 0.074, 0.07), (0.146, 0.01, 0, 0.05, 0.05)], cap=(0.02, 0.014), views=EP)
f.soft("50", "hair-front", "head", HAIR, SEPIA, [(0.098, 0.012, 0, 0.08, 0.08), (0.128, 0.012, 0, 0.074, 0.072), (0.146, 0.01, 0, 0.05, 0.05)], cap=(0.014, 0.014), views=("front",), d3=False)
f.blob("50", "hairline", "head", HAIR, SEPIA, (0.128, -0.05, 0), (0.02, 0.042, 0.062), role="texture", on="head", views=EP)
f.blob("50", "nose", "head", SKIN, FLESH, (0.03, -0.1, 0), (0.02, 0.019, 0.013), on="head")
for side, m in SIDES:
    f.blob("50", f"eye-{side}", "head", SKIN, SEPIA, (0.058, -0.094, 0.03 * m), (0.008, 0.008, 0.008), role="texture", on="head")
f.pencil("50", "mouth", "head", SKIN, [(-0.018, -0.089, -0.014), (-0.021, -0.091, 0.0), (-0.018, -0.089, 0.014)], on="head")
f.blob("50", "hair-bun", "hair-bun", HAIR, SEPIA, (0.03, 0, 0), (0.034, 0.036, 0.036))
f.soft("50", "cup", "cup", CHINA, "paper", [(0, 0, 0, 0.024, 0.024), (0.02, 0, 0, 0.039, 0.039), (0.045, 0, 0, 0.045, 0.045), (0.065, 0, 0, 0.046, 0.046)], cap=(0.006, 0))
f.soft("50", "cup-shade", "cup", CHINA, "ultramarine-pale", [(0.01, -0.02, 0.012, 0.014, 0.016), (0.036, -0.024, 0.014, 0.027, 0.028), (0.06, -0.022, 0.012, 0.026, 0.027)], role="texture", cap=(0.004, 0.002))
f.soft("50", "coffee", "cup", CHINA, "burnt-sienna", [(0.058, 0, 0, 0.037, 0.037), (0.0665, 0, 0, 0.039, 0.039)], role="texture", cap=(0, 0.002))
f.soft("50", "cup-handle", "cup", CHINA, "paper", [(0.02, 0.046, 0, 0.007, 0.006), (0.036, 0.058, 0, 0.008, 0.006), (0.052, 0.048, 0, 0.007, 0.006)], rot=None, on="cup")
f.soft("50", "milk-jug", "milk-jug", STEEL, "neutral-tint-pale", [(0, 0, 0, 0.041, 0.041), (0.05, 0, 0, 0.043, 0.043), (0.09, 0, 0, 0.037, 0.037), (0.115, 0, 0, 0.036, 0.036)], cap=(0.005, 0))
f.soft("50", "jug-shade", "milk-jug", STEEL, "neutral-tint", [(0.012, 0.018, -0.014, 0.02, 0.022), (0.052, 0.022, -0.016, 0.028, 0.028), (0.1, 0.018, -0.014, 0.024, 0.024)], role="texture", cap=(0.004, 0.002))
f.blob("50", "jug-light", "milk-jug", STEEL, "paper", (0.05, -0.032, 0.022, ), (0.03, 0.012, 0.012), role="texture")
f.soft("50", "jug-spout", "milk-jug", STEEL, "neutral-tint-pale", [(0.09, 0.034, 0, 0.008, 0.012), (0.108, 0.042, 0, 0.009, 0.012), (0.122, 0.05, 0, 0.005, 0.008)], rot=None, on="milk-jug")
f.soft("50", "jug-handle", "milk-jug", STEEL, "neutral-tint-pale", [(0.03, -0.046, 0, 0.006, 0.006), (0.045, -0.07, 0, 0.006, 0.006), (0.075, -0.072, 0, 0.006, 0.006), (0.092, -0.046, 0, 0.006, 0.006)], rot=None, on="milk-jug", steps=1)

# ── 1:100: small forms merge, one spindle per major form, the face is two dots ─
f.soft("100", "seat", "pelvis", DENIM, JEANS, [(-0.095, 0.012, 0, 0.092, 0.15), (0, 0.014, 0, 0.106, 0.166), (0.085, 0.012, 0, 0.098, 0.156)], cap=(0.03, 0.02))
for side, m in SIDES:
    f.soft("100", f"thigh-{side}", f"thigh-{side}", DENIM, JEANS, [(0, -0.004, 0.004 * m, 0.086, 0.079), (0.2, 0.002, 0.002 * m, 0.074, 0.068), (0.416, -0.004, 0, 0.054, 0.05)], cap=(0.02, 0.02))
    f.soft("100", f"shank-{side}", f"shank-{side}", DENIM, JEANS, [(0, -0.004, 0, 0.054, 0.05), (0.13, -0.012, 0, 0.057, 0.051), (0.395, 0, 0, 0.039, 0.037)], cap=(0.02, 0.006))
    f.soft("100", f"shank-shade-{side}", f"shank-{side}", DENIM, JEANS_DEEP, [(0.04, 0.024, 0.014, 0.014, 0.013), (0.15, 0.03, 0.014, 0.032, 0.03), (0.36, 0.018, 0.01, 0.013, 0.012)], role="texture")
    f.soft("100", f"sneaker-{side}", f"toe-{side}", SHOE, "paper", [(-0.19, 0.036, 0, 0.034, 0.04), (-0.1, 0.044, 0, 0.043, 0.048), (0.05, 0.026, 0, 0.025, 0.045)])
    f.soft("100", f"sleeve-{side}", f"arm-{side}", JERSEY, TOP, [(0, 0, 0, 0.052, 0.052), (0.14, 0.002, 0, 0.048, 0.047), (0.315, 0, 0, 0.041, 0.041)], cap=(0.03, 0.015))
    f.soft("100", f"forearm-{side}", f"forearm-{side}", JERSEY, TOP, [(0, 0, 0, 0.042, 0.041), (0.12, 0.002, 0, 0.039, 0.037), (0.225, 0.003, 0, 0.033, 0.031)], cap=(0.015, 0.008))
    f.soft("100", f"hand-{side}", f"hand-{side}", SKIN, FLESH, [(0, 0, 0, 0.03, 0.024), (0.07, 0.01, 0, 0.04, 0.023), (0.138, 0.018, 0, 0.025, 0.017)], cap=(0.005, 0.014))
f.soft("100", "top", "torso", JERSEY, TOP, [(-0.2, -0.002, 0, 0.1, 0.158), (-0.05, -0.008, 0, 0.097, 0.146), (0.1, -0.012, 0, 0.108, 0.16), (0.24, -0.006, 0, 0.094, 0.178), (0.297, 0.008, 0, 0.07, 0.14)], cap=(0.02, 0.03), weights=TOPW)
f.soft("100", "top-shade", "torso", JERSEY, TOP_DEEP, [(-0.16, -0.04, 0.094, 0.034, 0.045), (0.03, -0.05, 0.102, 0.056, 0.068), (0.24, -0.036, 0.096, 0.028, 0.045)], role="texture", weights=TOPW)
f.soft("100", "neck", "neck", SKIN, FLESH, [(0, 0, 0, 0.048, 0.047), (0.07, 0, 0, 0.043, 0.043)], cap=(0.01, 0.008))
f.soft("100", "apron-skirt", "lumbar", CANVAS, APRON, [(-0.52, -0.076, 0, 0.04, 0.15, 3), (-0.27, -0.088, 0.002, 0.05, 0.158, 3), (-0.04, -0.103, 0, 0.042, 0.15, 3)], cap=(0.012, 0.012), weights=SKIRT)
f.soft("100", "apron-skirt-shade", "lumbar", CANVAS, APRON_DEEP, [(-0.495, -0.108, 0.062, 0.022, 0.064), (-0.3, -0.122, 0.072, 0.03, 0.082), (-0.08, -0.134, 0.06, 0.018, 0.045)], role="texture", on="apron-skirt", weights=SKIRT)
f.pencil("100", "apron-fold", "pelvis", CANVAS, [(-0.4, -0.103, -0.03), (-0.2, -0.116, -0.022), (-0.04, -0.124, -0.028)], on="apron-skirt")
f.pencil("100", "apron-tie", "pelvis", CANVAS, [(0.05, -0.112, -0.14), (0.058, -0.12, 0.0), (0.05, -0.112, 0.14)], on="apron-skirt")
f.soft("100", "apron-bib", "lumbar", CANVAS, APRON, [(-0.02, -0.1, 0, 0.03, 0.124, 3), (0.16, -0.1, 0.002, 0.034, 0.12, 3), (0.375, -0.108, 0, 0.026, 0.088, 3)], cap=(0.01, 0.01), weights=BIB)
f.pencil("100", "bib-pocket", "torso", CANVAS, [(0.13, -0.12, -0.04), (0.045, -0.112, 0.0), (0.13, -0.12, 0.04)], on="apron-bib")
f.soft("100", "head", "head", SKIN, FLESH, [(-0.052, -0.014, 0, 0.05, 0.044), (0.0, -0.008, 0, 0.088, 0.07), (0.08, 0.002, 0, 0.095, 0.076), (0.142, 0.008, 0, 0.058, 0.052)], cap=(0.02, 0.012))
f.soft("100", "hair", "head", HAIR, SEPIA, [(0.01, 0.05, 0, 0.045, 0.07), (0.085, 0.034, 0, 0.074, 0.083), (0.146, 0.01, 0, 0.05, 0.05)], cap=(0.02, 0.014), views=EP)
f.soft("100", "hair-front", "head", HAIR, SEPIA, [(0.098, 0.012, 0, 0.08, 0.08), (0.146, 0.01, 0, 0.05, 0.05)], cap=(0.014, 0.014), views=("front",), d3=False)
for side, m in SIDES:
    f.blob("100", f"eye-{side}", "head", SKIN, SEPIA, (0.058, -0.092, 0.03 * m), (0.009, 0.009, 0.009), role="texture", on="head")
f.blob("100", "hair-bun", "hair-bun", HAIR, SEPIA, (0.03, 0, 0), (0.034, 0.036, 0.036))
f.soft("100", "cup", "cup", CHINA, "paper", [(0, 0, 0, 0.026, 0.026), (0.03, 0, 0, 0.043, 0.043), (0.065, 0, 0, 0.046, 0.046)], cap=(0.006, 0))
f.soft("100", "coffee", "cup", CHINA, "burnt-sienna", [(0.058, 0, 0, 0.037, 0.037), (0.0665, 0, 0, 0.039, 0.039)], role="texture", cap=(0, 0.002))
f.soft("100", "milk-jug", "milk-jug", STEEL, "neutral-tint-pale", [(0, 0, 0, 0.041, 0.041), (0.06, 0, 0, 0.042, 0.042), (0.115, 0, 0, 0.036, 0.036)], cap=(0.005, 0))
f.soft("100", "jug-shade", "milk-jug", STEEL, "neutral-tint", [(0.012, 0.02, -0.014, 0.022, 0.024), (0.055, 0.024, -0.016, 0.03, 0.03), (0.1, 0.02, -0.014, 0.025, 0.025)], role="texture", cap=(0.004, 0.002))
f.soft("100", "jug-spout", "milk-jug", STEEL, "neutral-tint-pale", [(0.088, 0.03, 0, 0.012, 0.015), (0.122, 0.05, 0, 0.007, 0.01)], rot=None, on="milk-jug")

# ── 1:200: one wash per mass, one second wash down the apron and one down the legs ─
f.soft("200", "seat", "pelvis", DENIM, JEANS, [(-0.095, 0.012, 0, 0.094, 0.152), (0.085, 0.012, 0, 0.1, 0.16)], cap=(0.03, 0.02))
for side, m in SIDES:
    f.soft("200", f"thigh-{side}", f"thigh-{side}", DENIM, JEANS, [(0, -0.004, 0.004 * m, 0.086, 0.079), (0.416, -0.004, 0, 0.056, 0.052)], cap=(0.02, 0.02))
    f.soft("200", f"shank-{side}", f"shank-{side}", DENIM, JEANS, [(0, -0.006, 0, 0.056, 0.052), (0.395, 0, 0, 0.04, 0.038)], cap=(0.02, 0.006))
    f.soft("200", f"sneaker-{side}", f"toe-{side}", SHOE, "paper", [(-0.185, 0.04, 0, 0.038, 0.044), (0.045, 0.03, 0, 0.029, 0.048)])
    f.soft("200", f"sleeve-{side}", f"arm-{side}", JERSEY, TOP, [(0, 0, 0, 0.054, 0.054), (0.315, 0, 0, 0.044, 0.044)], cap=(0.03, 0.015))
    f.soft("200", f"forearm-{side}", f"forearm-{side}", JERSEY, TOP, [(0, 0, 0, 0.044, 0.043), (0.24, 0.004, 0, 0.036, 0.034), (0.396, 0.016, 0, 0.03, 0.028)], cap=(0.015, 0.014))
f.soft("200", "leg-shade", "shank-l", DENIM, JEANS_DEEP, [(0.04, 0.03, 0.012, 0.022, 0.022), (0.2, 0.032, 0.012, 0.034, 0.032), (0.36, 0.022, 0.01, 0.02, 0.02)], role="texture")
f.soft("200", "top", "torso", JERSEY, TOP, [(-0.2, -0.002, 0, 0.1, 0.158), (0.05, -0.01, 0, 0.104, 0.152), (0.25, -0.004, 0, 0.094, 0.178), (0.34, 0.016, 0, 0.05, 0.07)], cap=(0.02, 0.03), weights=TOPW)
f.soft("200", "apron", "lumbar", CANVAS, APRON, [(-0.52, -0.02, 0, 0.042, 0.152, 3), (-0.2, -0.03, 0, 0.052, 0.158, 3), (0.1, -0.098, 0, 0.036, 0.128, 3), (0.375, -0.108, 0, 0.028, 0.09, 3)], cap=(0.012, 0.01), weights=[{"bone": "pelvis", "weight": 0.6}, {"bone": "torso", "weight": 0.4}])
f.soft("200", "apron-shade", "lumbar", CANVAS, APRON_DEEP, [(-0.48, -0.052, 0.07, 0.03, 0.07), (-0.2, -0.066, 0.076, 0.036, 0.08), (0.12, -0.122, 0.064, 0.024, 0.058)], role="texture", on="apron", weights=[{"bone": "pelvis", "weight": 0.6}, {"bone": "torso", "weight": 0.4}])
f.soft("200", "head", "head", SKIN, FLESH, [(-0.05, -0.014, 0, 0.056, 0.05), (0.04, -0.002, 0, 0.096, 0.076), (0.14, 0.008, 0, 0.062, 0.056)], cap=(0.02, 0.014))
f.soft("200", "hair", "head", HAIR, SEPIA, [(0.02, 0.05, 0, 0.05, 0.072), (0.1, 0.03, 0, 0.078, 0.084), (0.146, 0.01, 0, 0.052, 0.052)], role="texture", cap=(0.02, 0.014), views=EP)
f.soft("200", "hair-front", "head", HAIR, SEPIA, [(0.095, 0.012, 0, 0.08, 0.08), (0.146, 0.01, 0, 0.052, 0.052)], role="texture", cap=(0.014, 0.014), views=("front",), d3=False)
f.blob("200", "hair-bun", "hair-bun", HAIR, SEPIA, (0.03, 0, 0), (0.036, 0.038, 0.038))
f.soft("200", "cup", "cup", CHINA, "paper", [(0, 0, 0, 0.03, 0.03), (0.065, 0, 0, 0.047, 0.047)], cap=(0.006, 0.002))
f.soft("200", "milk-jug", "milk-jug", STEEL, "neutral-tint-pale", [(0, 0, 0, 0.042, 0.042), (0.115, 0, 0, 0.038, 0.038)], cap=(0.005, 0.002))

# ── 1:500: a head dot with a sepia touch, a torso wash, the apron, two leg washes, the two forearm strokes that carry cup and jug, one drop ─
f.soft("500", "top", "torso", JERSEY, TOP, [(-0.25, 0.004, 0, 0.1, 0.165), (0.05, -0.01, 0, 0.106, 0.185), (0.26, -0.004, 0, 0.094, 0.2), (0.33, 0.016, 0, 0.05, 0.08)], cap=(0.03, 0.03), weights=TOPW)
for side, m in SIDES:
    f.soft("500", f"leg-{side}", f"thigh-{side}", DENIM, JEANS, [(-0.02, -0.004, 0.004 * m, 0.088, 0.082), (0.42, -0.004, 0, 0.06, 0.056), (0.8, 0.0, 0, 0.046, 0.044)], cap=(0.02, 0.02))
    f.soft("500", f"sneaker-{side}", f"toe-{side}", SHOE, "neutral-tint-pale", [(-0.18, 0.04, 0, 0.038, 0.046), (0.04, 0.032, 0, 0.03, 0.048)], role="texture")
    f.soft("500", f"forearm-{side}", f"forearm-{side}", JERSEY, TOP, [(-0.02, 0, 0, 0.046, 0.045), (0.24, 0.004, 0, 0.04, 0.038), (0.396, 0.016, 0, 0.032, 0.03)], role="texture", cap=(0.02, 0.016))
f.soft("500", "apron", "lumbar", CANVAS, APRON, [(-0.52, -0.02, 0, 0.044, 0.154, 3), (-0.1, -0.04, 0, 0.05, 0.156, 3), (0.375, -0.106, 0, 0.03, 0.1, 3)], role="texture", cap=(0.012, 0.01), weights=[{"bone": "pelvis", "weight": 0.6}, {"bone": "torso", "weight": 0.4}])
f.soft("500", "drop", "lumbar", CANVAS, APRON_DEEP, [(-0.5, -0.05, 0.05, 0.036, 0.085), (-0.3, -0.058, 0.06, 0.044, 0.1), (-0.08, -0.07, 0.05, 0.034, 0.08)], role="texture", on="apron", weights=[{"bone": "pelvis", "weight": 0.6}, {"bone": "torso", "weight": 0.4}])
f.soft("500", "head", "head", SKIN, FLESH, [(-0.08, -0.012, 0, 0.05, 0.05), (0.04, -0.002, 0, 0.096, 0.078), (0.138, 0.008, 0, 0.064, 0.058)], cap=(0.02, 0.016))
f.soft("500", "hair", "head", HAIR, SEPIA, [(0.03, 0.056, 0, 0.056, 0.074), (0.11, 0.036, 0, 0.082, 0.084), (0.146, 0.016, 0, 0.056, 0.056)], role="texture", cap=(0.03, 0.014), views=EP)
f.soft("500", "hair-front", "head", HAIR, SEPIA, [(0.085, 0.014, 0, 0.082, 0.082), (0.146, 0.012, 0, 0.056, 0.056)], role="texture", cap=(0.014, 0.014), views=("front",), d3=False)
f.soft("500", "cup", "cup", CHINA, "paper", [(0, 0, 0, 0.034, 0.034), (0.065, 0, 0, 0.047, 0.047)], role="texture", cap=(0.006, 0.002))
f.soft("500", "milk-jug", "milk-jug", STEEL, "neutral-tint", [(0, 0, 0, 0.042, 0.042), (0.115, 0, 0, 0.038, 0.038)], role="texture", cap=(0.005, 0.002))

# ── the ultramarine stroke on the ground (paint on the paper, not modelled) ────
f.ground("50", "toe-r", [(-0.17, 0.004), (-0.02, 0.011), (0.2, 0.006), (0.36, -0.003), (0.22, -0.017), (0.02, -0.021), (-0.16, -0.011)], [(-0.21, 0.004), (0.0, 0.01), (0.2, 0.007), (0.31, -0.004), (0.16, -0.018), (-0.09, -0.021), (-0.2, -0.01)], [(-0.1, -0.2), (0.1, -0.26), (0.27, -0.21), (0.31, -0.06), (0.25, 0.02), (0.2, -0.1), (0.05, -0.17)])
f.ground("100", "toe-r", [(-0.17, 0.004), (0.1, 0.012), (0.36, -0.003), (0.2, -0.02), (-0.02, -0.022), (-0.16, -0.011)], [(-0.21, 0.004), (0.05, 0.012), (0.31, -0.004), (0.14, -0.02), (-0.1, -0.022), (-0.2, -0.01)], [(-0.1, -0.2), (0.12, -0.27), (0.3, -0.16), (0.26, 0.02), (0.18, -0.1), (0.04, -0.17)])
f.ground("200", "toe-r", [(-0.18, 0.004), (0.1, 0.014), (0.38, -0.004), (0.14, -0.026), (-0.17, -0.014)], [(-0.22, 0.004), (0.04, 0.014), (0.32, -0.004), (0.06, -0.026), (-0.21, -0.014)], [(-0.1, -0.2), (0.14, -0.28), (0.32, -0.14), (0.24, 0.0), (0.1, -0.14)])
f.ground("500", "toe-r", [(-0.2, 0.0), (0.1, 0.02), (0.4, 0.0), (0.1, -0.04)], [(-0.24, 0.0), (0.04, 0.02), (0.34, 0.0), (0.04, -0.04)], [(-0.1, -0.2), (0.16, -0.3), (0.34, -0.12), (0.12, -0.1)])

f.notes = ("Drawn and modelled by hand for the aquarell style on the rig of the barista, every scale on its own; the realistic asset was only read for the body height, the widths, the joint positions and where apron, cup and jug sit.", "Von Hand für den Aquarell-Stil auf dem Rig der Barista gezeichnet und modelliert, jeder Massstab für sich; das realistische Asset wurde nur für Körperhöhe, Breiten, Gelenklagen und die Lage von Schürze, Tasse und Kännchen gelesen.")
f.says("50", "rep",
       ("A loosely washed barista: an alizarin jersey top and ultramarine jeans behind a yellow-ochre waxed apron (bib and skirt), each a pale first wash inside the pencil with a spindle of full pigment on the shadow side (ahead and to her left), a cool blue glaze under the apron hem, pale burnt-sienna skin, sepia hair with a bun, sneakers and cup left as bare paper, a grey steel milk jug with a paper light.", "Eine locker lavierte Barista: alizarinrotes Jerseyoberteil und ultramarine Jeans hinter einer ockergelben Wachstuchschürze (Latz und Rock), je eine helle Erstlavierung im Bleistift mit einer Spindel vollen Pigments auf der Schattenseite (vorn und links von ihr), eine kühle blaue Lasur unter dem Schürzensaum, Haut in heller gebrannter Siena, Sepia-Haar mit Dutt, Turnschuhe und Tasse als blankes Papier, ein graues Stahlkännchen mit Papierlicht."),
       ("Height 1.73 m, 0.41 m across the hanging arms, 0.34 m deep at rest; realistic head ratio of about 1:7.5; the apron hangs from the chest to the knees. Joints sit on the bones, so pouring, steaming and serving keep the anatomy.", "Höhe 1,73 m, 0,41 m über die hängenden Arme, 0,34 m tief in Ruhe; realistisches Kopfverhältnis von etwa 1:7,5; die Schürze hängt von der Brust bis zu den Knien. Die Gelenke liegen auf den Knochen, so dass Giessen, Aufschäumen und Servieren die Anatomie behalten."),
       ("Every limb segment is one soft body, the same in the three views; the hand is a mitten without fingers; bib and skirt are two soft slabs; the cup is a pebble with a brown coffee disc, the jug a tapering stroke with spout and loop handle; pocket, straps, tie, fold, cuffs, laces and mouth are single graphite strokes; the face is two sepia dots and a nose.", "Jedes Gliedsegment ist ein weicher Körper, derselbe in den drei Ansichten; die Hand ist ein Fäustling ohne Finger; Latz und Rock sind zwei weiche Platten; die Tasse ist ein Kiesel mit brauner Kaffeescheibe, das Kännchen ein sich verjüngender Strich mit Ausguss und Henkelschlaufe; Tasche, Träger, Bindeband, Falte, Bündchen, Schnürsenkel und Mund sind einzelne Graphitstriche; das Gesicht besteht aus zwei Sepia-Punkten und einer Nase."),
       ("Fingers and thumbs, ears, brows, lips, kneecaps, socks, neckline rib, sole and toe-cap lines, the latte art and the milk stream.", "Finger und Daumen, Ohren, Brauen, Lippen, Kniescheiben, Socken, Halsbündchen, Sohlen- und Kappenlinien, die Latte Art und der Milchstrahl."))
f.says("50", "vol",
       ("The body of the drawing: one loaded brush stroke per limb segment, round at both ends, in the pale first wash; apron bib and skirt are soft slabs lying proud on the front; each spindle of full pigment and the blue glaze are bodies of their own that swell out of the first wash on the shadow side, so the two-tone wash is there from every angle.", "Der Körper der Zeichnung: ein Strich mit vollem Pinsel je Gliedsegment, an beiden Enden rund, in der hellen Erstlavierung; Schürzenlatz und -rock sind weiche Platten, die vorn aufliegen; jede Spindel vollen Pigments und die blaue Lasur sind eigene Körper, die auf der Schattenseite aus der Erstlavierung quellen, so dass die zweitonige Lavierung aus jedem Winkel da ist."),
       ("1.73 m tall, 0.41 m across the arms, 0.34 m deep at rest; head 0.22 m; apron 0.31 m wide, 0.91 m long; cup 0.09 m, jug 0.12 m tall.", "1,73 m gross, 0,41 m über die Arme, 0,34 m tief in Ruhe; Kopf 0,22 m; Schürze 0,31 m breit, 0,91 m lang; Tasse 0,09 m, Kännchen 0,12 m hoch."),
       ("Each limb segment is one body; the hand is a mitten on the hand bone, the sneaker one body on the toe bone with a grey sole; the bib hangs between chest and waist (skinned to torso and lumbar), the skirt from the pelvis; graphite strokes are thin strands on the surface.", "Jedes Gliedsegment ist ein Körper; die Hand ist ein Fäustling am Handknochen, der Turnschuh ein Körper am Zehenknochen mit grauer Sohle; der Latz hängt zwischen Brust und Taille (an Torso und Lende gebunden), der Rock am Becken; Graphitstriche sind dünne Stränge auf der Oberfläche."),
       ("Fingers, ears, skeleton, underwear and socks, seams; the ground stroke of the drawing (paint on the paper).", "Finger, Ohren, Skelett, Unterwäsche und Socken, Nähte; der Bodenstrich der Zeichnung (Farbe auf dem Papier)."))
f.says("100", "rep",
       ("The same barista with a bigger brush: pale first washes for top, apron, jeans, skin and paper sneakers, one spindle of full pigment on the top, the apron skirt and each shank, sepia hair and bun, the cup with its coffee disc and the jug with one grey shade.", "Dieselbe Barista mit grösserem Pinsel: helle Erstlavierungen für Oberteil, Schürze, Jeans, Haut und papierweisse Turnschuhe, je eine Spindel vollen Pigments auf Oberteil, Schürzenrock und jedem Unterschenkel, Sepia-Haar mit Dutt, die Tasse mit Kaffeescheibe und das Kännchen mit einem grauen Schatten."),
       ("As at 1:50: 1.73 m tall, 0.41 m across the arms; the bodies are laid through three to five placed sections instead of four to seven.", "Wie bei 1:50: 1,73 m gross, 0,41 m über die Arme; die Körper sind durch drei bis fünf gesetzte Schnitte gelegt statt durch vier bis sieben."),
       ("Sole merged into the sneaker, hairline into the hair cap, handle into the cup; the face is two sepia dots; four graphite strokes remain (apron fold, tie, pocket, none on the limbs).", "Sohle im Turnschuh aufgegangen, Haaransatz in der Haarkappe, Henkel in der Tasse; das Gesicht besteht aus zwei Sepia-Punkten; vier Graphitstriche bleiben (Schürzenfalte, Bindeband, Tasche, keine an den Gliedern)."),
       ("Nose, mouth, cuffs, laces, straps, the blue glaze, the shades of sleeves, forearms and bib, the paper light and the handle of the jug.", "Nase, Mund, Bündchen, Schnürsenkel, Träger, die blaue Lasur, die Schatten von Ärmeln, Unterarmen und Latz, das Papierlicht und der Henkel des Kännchens."))
f.says("100", "vol",
       ("The bodies of the 1:100 drawing: one soft body per form, a proud spindle of full pigment on top, apron skirt and shanks, eyes as two sepia drops.", "Die Körper der Zeichnung 1:100: ein weicher Körper je Form, je eine vorstehende Spindel vollen Pigments auf Oberteil, Schürzenrock und Unterschenkeln, die Augen als zwei Sepia-Tropfen."),
       ("1.73 m tall, 0.41 m across the arms, 0.34 m deep at rest.", "1,73 m gross, 0,41 m über die Arme, 0,34 m tief in Ruhe."),
       ("Sneaker and sole are one body, the cup has no handle, the jug keeps its spout; three graphite strands.", "Turnschuh und Sohle sind ein Körper, die Tasse hat keinen Henkel, das Kännchen behält seinen Ausguss; drei Graphitstränge."),
       ("Nose, mouth, hairline, cuffs, laces, straps, glaze, the smaller shades; the ground stroke.", "Nase, Mund, Haaransatz, Bündchen, Schnürsenkel, Träger, Lasur, die kleineren Schatten; der Bodenstrich."))
f.says("200", "rep",
       ("A few wet touches: head with a sepia hair touch and bun, the alizarin top, one ochre apron wash from chest to knee with one loose second wash down its left, thigh and shank per leg in pale ultramarine with one deep touch on the left shank, paper shoes, cup and jug as two small touches.", "Wenige nasse Tupfer: Kopf mit Sepia-Haartupfer und Dutt, das alizarinrote Oberteil, eine ockerfarbene Schürzenlavierung von der Brust bis zum Knie mit einer lockeren Zweitlavierung links daran hinunter, Ober- und Unterschenkel je Bein in hellem Ultramarin mit einem tiefen Tupfer am linken Unterschenkel, papierweisse Schuhe, Tasse und Kännchen als zwei kleine Tupfer."),
       ("1.73 m tall, 0.41 m across the arms; every body through two to four placed sections.", "1,73 m gross, 0,41 m über die Arme; jeder Körper durch zwei bis vier gesetzte Schnitte."),
       ("Bib and skirt are one apron wash, the neck is the top's collar end, the hand is the end of the forearm stroke; upper and lower arm stay two strokes so the elbow bends over cup and jug.", "Latz und Rock sind eine Schürzenlavierung, der Hals ist das Kragenende des Oberteils, die Hand ist das Ende des Unterarmstrichs; Ober- und Unterarm bleiben zwei Striche, damit der Ellbogen über Tasse und Kännchen beugt."),
       ("The face, every graphite stroke, coffee, spout, the shade of the top.", "Das Gesicht, jeder Graphitstrich, Kaffee, Ausguss, der Schatten des Oberteils."))
f.says("200", "vol",
       ("One soft body per mass of the 1:200 drawing, the apron one slab skinned to pelvis and torso, two proud second-wash bodies (apron, left shank).", "Ein weicher Körper je Masse der Zeichnung 1:200, die Schürze eine an Becken und Torso gebundene Platte, zwei vorstehende Zweitlavierungskörper (Schürze, linker Unterschenkel)."),
       ("1.73 m tall, 0.41 m across the arms, 0.34 m deep at rest.", "1,73 m gross, 0,41 m über die Arme, 0,34 m tief in Ruhe."),
       ("Forearm and hand are one body on the forearm bone, neck and top one body on the torso.", "Unterarm und Hand sind ein Körper am Unterarmknochen, Hals und Oberteil ein Körper am Torso."),
       ("Face, graphite, coffee, spout; the ground stroke.", "Gesicht, Graphit, Kaffee, Ausguss; der Bodenstrich."))
f.says("500", "rep",
       ("A blot that is still a watercolour barista: a skin dot with a sepia touch, an alizarin torso wash that takes the upper arms, the ochre apron as her sign with one drop of full ochre on its lower left, one pale ultramarine wash per leg, and the two forearm strokes that hold a paper cup and a grey jug in front of her.", "Ein Fleck, der noch eine Aquarell-Barista ist: ein Hautpunkt mit Sepia-Tupfer, eine alizarinrote Torsolavierung, die die Oberarme aufnimmt, die ockerfarbene Schürze als ihr Zeichen mit einem Tropfen vollen Ockers links unten, eine hellultramarine Lavierung je Bein und die zwei Unterarmstriche, die eine papierweisse Tasse und ein graues Kännchen vor ihr halten."),
       ("1.73 m tall, 0.40 m across the shoulders of the torso wash; three placed sections per body at most.", "1,73 m gross, 0,40 m über die Schultern der Torsolavierung; höchstens drei gesetzte Schnitte je Körper."),
       ("Upper arms, neck and seat are part of the torso wash; thigh, shank and sock are one leg wash on the thigh bone; hair and bun are one touch.", "Oberarme, Hals und Gesäss sind Teil der Torsolavierung; Ober-, Unterschenkel und Socke sind eine Beinlavierung am Oberschenkelknochen; Haar und Dutt sind ein Tupfer."),
       ("Face, graphite, bun as a form of its own, coffee, every second wash but the one drop.", "Gesicht, Graphit, Dutt als eigene Form, Kaffee, jede Zweitlavierung ausser dem einen Tropfen."))
f.says("500", "vol",
       ("The few bodies of the 1:500 blot: head with hair touch, torso wash, apron slab with its proud drop, a leg stroke and a shoe touch per side, two forearm strokes, cup and jug.", "Die wenigen Körper des Flecks 1:500: Kopf mit Haartupfer, Torsolavierung, Schürzenplatte mit vorstehendem Tropfen, je Seite ein Beinstrich und ein Schuhtupfer, zwei Unterarmstriche, Tasse und Kännchen."),
       ("1.73 m tall, 0.40 m across the shoulders, 0.34 m deep at rest.", "1,73 m gross, 0,40 m über die Schultern, 0,34 m tief in Ruhe."),
       ("The forearm strokes stay on their bones because the pose carries cup and jug in front of the trunk; the legs are rigid strokes on the thigh bones.", "Die Unterarmstriche bleiben an ihren Knochen, weil die Pose Tasse und Kännchen vor dem Rumpf trägt; die Beine sind starre Striche an den Oberschenkelknochen."),
       ("Upper arms, hands, neck, seat and bun as bodies of their own; the ground stroke.", "Oberarme, Hände, Hals, Gesäss und Dutt als eigene Körper; der Bodenstrich."))
f.write()
