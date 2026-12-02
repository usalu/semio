"""🩺️ The patient with an IV pole in aquarell, drawn and modelled by hand at 1:50, 1:100, 1:200 and 1:500: a pale ultramarine hospital gown over bare legs in pale burnt sienna, grey felt slippers and grey hair, the right hand on the handle of a pole drawn as one neutral-tint brush line on a five-legged base with sepia castors, a pump box and a saline bag left as paper with a blue touch.

Usage: python3 🧰️aquarell/patient-with-iv-pole.py (after `<bun> 🧰️aquarell/frames.ts 👤️humans/patient-with-iv-pole` and `<bun> 🧰️aquarell/pose-b.ts patient-with-iv-pole`)
"""
import os
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "humans-board.py"), encoding="utf-8").read())

f = Figure("👤️humans/patient-with-iv-pole")
SKIN, HAIR, COTTON, LEG, FELT, STEEL, CASTOR, SALINE, PUMP = "skin", "hair", "gown-cotton", "leg-skin", "felt-slipper", "chromed-steel", "castor-polymer", "saline", "pump-housing"
GOWN, GOWN_DEEP, FLESH, FLESH_DEEP, GREY, GREY_DEEP, SEPIA = "ultramarine-pale", "ultramarine", "burnt-sienna-pale", "burnt-sienna", "neutral-tint-pale", "neutral-tint", "sepia"
SIDES = (("l", 1), ("r", -1))
EP = ("elevation", "plan")
TRUNK = [{"bone": "torso", "weight": 0.6}, {"bone": "lumbar", "weight": 0.4}]
LONG = [{"bone": "torso", "weight": 0.5}, {"bone": "pelvis", "weight": 0.5}]
LEGS = (("1", 0.0, 0.25), ("2", -0.25, 0.085), ("3", -0.16, -0.21), ("4", 0.16, -0.21), ("5", 0.25, 0.085))

# ── 1:50 ──────────────────────────────────────────────────────────────────────
for side, m in SIDES:
    hem = [{"bone": f"thigh-{side}", "weight": 0.5}, {"bone": "pelvis", "weight": 0.5}]
    f.soft("50", f"thigh-{side}", f"thigh-{side}", LEG, FLESH, [(0.24, 0, 0, 0.086, 0.078), (0.35, 0, 0, 0.076, 0.07), (0.435, 0, 0, 0.066, 0.062)], cap=(0.02, 0.02))
    f.soft("50", f"shank-{side}", f"shank-{side}", LEG, FLESH, [(-0.02, 0.002, 0, 0.064, 0.058), (0.1, -0.004, 0, 0.068, 0.06), (0.3, -0.002, 0, 0.05, 0.046), (0.42, 0, 0, 0.044, 0.042)], cap=(0.02, 0.01))
    f.soft("50", f"shank-shade-{side}", f"shank-{side}", LEG, FLESH_DEEP, [(0.03, 0.028, 0.014, 0.015, 0.014), (0.12, 0.03, 0.016, 0.034, 0.03), (0.28, 0.024, 0.012, 0.024, 0.022), (0.4, 0.018, 0.01, 0.012, 0.012)], role="texture")
    f.soft("50", f"slipper-heel-{side}", f"foot-{side}", FELT, GREY, [(-0.007, -0.075, 0, 0.033, 0.045), (0.032, -0.054, 0, 0.038, 0.049), (0.099, -0.019, 0, 0.035, 0.051), (0.159, 0.012, 0, 0.031, 0.05)], cap=(0.011, 0.012))
    f.soft("50", f"slipper-toe-{side}", f"toe-{side}", FELT, GREY, [(-0.036, 0.032, 0, 0.03, 0.051), (0.021, 0.03, 0, 0.028, 0.05), (0.05, 0.026, 0, 0.024, 0.044)], cap=(0.012, 0.015))
    f.soft("50", f"slipper-shade-{side}", f"toe-{side}", FELT, GREY_DEEP, [(-0.1, 0.05, 0.004, 0.02, 0.036), (-0.03, 0.044, 0.004, 0.022, 0.04), (0.04, 0.034, 0.004, 0.016, 0.034)], role="texture")
    f.soft("50", f"gown-skirt-{side}", "pelvis", COTTON, GOWN, [(0.03, 0.002, 0.074 * m, 0.138, 0.126), (-0.12, 0.002, 0.078 * m, 0.146, 0.132), (-0.28, 0.0, 0.082 * m, 0.152, 0.136), (-0.4, 0.0, 0.084 * m, 0.15, 0.132)], cap=(0.012, 0.01), weights=hem)
    f.soft("50", f"sleeve-{side}", f"arm-{side}", COTTON, GOWN, [(-0.02, 0, 0, 0.064, 0.066), (0.12, 0.002, 0, 0.062, 0.064), (0.33, 0, 0, 0.054, 0.056)], cap=(0.03, 0.012))
    f.soft("50", f"sleeve-shade-{side}", f"arm-{side}", COTTON, GOWN_DEEP, [(0.02, 0.03, 0.016, 0.015, 0.015), (0.14, 0.034, 0.018, 0.03, 0.028), (0.3, 0.028, 0.012, 0.016, 0.016)], role="texture")
    f.soft("50", f"forearm-{side}", f"forearm-{side}", SKIN, FLESH, [(0, 0, 0.008 * m, 0.046, 0.046), (0.12, 0, 0.018 * m, 0.042, 0.042), (0.25, 0, 0.028 * m, 0.034, 0.034)], cap=(0.016, 0.008))
    f.soft("50", f"hand-{side}", f"hand-{side}", SKIN, FLESH, [(0, 0, 0, 0.03, 0.026), (0.05, 0.002, 0, 0.04, 0.03), (0.1, 0.004, 0, 0.03, 0.024)], cap=(0.006, 0.014))
