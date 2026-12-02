"""👷️ The construction worker with a shovel in aquarell, drawn and modelled by hand at 1:50, 1:100, 1:200 and 1:500: a yellow-ochre hi-vis vest over ultramarine shirt sleeves, neutral-tint work trousers with knee pads, sepia boots, burnt-sienna gloves, a helmet left as bare paper, and a shovel of one burnt-sienna brush line with a grey blade.

Usage: python3 🧰️aquarell/construction-worker-with-shovel.py (after `<bun> 🧰️aquarell/frames.ts 👤️humans/construction-worker-with-shovel` and `<bun> 🧰️aquarell/pose-b.ts construction-worker-with-shovel`)
"""
import os
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "humans-board.py"), encoding="utf-8").read())

f = Figure("👤️humans/construction-worker-with-shovel")
SKIN, HAIR, COTTON, BOOT, GLOVE, HIVIS, BAND, SHELL, WOOD, GRIP, STEEL = "skin", "hair", "cotton-clothing", "leather-shoe", "glove", "hi-vis-polyester", "retroreflective", "hdpe-shell", "ash-wood", "pp-grip", "blade-steel"
VEST, VEST_DEEP, SHIRT, SHIRT_DEEP, TROUSERS, TROUSERS_DEEP, FLESH, LEATHER, SEPIA = "yellow-ochre-pale", "yellow-ochre", "ultramarine-pale", "ultramarine", "neutral-tint-pale", "neutral-tint", "burnt-sienna-pale", "burnt-sienna", "sepia"
SIDES = (("l", 1), ("r", -1))

# ── 1:50 ──────────────────────────────────────────────────────────────────────
f.soft("50", "seat", "pelvis", COTTON, TROUSERS, [(-0.09, 0.008, 0, 0.118, 0.172), (0, 0.01, 0, 0.128, 0.184), (0.09, 0.008, 0, 0.12, 0.18)], cap=(0.03, 0.02))
for side, m in SIDES:
    f.soft("50", f"thigh-{side}", f"thigh-{side}", COTTON, TROUSERS, [(0, 0, 0.006 * m, 0.108, 0.09), (0.14, 0, 0.006 * m, 0.1, 0.086), (0.3, 0, 0.003 * m, 0.082, 0.074), (0.42, 0, 0, 0.07, 0.064)], cap=(0.02, 0.02))
    f.soft("50", f"thigh-shade-{side}", f"thigh-{side}", COTTON, TROUSERS_DEEP, [(0.04, 0.05, 0.024, 0.026, 0.024), (0.14, 0.056, 0.026, 0.05, 0.044), (0.3, 0.046, 0.022, 0.04, 0.036), (0.4, 0.034, 0.016, 0.022, 0.02)], role="texture")
    f.pencil("50", f"cargo-pocket-{side}", f"thigh-{side}", COTTON, [(0.14, 0.036, 0.092 * m), (0.22, 0.04, 0.09 * m), (0.3, 0.034, 0.086 * m)])
    f.soft("50", f"shank-{side}", f"shank-{side}", COTTON, TROUSERS, [(-0.03, 0, 0, 0.07, 0.064), (0.1, 0.002, 0, 0.072, 0.064), (0.3, 0, 0, 0.058, 0.054), (0.41, 0, 0, 0.054, 0.05)], cap=(0.02, 0.01))
    f.soft("50", f"knee-pad-{side}", f"shank-{side}", COTTON, TROUSERS_DEEP, [(-0.04, 0.05, 0, 0.03, 0.045), (0.03, 0.06, 0, 0.034, 0.05), (0.1, 0.05, 0, 0.026, 0.04)], role="texture")
    f.soft("50", f"boot-{side}", f"foot-{side}", BOOT, SEPIA, [(-0.07, -0.03, 0, 0.062, 0.05), (0, -0.02, 0, 0.076, 0.054), (0.06, -0.05, 0, 0.046, 0.055), (0.13, -0.062, 0, 0.032, 0.054)], cap=(0.012, 0.006))
    f.soft("50", f"toe-cap-{side}", f"toe-{side}", BOOT, SEPIA, [(-0.02, 0.04, 0, 0.04, 0.054), (0.04, 0.036, 0, 0.036, 0.054), (0.075, 0.03, 0, 0.028, 0.046)], cap=(0.004, 0.016))
    f.soft("50", f"sleeve-{side}", f"upper-arm-{side}", COTTON, SHIRT, [(-0.03, 0, 0.004 * m, 0.06, 0.066), (0.1, 0, 0.004 * m, 0.06, 0.064), (0.31, 0, 0, 0.05, 0.05)], cap=(0.03, 0.016))
    f.soft("50", f"sleeve-shade-{side}", f"upper-arm-{side}", COTTON, SHIRT_DEEP, [(0.02, 0.026, 0.016, 0.016, 0.016), (0.12, 0.03, 0.018, 0.032, 0.03), (0.29, 0.022, 0.012, 0.016, 0.016)], role="texture")
    f.soft("50", f"forearm-{side}", f"forearm-{side}", COTTON, SHIRT, [(0, 0, 0, 0.05, 0.047), (0.12, 0.002, 0, 0.048, 0.044), (0.23, 0.002, 0, 0.042, 0.04)], cap=(0.016, 0.008))
    f.soft("50", f"forearm-shade-{side}", f"forearm-{side}", COTTON, SHIRT_DEEP, [(0.02, 0.022, 0.012, 0.012, 0.012), (0.1, 0.026, 0.014, 0.026, 0.024), (0.21, 0.018, 0.01, 0.012, 0.012)], role="texture")
    f.soft("50", f"glove-{side}", f"hand-{side}", GLOVE, LEATHER, [(-0.02, 0, 0, 0.04, 0.038), (0.04, 0.002, 0, 0.046, 0.036), (0.1, 0.004, 0, 0.04, 0.03)], cap=(0.008, 0.02))
