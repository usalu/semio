"""📦️ The courier with a hand truck in aquarell, drawn and modelled by hand at 1:50, 1:100, 1:200 and 1:500: an alizarin softshell jacket and ultramarine work trousers, a sap-green cap with a brim, grey gloves and sepia boots, pushing a hand truck of ultramarine brush lines on sepia tyres that carries three yellow-ochre parcels with burnt-sienna tape.

Usage: python3 🧰️aquarell/courier-with-hand-truck.py (after `<bun> 🧰️aquarell/frames.ts 👤️humans/courier-with-hand-truck` and `<bun> 🧰️aquarell/pose-b.ts courier-with-hand-truck`)
"""
import os
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "humans-board.py"), encoding="utf-8").read())

f = Figure("👤️humans/courier-with-hand-truck")
SKIN, HAIR, SHELL, WORK, BOOT, GLOVE, WOOL, TUBE, TYRE, BOARD = "skin", "hair", "hivis-softshell", "cotton-workwear", "leather-work-boot", "fabric-glove", "wool-cap", "steel-tube", "tyre-rubber", "cardboard"
RED, RED_DEEP, BLUE, BLUE_DEEP, GREEN, GREEN_DEEP, CARD, CARD_DEEP, FLESH, GREY, GREY_DEEP, TAPE, SEPIA = "alizarin-pale", "alizarin", "ultramarine-pale", "ultramarine", "sap-green-pale", "sap-green", "yellow-ochre-pale", "yellow-ochre", "burnt-sienna-pale", "neutral-tint-pale", "neutral-tint", "burnt-sienna", "sepia"
SIDES = (("l", 1), ("r", -1))
PARCELS = (("a", 0.078, -0.3575, 0.19, 0.2, 0.226), ("b", 0.428, -0.3375, 0.14, 0.18, 0.196), ("c", 0.695, -0.2995, 0.106, 0.142, 0.176))

# ── 1:50 ──────────────────────────────────────────────────────────────────────
f.soft("50", "seat", "pelvis", WORK, BLUE, [(-0.1, 0.008, 0, 0.112, 0.158), (0, 0.008, 0, 0.12, 0.168), (0.1, 0.006, 0, 0.114, 0.166)], cap=(0.03, 0.02))
for side, m in SIDES:
    f.soft("50", f"thigh-{side}", f"thigh-{side}", WORK, BLUE, [(0, 0, -0.004 * m, 0.1, 0.09), (0.15, 0, -0.004 * m, 0.094, 0.084), (0.32, 0, 0, 0.076, 0.07), (0.445, 0, 0, 0.066, 0.062)], cap=(0.02, 0.02))
    f.soft("50", f"thigh-shade-{side}", f"thigh-{side}", WORK, BLUE_DEEP, [(0.04, 0.046, 0.022, 0.024, 0.022), (0.15, 0.052, 0.024, 0.048, 0.042), (0.32, 0.042, 0.02, 0.038, 0.034), (0.43, 0.032, 0.014, 0.02, 0.018)], role="texture")
    f.pencil("50", f"cargo-pocket-{side}", f"thigh-{side}", WORK, [(0.2, 0.034, 0.088 * m), (0.28, 0.038, 0.086 * m), (0.36, 0.032, 0.08 * m)])
    f.soft("50", f"shank-{side}", f"shank-{side}", WORK, BLUE, [(-0.02, -0.004, 0, 0.068, 0.062), (0.1, -0.006, 0, 0.07, 0.062), (0.3, -0.004, 0, 0.056, 0.052), (0.38, -0.002, 0, 0.054, 0.05)], cap=(0.02, 0.01))
    f.soft("50", f"shank-shade-{side}", f"shank-{side}", WORK, BLUE_DEEP, [(0.02, 0.026, 0.014, 0.014, 0.013), (0.11, 0.03, 0.016, 0.034, 0.03), (0.22, 0.026, 0.014, 0.026, 0.024), (0.3, 0.02, 0.01, 0.014, 0.013)], role="texture")
    f.soft("50", f"boot-{side}", f"toe-{side}", BOOT, SEPIA, [(-0.235, 0.06, 0, 0.058, 0.05), (-0.17, 0.07, 0, 0.066, 0.054), (-0.08, 0.046, 0, 0.044, 0.054), (0.0, 0.04, 0, 0.038, 0.054), (0.05, 0.034, 0, 0.03, 0.048)], cap=(0.012, 0.016))
    f.soft("50", f"sleeve-{side}", f"arm-{side}", SHELL, RED, [(-0.03, 0, 0.006 * m, 0.06, 0.062), (0.12, 0.002, 0.006 * m, 0.058, 0.06), (0.337, 0, 0, 0.046, 0.046)], cap=(0.03, 0.016))
    f.soft("50", f"sleeve-shade-{side}", f"arm-{side}", SHELL, RED_DEEP, [(0.02, 0.026, 0.016, 0.016, 0.016), (0.13, 0.03, 0.018, 0.03, 0.028), (0.31, 0.022, 0.012, 0.015, 0.015)], role="texture")
    f.soft("50", f"forearm-{side}", f"forearm-{side}", SHELL, RED, [(0, 0, 0, 0.047, 0.046), (0.12, 0, 0, 0.045, 0.043), (0.245, 0, 0, 0.038, 0.037)], cap=(0.016, 0.008))
    f.soft("50", f"forearm-shade-{side}", f"forearm-{side}", SHELL, RED_DEEP, [(0.02, 0.02, 0.012, 0.012, 0.012), (0.1, 0.024, 0.014, 0.024, 0.022), (0.22, 0.016, 0.01, 0.012, 0.012)], role="texture")
    f.soft("50", f"glove-{side}", f"hand-{side}", GLOVE, GREY_DEEP, [(-0.015, 0, 0, 0.036, 0.034), (0.05, 0.004, 0, 0.044, 0.034), (0.115, 0.006, 0, 0.036, 0.028)], cap=(0.008, 0.02), role="texture")