f.soft("50", "gown-skirt-shade", "pelvis", COTTON, GOWN_DEEP, [(-0.02, -0.108, 0.07, 0.04, 0.05), (-0.16, -0.114, 0.084, 0.05, 0.078), (-0.3, -0.118, 0.09, 0.05, 0.08), (-0.39, -0.114, 0.084, 0.036, 0.056)], role="texture", on="gown-skirt-l", weights=[{"bone": "thigh-l", "weight": 0.5}, {"bone": "pelvis", "weight": 0.5}])
f.soft("50", "gown-waist", "lumbar", COTTON, GOWN, [(-0.08, 0, 0, 0.132, 0.186), (0.05, -0.004, 0, 0.134, 0.184), (0.2, 0, 0, 0.134, 0.19)], cap=(0.012, 0.012))
f.pencil("50", "gown-tie", "lumbar", COTTON, [(0.0, 0.02, -0.186), (0.0, -0.1, -0.13), (0.0, -0.14, 0.0), (0.0, -0.1, 0.13), (0.0, 0.02, 0.186)], on="gown-waist", r=0.004)
f.soft("50", "gown", "torso", COTTON, GOWN, [(-0.03, 0.003, 0, 0.134, 0.19), (0.1, 0.004, 0, 0.138, 0.198), (0.2, 0.006, 0, 0.138, 0.206), (0.27, 0.008, 0, 0.12, 0.204), (0.31, 0.01, 0, 0.088, 0.166)], cap=(0.012, 0.02))
f.soft("50", "gown-shade", "torso", COTTON, GOWN_DEEP, [(-0.01, -0.068, 0.078, 0.05, 0.068), (0.1, -0.076, 0.088, 0.068, 0.094), (0.2, -0.072, 0.092, 0.064, 0.092), (0.28, -0.056, 0.078, 0.034, 0.054)], role="texture", on="gown")
f.pencil("50", "gown-neckline", "torso", COTTON, [(0.3, -0.07, -0.06), (0.25, -0.128, 0.0), (0.3, -0.07, 0.06)], on="gown")
f.soft("50", "neck", "neck", SKIN, FLESH, [(-0.03, 0, 0, 0.06, 0.06), (0.12, 0, 0, 0.054, 0.054)], cap=(0.01, 0.008))
f.soft("50", "head", "head", SKIN, FLESH, [(-0.078, -0.012, 0, 0.048, 0.044), (-0.04, -0.008, 0, 0.078, 0.062), (0.01, -0.004, 0, 0.094, 0.071), (0.06, -0.002, 0, 0.098, 0.074), (0.105, 0.002, 0, 0.088, 0.07), (0.132, 0.004, 0, 0.06, 0.054)], cap=(0.02, 0.012))
f.soft("50", "hair", "head", HAIR, GREY_DEEP, [(0.0, 0.054, 0, 0.044, 0.074), (0.05, 0.042, 0, 0.062, 0.08), (0.1, 0.028, 0, 0.078, 0.083), (0.135, 0.012, 0, 0.074, 0.07), (0.148, 0.008, 0, 0.05, 0.05)], cap=(0.02, 0.014), views=EP)
f.soft("50", "hair-front", "head", HAIR, GREY_DEEP, [(0.105, 0.01, 0, 0.082, 0.08), (0.132, 0.01, 0, 0.074, 0.07), (0.148, 0.008, 0, 0.05, 0.05)], cap=(0.012, 0.014), views=("front",), d3=False)
f.blob("50", "nose", "head", SKIN, FLESH, (0.016, -0.106, 0), (0.024, 0.02, 0.014), on="head")
for side, m in SIDES:
    f.blob("50", f"eye-{side}", "head", SKIN, SEPIA, (0.048, -0.094, 0.03 * m), (0.008, 0.008, 0.008), role="texture", on="head")
f.pencil("50", "mouth", "head", SKIN, [(-0.032, -0.088, -0.014), (-0.034, -0.09, 0.0), (-0.032, -0.088, 0.014)], on="head")
f.soft("50", "iv-tube", "iv-pole", STEEL, GREY_DEEP, [(-0.96, 0, 0, 0.014, 0.014), (0.0, 0.003, 0, 0.014, 0.014), (1.02, 0, 0, 0.014, 0.014)], role="texture", cap=(0.006, 0.006))
f.blob("50", "iv-hub", "iv-pole", CASTOR, GREY_DEEP, (-0.935, 0, 0), (0.06, 0.03, 0.03), role="texture")
for name, v, w in LEGS:
    f.soft("50", f"iv-leg-{name}", "iv-pole", STEEL, GREY_DEEP, [(-0.945, 0, 0, 0.012, 0.012), (-0.945, v * 0.5, w * 0.5, 0.012, 0.012), (-0.95, v * 0.94, w * 0.94, 0.012, 0.012)], rot=None, role="texture", steps=0)
    f.blob("50", f"iv-castor-{name}", "iv-pole", CASTOR, SEPIA, (-0.975, v * 0.94, w * 0.94), (0.025, 0.024, 0.017), role="texture")