f.soft("50", "vest", "torso", HIVIS, VEST, [(-0.03, -0.036, 0, 0.132, 0.186), (0.1, -0.04, 0, 0.138, 0.184), (0.22, -0.04, 0, 0.14, 0.186), (0.34, -0.036, 0, 0.132, 0.19), (0.43, -0.028, 0, 0.11, 0.186), (0.47, -0.02, 0, 0.08, 0.15)], cap=(0.02, 0.02))
f.soft("50", "vest-shade", "torso", HIVIS, VEST_DEEP, [(0.0, -0.09, 0.07, 0.05, 0.06), (0.12, -0.098, 0.08, 0.074, 0.092), (0.28, -0.096, 0.084, 0.07, 0.09), (0.42, -0.076, 0.07, 0.036, 0.05)], role="texture", on="vest")
for band, u in (("low", 0.04), ("high", 0.17)):
    f.pencil("50", f"vest-band-{band}", "torso", BAND, [(u, -0.02, -0.19), (u, -0.14, -0.134), (u, -0.181, 0.0), (u, -0.14, 0.134), (u, -0.02, 0.19)], on="vest", r=0.005)
for side, m in SIDES:
    f.pencil("50", f"vest-brace-{side}", "torso", BAND, [(0.19, -0.176, 0.1 * m), (0.33, -0.166, 0.104 * m), (0.44, -0.12, 0.1 * m)], on="vest", r=0.005)
f.soft("50", "neck", "neck", SKIN, FLESH, [(-0.06, 0.01, 0, 0.066, 0.066), (0.07, 0.008, 0, 0.058, 0.058)], cap=(0.01, 0.008))
f.soft("50", "head", "head", SKIN, FLESH, [(-0.092, -0.03, 0, 0.046, 0.044), (-0.05, -0.026, 0, 0.078, 0.064), (0.0, -0.02, 0, 0.094, 0.075), (0.046, -0.016, 0, 0.096, 0.076)], cap=(0.016, 0.004))
f.soft("50", "hair-nape", "head", HAIR, SEPIA, [(-0.02, 0.06, 0, 0.036, 0.06), (0.03, 0.064, 0, 0.04, 0.066)], role="texture", cap=(0.012, 0.008), views=("elevation", "plan"))
f.blob("50", "nose", "head", SKIN, FLESH, (-0.012, -0.118, 0), (0.022, 0.02, 0.014), on="head")
for side, m in SIDES:
    f.blob("50", f"eye-{side}", "head", SKIN, SEPIA, (0.012, -0.106, 0.03 * m), (0.008, 0.008, 0.009), role="texture", on="head")
f.pencil("50", "mouth", "head", SKIN, [(-0.058, -0.1, -0.015), (-0.061, -0.102, 0.0), (-0.058, -0.1, 0.015)], on="head")
f.soft("50", "helmet", "head", SHELL, "paper", [(0.05, -0.012, 0, 0.128, 0.111), (0.08, -0.012, 0, 0.13, 0.11), (0.125, -0.008, 0, 0.112, 0.096), (0.16, -0.004, 0, 0.07, 0.064)], cap=(0.008, 0.012))
f.soft("50", "helmet-shade", "head", SHELL, "ultramarine-pale", [(0.062, -0.066, 0.046, 0.056, 0.046), (0.1, -0.064, 0.05, 0.06, 0.05), (0.145, -0.046, 0.04, 0.034, 0.03)], role="texture", on="helmet")
f.soft("50", "helmet-peak", "head", SHELL, "paper", [(0.05, -0.11, 0, 0.01, 0.09), (0.046, -0.16, 0, 0.009, 0.08), (0.044, -0.195, 0, 0.006, 0.05)], rot=FLAT, on="helmet")
f.pencil("50", "helmet-ridge", "head", SHELL, [(0.15, -0.1, 0.0), (0.176, -0.02, 0.0), (0.158, 0.08, 0.0)], on="helmet")
f.soft("50", "shovel-shaft", "shovel", WOOD, FLESH, [(0.01, 0, 0, 0.019, 0.019), (0.5, 0.004, 0, 0.02, 0.02), (0.95, 0, 0, 0.021, 0.021)], cap=(0.006, 0.01))
f.soft("50", "shovel-shaft-shade", "shovel", WOOD, LEATHER, [(0.06, 0.008, -0.008, 0.012, 0.012), (0.5, 0.012, -0.008, 0.013, 0.013), (0.9, 0.008, -0.008, 0.012, 0.012)], role="texture", cap=(0.006, 0.006))
f.soft("50", "shovel-grip", "shovel", GRIP, SEPIA, [(0, -0.062, 0, 0.016, 0.016), (0, 0.062, 0, 0.016, 0.016)], rot=FLAT, role="texture", cap=(0.008, 0.008))
f.soft("50", "shovel-blade", "shovel", STEEL, TROUSERS, [(0.94, 0, 0, 0.1, 0.006), (1.0, 0, 0, 0.118, 0.007), (1.1, 0, 0, 0.1, 0.007), (1.17, 0, 0, 0.055, 0.006), (1.205, 0, 0, 0.02, 0.005)], cap=(0.004, 0.004), steps=1)
f.soft("50", "shovel-blade-shade", "shovel", STEEL, TROUSERS_DEEP, [(0.96, 0.04, 0.003, 0.05, 0.006), (1.05, 0.05, 0.003, 0.06, 0.007), (1.15, 0.03, 0.003, 0.04, 0.006)], role="texture", cap=(0.004, 0.004), on="shovel-blade")