f.soft("50", "jacket", "torso", SHELL, RED, [(-0.12, 0.0, 0, 0.126, 0.18), (0.0, -0.004, 0, 0.132, 0.186), (0.14, -0.004, 0, 0.134, 0.188), (0.3, -0.004, 0, 0.136, 0.194), (0.42, 0.0, 0, 0.124, 0.196), (0.49, 0.006, 0, 0.086, 0.15)], cap=(0.02, 0.02))
f.soft("50", "jacket-shade", "torso", SHELL, RED_DEEP, [(-0.09, -0.056, 0.07, 0.05, 0.06), (0.06, -0.062, 0.08, 0.074, 0.092), (0.26, -0.062, 0.086, 0.07, 0.092), (0.42, -0.046, 0.074, 0.036, 0.05)], role="texture", on="jacket")
for band, u in (("low", 0.03), ("high", 0.13)):
    f.pencil("50", f"jacket-band-{band}", "torso", SHELL, [(u, 0.02, -0.19), (u, -0.1, -0.136), (u, -0.14, 0.0), (u, -0.1, 0.136), (u, 0.02, 0.19)], on="jacket", r=0.005)
f.pencil("50", "jacket-zip", "torso", SHELL, [(0.46, -0.1, 0.0), (0.3, -0.142, 0.003), (0.16, -0.14, 0.0)], on="jacket")
f.soft("50", "neck", "neck", SKIN, FLESH, [(-0.03, 0.004, 0, 0.062, 0.06), (0.11, 0, 0, 0.056, 0.056)], cap=(0.01, 0.008))
f.soft("50", "head", "head", SKIN, FLESH, [(-0.046, -0.024, 0, 0.05, 0.046), (-0.01, -0.016, 0, 0.082, 0.066), (0.04, -0.01, 0, 0.096, 0.076), (0.078, -0.008, 0, 0.096, 0.078)], cap=(0.016, 0.004))
f.soft("50", "hair-nape", "head", HAIR, SEPIA, [(0.0, 0.05, 0, 0.034, 0.062), (0.06, 0.052, 0, 0.04, 0.07)], role="texture", cap=(0.012, 0.008), views=("elevation", "plan"))
f.blob("50", "nose", "head", SKIN, FLESH, (0.022, -0.118, 0), (0.024, 0.02, 0.014), on="head")
for side, m in SIDES:
    f.blob("50", f"eye-{side}", "head", SKIN, SEPIA, (0.048, -0.104, 0.031 * m), (0.008, 0.008, 0.009), role="texture", on="head")
f.pencil("50", "mouth", "head", SKIN, [(-0.026, -0.098, -0.015), (-0.029, -0.1, 0.0), (-0.026, -0.098, 0.015)], on="head")
f.soft("50", "cap", "head", WOOL, GREEN, [(0.082, -0.008, 0, 0.106, 0.086), (0.115, -0.008, 0, 0.106, 0.086), (0.152, -0.006, 0, 0.092, 0.076), (0.172, -0.004, 0, 0.06, 0.054)], cap=(0.008, 0.012))
f.soft("50", "cap-shade", "head", WOOL, GREEN_DEEP, [(0.09, -0.056, 0.036, 0.048, 0.04), (0.125, -0.054, 0.04, 0.05, 0.042), (0.16, -0.036, 0.03, 0.028, 0.026)], role="texture", on="cap")
f.soft("50", "cap-brim", "head", WOOL, GREEN, [(0.078, -0.1, 0, 0.01, 0.07), (0.072, -0.15, 0, 0.009, 0.066), (0.068, -0.176, 0, 0.006, 0.045)], rot=FLAT, on="cap")
for side, m in SIDES:
    f.soft("50", f"rail-{side}", "hand-truck", TUBE, BLUE_DEEP, [(-0.11, -0.14, 0.1465 * m, 0.016, 0.016), (0.45, -0.136, 0.1465 * m, 0.016, 0.016), (1.0, -0.14, 0.1465 * m, 0.016, 0.016)], role="texture", cap=(0.01, 0.01), lift={"front": -0.6, "plan": -0.6})
    f.soft("50", f"strut-{side}", "hand-truck", TUBE, BLUE_DEEP, [(0.1, -0.14, 0.1465 * m, 0.014, 0.014), (0.0, 0.0, 0.165 * m, 0.014, 0.014)], rot=None, role="texture", lift={"front": -0.6, "plan": -0.6})
    f.soft("50", f"wheel-{side}", "truck-lift", TYRE, SEPIA, [(0, 0, 0.25 * m - 0.03, 0.126, 0.126), (0, 0, 0.25 * m + 0.03, 0.126, 0.126)], rot=SIDE, cap=(0.006, 0.006))
    f.blob("50", f"hub-{side}", "truck-lift", TUBE, GREY, (0, 0, 0.25 * m), (0.05, 0.05, 0.042), role="texture")
f.soft("50", "handle", "hand-truck", TUBE, BLUE_DEEP, [(1.005, -0.14, -0.15, 0.016, 0.016), (1.005, -0.14, 0.15, 0.016, 0.016)], rot=SIDE, role="texture", cap=(0.008, 0.008), lift={"front": -0.6})
for brace, u in (("0", 0.2), ("1", 0.47), ("2", 0.74)):
    f.soft("50", f"brace-{brace}", "hand-truck", TUBE, BLUE_DEEP, [(u, -0.14, -0.15, 0.011, 0.011), (u, -0.14, 0.15, 0.011, 0.011)], rot=SIDE, role="texture", cap=(0.004, 0.004), lift={"front": -0.6, "plan": -0.6})