f.soft("50", "iv-crossbar", "iv-pole", STEEL, GREY_DEEP, [(1.0, 0, -0.136, 0.008, 0.008), (1.0, 0, 0.136, 0.008, 0.008)], rot=SIDE, role="texture", cap=(0.004, 0.004))
f.soft("50", "iv-bag", "iv-pole", SALINE, "paper", [(0.8, 0, 0.11, 0.016, 0.045, 3), (0.88, 0, 0.11, 0.022, 0.06, 3), (0.985, 0, 0.11, 0.016, 0.05, 3)], cap=(0.008, 0.006))
f.soft("50", "iv-bag-shade", "iv-pole", SALINE, "shadow-blue", [(0.81, -0.006, 0.12, 0.014, 0.03, 3), (0.86, -0.008, 0.122, 0.018, 0.04, 3), (0.92, -0.006, 0.12, 0.014, 0.032, 3)], role="texture", on="iv-bag")
f.pencil("50", "iv-line", "iv-pole", SALINE, [(0.795, 0.0, 0.11), (0.6, -0.02, 0.07), (0.33, -0.05, 0.02)], r=0.0025)
f.soft("50", "iv-pump", "iv-pole", PUMP, GREY, [(0.155, -0.062, 0, 0.048, 0.068, 5), (0.24, -0.064, 0, 0.05, 0.07, 5), (0.325, -0.062, 0, 0.048, 0.068, 5)], cap=(0.008, 0.008), steps=0)
f.soft("50", "iv-pump-shade", "iv-pole", PUMP, GREY_DEEP, [(0.17, -0.09, 0.02, 0.024, 0.04, 4), (0.24, -0.092, 0.022, 0.026, 0.044, 4), (0.31, -0.09, 0.02, 0.024, 0.04, 4)], role="texture", on="iv-pump", steps=0)
f.soft("50", "iv-handle", "iv-grip", STEEL, GREY_DEEP, [(0, 0, -0.22, 0.014, 0.014), (0, 0, 0.04, 0.014, 0.014)], rot=SIDE, role="texture", cap=(0.006, 0.006))

# ── 1:100 ─────────────────────────────────────────────────────────────────────
for side, m in SIDES:
    hem = [{"bone": f"thigh-{side}", "weight": 0.5}, {"bone": "pelvis", "weight": 0.5}]
    f.soft("100", f"shank-{side}", f"shank-{side}", LEG, FLESH, [(-0.08, 0.002, 0, 0.07, 0.064), (0.1, -0.004, 0, 0.068, 0.06), (0.42, 0, 0, 0.044, 0.042)], cap=(0.02, 0.01))
    f.soft("100", f"shank-shade-{side}", f"shank-{side}", LEG, FLESH_DEEP, [(0.03, 0.03, 0.014, 0.017, 0.016), (0.14, 0.032, 0.016, 0.034, 0.03), (0.39, 0.02, 0.01, 0.014, 0.014)], role="texture")
    f.soft("100", f"slipper-heel-{side}", f"foot-{side}", FELT, GREY, [(-0.005, -0.073, 0, 0.034, 0.046), (0.063, -0.034, 0, 0.038, 0.05), (0.153, 0.009, 0, 0.034, 0.052)], cap=(0.011, 0.012))
    f.soft("100", f"slipper-toe-{side}", f"toe-{side}", FELT, GREY, [(-0.039, 0.034, 0, 0.032, 0.052), (0.05, 0.026, 0, 0.024, 0.044)], cap=(0.012, 0.015))
    f.soft("100", f"gown-skirt-{side}", "pelvis", COTTON, GOWN, [(0.03, 0.002, 0.074 * m, 0.138, 0.126), (-0.2, 0.0, 0.08 * m, 0.15, 0.134), (-0.4, 0.0, 0.084 * m, 0.15, 0.132)], cap=(0.012, 0.01), weights=hem)
    f.soft("100", f"sleeve-{side}", f"arm-{side}", COTTON, GOWN, [(-0.02, 0, 0, 0.064, 0.066), (0.33, 0, 0, 0.054, 0.056)], cap=(0.03, 0.012))
    f.soft("100", f"forearm-{side}", f"forearm-{side}", SKIN, FLESH, [(0, 0, 0.008 * m, 0.046, 0.046), (0.25, 0, 0.028 * m, 0.034, 0.034)], cap=(0.016, 0.008))
    f.soft("100", f"hand-{side}", f"hand-{side}", SKIN, FLESH, [(0, 0, 0, 0.032, 0.028), (0.1, 0.004, 0, 0.032, 0.026)], cap=(0.006, 0.014))
f.soft("100", "gown-skirt-shade", "pelvis", COTTON, GOWN_DEEP, [(-0.02, -0.11, 0.07, 0.042, 0.054), (-0.2, -0.118, 0.088, 0.052, 0.08), (-0.39, -0.116, 0.084, 0.038, 0.058)], role="texture", on="gown-skirt-l", weights=[{"bone": "thigh-l", "weight": 0.5}, {"bone": "pelvis", "weight": 0.5}])
f.soft("100", "gown-waist", "lumbar", COTTON, GOWN, [(-0.08, 0, 0, 0.132, 0.186), (0.2, 0, 0, 0.134, 0.19)], cap=(0.012, 0.012))
f.pencil("100", "gown-tie", "lumbar", COTTON, [(0.0, 0.02, -0.186), (0.0, -0.142, 0.0), (0.0, 0.02, 0.186)], on="gown-waist", r=0.004)
f.soft("100", "gown", "torso", COTTON, GOWN, [(-0.03, 0.003, 0, 0.134, 0.19), (0.14, 0.004, 0, 0.138, 0.202), (0.27, 0.008, 0, 0.12, 0.204), (0.31, 0.01, 0, 0.088, 0.166)], cap=(0.012, 0.02))
f.soft("100", "gown-shade", "torso", COTTON, GOWN_DEEP, [(-0.01, -0.07, 0.078, 0.052, 0.072), (0.14, -0.078, 0.09, 0.068, 0.094), (0.28, -0.058, 0.078, 0.038, 0.058)], role="texture", on="gown")
f.soft("100", "neck", "neck", SKIN, FLESH, [(-0.03, 0, 0, 0.06, 0.06), (0.12, 0, 0, 0.054, 0.054)], cap=(0.01, 0.008))
f.soft("100", "head", "head", SKIN, FLESH, [(-0.078, -0.012, 0, 0.048, 0.044), (-0.01, -0.006, 0, 0.088, 0.068), (0.07, -0.002, 0, 0.098, 0.074), (0.132, 0.004, 0, 0.06, 0.054)], cap=(0.02, 0.012))
f.soft("100", "hair", "head", HAIR, GREY_DEEP, [(0.0, 0.054, 0, 0.044, 0.074), (0.09, 0.03, 0, 0.076, 0.083), (0.148, 0.008, 0, 0.05, 0.05)], cap=(0.02, 0.014), views=EP)
f.soft("100", "hair-front", "head", HAIR, GREY_DEEP, [(0.105, 0.01, 0, 0.082, 0.08), (0.148, 0.008, 0, 0.05, 0.05)], cap=(0.012, 0.014), views=("front",), d3=False)
for side, m in SIDES:
    f.blob("100", f"eye-{side}", "head", SKIN, SEPIA, (0.046, -0.092, 0.03 * m), (0.009, 0.009, 0.009), role="texture", on="head")