# ── 1:100 ─────────────────────────────────────────────────────────────────────
f.soft("100", "seat", "pelvis", COTTON, TROUSERS, [(-0.09, 0.008, 0, 0.118, 0.172), (0.09, 0.008, 0, 0.124, 0.182)], cap=(0.03, 0.02))
for side, m in SIDES:
    f.soft("100", f"thigh-{side}", f"thigh-{side}", COTTON, TROUSERS, [(0, 0, 0.006 * m, 0.108, 0.09), (0.2, 0, 0.005 * m, 0.094, 0.082), (0.42, 0, 0, 0.07, 0.064)], cap=(0.02, 0.02))
    f.soft("100", f"thigh-shade-{side}", f"thigh-{side}", COTTON, TROUSERS_DEEP, [(0.04, 0.052, 0.024, 0.03, 0.028), (0.18, 0.058, 0.026, 0.05, 0.046), (0.39, 0.036, 0.016, 0.024, 0.022)], role="texture")
    f.soft("100", f"shank-{side}", f"shank-{side}", COTTON, TROUSERS, [(-0.03, 0, 0, 0.07, 0.064), (0.12, 0.002, 0, 0.072, 0.064), (0.41, 0, 0, 0.054, 0.05)], cap=(0.02, 0.01))
    f.soft("100", f"knee-pad-{side}", f"shank-{side}", COTTON, TROUSERS_DEEP, [(-0.04, 0.052, 0, 0.032, 0.046), (0.1, 0.052, 0, 0.03, 0.044)], role="texture")
    f.soft("100", f"boot-{side}", f"foot-{side}", BOOT, SEPIA, [(-0.07, -0.03, 0, 0.062, 0.05), (0, -0.02, 0, 0.076, 0.054), (0.13, -0.062, 0, 0.032, 0.054)], cap=(0.012, 0.006))
    f.soft("100", f"toe-cap-{side}", f"toe-{side}", BOOT, SEPIA, [(-0.02, 0.04, 0, 0.04, 0.054), (0.075, 0.032, 0, 0.03, 0.048)], cap=(0.004, 0.016))
    f.soft("100", f"sleeve-{side}", f"upper-arm-{side}", COTTON, SHIRT, [(-0.03, 0, 0.004 * m, 0.06, 0.066), (0.31, 0, 0, 0.05, 0.05)], cap=(0.03, 0.016))
    f.soft("100", f"forearm-{side}", f"forearm-{side}", COTTON, SHIRT, [(0, 0, 0, 0.05, 0.047), (0.23, 0.002, 0, 0.042, 0.04)], cap=(0.016, 0.008))
    f.soft("100", f"glove-{side}", f"hand-{side}", GLOVE, LEATHER, [(-0.02, 0, 0, 0.042, 0.04), (0.1, 0.004, 0, 0.042, 0.032)], cap=(0.008, 0.02))
f.soft("100", "vest", "torso", HIVIS, VEST, [(-0.03, -0.036, 0, 0.132, 0.186), (0.16, -0.04, 0, 0.14, 0.186), (0.36, -0.034, 0, 0.13, 0.19), (0.47, -0.02, 0, 0.08, 0.15)], cap=(0.02, 0.02))
f.soft("100", "vest-shade", "torso", HIVIS, VEST_DEEP, [(0.0, -0.092, 0.07, 0.054, 0.066), (0.2, -0.1, 0.084, 0.076, 0.094), (0.42, -0.078, 0.07, 0.04, 0.054)], role="texture", on="vest")
for band, u in (("low", 0.04), ("high", 0.17)):
    f.pencil("100", f"vest-band-{band}", "torso", BAND, [(u, -0.02, -0.19), (u, -0.184, 0.0), (u, -0.02, 0.19)], on="vest", r=0.004)