f.soft("50", "plate", "hand-truck", TUBE, BLUE, [(-0.115, -0.12, 0, 0.015, 0.158, 4), (-0.115, -0.4, 0, 0.015, 0.158, 4)], rot=FLAT, cap=(0.008, 0.008))
f.soft("50", "axle", "truck-lift", TUBE, BLUE_DEEP, [(0, 0, -0.22, 0.012, 0.012), (0, 0, 0.22, 0.012, 0.012)], rot=SIDE, role="texture", cap=(0.004, 0.004))
for name, u, v, hu, hv, hw in PARCELS:
    f.soft("50", f"parcel-{name}", "parcels", BOARD, CARD, [(u - hu, v, 0, hv, hw, 6), (u, v - 0.003, 0, hv + 0.004, hw + 0.004, 6), (u + hu, v, 0, hv, hw, 6)], cap=(0.012, 0.012), steps=0)
    f.soft("50", f"parcel-shade-{name}", "parcels", BOARD, CARD_DEEP, [(u - hu * 0.8, v + hv * 0.3, hw * 0.45, hv * 0.6, hw * 0.6, 4), (u, v + hv * 0.34, hw * 0.47, hv * 0.64, hw * 0.6, 4), (u + hu * 0.7, v + hv * 0.3, hw * 0.45, hv * 0.56, hw * 0.58, 4)], role="texture", cap=(0.008, 0.008), on=f"parcel-{name}", steps=0)
    f.soft("50", f"tape-{name}", "parcels", BOARD, TAPE, [(u - hu * 0.96, v - hv - 0.004, 0, 0.004, 0.024), (u + hu * 0.96, v - hv - 0.004, 0, 0.004, 0.024)], role="texture", cap=(0.004, 0.004), on=f"parcel-{name}")

# ── 1:100 ─────────────────────────────────────────────────────────────────────
f.soft("100", "seat", "pelvis", WORK, BLUE, [(-0.1, 0.008, 0, 0.112, 0.158), (0.1, 0.006, 0, 0.118, 0.168)], cap=(0.03, 0.02))
for side, m in SIDES:
    f.soft("100", f"thigh-{side}", f"thigh-{side}", WORK, BLUE, [(0, 0, -0.004 * m, 0.1, 0.09), (0.2, 0, -0.003 * m, 0.09, 0.08), (0.445, 0, 0, 0.066, 0.062)], cap=(0.02, 0.02))
    f.soft("100", f"thigh-shade-{side}", f"thigh-{side}", WORK, BLUE_DEEP, [(0.04, 0.048, 0.022, 0.028, 0.026), (0.18, 0.054, 0.024, 0.048, 0.044), (0.42, 0.034, 0.014, 0.022, 0.02)], role="texture")
    f.soft("100", f"shank-{side}", f"shank-{side}", WORK, BLUE, [(-0.02, -0.004, 0, 0.068, 0.062), (0.12, -0.006, 0, 0.07, 0.062), (0.38, -0.002, 0, 0.054, 0.05)], cap=(0.02, 0.01))
    f.soft("100", f"boot-{side}", f"toe-{side}", BOOT, SEPIA, [(-0.235, 0.06, 0, 0.058, 0.05), (-0.17, 0.07, 0, 0.066, 0.054), (-0.06, 0.044, 0, 0.042, 0.054), (0.05, 0.034, 0, 0.03, 0.048)], cap=(0.012, 0.016))
    f.soft("100", f"sleeve-{side}", f"arm-{side}", SHELL, RED, [(-0.03, 0, 0.006 * m, 0.06, 0.062), (0.337, 0, 0, 0.046, 0.046)], cap=(0.03, 0.016))
    f.soft("100", f"forearm-{side}", f"forearm-{side}", SHELL, RED, [(0, 0, 0, 0.047, 0.046), (0.245, 0, 0, 0.038, 0.037)], cap=(0.016, 0.008))
    f.soft("100", f"glove-{side}", f"hand-{side}", GLOVE, GREY_DEEP, [(-0.015, 0, 0, 0.038, 0.036), (0.115, 0.006, 0, 0.038, 0.03)], cap=(0.008, 0.02), role="texture")
f.soft("100", "jacket", "torso", SHELL, RED, [(-0.12, 0.0, 0, 0.126, 0.18), (0.08, -0.004, 0, 0.134, 0.188), (0.34, -0.004, 0, 0.134, 0.196), (0.49, 0.006, 0, 0.086, 0.15)], cap=(0.02, 0.02))
f.soft("100", "jacket-shade", "torso", SHELL, RED_DEEP, [(-0.09, -0.058, 0.07, 0.054, 0.066), (0.14, -0.064, 0.086, 0.076, 0.094), (0.42, -0.048, 0.074, 0.04, 0.054)], role="texture", on="jacket")
f.pencil("100", "jacket-band", "torso", SHELL, [(0.08, 0.02, -0.19), (0.08, -0.144, 0.0), (0.08, 0.02, 0.19)], on="jacket", r=0.004)
f.soft("100", "neck", "neck", SKIN, FLESH, [(-0.03, 0.004, 0, 0.062, 0.06), (0.11, 0, 0, 0.056, 0.056)], cap=(0.01, 0.008))
f.soft("100", "head", "head", SKIN, FLESH, [(-0.046, -0.024, 0, 0.05, 0.046), (0.01, -0.014, 0, 0.09, 0.072), (0.078, -0.008, 0, 0.096, 0.078)], cap=(0.016, 0.004))
for side, m in SIDES:
    f.blob("100", f"eye-{side}", "head", SKIN, SEPIA, (0.046, -0.102, 0.031 * m), (0.009, 0.009, 0.01), role="texture", on="head")