f.soft("100", "iv-tube", "iv-pole", STEEL, GREY_DEEP, [(-0.96, 0, 0, 0.016, 0.016), (1.02, 0, 0, 0.016, 0.016)], role="texture", cap=(0.006, 0.006))
for name, v, w in LEGS:
    f.soft("100", f"iv-leg-{name}", "iv-pole", STEEL, GREY_DEEP, [(-0.95, 0, 0, 0.016, 0.016), (-0.98, v * 0.92, w * 0.92, 0.02, 0.02)], rot=None, role="texture", cap=(0.01, 0.014))
f.soft("100", "iv-crossbar", "iv-pole", STEEL, GREY_DEEP, [(1.0, 0, -0.136, 0.012, 0.012), (1.0, 0, 0.136, 0.012, 0.012)], rot=SIDE, role="texture", cap=(0.004, 0.004))
f.soft("100", "iv-bag", "iv-pole", SALINE, "paper", [(0.8, 0, 0.11, 0.018, 0.048, 3), (0.985, 0, 0.11, 0.02, 0.056, 3)], cap=(0.008, 0.006))
f.soft("100", "iv-bag-shade", "iv-pole", SALINE, "shadow-blue", [(0.81, -0.008, 0.12, 0.016, 0.034, 3), (0.92, -0.008, 0.12, 0.016, 0.036, 3)], role="texture", on="iv-bag", cap=(0.006, 0.006))
f.pencil("100", "iv-line", "iv-pole", SALINE, [(0.795, 0.0, 0.11), (0.6, -0.02, 0.07), (0.33, -0.05, 0.02)], r=0.0025)
f.soft("100", "iv-pump", "iv-pole", PUMP, GREY, [(0.155, -0.062, 0, 0.05, 0.07, 5), (0.325, -0.062, 0, 0.05, 0.07, 5)], cap=(0.008, 0.008))
f.soft("100", "iv-handle", "iv-grip", STEEL, GREY_DEEP, [(0, 0, -0.22, 0.016, 0.016), (0, 0, 0.04, 0.016, 0.016)], rot=SIDE, role="texture", cap=(0.006, 0.006))

# ── 1:200 ─────────────────────────────────────────────────────────────────────
for side, m in SIDES:
    f.soft("200", f"shank-{side}", f"shank-{side}", LEG, FLESH, [(-0.08, 0.002, 0, 0.072, 0.066), (0.42, 0, 0, 0.048, 0.046)], cap=(0.02, 0.01))
    f.soft("200", f"slipper-heel-{side}", f"foot-{side}", FELT, GREY_DEEP, [(0, -0.071, 0, 0.038, 0.048), (0.15, 0.01, 0, 0.035, 0.051)], role="texture", cap=(0.011, 0.012))
    f.soft("200", f"slipper-toe-{side}", f"toe-{side}", FELT, GREY_DEEP, [(-0.035, 0.035, 0, 0.033, 0.05), (0.05, 0.03, 0, 0.028, 0.046)], role="texture", cap=(0.012, 0.015))
    f.soft("200", f"sleeve-{side}", f"arm-{side}", COTTON, GOWN, [(-0.02, 0, 0, 0.066, 0.068), (0.33, 0, 0, 0.056, 0.058)], cap=(0.03, 0.012))
    f.soft("200", f"forearm-{side}", f"forearm-{side}", SKIN, FLESH, [(0, 0, 0.008 * m, 0.048, 0.048), (0.26, 0, 0.03 * m, 0.038, 0.038), (0.37, 0.002, 0.034 * m, 0.032, 0.028)], cap=(0.016, 0.016))