f.soft("100", "neck", "neck", SKIN, FLESH, [(-0.06, 0.01, 0, 0.066, 0.066), (0.07, 0.008, 0, 0.058, 0.058)], cap=(0.01, 0.008))
f.soft("100", "head", "head", SKIN, FLESH, [(-0.092, -0.03, 0, 0.046, 0.044), (-0.03, -0.024, 0, 0.088, 0.07), (0.046, -0.016, 0, 0.096, 0.076)], cap=(0.016, 0.004))
for side, m in SIDES:
    f.blob("100", f"eye-{side}", "head", SKIN, SEPIA, (0.01, -0.104, 0.03 * m), (0.009, 0.009, 0.01), role="texture", on="head")
f.soft("100", "helmet", "head", SHELL, "paper", [(0.05, -0.012, 0, 0.128, 0.111), (0.09, -0.012, 0, 0.128, 0.108), (0.16, -0.004, 0, 0.07, 0.064)], cap=(0.008, 0.012))
f.soft("100", "helmet-shade", "head", SHELL, "ultramarine-pale", [(0.062, -0.068, 0.046, 0.058, 0.048), (0.1, -0.066, 0.05, 0.062, 0.052), (0.145, -0.046, 0.04, 0.036, 0.032)], role="texture", on="helmet")
f.soft("100", "helmet-peak", "head", SHELL, "paper", [(0.05, -0.11, 0, 0.012, 0.09), (0.044, -0.195, 0, 0.008, 0.054)], rot=FLAT, on="helmet")
f.soft("100", "shovel-shaft", "shovel", WOOD, FLESH, [(0.01, 0, 0, 0.02, 0.02), (0.5, 0.004, 0, 0.021, 0.021), (0.95, 0, 0, 0.022, 0.022)], cap=(0.006, 0.01))
f.soft("100", "shovel-grip", "shovel", GRIP, SEPIA, [(0, -0.062, 0, 0.018, 0.018), (0, 0.062, 0, 0.018, 0.018)], rot=FLAT, role="texture", cap=(0.008, 0.008))
f.soft("100", "shovel-blade", "shovel", STEEL, TROUSERS, [(0.94, 0, 0, 0.1, 0.007), (1.02, 0, 0, 0.118, 0.008), (1.14, 0, 0, 0.08, 0.008), (1.205, 0, 0, 0.02, 0.006)], cap=(0.004, 0.004))
f.soft("100", "shovel-blade-shade", "shovel", STEEL, TROUSERS_DEEP, [(0.96, 0.04, 0.003, 0.052, 0.007), (1.05, 0.05, 0.003, 0.062, 0.008), (1.15, 0.03, 0.003, 0.042, 0.007)], role="texture", cap=(0.004, 0.004), on="shovel-blade")

# ── 1:200 ─────────────────────────────────────────────────────────────────────
f.soft("200", "seat", "pelvis", COTTON, TROUSERS, [(-0.09, 0.008, 0, 0.12, 0.174), (0.09, 0.008, 0, 0.124, 0.182)], cap=(0.03, 0.02))
for side, m in SIDES:
    f.soft("200", f"thigh-{side}", f"thigh-{side}", COTTON, TROUSERS, [(0, 0, 0.006 * m, 0.108, 0.09), (0.42, 0, 0, 0.072, 0.066)], cap=(0.02, 0.02))
    f.soft("200", f"shank-{side}", f"shank-{side}", COTTON, TROUSERS, [(-0.03, 0, 0, 0.072, 0.066), (0.41, 0, 0, 0.056, 0.052)], cap=(0.02, 0.01))
    f.soft("200", f"boot-{side}", f"foot-{side}", BOOT, SEPIA, [(-0.07, -0.03, 0, 0.062, 0.052), (0.06, -0.046, 0, 0.05, 0.056), (0.2, -0.062, 0, 0.032, 0.05)], cap=(0.012, 0.016))
    f.soft("200", f"sleeve-{side}", f"upper-arm-{side}", COTTON, SHIRT, [(-0.03, 0, 0.004 * m, 0.062, 0.066), (0.31, 0, 0, 0.052, 0.052)], cap=(0.03, 0.016))
    f.soft("200", f"forearm-{side}", f"forearm-{side}", COTTON, SHIRT, [(0, 0, 0, 0.052, 0.049), (0.25, 0.002, 0, 0.044, 0.042), (0.37, 0.004, 0, 0.042, 0.034)], cap=(0.016, 0.02))