f.soft("100", "cap", "head", WOOL, GREEN, [(0.082, -0.008, 0, 0.106, 0.086), (0.125, -0.008, 0, 0.104, 0.084), (0.172, -0.004, 0, 0.06, 0.054)], cap=(0.008, 0.012))
f.soft("100", "cap-shade", "head", WOOL, GREEN_DEEP, [(0.09, -0.058, 0.036, 0.05, 0.042), (0.125, -0.056, 0.04, 0.052, 0.044), (0.16, -0.036, 0.03, 0.03, 0.028)], role="texture", on="cap")
f.soft("100", "cap-brim", "head", WOOL, GREEN, [(0.078, -0.1, 0, 0.012, 0.07), (0.068, -0.176, 0, 0.008, 0.048)], rot=FLAT, on="cap")
for side, m in SIDES:
    f.soft("100", f"rail-{side}", "hand-truck", TUBE, BLUE_DEEP, [(-0.11, -0.14, 0.1465 * m, 0.018, 0.018), (1.0, -0.14, 0.1465 * m, 0.018, 0.018)], role="texture", cap=(0.01, 0.01), lift={"front": -0.6, "plan": -0.6})
    f.soft("100", f"wheel-{side}", "truck-lift", TYRE, SEPIA, [(0, 0, 0.25 * m - 0.03, 0.126, 0.126), (0, 0, 0.25 * m + 0.03, 0.126, 0.126)], rot=SIDE, cap=(0.006, 0.006))
    f.blob("100", f"hub-{side}", "truck-lift", TUBE, GREY, (0, 0, 0.25 * m), (0.054, 0.054, 0.042), role="texture")
f.soft("100", "handle", "hand-truck", TUBE, BLUE_DEEP, [(1.005, -0.14, -0.15, 0.018, 0.018), (1.005, -0.14, 0.15, 0.018, 0.018)], rot=SIDE, role="texture", cap=(0.008, 0.008), lift={"front": -0.6})
f.soft("100", "plate", "hand-truck", TUBE, BLUE, [(-0.115, -0.12, 0, 0.016, 0.158, 4), (-0.115, -0.4, 0, 0.016, 0.158, 4)], rot=FLAT, cap=(0.008, 0.008))
f.soft("100", "axle", "truck-lift", TUBE, BLUE_DEEP, [(0, 0, -0.22, 0.014, 0.014), (0, 0, 0.22, 0.014, 0.014)], rot=SIDE, role="texture", cap=(0.004, 0.004))
for name, u, v, hu, hv, hw in PARCELS:
    f.soft("100", f"parcel-{name}", "parcels", BOARD, CARD, [(u - hu, v, 0, hv, hw, 6), (u + hu, v, 0, hv, hw, 6)], cap=(0.012, 0.012))
    f.soft("100", f"parcel-shade-{name}", "parcels", BOARD, CARD_DEEP, [(u - hu * 0.8, v + hv * 0.32, hw * 0.46, hv * 0.62, hw * 0.6, 4), (u + hu * 0.7, v + hv * 0.32, hw * 0.46, hv * 0.6, hw * 0.6, 4)], role="texture", cap=(0.008, 0.008), on=f"parcel-{name}")
f.soft("100", "tape-a", "parcels", BOARD, TAPE, [(0.078 - 0.18, -0.3575 - 0.204, 0, 0.005, 0.03), (0.078 + 0.18, -0.3575 - 0.204, 0, 0.005, 0.03)], role="texture", cap=(0.004, 0.004), on="parcel-a")

# ── 1:200 ─────────────────────────────────────────────────────────────────────
f.soft("200", "seat", "pelvis", WORK, BLUE, [(-0.1, 0.008, 0, 0.114, 0.16), (0.1, 0.006, 0, 0.118, 0.168)], cap=(0.03, 0.02))
for side, m in SIDES:
    f.soft("200", f"thigh-{side}", f"thigh-{side}", WORK, BLUE, [(0, 0, -0.004 * m, 0.1, 0.09), (0.445, 0, 0, 0.068, 0.064)], cap=(0.02, 0.02))
    f.soft("200", f"shank-{side}", f"shank-{side}", WORK, BLUE, [(-0.02, -0.004, 0, 0.07, 0.064), (0.38, -0.002, 0, 0.056, 0.052)], cap=(0.02, 0.01))
    f.soft("200", f"boot-{side}", f"toe-{side}", BOOT, SEPIA, [(-0.23, 0.064, 0, 0.062, 0.052), (-0.08, 0.05, 0, 0.048, 0.056), (0.05, 0.036, 0, 0.032, 0.05)], cap=(0.012, 0.016))
    f.soft("200", f"sleeve-{side}", f"arm-{side}", SHELL, RED, [(-0.03, 0, 0.006 * m, 0.062, 0.064), (0.337, 0, 0, 0.048, 0.048)], cap=(0.03, 0.016))
    f.soft("200", f"forearm-{side}", f"forearm-{side}", SHELL, RED, [(0, 0, 0, 0.049, 0.048), (0.26, 0, 0, 0.04, 0.039), (0.38, 0.006, 0, 0.038, 0.03)], cap=(0.016, 0.02))
    f.soft("200", f"wheel-{side}", "truck-lift", TYRE, SEPIA, [(0, 0, 0.25 * m - 0.034, 0.127, 0.127), (0, 0, 0.25 * m + 0.034, 0.127, 0.127)], rot=SIDE, cap=(0.006, 0.006))