f.soft("200", "leg-shade", "shank-l", LEG, FLESH_DEEP, [(0.03, 0.034, 0.014, 0.022, 0.02), (0.16, 0.036, 0.016, 0.036, 0.032), (0.39, 0.024, 0.01, 0.018, 0.018)], role="texture")
f.soft("200", "gown-skirt", "pelvis", COTTON, GOWN, [(0.03, 0.0, 0, 0.14, 0.196), (-0.2, 0.0, 0, 0.15, 0.21), (-0.4, 0.0, 0, 0.15, 0.214)], cap=(0.012, 0.01))
f.soft("200", "gown", "torso", COTTON, GOWN, [(-0.26, 0.0, 0, 0.132, 0.186), (0.0, 0.002, 0, 0.136, 0.192), (0.24, 0.006, 0, 0.13, 0.206), (0.31, 0.01, 0, 0.088, 0.166)], cap=(0.012, 0.02), weights=TRUNK)
f.soft("200", "gown-shade", "torso", COTTON, GOWN_DEEP, [(-0.22, -0.068, 0.078, 0.05, 0.07), (0.02, -0.076, 0.088, 0.068, 0.094), (0.26, -0.06, 0.078, 0.04, 0.06)], role="texture", on="gown", weights=TRUNK)
f.soft("200", "head", "head", SKIN, FLESH, [(-0.14, -0.006, 0, 0.05, 0.05), (0.03, -0.004, 0, 0.098, 0.074), (0.13, 0.004, 0, 0.064, 0.058)], cap=(0.02, 0.014))
f.soft("200", "hair", "head", HAIR, GREY_DEEP, [(0.01, 0.052, 0, 0.05, 0.076), (0.1, 0.028, 0, 0.08, 0.084), (0.148, 0.008, 0, 0.052, 0.052)], role="texture", cap=(0.02, 0.014), views=EP)
f.soft("200", "hair-front", "head", HAIR, GREY_DEEP, [(0.1, 0.01, 0, 0.084, 0.082), (0.148, 0.008, 0, 0.052, 0.052)], role="texture", cap=(0.012, 0.014), views=("front",), d3=False)
f.soft("200", "iv-tube", "iv-pole", STEEL, GREY_DEEP, [(-0.96, 0, 0, 0.02, 0.02), (1.02, 0, 0, 0.02, 0.02)], role="texture", cap=(0.006, 0.006))
for name, v, w in LEGS:
    f.soft("200", f"iv-leg-{name}", "iv-pole", STEEL, GREY_DEEP, [(-0.955, 0, 0, 0.02, 0.02), (-0.976, v * 0.9, w * 0.9, 0.024, 0.024)], rot=None, role="texture", cap=(0.01, 0.018))
f.soft("200", "iv-bag", "iv-pole", SALINE, "shadow-blue", [(0.8, 0, 0.09, 0.022, 0.06, 3), (0.985, 0, 0.09, 0.024, 0.07, 3)], role="texture", cap=(0.008, 0.02))
f.soft("200", "iv-pump", "iv-pole", PUMP, GREY, [(0.155, -0.062, 0, 0.052, 0.07, 5), (0.325, -0.062, 0, 0.052, 0.07, 5)], cap=(0.008, 0.008))
f.soft("200", "iv-handle", "iv-grip", STEEL, GREY_DEEP, [(0, 0, -0.22, 0.02, 0.02), (0, 0, 0.04, 0.02, 0.02)], rot=SIDE, role="texture", cap=(0.006, 0.006))

# ── 1:500 ─────────────────────────────────────────────────────────────────────
for side, m in SIDES:
    f.soft("500", f"leg-{side}", f"thigh-{side}", LEG, FLESH, [(0.3, 0, 0, 0.086, 0.078), (0.52, 0, 0, 0.07, 0.064), (0.85, 0, 0, 0.052, 0.05)], cap=(0.02, 0.01))
    f.soft("500", f"slipper-heel-{side}", f"foot-{side}", FELT, GREY_DEEP, [(0.004, -0.069, 0, 0.04, 0.05), (0.144, 0.008, 0, 0.038, 0.052)], role="texture", cap=(0.011, 0.012))
    f.soft("500", f"slipper-toe-{side}", f"toe-{side}", FELT, GREY_DEEP, [(-0.039, 0.037, 0, 0.036, 0.052), (0.05, 0.03, 0, 0.03, 0.048)], role="texture", cap=(0.012, 0.015))
    f.soft("500", f"forearm-{side}", f"forearm-{side}", SKIN, FLESH, [(-0.02, 0, 0.006 * m, 0.05, 0.05), (0.37, 0.002, 0.034 * m, 0.036, 0.034)], role="texture", cap=(0.016, 0.016))
f.soft("500", "gown", "lumbar", COTTON, GOWN, [(-0.5, 0.0, 0, 0.15, 0.214), (-0.2, 0.0, 0, 0.144, 0.198), (0.2, 0.0, 0, 0.134, 0.198), (0.42, 0.006, 0, 0.128, 0.248), (0.495, 0.01, 0, 0.088, 0.166)], cap=(0.012, 0.02), weights=LONG)
f.soft("500", "drop", "lumbar", COTTON, GOWN_DEEP, [(-0.48, -0.09, 0.08, 0.056, 0.09), (-0.28, -0.098, 0.09, 0.064, 0.104), (-0.06, -0.088, 0.08, 0.05, 0.08)], role="texture", on="gown", weights=LONG)
f.soft("500", "head", "head", SKIN, FLESH, [(-0.14, -0.006, 0, 0.052, 0.052), (0.03, -0.004, 0, 0.098, 0.076), (0.13, 0.004, 0, 0.066, 0.06)], cap=(0.02, 0.014))
f.soft("500", "hair", "head", HAIR, GREY_DEEP, [(0.02, 0.052, 0, 0.056, 0.078), (0.1, 0.03, 0, 0.082, 0.085), (0.148, 0.01, 0, 0.056, 0.056)], role="texture", cap=(0.02, 0.014), views=EP)
f.soft("500", "hair-front", "head", HAIR, GREY_DEEP, [(0.095, 0.012, 0, 0.084, 0.084), (0.148, 0.01, 0, 0.056, 0.056)], role="texture", cap=(0.012, 0.014), views=("front",), d3=False)
f.soft("500", "iv-tube", "iv-pole", STEEL, GREY_DEEP, [(-0.98, 0, 0, 0.026, 0.026), (1.02, 0, 0, 0.026, 0.026)], role="texture", cap=(0.01, 0.006))
f.blob("500", "iv-base", "iv-pole", STEEL, GREY, (-0.962, 0, 0.012), (0.036, 0.25, 0.224), role="texture")
f.soft("500", "iv-bag", "iv-pole", SALINE, "shadow-blue", [(0.78, 0, 0.07, 0.03, 0.07, 3), (0.985, 0, 0.07, 0.034, 0.09, 3)], role="texture", cap=(0.008, 0.02))