f.soft("200", "leg-shade", "thigh-l", COTTON, TROUSERS_DEEP, [(0.04, 0.056, 0.024, 0.034, 0.032), (0.2, 0.06, 0.026, 0.052, 0.048), (0.39, 0.04, 0.016, 0.028, 0.026)], role="texture")
f.soft("200", "vest", "torso", HIVIS, VEST, [(-0.03, -0.036, 0, 0.132, 0.186), (0.2, -0.04, 0, 0.14, 0.188), (0.42, -0.03, 0, 0.114, 0.188), (0.52, -0.01, 0, 0.06, 0.07)], cap=(0.02, 0.02))
f.soft("200", "vest-shade", "torso", HIVIS, VEST_DEEP, [(0.0, -0.094, 0.07, 0.056, 0.07), (0.2, -0.102, 0.084, 0.078, 0.096), (0.42, -0.08, 0.07, 0.042, 0.056)], role="texture", on="vest")
f.soft("200", "head", "head", SKIN, FLESH, [(-0.1, -0.028, 0, 0.05, 0.05), (-0.02, -0.022, 0, 0.09, 0.072), (0.046, -0.016, 0, 0.096, 0.076)], cap=(0.016, 0.004))
f.soft("200", "helmet", "head", SHELL, "paper", [(0.05, -0.03, 0, 0.146, 0.111), (0.1, -0.014, 0, 0.126, 0.106), (0.16, -0.004, 0, 0.072, 0.066)], cap=(0.008, 0.012))
f.soft("200", "shovel-shaft", "shovel", WOOD, LEATHER, [(-0.02, 0, 0, 0.022, 0.022), (0.95, 0, 0, 0.024, 0.024)], role="texture", cap=(0.01, 0.01))
f.soft("200", "shovel-blade", "shovel", STEEL, TROUSERS_DEEP, [(0.94, 0, 0, 0.1, 0.01), (1.04, 0, 0, 0.118, 0.012), (1.205, 0, 0, 0.03, 0.008)], role="texture", cap=(0.004, 0.004))

# ── 1:500 ─────────────────────────────────────────────────────────────────────
f.soft("500", "seat", "pelvis", COTTON, TROUSERS, [(-0.09, 0.008, 0, 0.12, 0.176), (0.09, 0.008, 0, 0.124, 0.182)], role="texture", cap=(0.03, 0.02))
for side, m in SIDES:
    f.soft("500", f"thigh-{side}", f"thigh-{side}", COTTON, TROUSERS, [(0, 0, 0.006 * m, 0.108, 0.092), (0.42, 0, 0, 0.076, 0.07)], cap=(0.02, 0.02))
    f.soft("500", f"shank-{side}", f"shank-{side}", COTTON, TROUSERS, [(-0.03, 0, 0, 0.074, 0.068), (0.41, 0, 0, 0.06, 0.056)], cap=(0.02, 0.01))
    f.soft("500", f"boot-{side}", f"foot-{side}", BOOT, SEPIA, [(-0.07, -0.03, 0, 0.062, 0.054), (0.2, -0.06, 0, 0.034, 0.052)], role="texture", cap=(0.012, 0.016))
    f.soft("500", f"sleeve-{side}", f"upper-arm-{side}", COTTON, SHIRT, [(-0.03, 0, 0.004 * m, 0.062, 0.066), (0.31, 0, 0, 0.054, 0.054)], role="texture", cap=(0.03, 0.016))
    f.soft("500", f"forearm-{side}", f"forearm-{side}", COTTON, SHIRT, [(0, 0, 0, 0.054, 0.05), (0.37, 0.004, 0, 0.044, 0.038)], role="texture", cap=(0.016, 0.02))
f.soft("500", "vest", "torso", HIVIS, VEST, [(-0.03, -0.036, 0, 0.132, 0.186), (0.22, -0.04, 0, 0.14, 0.19), (0.44, -0.028, 0, 0.11, 0.188), (0.52, -0.01, 0, 0.06, 0.07)], cap=(0.02, 0.02))
f.soft("500", "drop", "torso", HIVIS, VEST_DEEP, [(-0.01, -0.096, 0.07, 0.06, 0.08), (0.14, -0.104, 0.084, 0.08, 0.1), (0.3, -0.094, 0.078, 0.056, 0.076)], role="texture", on="vest")
f.soft("500", "head", "head", SKIN, FLESH, [(-0.1, -0.028, 0, 0.052, 0.052), (-0.02, -0.022, 0, 0.09, 0.074), (0.046, -0.016, 0, 0.096, 0.078)], cap=(0.016, 0.004))
f.soft("500", "helmet", "head", SHELL, "paper", [(0.05, -0.03, 0, 0.146, 0.111), (0.16, -0.004, 0, 0.076, 0.07)], cap=(0.008, 0.012))
f.soft("500", "shovel-shaft", "shovel", WOOD, LEATHER, [(-0.02, 0, 0, 0.026, 0.026), (0.95, 0, 0, 0.026, 0.026)], role="texture", cap=(0.01, 0.01))
f.soft("500", "shovel-blade", "shovel", STEEL, TROUSERS_DEEP, [(0.94, 0, 0, 0.1, 0.016), (1.04, 0, 0, 0.118, 0.018), (1.205, 0, 0, 0.03, 0.012)], cap=(0.004, 0.004))