f.soft("200", "leg-shade", "thigh-l", WORK, BLUE_DEEP, [(0.04, 0.052, 0.022, 0.032, 0.03), (0.2, 0.056, 0.024, 0.05, 0.046), (0.42, 0.038, 0.014, 0.026, 0.024)], role="texture")
f.soft("200", "jacket", "torso", SHELL, RED, [(-0.12, 0.0, 0, 0.126, 0.18), (0.14, -0.004, 0, 0.134, 0.19), (0.42, 0.0, 0, 0.124, 0.196), (0.54, -0.006, 0, 0.06, 0.066)], cap=(0.02, 0.02))
f.soft("200", "jacket-shade", "torso", SHELL, RED_DEEP, [(-0.09, -0.06, 0.07, 0.056, 0.07), (0.14, -0.066, 0.086, 0.078, 0.096), (0.42, -0.05, 0.074, 0.042, 0.056)], role="texture", on="jacket")
f.soft("200", "head", "head", SKIN, FLESH, [(-0.05, -0.022, 0, 0.054, 0.05), (0.02, -0.012, 0, 0.092, 0.074), (0.078, -0.008, 0, 0.096, 0.078)], cap=(0.016, 0.004))
f.soft("200", "cap", "head", WOOL, GREEN, [(0.082, -0.03, 0, 0.13, 0.086), (0.125, -0.01, 0, 0.106, 0.084), (0.172, -0.004, 0, 0.062, 0.056)], cap=(0.008, 0.012))
f.soft("200", "frame", "hand-truck", TUBE, BLUE_DEEP, [(-0.11, -0.14, 0, 0.02, 0.16, 4), (1.0, -0.14, 0, 0.02, 0.16, 4)], role="texture", cap=(0.01, 0.012), lift={"front": -0.6, "plan": -0.6})
f.soft("200", "plate", "hand-truck", TUBE, BLUE_DEEP, [(-0.115, -0.12, 0, 0.02, 0.158, 4), (-0.115, -0.4, 0, 0.02, 0.158, 4)], rot=FLAT, role="texture", cap=(0.008, 0.008))
for name, u, v, hu, hv, hw in PARCELS:
    f.soft("200", f"parcel-{name}", "parcels", BOARD, CARD, [(u - hu, v, 0, hv, hw, 6), (u + hu, v, 0, hv, hw, 6)], cap=(0.012, 0.012))
f.soft("200", "parcel-shade", "parcels", BOARD, CARD_DEEP, [(-0.08, -0.29, 0.104, 0.13, 0.136, 4), (0.24, -0.29, 0.104, 0.13, 0.136, 4)], role="texture", cap=(0.008, 0.008), on="parcel-a")

# ── 1:500 ─────────────────────────────────────────────────────────────────────
f.soft("500", "seat", "pelvis", WORK, BLUE, [(-0.1, 0.008, 0, 0.114, 0.16), (0.1, 0.006, 0, 0.118, 0.168)], role="texture", cap=(0.03, 0.02))
for side, m in SIDES:
    f.soft("500", f"leg-{side}", f"thigh-{side}", WORK, BLUE, [(0, 0, -0.004 * m, 0.1, 0.09), (0.44, 0, 0, 0.072, 0.068), (0.84, -0.004, 0, 0.058, 0.054)], cap=(0.02, 0.01))
    f.soft("500", f"boot-{side}", f"toe-{side}", BOOT, SEPIA, [(-0.23, 0.064, 0, 0.062, 0.054), (0.05, 0.04, 0, 0.036, 0.052)], role="texture", cap=(0.012, 0.016))
    f.soft("500", f"forearm-{side}", f"forearm-{side}", SHELL, RED, [(-0.02, 0, 0, 0.052, 0.05), (0.38, 0.006, 0, 0.04, 0.034)], role="texture", cap=(0.016, 0.02))
    f.soft("500", f"wheel-{side}", "truck-lift", TYRE, SEPIA, [(0, 0, 0.25 * m - 0.034, 0.127, 0.127), (0, 0, 0.25 * m + 0.034, 0.127, 0.127)], rot=SIDE, cap=(0.006, 0.006))
f.soft("500", "jacket", "torso", SHELL, RED, [(-0.12, 0.0, 0, 0.126, 0.184), (0.14, -0.004, 0, 0.134, 0.21), (0.42, 0.0, 0, 0.124, 0.236), (0.54, -0.006, 0, 0.06, 0.07)], cap=(0.02, 0.02))
f.soft("500", "drop", "torso", SHELL, RED_DEEP, [(-0.1, -0.062, 0.07, 0.06, 0.08), (0.08, -0.07, 0.086, 0.08, 0.1), (0.26, -0.062, 0.08, 0.056, 0.076)], role="texture", on="jacket")
f.soft("500", "head", "head", SKIN, FLESH, [(-0.05, -0.022, 0, 0.056, 0.052), (0.02, -0.012, 0, 0.092, 0.076), (0.078, -0.008, 0, 0.096, 0.08)], cap=(0.016, 0.004))
f.soft("500", "cap", "head", WOOL, GREEN_DEEP, [(0.082, -0.03, 0, 0.13, 0.086), (0.172, -0.004, 0, 0.066, 0.06)], role="texture", cap=(0.008, 0.012))
f.soft("500", "frame", "hand-truck", TUBE, BLUE_DEEP, [(-0.11, -0.14, 0, 0.024, 0.16, 4), (1.0, -0.14, 0, 0.024, 0.16, 4)], role="texture", cap=(0.01, 0.012), lift={"front": -0.6, "plan": -0.6})
f.soft("500", "parcels", "parcels", BOARD, CARD, [(-0.11, -0.3575, 0, 0.2, 0.226, 6), (0.28, -0.35, 0, 0.19, 0.21, 6), (0.58, -0.31, 0, 0.16, 0.19, 6), (0.8, -0.2995, 0, 0.142, 0.176, 6)], cap=(0.012, 0.012))
f.soft("500", "parcel-drop", "parcels", BOARD, CARD_DEEP, [(-0.08, -0.28, 0.1, 0.14, 0.14, 4), (0.3, -0.28, 0.1, 0.13, 0.13, 4)], role="texture", cap=(0.008, 0.008), on="parcels")