# ── an ultramarine stroke on the ground under the patient and one under the pole ─
f.ground("50", "toe-r", [(-0.2, 0.004), (-0.02, 0.011), (0.2, 0.006), (0.38, -0.003), (0.22, -0.018), (0.02, -0.021), (-0.18, -0.011)], [(-0.25, 0.004), (0.0, 0.011), (0.22, 0.007), (0.34, -0.004), (0.16, -0.019), (-0.1, -0.022), (-0.25, -0.011)], [(-0.1, -0.2), (0.1, -0.27), (0.3, -0.21), (0.34, -0.05), (0.28, 0.03), (0.22, -0.1), (0.05, -0.17)])
f.ground("50", "iv-pole", [(-0.3, -0.207), (0.0, -0.199), (0.3, -0.205), (0.42, -0.215), (0.2, -0.231), (-0.1, -0.234), (-0.3, -0.222)], [(-0.72, -0.207), (-0.42, -0.199), (-0.14, -0.205), (-0.04, -0.215), (-0.24, -0.231), (-0.52, -0.234), (-0.72, -0.222)], [(-0.2, -0.62), (0.1, -0.72), (0.36, -0.62), (0.42, -0.44), (0.34, -0.34), (0.26, -0.5), (0.0, -0.58)], id="ground-wash-pole")
f.ground("100", "toe-r", [(-0.2, 0.004), (0.1, 0.012), (0.38, -0.003), (0.2, -0.02), (-0.02, -0.022), (-0.18, -0.011)], [(-0.25, 0.004), (0.04, 0.012), (0.34, -0.004), (0.12, -0.021), (-0.12, -0.023), (-0.25, -0.011)], [(-0.1, -0.2), (0.12, -0.28), (0.34, -0.13), (0.28, 0.03), (0.2, -0.1), (0.04, -0.17)])
f.ground("100", "iv-pole", [(-0.3, -0.207), (0.06, -0.198), (0.42, -0.215), (0.16, -0.232), (-0.12, -0.234), (-0.3, -0.222)], [(-0.72, -0.207), (-0.38, -0.198), (-0.04, -0.215), (-0.28, -0.232), (-0.54, -0.234), (-0.72, -0.222)], [(-0.2, -0.62), (0.12, -0.73), (0.42, -0.5), (0.34, -0.34), (0.24, -0.5), (-0.02, -0.58)], id="ground-wash-pole")
f.ground("200", "toe-r", [(-0.21, 0.004), (0.1, 0.014), (0.4, -0.004), (0.12, -0.026), (-0.19, -0.014)], [(-0.26, 0.004), (0.04, 0.015), (0.36, -0.004), (0.04, -0.028), (-0.25, -0.015)], [(-0.1, -0.2), (0.14, -0.29), (0.36, -0.11), (0.26, 0.02), (0.1, -0.13)])
f.ground("200", "iv-pole", [(-0.32, -0.207), (0.06, -0.196), (0.44, -0.215), (0.06, -0.238), (-0.3, -0.226)], [(-0.74, -0.207), (-0.38, -0.196), (-0.02, -0.215), (-0.4, -0.238), (-0.72, -0.226)], [(-0.2, -0.62), (0.14, -0.74), (0.44, -0.48), (0.3, -0.34), (0.06, -0.52)], id="ground-wash-pole")
f.ground("500", "toe-r", [(-0.22, 0.0), (0.1, 0.02), (0.42, 0.0), (0.1, -0.04)], [(-0.28, 0.0), (0.04, 0.022), (0.38, 0.0), (0.04, -0.042)], [(-0.1, -0.2), (0.16, -0.3), (0.38, -0.1), (0.12, -0.08)])
f.ground("500", "iv-pole", [(-0.34, -0.211), (0.06, -0.19), (0.46, -0.211), (0.06, -0.25)], [(-0.76, -0.211), (-0.38, -0.19), (0.0, -0.211), (-0.38, -0.25)], [(-0.2, -0.62), (0.16, -0.76), (0.46, -0.46), (0.1, -0.44)], id="ground-wash-pole")

f.notes = ("Drawn and modelled by hand for the aquarell style on the rig of the patient with an IV pole, every scale on its own; the realistic asset was only read for the body height, the widths, the joint positions and where pole, base, bag and pump sit.", "Von Hand für den Aquarell-Stil auf dem Rig des Patienten mit Infusionsständer gezeichnet und modelliert, jeder Massstab für sich; das realistische Asset wurde nur für Körperhöhe, Breiten, Gelenklagen und die Lage von Stange, Fuss, Beutel und Pumpe gelesen.")
f.says("50", "rep",
       ("A loosely washed patient: a pale ultramarine hospital gown in chest, waist and two skirt halves with a spindle of full blue on the shadow side and a graphite tie, bare forearms and legs in pale burnt sienna with a warm second wash down the shanks, grey felt slippers with a deeper toe and grey hair; beside the right hand an IV pole in one neutral-tint brush line on five legs with sepia castors, a pale grey pump box with a deeper side, a crossbar and a saline bag left as paper with a blue touch and a graphite drip line.", "Ein locker lavierter Patient: ein hellultramarines Spitalhemd aus Brust, Taille und zwei Schosshälften mit einer Spindel vollen Blaus auf der Schattenseite und einem Graphitband, nackte Unterarme und Beine in heller gebrannter Siena mit warmer Zweitlavierung an den Unterschenkeln, graue Filzpantoffeln mit tieferer Spitze und graues Haar; neben der rechten Hand ein Infusionsständer als eine Neutraltinte-Pinsellinie auf fünf Beinen mit Sepia-Rollen, ein hellgrauer Pumpenkasten mit tieferer Seite, ein Querbügel und ein als Papier belassener Infusionsbeutel mit blauem Tupfer und Graphit-Tropfleitung."),
       ("Height 1.80 m, the pole 2.02 m, 0.91 m across figure and pole at rest; realistic head ratio of about 1:7.5; the gown ends above the knee; base 0.50 m across. Joints sit on the bones, so the slow walk keeps the anatomy and the pole rolls beside the hand.", "Höhe 1,80 m, der Ständer 2,02 m, 0,91 m über Figur und Ständer in Ruhe; realistisches Kopfverhältnis von etwa 1:7,5; das Hemd endet über dem Knie; Fuss 0,50 m breit. Die Gelenke liegen auf den Knochen, so dass das langsame Gehen die Anatomie behält und der Ständer neben der Hand rollt."),
       ("Every limb segment is one soft body, the same in the three views; the hand is a mitten; each skirt half follows its thigh by half; every tube of the pole is one brush line, the castors are drops, bag and pump soft slabs; tie, neckline, drip line and mouth are graphite strokes; the face is two sepia dots and a nose.", "Jedes Gliedsegment ist ein weicher Körper, derselbe in den drei Ansichten; die Hand ist ein Fäustling; jede Schosshälfte folgt ihrem Oberschenkel zur Hälfte; jedes Rohr des Ständers ist eine Pinsellinie, die Rollen sind Tropfen, Beutel und Pumpe weiche Platten; Band, Halsausschnitt, Tropfleitung und Mund sind Graphitstriche; das Gesicht besteht aus zwei Sepia-Punkten und einer Nase."),
       ("Fingers, ears, brows, the back opening and print of the gown, soles, the cannula and tape, hooks of the crossbar, display and clamp of the pump.", "Finger, Ohren, Brauen, der Rückenschlitz und das Muster des Hemds, Sohlen, Kanüle und Pflaster, Haken des Querbügels, Anzeige und Klemme der Pumpe."))