# ── an ultramarine stroke on the ground under each boot (the stride keeps them apart) ─
for side, m in SIDES:
    z = 0.088 * m
    f.ground("50", f"toe-{side}", [(-0.12, -0.925), (0.1, -0.918), (0.3, -0.924), (0.4, -0.932), (0.25, -0.946), (0.0, -0.95), (-0.1, -0.94)], [(z - 0.15, -0.925), (z, -0.919), (z + 0.15, -0.923), (z + 0.21, -0.932), (z + 0.11, -0.946), (z - 0.07, -0.948), (z - 0.15, -0.938)], [(0.0, z - 0.11), (0.16, z - 0.16), (0.32, z - 0.12), (0.36, z - 0.01), (0.3, z + 0.05), (0.26, z - 0.04), (0.1, z - 0.09)], id=f"ground-wash-{side}")
    f.ground("100", f"toe-{side}", [(-0.12, -0.925), (0.14, -0.917), (0.4, -0.932), (0.22, -0.948), (0.0, -0.95), (-0.1, -0.94)], [(z - 0.15, -0.925), (z + 0.03, -0.918), (z + 0.21, -0.932), (z + 0.08, -0.948), (z - 0.08, -0.949), (z - 0.15, -0.938)], [(0.0, z - 0.11), (0.18, z - 0.17), (0.36, z - 0.06), (0.3, z + 0.05), (0.22, z - 0.05), (0.08, z - 0.09)], id=f"ground-wash-{side}")
    f.ground("200", f"toe-{side}", [(-0.13, -0.925), (0.14, -0.914), (0.42, -0.932), (0.14, -0.956), (-0.11, -0.944)], [(z - 0.16, -0.925), (z + 0.03, -0.915), (z + 0.22, -0.932), (z + 0.03, -0.954), (z - 0.15, -0.942)], [(0.0, z - 0.11), (0.2, z - 0.18), (0.38, z - 0.05), (0.28, z + 0.05), (0.12, z - 0.07)], id=f"ground-wash-{side}")
    f.ground("500", f"toe-{side}", [(-0.14, -0.929), (0.14, -0.908), (0.44, -0.929), (0.14, -0.968)], [(z - 0.18, -0.929), (z + 0.03, -0.91), (z + 0.24, -0.929), (z + 0.03, -0.966)], [(0.0, z - 0.11), (0.22, z - 0.2), (0.4, z - 0.04), (0.16, z - 0.03)], id=f"ground-wash-{side}")

f.notes = ("Drawn and modelled by hand for the aquarell style on the rig of the construction worker with a shovel, every scale on its own; the realistic asset was only read for the body height, the widths, the joint positions and the length and place of the shovel.", "Von Hand für den Aquarell-Stil auf dem Rig des Bauarbeiters mit Schaufel gezeichnet und modelliert, jeder Massstab für sich; das realistische Asset wurde nur für Körperhöhe, Breiten, Gelenklagen sowie Länge und Lage der Schaufel gelesen.")
f.says("50", "rep",
       ("A loosely washed worker driving the blade: a yellow-ochre hi-vis vest with a spindle of full ochre and graphite strokes for the reflective bands and braces, ultramarine shirt sleeves, neutral-tint trousers with deeper knee pads, sepia boots, burnt-sienna gloves, a helmet reserved as bare paper with a pale blue shade and a peak; the shovel is one pale sienna brush line with a sepia grip and a thin grey blade.", "Ein locker lavierter Arbeiter, der das Blatt eintreibt: eine ockergelbe Warnweste mit einer Spindel vollen Ockers und Graphitstrichen für Reflexbänder und Träger, ultramarine Hemdärmel, Hosen in Neutraltinte mit tieferen Knieschonern, Sepia-Stiefel, Handschuhe in gebrannter Siena, ein als blankes Papier ausgesparter Helm mit hellblauem Schatten und Schirm; die Schaufel ist eine hellsienafarbene Pinsellinie mit Sepia-Griff und dünnem grauem Blatt."),
       ("Height 1.74 m in the stride, 0.50 m across the hanging arms; realistic head ratio of about 1:7.5; shovel 1.21 m with a blade 0.24 m wide. Joints sit on the bones, so driving, prying, lifting and resting keep the anatomy.", "Höhe 1,74 m im Ausfallschritt, 0,50 m über die hängenden Arme; realistisches Kopfverhältnis von etwa 1:7,5; Schaufel 1,21 m mit 0,24 m breitem Blatt. Die Gelenke liegen auf den Knochen, so dass Eintreiben, Hebeln, Heben und Rasten die Anatomie behalten."),
       ("Every limb segment is one soft body, the same in the three views; the glove is a fist; the boot is a shaft on the foot bone and a cap on the toe bone; bands, braces, cargo pockets, helmet ridge and mouth are graphite strokes; the face is two sepia dots and a nose; the ground wash is one stroke under each boot.", "Jedes Gliedsegment ist ein weicher Körper, derselbe in den drei Ansichten; der Handschuh ist eine Faust; der Stiefel ist ein Schaft am Fussknochen und eine Kappe am Zehenknochen; Bänder, Träger, Cargotaschen, Helmgrat und Mund sind Graphitstriche; das Gesicht besteht aus zwei Sepia-Punkten und einer Nase; die Bodenlavierung ist ein Strich unter jedem Stiefel."),
       ("Fingers, ears, brows, shirt collar, vest zip, helmet rim and headband, laces, the grip legs and the socket of the shovel.", "Finger, Ohren, Brauen, Hemdkragen, Westenreissverschluss, Helmrand und Kopfband, Schnürsenkel, die Griffschenkel und die Tülle der Schaufel."))