# ── an ultramarine stroke on the ground under the courier and one under the truck ─
f.ground("50", "toe-r", [(-0.19, 0.004), (0.0, 0.011), (0.2, 0.006), (0.36, -0.003), (0.2, -0.018), (0.0, -0.021), (-0.17, -0.011)], [(-0.24, 0.004), (0.0, 0.01), (0.2, 0.007), (0.3, -0.004), (0.14, -0.018), (-0.1, -0.021), (-0.23, -0.01)], [(-0.1, -0.22), (0.1, -0.28), (0.28, -0.22), (0.32, -0.06), (0.26, 0.02), (0.2, -0.1), (0.05, -0.18)])
f.ground("50", "truck-lift", [(0.72, 0.004), (0.95, 0.012), (1.25, 0.006), (1.5, -0.004), (1.25, -0.02), (0.95, -0.024), (0.74, -0.012)], [(-0.34, 0.004), (0.0, 0.012), (0.3, 0.006), (0.42, -0.004), (0.2, -0.02), (-0.15, -0.024), (-0.34, -0.012)], [(0.8, -0.3), (1.1, -0.4), (1.45, -0.34), (1.56, -0.1), (1.46, 0.0), (1.36, -0.16), (1.0, -0.26)], id="ground-wash-truck")
f.ground("100", "toe-r", [(-0.19, 0.004), (0.1, 0.012), (0.36, -0.003), (0.18, -0.02), (-0.02, -0.022), (-0.17, -0.011)], [(-0.24, 0.004), (0.04, 0.011), (0.3, -0.004), (0.12, -0.02), (-0.12, -0.022), (-0.23, -0.01)], [(-0.1, -0.22), (0.12, -0.29), (0.32, -0.14), (0.26, 0.02), (0.18, -0.1), (0.04, -0.18)])
f.ground("100", "truck-lift", [(0.72, 0.004), (1.05, 0.013), (1.5, -0.004), (1.22, -0.022), (0.92, -0.025), (0.74, -0.012)], [(-0.34, 0.004), (0.04, 0.013), (0.42, -0.004), (0.16, -0.022), (-0.18, -0.025), (-0.34, -0.012)], [(0.8, -0.3), (1.14, -0.41), (1.56, -0.2), (1.46, 0.0), (1.32, -0.17), (0.98, -0.26)], id="ground-wash-truck")
f.ground("200", "toe-r", [(-0.2, 0.004), (0.1, 0.014), (0.38, -0.004), (0.12, -0.026), (-0.18, -0.014)], [(-0.25, 0.004), (0.04, 0.014), (0.32, -0.004), (0.04, -0.026), (-0.24, -0.014)], [(-0.1, -0.22), (0.14, -0.3), (0.34, -0.12), (0.24, 0.0), (0.1, -0.14)])
f.ground("200", "truck-lift", [(0.7, 0.004), (1.05, 0.016), (1.52, -0.004), (1.1, -0.03), (0.72, -0.016)], [(-0.36, 0.004), (0.04, 0.016), (0.44, -0.004), (0.02, -0.03), (-0.34, -0.016)], [(0.8, -0.3), (1.16, -0.42), (1.58, -0.18), (1.44, 0.0), (1.1, -0.2)], id="ground-wash-truck")
f.ground("500", "toe-r", [(-0.22, 0.0), (0.1, 0.02), (0.4, 0.0), (0.1, -0.04)], [(-0.26, 0.0), (0.04, 0.02), (0.34, 0.0), (0.04, -0.04)], [(-0.1, -0.22), (0.16, -0.32), (0.36, -0.1), (0.12, -0.1)])
f.ground("500", "truck-lift", [(0.68, 0.0), (1.05, 0.024), (1.54, 0.0), (1.05, -0.044)], [(-0.38, 0.0), (0.02, 0.024), (0.46, 0.0), (0.02, -0.044)], [(0.8, -0.3), (1.2, -0.44), (1.6, -0.16), (1.18, -0.14)], id="ground-wash-truck")

f.notes = ("Drawn and modelled by hand for the aquarell style on the rig of the courier with a hand truck, every scale on its own; the realistic asset was only read for the body height, the widths, the joint positions and where rails, plate, wheels and parcels sit.", "Von Hand für den Aquarell-Stil auf dem Rig des Kuriers mit Sackkarre gezeichnet und modelliert, jeder Massstab für sich; das realistische Asset wurde nur für Körperhöhe, Breiten, Gelenklagen und die Lage von Holmen, Schaufel, Rädern und Paketen gelesen.")
f.says("50", "rep",
       ("A loosely washed courier waiting behind his hand truck: an alizarin softshell jacket with a spindle of full pigment, two graphite reflective bands and a zip, ultramarine work trousers with deeper spindles, a sap-green cap with brim, dark grey gloves and sepia boots; the truck is drawn in ultramarine brush lines (rails, handle, braces, struts, axle) with a pale blue toe plate and sepia tyres with a pale hub, and carries three yellow-ochre parcels, each with a full ochre shade and a burnt-sienna tape.", "Ein locker lavierter Kurier, der hinter seiner Sackkarre wartet: eine alizarinrote Softshelljacke mit einer Spindel vollen Pigments, zwei Graphit-Reflexbändern und Reissverschluss, ultramarine Arbeitshosen mit tieferen Spindeln, eine saftgrüne Mütze mit Schirm, dunkelgraue Handschuhe und Sepia-Stiefel; die Karre ist in ultramarinen Pinsellinien gezeichnet (Holme, Griff, Streben, Stützen, Achse) mit hellblauer Schaufel und Sepia-Reifen mit heller Nabe und trägt drei ockergelbe Pakete, jedes mit vollem Ockerschatten und einem Klebeband in gebrannter Siena."),
       ("Height 1.82 m with the cap, 0.50 m across the hanging arms; realistic head ratio of about 1:7.5; truck 1.12 m long on wheels of 0.26 m, 0.58 m wide over the tyres; the stack reaches 1.43 m ahead of the courier. Joints sit on the bones, so waiting, tilting back, parking and walking keep the anatomy.", "Höhe 1,82 m mit Mütze, 0,50 m über die hängenden Arme; realistisches Kopfverhältnis von etwa 1:7,5; Karre 1,12 m lang auf Rädern von 0,26 m, 0,58 m breit über die Reifen; der Stapel reicht 1,43 m vor den Kurier. Die Gelenke liegen auf den Knochen, so dass Warten, Zurückkippen, Abstellen und Gehen die Anatomie behalten."),
       ("Every limb segment is one soft body, the same in the three views; the glove is a fist; the boot is one body on the toe bone; each tube of the truck is one brush line, the wheels are freehand discs, each parcel a soft box; bands, zip, cargo pockets and mouth are graphite strokes; the face is two sepia dots and a nose.", "Jedes Gliedsegment ist ein weicher Körper, derselbe in den drei Ansichten; der Handschuh ist eine Faust; der Stiefel ist ein Körper am Zehenknochen; jedes Rohr der Karre ist eine Pinsellinie, die Räder sind freihändige Scheiben, jedes Paket eine weiche Schachtel; Bänder, Reissverschluss, Cargotaschen und Mund sind Graphitstriche; das Gesicht besteht aus zwei Sepia-Punkten und einer Nase."),
       ("Fingers, ears, brows, collar, cuff straps, boot soles and laces, cap cuff, the bows of the handle, rims and snap rings, the cross tapes of the parcels.", "Finger, Ohren, Brauen, Kragen, Ärmelriegel, Stiefelsohlen und Schnürsenkel, Mützenbund, die Bügel des Griffs, Felgen und Sicherungsringe, die Querbänder der Pakete."))