f.says("50", "vol",
       ("The body of the drawing: one loaded brush stroke per limb segment, the gown in four soft bodies with proud spindles of full blue, proud warm spindles on the shanks; the pole a round stroke with hub, five leg strokes, castor drops, crossbar, a paper bag with a proud blue touch, a soft pump box with a proud deeper side, and the handle on its own bone.", "Der Körper der Zeichnung: ein Strich mit vollem Pinsel je Gliedsegment, das Hemd in vier weichen Körpern mit vorstehenden Spindeln vollen Blaus, vorstehende warme Spindeln an den Unterschenkeln; der Ständer ein runder Strich mit Nabe, fünf Beinstrichen, Rollentropfen, Querbügel, einem Papierbeutel mit vorstehendem blauem Tupfer, einem weichen Pumpenkasten mit vorstehender tieferer Seite und dem Griff an seinem eigenen Knochen."),
       ("1.80 m tall (pole 2.02 m), 0.91 m across figure and pole, 0.53 m deep at rest.", "1,80 m gross (Ständer 2,02 m), 0,91 m über Figur und Ständer, 0,53 m tief in Ruhe."),
       ("Each limb segment is one body; the skirt halves are skinned to thigh and pelvis; only the lower thigh is modelled; pole, base, bag and pump ride on the pole bone.", "Jedes Gliedsegment ist ein Körper; die Schosshälften sind an Oberschenkel und Becken gebunden; nur der untere Oberschenkel ist modelliert; Stange, Fuss, Beutel und Pumpe sitzen am Ständerknochen."),
       ("Fingers, ears, skeleton, underlayers; the ground strokes of the drawing (paint on the paper).", "Finger, Ohren, Skelett, Unterschichten; die Bodenstriche der Zeichnung (Farbe auf dem Papier)."))
f.says("100", "rep",
       ("The same patient with a bigger brush: gown with one spindle of full blue on chest and skirt and the tie stroke, sienna forearms and shanks with a warm touch, grey slippers and hair; the pole keeps tube, five legs, crossbar, the paper bag with its blue touch, the drip line, pump and handle.", "Derselbe Patient mit grösserem Pinsel: Hemd mit je einer Spindel vollen Blaus auf Brust und Schoss und dem Bandstrich, sienafarbene Unterarme und Unterschenkel mit warmem Tupfer, graue Pantoffeln und Haare; der Ständer behält Stange, fünf Beine, Querbügel, den Papierbeutel mit blauem Tupfer, die Tropfleitung, Pumpe und Griff."),
       ("As at 1:50; the bodies are laid through two to four placed sections.", "Wie bei 1:50; die Körper sind durch zwei bis vier gesetzte Schnitte gelegt."),
       ("The face is two sepia dots; the thigh below the hem is the top of the shank stroke; castors and hub are the swollen ends of the leg strokes; two graphite strokes remain (tie, drip line).", "Das Gesicht besteht aus zwei Sepia-Punkten; der Oberschenkel unter dem Saum ist der Anfang des Unterschenkelstrichs; Rollen und Nabe sind die verdickten Enden der Beinstriche; zwei Graphitstriche bleiben (Band, Tropfleitung)."),
       ("Nose, mouth, neckline, the shades of sleeves, slippers and pump.", "Nase, Mund, Halsausschnitt, die Schatten von Ärmeln, Pantoffeln und Pumpe."))
f.says("100", "vol",
       ("The bodies of the 1:100 drawing: one soft body per form, proud spindles on gown chest, left skirt half and shanks, eyes as two sepia drops, the pole in eleven bodies.", "Die Körper der Zeichnung 1:100: ein weicher Körper je Form, vorstehende Spindeln auf Hemdbrust, linker Schosshälfte und Unterschenkeln, die Augen als zwei Sepia-Tropfen, der Ständer in elf Körpern."),
       ("1.80 m tall (pole 2.02 m), 0.91 m across figure and pole at rest.", "1,80 m gross (Ständer 2,02 m), 0,91 m über Figur und Ständer in Ruhe."),
       ("The shank body starts above the knee; the leg strokes of the base swell at their ends instead of castors.", "Der Unterschenkelkörper beginnt über dem Knie; die Beinstriche des Fusses verdicken sich am Ende anstelle von Rollen."),
       ("Nose, mouth, neckline, hub, castors as bodies of their own; the ground strokes.", "Nase, Mund, Halsausschnitt, Nabe, Rollen als eigene Körper; die Bodenstriche."))