f.says("50", "vol",
       ("The body of the drawing: one loaded brush stroke per limb segment with proud spindles of full pigment on vest, sleeves, forearms and thighs, knee pads as proud patches, a paper helmet dome with a pale blue cap and a soft peak, bands and braces as thin graphite strands; the shovel a round stroke with a proud darker side, a grip bar and a thin lens of a blade.", "Der Körper der Zeichnung: ein Strich mit vollem Pinsel je Gliedsegment mit vorstehenden Spindeln vollen Pigments auf Weste, Ärmeln, Unterarmen und Oberschenkeln, Knieschoner als vorstehende Flecken, eine papierweisse Helmkuppel mit hellblauer Kappe und weichem Schirm, Bänder und Träger als dünne Graphitstränge; die Schaufel ein runder Strich mit vorstehender dunklerer Seite, ein Griffbalken und eine dünne Linse als Blatt."),
       ("1.80 m from sole to helmet at rest, 0.50 m across the arms, 0.37 m deep; shovel 1.21 m.", "1,80 m von der Sohle bis zum Helm in Ruhe, 0,50 m über die Arme, 0,37 m tief; Schaufel 1,21 m."),
       ("Each limb segment is one body; the head ends under the helmet so the helmet stays paper; the shovel rides on its own bone in the right hand.", "Jedes Gliedsegment ist ein Körper; der Kopf endet unter dem Helm, damit der Helm Papier bleibt; die Schaufel sitzt an ihrem eigenen Knochen in der rechten Hand."),
       ("Fingers, ears, skeleton, underlayers, harness; the ground strokes of the drawing (paint on the paper).", "Finger, Ohren, Skelett, Unterschichten, Gurtzeug; die Bodenstriche der Zeichnung (Farbe auf dem Papier)."))
f.says("100", "rep",
       ("The same worker with a bigger brush: vest with one spindle of full ochre and two band strokes, blue sleeves, grey trousers with a deeper touch on each thigh and knee, sepia boots, sienna gloves, the paper helmet with its blue shade and peak, the shovel with grip and shaded blade.", "Derselbe Arbeiter mit grösserem Pinsel: Weste mit einer Spindel vollen Ockers und zwei Bandstrichen, blaue Ärmel, graue Hosen mit einem tieferen Tupfer an jedem Oberschenkel und Knie, Sepia-Stiefel, Sienahandschuhe, der papierweisse Helm mit blauem Schatten und Schirm, die Schaufel mit Griff und schattiertem Blatt."),
       ("As at 1:50; the bodies are laid through two to four placed sections.", "Wie bei 1:50; die Körper sind durch zwei bis vier gesetzte Schnitte gelegt."),
       ("The face is two sepia dots; two graphite strokes remain, the reflective bands.", "Das Gesicht besteht aus zwei Sepia-Punkten; zwei Graphitstriche bleiben, die Reflexbänder."),
       ("Nose, mouth, braces, cargo pockets, helmet ridge, hair, the shades of the arms and of the shaft.", "Nase, Mund, Träger, Cargotaschen, Helmgrat, Haar, die Schatten der Arme und des Stiels."))
f.says("100", "vol",
       ("The bodies of the 1:100 drawing: one soft body per form, proud spindles on vest and thighs, knee patches, eyes as two sepia drops, helmet with shade and peak, the shovel in four bodies.", "Die Körper der Zeichnung 1:100: ein weicher Körper je Form, vorstehende Spindeln auf Weste und Oberschenkeln, Knieflecken, die Augen als zwei Sepia-Tropfen, Helm mit Schatten und Schirm, die Schaufel in vier Körpern."),
       ("1.80 m from sole to helmet at rest, 0.50 m across the arms; shovel 1.21 m.", "1,80 m von der Sohle bis zum Helm in Ruhe, 0,50 m über die Arme; Schaufel 1,21 m."),
       ("Boot shaft and toe cap stay two bodies so the toe rolls; the glove is one fist.", "Stiefelschaft und Zehenkappe bleiben zwei Körper, damit die Zehe abrollt; der Handschuh ist eine Faust."),
       ("Nose, mouth, braces, pockets, ridge, hair; the ground strokes.", "Nase, Mund, Träger, Taschen, Grat, Haar; die Bodenstriche."))