f.says("50", "vol",
       ("The body of the drawing: one loaded brush stroke per limb segment with proud spindles of full pigment on jacket, sleeves, forearms, thighs and shanks, a cap dome with a proud deeper side and a soft brim; the truck is round brush-line tubes, a soft plate and two rounded discs with proud hubs; the parcels are three soft boxes, each with a proud shade body and a tape strip on top.", "Der Körper der Zeichnung: ein Strich mit vollem Pinsel je Gliedsegment mit vorstehenden Spindeln vollen Pigments auf Jacke, Ärmeln, Unterarmen, Ober- und Unterschenkeln, eine Mützenkuppel mit vorstehender tieferer Seite und weichem Schirm; die Karre besteht aus runden Pinsellinien-Rohren, einer weichen Schaufel und zwei gerundeten Scheiben mit vorstehenden Naben; die Pakete sind drei weiche Schachteln, jede mit vorstehendem Schattenkörper und einem Bandstreifen oben."),
       ("1.82 m tall, 0.58 m wide over the tyres, 1.57 m long with truck and parcels at rest.", "1,82 m gross, 0,58 m breit über die Reifen, 1,57 m lang mit Karre und Paketen in Ruhe."),
       ("Each limb segment is one body; the head ends under the cap; rails, struts, braces, handle and plate ride on the hand-truck bone, wheels and axle on the lift bone, the parcels on their own bone.", "Jedes Gliedsegment ist ein Körper; der Kopf endet unter der Mütze; Holme, Stützen, Streben, Griff und Schaufel sitzen am Karrenknochen, Räder und Achse am Hubknochen, die Pakete an ihrem eigenen Knochen."),
       ("Fingers, ears, skeleton, underlayers, small hardware of the truck; the ground strokes of the drawing (paint on the paper).", "Finger, Ohren, Skelett, Unterschichten, Kleinteile der Karre; die Bodenstriche der Zeichnung (Farbe auf dem Papier)."))
f.says("100", "rep",
       ("The same courier with a bigger brush: jacket with one spindle of full alizarin and one band stroke, blue trousers with a deeper touch on each thigh, green cap with shade and brim, grey gloves, sepia boots; the truck keeps rails, handle, plate, axle and two tyres with hubs; three parcels with their shades and one tape.", "Derselbe Kurier mit grösserem Pinsel: Jacke mit einer Spindel vollen Alizarins und einem Bandstrich, blaue Hosen mit einem tieferen Tupfer an jedem Oberschenkel, grüne Mütze mit Schatten und Schirm, graue Handschuhe, Sepia-Stiefel; die Karre behält Holme, Griff, Schaufel, Achse und zwei Reifen mit Naben; drei Pakete mit ihren Schatten und einem Klebeband."),
       ("As at 1:50; the bodies are laid through two to four placed sections.", "Wie bei 1:50; die Körper sind durch zwei bis vier gesetzte Schnitte gelegt."),
       ("The face is two sepia dots; one graphite stroke remains, the reflective band; struts and braces went into the rails.", "Das Gesicht besteht aus zwei Sepia-Punkten; ein Graphitstrich bleibt, das Reflexband; Stützen und Streben sind in den Holmen aufgegangen."),
       ("Nose, mouth, zip, cargo pockets, hair, the shades of arms and shanks, two tapes.", "Nase, Mund, Reissverschluss, Cargotaschen, Haar, die Schatten von Armen und Unterschenkeln, zwei Klebebänder."))
f.says("100", "vol",
       ("The bodies of the 1:100 drawing: one soft body per form, proud spindles on jacket and thighs, eyes as two sepia drops, cap with shade and brim, the truck in six bodies and two wheels with hubs, three parcels with proud shades.", "Die Körper der Zeichnung 1:100: ein weicher Körper je Form, vorstehende Spindeln auf Jacke und Oberschenkeln, die Augen als zwei Sepia-Tropfen, Mütze mit Schatten und Schirm, die Karre in sechs Körpern und zwei Rädern mit Naben, drei Pakete mit vorstehenden Schatten."),
       ("1.82 m tall, 0.58 m wide over the tyres, 1.57 m long at rest.", "1,82 m gross, 0,58 m breit über die Reifen, 1,57 m lang in Ruhe."),
       ("Boot and shaft are one body on the toe bone; the glove is one fist.", "Stiefel und Schaft sind ein Körper am Zehenknochen; der Handschuh ist eine Faust."),
       ("Nose, mouth, zip, pockets, hair, struts, braces; the ground strokes.", "Nase, Mund, Reissverschluss, Taschen, Haar, Stützen, Streben; die Bodenstriche."))