f.says("200", "rep",
       ("A few wet touches: a head with a grey hair touch, one pale blue gown wash with a loose second wash and a skirt wash below it, sienna forearms and shanks with one warm touch, dark slipper touches; the pole is one neutral-tint line on five short strokes with a blue bag touch, a grey pump touch and the handle.", "Wenige nasse Tupfer: ein Kopf mit grauem Haartupfer, eine hellblaue Hemdlavierung mit lockerer Zweitlavierung und eine Schosslavierung darunter, sienafarbene Unterarme und Unterschenkel mit einem warmen Tupfer, dunkle Pantoffeltupfer; der Ständer ist eine Neutraltinte-Linie auf fünf kurzen Strichen mit blauem Beuteltupfer, grauem Pumpentupfer und dem Griff."),
       ("1.80 m tall (pole 2.02 m), 0.91 m across; every body through two to four placed sections.", "1,80 m gross (Ständer 2,02 m), 0,91 m breit; jeder Körper durch zwei bis vier gesetzte Schnitte."),
       ("Chest and waist are one gown wash skinned to torso and lumbar, the skirt is one wash on the pelvis, neck and head are one body, the hand is the end of the forearm stroke.", "Brust und Taille sind eine an Torso und Lende gebundene Hemdlavierung, der Schoss ist eine Lavierung am Becken, Hals und Kopf sind ein Körper, die Hand ist das Ende des Unterarmstrichs."),
       ("The face, every graphite stroke, crossbar, the paper of the bag.", "Das Gesicht, jeder Graphitstrich, Querbügel, das Papier des Beutels."))
f.says("200", "vol",
       ("One soft body per mass of the 1:200 drawing, two proud second-wash bodies (gown, left shank), the pole in nine bodies.", "Ein weicher Körper je Masse der Zeichnung 1:200, zwei vorstehende Zweitlavierungskörper (Hemd, linker Unterschenkel), der Ständer in neun Körpern."),
       ("1.80 m tall (pole 2.02 m), 0.91 m across figure and pole at rest.", "1,80 m gross (Ständer 2,02 m), 0,91 m über Figur und Ständer in Ruhe."),
       ("Forearm and hand are one body on the forearm bone; the skirt is rigid on the pelvis.", "Unterarm und Hand sind ein Körper am Unterarmknochen; der Schoss ist starr am Becken."),
       ("Face, graphite, crossbar, neck as a body of its own; the ground strokes.", "Gesicht, Graphit, Querbügel, Hals als eigener Körper; die Bodenstriche."))
f.says("500", "rep",
       ("A blot that is still a watercolour patient: a skin dot with a grey touch, one pale blue gown wash from shoulder to hem with a deep drop on its lower left, a sienna leg stroke per side, unlined forearm strokes, and beside it the pole as one neutral-tint line on a pale grey base touch with a blue dot for the bag.", "Ein Fleck, der noch ein Aquarell-Patient ist: ein Hautpunkt mit grauem Tupfer, eine hellblaue Hemdlavierung von der Schulter bis zum Saum mit einem tiefen Tropfen links unten, ein Siena-Beinstrich je Seite, linienlose Unterarmstriche und daneben der Ständer als eine Neutraltinte-Linie auf einem hellgrauen Fusstupfer mit einem blauen Punkt für den Beutel."),
       ("1.80 m tall (pole 2.02 m), 0.50 m across the shoulders of the gown wash; two to five placed sections per body.", "1,80 m gross (Ständer 2,02 m), 0,50 m über die Schultern der Hemdlavierung; zwei bis fünf gesetzte Schnitte je Körper."),
       ("Head, gown and legs carry a pencil contour, the rest none; upper arms, waist and skirt are part of the gown wash skinned to torso and pelvis; the five legs of the base are one flat touch.", "Kopf, Hemd und Beine tragen eine Bleistiftkontur, der Rest keine; Oberarme, Taille und Schoss sind Teil der an Torso und Becken gebundenen Hemdlavierung; die fünf Beine des Fusses sind ein flacher Tupfer."),
       ("Face, graphite, pump, handle, hands, every second wash but the one drop.", "Gesicht, Graphit, Pumpe, Griff, Hände, jede Zweitlavierung ausser dem einen Tropfen."))
f.says("500", "vol",
       ("The few bodies of the 1:500 blot: head with hair touch, gown with its proud drop, a leg stroke and a slipper touch per side, two forearm strokes, the pole line, a flat base and the bag.", "Die wenigen Körper des Flecks 1:500: Kopf mit Haartupfer, Hemd mit vorstehendem Tropfen, je Seite ein Beinstrich und ein Pantoffeltupfer, zwei Unterarmstriche, die Ständerlinie, ein flacher Fuss und der Beutel."),
       ("1.80 m tall (pole 2.02 m), 0.91 m across figure and pole at rest.", "1,80 m gross (Ständer 2,02 m), 0,91 m über Figur und Ständer in Ruhe."),
       ("The legs are rigid strokes on the thigh bones; the base is one flat ellipsoid on the pole bone.", "Die Beine sind starre Striche an den Oberschenkelknochen; der Fuss ist ein flaches Ellipsoid am Ständerknochen."),
       ("Upper arms, hands, neck, pump, handle as bodies of their own; the ground strokes.", "Oberarme, Hände, Hals, Pumpe, Griff als eigene Körper; die Bodenstriche."))
f.write()