f.says("200", "rep",
       ("A few wet touches: a head under the paper helmet, the ochre vest with one loose second wash, blue arm strokes, grey legs with one deep touch on the left thigh, sepia boots and the shovel as a sienna line with a grey blade touch.", "Wenige nasse Tupfer: ein Kopf unter dem papierweissen Helm, die ockerfarbene Weste mit einer lockeren Zweitlavierung, blaue Armstriche, graue Beine mit einem tiefen Tupfer am linken Oberschenkel, Sepia-Stiefel und die Schaufel als Sienalinie mit grauem Blatttupfer."),
       ("1.74 m tall in the stride, 0.50 m across the arms; every body through two to four placed sections.", "1,74 m gross im Ausfallschritt, 0,50 m über die Arme; jeder Körper durch zwei bis vier gesetzte Schnitte."),
       ("The neck is the collar end of the vest, the glove the end of the forearm stroke, boot and toe cap one touch on the foot bone, helmet and peak one dome, grip and shaft one line.", "Der Hals ist das Kragenende der Weste, der Handschuh das Ende des Unterarmstrichs, Stiefel und Zehenkappe ein Tupfer am Fussknochen, Helm und Schirm eine Kuppel, Griff und Stiel eine Linie."),
       ("The face, every graphite stroke, knee pads, the shades of helmet and blade.", "Das Gesicht, jeder Graphitstrich, Knieschoner, die Schatten von Helm und Blatt."))
f.says("200", "vol",
       ("One soft body per mass of the 1:200 drawing, two proud second-wash bodies (vest, left thigh), the shovel in two bodies.", "Ein weicher Körper je Masse der Zeichnung 1:200, zwei vorstehende Zweitlavierungskörper (Weste, linker Oberschenkel), die Schaufel in zwei Körpern."),
       ("1.80 m from sole to helmet at rest, 0.50 m across the arms; shovel 1.21 m.", "1,80 m von der Sohle bis zum Helm in Ruhe, 0,50 m über die Arme; Schaufel 1,21 m."),
       ("Forearm and glove are one body on the forearm bone, boot and toe one body on the foot bone.", "Unterarm und Handschuh sind ein Körper am Unterarmknochen, Stiefel und Zehe ein Körper am Fussknochen."),
       ("Face, graphite, knee pads, neck as a body of its own; the ground strokes.", "Gesicht, Graphit, Knieschoner, Hals als eigener Körper; die Bodenstriche."))
f.says("500", "rep",
       ("A blot that is still a watercolour worker: a skin dot under a paper helmet, an ochre vest wash with one deep drop, unlined blue arm strokes and grey leg strokes with their pencil in the stride, sepia boot touches and the shovel as one sienna line ending in a grey touch.", "Ein Fleck, der noch ein Aquarell-Arbeiter ist: ein Hautpunkt unter einem papierweissen Helm, eine ockerfarbene Westenlavierung mit einem tiefen Tropfen, linienlose blaue Armstriche und graue Beinstriche mit Bleistift im Ausfallschritt, Sepia-Stiefeltupfer und die Schaufel als eine Sienalinie, die in einem grauen Tupfer endet."),
       ("1.74 m tall in the stride, 0.38 m across the vest; two to four placed sections per body.", "1,74 m gross im Ausfallschritt, 0,38 m über die Weste; zwei bis vier gesetzte Schnitte je Körper."),
       ("Head, helmet, vest, legs and the blade carry a pencil contour, arms, boots and shaft none; the limbs stay single strokes on their bones because stride and grip carry them far from the trunk.", "Kopf, Helm, Weste, Beine und das Blatt tragen eine Bleistiftkontur, Arme, Stiefel und Stiel keine; die Glieder bleiben einzelne Striche an ihren Knochen, weil Ausfallschritt und Griff sie weit vom Rumpf tragen."),
       ("Face, graphite, gloves, knee pads, every second wash but the one drop.", "Gesicht, Graphit, Handschuhe, Knieschoner, jede Zweitlavierung ausser dem einen Tropfen."))
f.says("500", "vol",
       ("The few bodies of the 1:500 blot: head, helmet, vest with its proud drop, seat, a stroke per limb segment, a boot touch per foot, shaft and blade.", "Die wenigen Körper des Flecks 1:500: Kopf, Helm, Weste mit vorstehendem Tropfen, Gesäss, ein Strich je Gliedsegment, ein Stiefeltupfer je Fuss, Stiel und Blatt."),
       ("1.80 m from sole to helmet at rest, 0.50 m across the arms; shovel 1.21 m.", "1,80 m von der Sohle bis zum Helm in Ruhe, 0,50 m über die Arme; Schaufel 1,21 m."),
       ("Thigh and shank, upper arm and forearm stay two strokes so knee and elbow bend in the dig.", "Ober- und Unterschenkel, Ober- und Unterarm bleiben zwei Striche, damit Knie und Ellbogen beim Graben beugen."),
       ("Gloves, neck, toe caps as bodies of their own; the ground strokes.", "Handschuhe, Hals, Zehenkappen als eigene Körper; die Bodenstriche."))
f.write()