f.says("200", "rep",
       ("A few wet touches: a head under the green cap, the alizarin jacket with one loose second wash, blue legs with one deep touch on the left thigh, sepia boots; the truck is one ultramarine frame stroke with a plate touch and two sepia tyres; three ochre parcels with one shared shade.", "Wenige nasse Tupfer: ein Kopf unter der grünen Mütze, die alizarinrote Jacke mit einer lockeren Zweitlavierung, blaue Beine mit einem tiefen Tupfer am linken Oberschenkel, Sepia-Stiefel; die Karre ist ein ultramariner Rahmenstrich mit Schaufeltupfer und zwei Sepia-Reifen; drei ockerfarbene Pakete mit einem gemeinsamen Schatten."),
       ("1.82 m tall, 0.58 m wide over the tyres; every body through two to four placed sections.", "1,82 m gross, 0,58 m breit über die Reifen; jeder Körper durch zwei bis vier gesetzte Schnitte."),
       ("The neck is the collar end of the jacket, the glove the end of the forearm stroke, cap and brim one dome, both rails and the handle one frame stroke.", "Der Hals ist das Kragenende der Jacke, der Handschuh das Ende des Unterarmstrichs, Mütze und Schirm eine Kuppel, beide Holme und der Griff ein Rahmenstrich."),
       ("The face, every graphite stroke, hubs, axle, tape, the shade of the cap.", "Das Gesicht, jeder Graphitstrich, Naben, Achse, Klebeband, der Schatten der Mütze."))
f.says("200", "vol",
       ("One soft body per mass of the 1:200 drawing, three proud second-wash bodies (jacket, left thigh, lowest parcel), the truck as a flat frame, a plate and two wheels.", "Ein weicher Körper je Masse der Zeichnung 1:200, drei vorstehende Zweitlavierungskörper (Jacke, linker Oberschenkel, unterstes Paket), die Karre als flacher Rahmen, eine Schaufel und zwei Räder."),
       ("1.82 m tall, 0.58 m wide over the tyres, 1.57 m long at rest.", "1,82 m gross, 0,58 m breit über die Reifen, 1,57 m lang in Ruhe."),
       ("Forearm and glove are one body on the forearm bone; the frame is one flat body on the hand-truck bone.", "Unterarm und Handschuh sind ein Körper am Unterarmknochen; der Rahmen ist ein flacher Körper am Karrenknochen."),
       ("Face, graphite, hubs, axle, neck as a body of its own; the ground strokes.", "Gesicht, Graphit, Naben, Achse, Hals als eigener Körper; die Bodenstriche."))
f.says("500", "rep",
       ("A blot that is still a watercolour courier with his load: a skin dot under a full green cap touch, an alizarin jacket wash that takes the upper arms with one deep drop, blue leg strokes and unlined red forearm strokes that reach an ultramarine frame line on two sepia wheel dots, and one ochre wash for the stack of parcels with its own deep drop.", "Ein Fleck, der noch ein Aquarell-Kurier mit seiner Last ist: ein Hautpunkt unter einem vollen grünen Mützentupfer, eine alizarinrote Jackenlavierung, die die Oberarme aufnimmt, mit einem tiefen Tropfen, blaue Beinstriche und linienlose rote Unterarmstriche, die zu einer ultramarinen Rahmenlinie auf zwei Sepia-Radpunkten reichen, und eine ockerfarbene Lavierung für den Paketstapel mit eigenem tiefem Tropfen."),
       ("1.82 m tall, 0.47 m across the jacket wash, 1.57 m long; two to four placed sections per body.", "1,82 m gross, 0,47 m über die Jackenlavierung, 1,57 m lang; zwei bis vier gesetzte Schnitte je Körper."),
       ("Head, jacket, legs, wheels and the parcel stack carry a pencil contour, the rest none; thigh, shank and boot shaft are one leg stroke on the thigh bone; the three parcels are one wash; plate and handle are part of the frame line.", "Kopf, Jacke, Beine, Räder und der Paketstapel tragen eine Bleistiftkontur, der Rest keine; Ober-, Unterschenkel und Stiefelschaft sind ein Beinstrich am Oberschenkelknochen; die drei Pakete sind eine Lavierung; Schaufel und Griff sind Teil der Rahmenlinie."),
       ("Face, graphite, gloves, upper arms and neck as forms of their own, every second wash but the two drops.", "Gesicht, Graphit, Handschuhe, Oberarme und Hals als eigene Formen, jede Zweitlavierung ausser den zwei Tropfen."))
f.says("500", "vol",
       ("The few bodies of the 1:500 blot: head with cap touch, jacket with its proud drop, seat, a leg stroke and a boot touch per side, two forearm strokes, the frame, two wheels and the parcel stack with its proud drop.", "Die wenigen Körper des Flecks 1:500: Kopf mit Mützentupfer, Jacke mit vorstehendem Tropfen, Gesäss, je Seite ein Beinstrich und ein Stiefeltupfer, zwei Unterarmstriche, der Rahmen, zwei Räder und der Paketstapel mit vorstehendem Tropfen."),
       ("1.82 m tall, 0.58 m wide over the tyres, 1.57 m long at rest.", "1,82 m gross, 0,58 m breit über die Reifen, 1,57 m lang in Ruhe."),
       ("The legs are rigid strokes on the thigh bones; the forearm strokes stay on their bones because they hold the handle.", "Die Beine sind starre Striche an den Oberschenkelknochen; die Unterarmstriche bleiben an ihren Knochen, weil sie den Griff halten."),
       ("Upper arms, gloves, neck, plate, single parcels as bodies of their own; the ground strokes.", "Oberarme, Handschuhe, Hals, Schaufel, einzelne Pakete als eigene Körper; die Bodenstriche."))
f.write()
