"""🏀️ The basketball player in aquarell, drawn and modelled by hand at 1:50, 1:100, 1:200 and 1:500: a tall athlete in a yellow-ochre jersey and ultramarine shorts, bare limbs in pale burnt sienna with a warm second wash, cropped sepia hair under a paper headband, paper high-tops with an alizarin flash and a burnt-sienna ball.

Usage: python3 🧰️aquarell/basketball-player.py (after `<bun> 🧰️aquarell/frames.ts 👤️humans/basketball-player` and `<bun> 🧰️aquarell/pose-b.ts basketball-player`)
"""
import os
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "humans-board.py"), encoding="utf-8").read())

f = Figure("👤️humans/basketball-player")
SKIN, HAIR, NYLON, SHOE, BALL = "skin", "hair", "nylon-clothing", "leather-shoe", "ball-composite"
JERSEY, JERSEY_DEEP, SHORTS, SHORTS_DEEP, FLESH, FLESH_DEEP, SEPIA = "yellow-ochre-pale", "yellow-ochre", "ultramarine-pale", "ultramarine", "burnt-sienna-pale", "burnt-sienna", "sepia"
SIDES = (("l", 1), ("r", -1))
EP = ("elevation", "plan")
TRUNK = [{"bone": "chest", "weight": 0.6}, {"bone": "torso", "weight": 0.4}]

# ── 1:50 ──────────────────────────────────────────────────────────────────────
f.soft("50", "shorts", "pelvis", NYLON, SHORTS, [(-0.12, 0.02, 0, 0.12, 0.176), (0, 0.02, 0, 0.132, 0.184), (0.11, 0.016, 0, 0.126, 0.178)], cap=(0.03, 0.02))
for side, m in SIDES:
    f.soft("50", f"thigh-{side}", f"thigh-{side}", SKIN, FLESH, [(0.3, 0.004, 0, 0.085, 0.08), (0.42, 0.004, 0, 0.072, 0.066), (0.5, 0.002, 0, 0.062, 0.058)], cap=(0.02, 0.02))
    f.soft("50", f"shorts-leg-{side}", f"thigh-{side}", NYLON, SHORTS, [(-0.02, 0.002, 0.008 * m, 0.112, 0.098), (0.15, 0.002, 0.008 * m, 0.114, 0.102), (0.33, 0, 0.006 * m, 0.11, 0.1), (0.39, 0, 0.004 * m, 0.104, 0.096)], cap=(0.02, 0.006))
    f.soft("50", f"shorts-shade-{side}", f"thigh-{side}", NYLON, SHORTS_DEEP, [(0.03, 0.05, 0.03, 0.03, 0.03), (0.15, 0.058, 0.034, 0.058, 0.05), (0.3, 0.056, 0.03, 0.05, 0.044), (0.38, 0.05, 0.024, 0.03, 0.028)], role="texture", on=f"shorts-leg-{side}")
    f.soft("50", f"shank-{side}", f"shank-{side}", SKIN, FLESH, [(-0.02, -0.006, 0, 0.064, 0.06), (0.13, -0.014, 0, 0.07, 0.064), (0.32, -0.008, 0, 0.05, 0.046), (0.44, -0.002, 0, 0.042, 0.04)], cap=(0.02, 0.01))
    f.soft("50", f"shank-shade-{side}", f"shank-{side}", SKIN, FLESH_DEEP, [(0.02, 0.026, 0.016, 0.016, 0.015), (0.13, 0.03, 0.018, 0.038, 0.032), (0.29, 0.024, 0.014, 0.026, 0.024), (0.42, 0.016, 0.01, 0.014, 0.013)], role="texture")
    f.soft("50", f"shoe-{side}", f"foot-{side}", SHOE, "paper", [(-0.075, -0.05, 0, 0.04, 0.05), (0, -0.04, 0, 0.05, 0.055), (0.08, -0.052, 0, 0.038, 0.057), (0.15, -0.06, 0, 0.03, 0.056)], cap=(0.012, 0.006))
    f.soft("50", f"shoe-flash-{side}", f"foot-{side}", SHOE, "alizarin", [(-0.05, -0.04, 0.03 * m, 0.02, 0.026), (0.02, -0.036, 0.034 * m, 0.03, 0.026), (0.1, -0.05, 0.036 * m, 0.016, 0.024)], role="texture")
    f.soft("50", f"sole-{side}", f"foot-{side}", SHOE, "neutral-tint-pale", [(-0.078, -0.078, 0, 0.012, 0.05), (0.03, -0.079, 0, 0.011, 0.057), (0.15, -0.079, 0, 0.011, 0.056)], role="texture", cap=(0.008, 0.002))
    f.soft("50", f"toe-{side}", f"toe-{side}", SHOE, "paper", [(-0.02, 0.03, 0, 0.03, 0.056), (0.05, 0.027, 0, 0.027, 0.054), (0.09, 0.022, 0, 0.02, 0.046)], cap=(0.004, 0.012))
    f.soft("50", f"sleeve-{side}", f"upper-arm-{side}", NYLON, JERSEY, [(-0.02, 0.004, 0, 0.062, 0.062), (0.05, 0.004, 0, 0.064, 0.062), (0.12, 0.004, 0, 0.06, 0.058)], cap=(0.03, 0.004))
    f.soft("50", f"upper-arm-{side}", f"upper-arm-{side}", SKIN, FLESH, [(0.08, 0.006, 0, 0.058, 0.055), (0.2, 0.006, 0, 0.056, 0.05), (0.35, 0.004, 0, 0.046, 0.044)], cap=(0.01, 0.02), on=f"sleeve-{side}", role="body", lift=None)
    f.soft("50", f"upper-arm-shade-{side}", f"upper-arm-{side}", SKIN, FLESH_DEEP, [(0.14, 0.03, 0.016, 0.014, 0.014), (0.22, 0.034, 0.018, 0.028, 0.024), (0.33, 0.024, 0.012, 0.014, 0.014)], role="texture", on=f"sleeve-{side}")
    f.soft("50", f"forearm-{side}", f"forearm-{side}", SKIN, FLESH, [(0, 0.004, 0, 0.048, 0.046), (0.1, 0.006, 0, 0.05, 0.046), (0.22, 0.002, 0, 0.038, 0.036), (0.292, 0, 0, 0.032, 0.03)], cap=(0.02, 0.008))
    f.soft("50", f"forearm-shade-{side}", f"forearm-{side}", SKIN, FLESH_DEEP, [(0.02, 0.026, 0.014, 0.012, 0.012), (0.1, 0.03, 0.016, 0.026, 0.022), (0.24, 0.02, 0.01, 0.012, 0.012)], role="texture")
    f.soft("50", f"hand-{side}", f"hand-{side}", SKIN, FLESH, [(0, 0, 0, 0.03, 0.024), (0.06, 0, 0, 0.044, 0.024), (0.115, -0.004, 0, 0.04, 0.022), (0.15, -0.01, 0, 0.026, 0.018)], cap=(0.005, 0.014))
f.soft("50", "jersey-waist", "torso", NYLON, JERSEY, [(-0.045, -0.045, 0, 0.128, 0.178), (0.06, -0.05, 0, 0.136, 0.176), (0.2, -0.05, 0, 0.136, 0.18)], cap=(0.012, 0.02))
f.soft("50", "jersey", "chest", NYLON, JERSEY, [(-0.02, -0.05, 0, 0.135, 0.176), (0.1, -0.052, 0, 0.142, 0.19), (0.22, -0.05, 0, 0.14, 0.2), (0.29, -0.04, 0, 0.118, 0.196), (0.335, -0.03, 0, 0.085, 0.15)], cap=(0.02, 0.02))
f.soft("50", "jersey-shade", "chest", NYLON, JERSEY_DEEP, [(0.0, -0.1, 0.07, 0.05, 0.06), (0.1, -0.106, 0.078, 0.076, 0.094), (0.22, -0.1, 0.082, 0.07, 0.092), (0.3, -0.08, 0.07, 0.036, 0.05)], role="texture")
f.soft("50", "jersey-waist-shade", "torso", NYLON, JERSEY_DEEP, [(-0.03, -0.094, 0.07, 0.044, 0.05), (0.07, -0.1, 0.076, 0.07, 0.084), (0.19, -0.1, 0.072, 0.05, 0.06)], role="texture")
f.pencil("50", "jersey-number", "chest", NYLON, [(0.23, -0.19, -0.034), (0.16, -0.2, -0.03), (0.08, -0.199, -0.034)], on="jersey")
f.soft("50", "neck", "neck", SKIN, FLESH, [(-0.02, 0, 0, 0.06, 0.06), (0.1, 0, 0, 0.055, 0.054)], cap=(0.01, 0.008))
f.soft("50", "head", "head", SKIN, FLESH, [(-0.085, -0.03, 0, 0.05, 0.046), (-0.04, -0.026, 0, 0.082, 0.066), (0.02, -0.022, 0, 0.1, 0.08), (0.08, -0.02, 0, 0.104, 0.083), (0.13, -0.018, 0, 0.094, 0.078), (0.158, -0.016, 0, 0.064, 0.058)], cap=(0.02, 0.012))
f.soft("50", "hair", "head", HAIR, SEPIA, [(0.06, 0.012, 0, 0.082, 0.082), (0.11, 0.0, 0, 0.098, 0.085), (0.15, -0.01, 0, 0.086, 0.075), (0.168, -0.014, 0, 0.05, 0.05)], cap=(0.02, 0.014), views=EP)
f.soft("50", "hair-front", "head", HAIR, SEPIA, [(0.112, -0.016, 0, 0.1, 0.085), (0.15, -0.014, 0, 0.086, 0.075), (0.168, -0.014, 0, 0.05, 0.05)], cap=(0.01, 0.014), views=("front",), d3=False)
f.soft("50", "headband", "head", NYLON, "paper", [(0.092, -0.018, 0, 0.107, 0.088), (0.124, -0.018, 0, 0.105, 0.087)], cap=(0.004, 0.004), lift={"elevation": 0.01, "front": 0.01}, views=("elevation", "front"))
f.blob("50", "nose", "head", SKIN, FLESH, (0.012, -0.12, 0), (0.024, 0.02, 0.014), on="head")
for side, m in SIDES:
    f.blob("50", f"eye-{side}", "head", SKIN, SEPIA, (0.046, -0.114, 0.033 * m), (0.008, 0.008, 0.009), role="texture", on="head")
f.pencil("50", "mouth", "head", SKIN, [(-0.04, -0.106, -0.016), (-0.043, -0.108, 0.0), (-0.04, -0.106, 0.016)], on="head")
f.blob("50", "ball", "ball", BALL, FLESH, (0, 0, 0), (0.118, 0.118, 0.118))
f.blob("50", "ball-shade", "ball", BALL, FLESH_DEEP, (0.022, -0.03, 0.02), (0.088, 0.084, 0.088), role="texture")
f.pencil("50", "ball-seam-side", "ball", BALL, [(-0.1, 0.02, -0.065), (-0.04, 0.03, -0.112), (0.04, 0.03, -0.112), (0.1, 0.02, -0.065)], r=0.0025)
f.pencil("50", "ball-seam-front", "ball", BALL, [(0.065, 0.02, -0.1), (0.112, 0.03, -0.04), (0.112, 0.03, 0.04), (0.065, 0.02, 0.1)], r=0.0025)
f.pencil("50", "ball-seam-top", "ball", BALL, [(-0.06, 0.103, -0.03), (0.0, 0.121, 0.0), (0.06, 0.103, 0.03)], r=0.0025)

# ── 1:100 ─────────────────────────────────────────────────────────────────────
f.soft("100", "shorts", "pelvis", NYLON, SHORTS, [(-0.12, 0.02, 0, 0.12, 0.176), (0, 0.02, 0, 0.132, 0.184), (0.11, 0.016, 0, 0.126, 0.178)], cap=(0.03, 0.02))
for side, m in SIDES:
    f.soft("100", f"thigh-{side}", f"thigh-{side}", SKIN, FLESH, [(0.3, 0.004, 0, 0.085, 0.08), (0.5, 0.002, 0, 0.062, 0.058)], cap=(0.02, 0.02))
    f.soft("100", f"shorts-leg-{side}", f"thigh-{side}", NYLON, SHORTS, [(-0.02, 0.002, 0.008 * m, 0.112, 0.098), (0.2, 0.002, 0.008 * m, 0.114, 0.102), (0.39, 0, 0.004 * m, 0.104, 0.096)], cap=(0.02, 0.006))
    f.soft("100", f"shank-{side}", f"shank-{side}", SKIN, FLESH, [(-0.02, -0.006, 0, 0.064, 0.06), (0.14, -0.014, 0, 0.07, 0.064), (0.44, -0.002, 0, 0.042, 0.04)], cap=(0.02, 0.01))
    f.soft("100", f"shank-shade-{side}", f"shank-{side}", SKIN, FLESH_DEEP, [(0.03, 0.028, 0.016, 0.018, 0.017), (0.15, 0.034, 0.018, 0.04, 0.034), (0.4, 0.02, 0.01, 0.016, 0.015)], role="texture")
    f.soft("100", f"shoe-{side}", f"foot-{side}", SHOE, "paper", [(-0.075, -0.05, 0, 0.04, 0.05), (0.02, -0.042, 0, 0.048, 0.056), (0.15, -0.06, 0, 0.03, 0.056)], cap=(0.012, 0.006))
    f.soft("100", f"shoe-flash-{side}", f"foot-{side}", SHOE, "alizarin", [(-0.05, -0.04, 0.03 * m, 0.024, 0.03), (0.03, -0.038, 0.034 * m, 0.034, 0.03), (0.1, -0.05, 0.036 * m, 0.02, 0.028)], role="texture")
    f.soft("100", f"toe-{side}", f"toe-{side}", SHOE, "paper", [(-0.02, 0.03, 0, 0.03, 0.056), (0.09, 0.024, 0, 0.022, 0.048)], cap=(0.004, 0.012))
    f.soft("100", f"sleeve-{side}", f"upper-arm-{side}", NYLON, JERSEY, [(-0.02, 0.004, 0, 0.062, 0.062), (0.12, 0.004, 0, 0.06, 0.058)], cap=(0.03, 0.004))
    f.soft("100", f"upper-arm-{side}", f"upper-arm-{side}", SKIN, FLESH, [(0.08, 0.006, 0, 0.058, 0.055), (0.2, 0.006, 0, 0.056, 0.05), (0.35, 0.004, 0, 0.046, 0.044)], cap=(0.01, 0.02), on=f"sleeve-{side}")
    f.soft("100", f"forearm-{side}", f"forearm-{side}", SKIN, FLESH, [(0, 0.004, 0, 0.048, 0.046), (0.1, 0.006, 0, 0.05, 0.046), (0.292, 0, 0, 0.032, 0.03)], cap=(0.02, 0.008))
    f.soft("100", f"hand-{side}", f"hand-{side}", SKIN, FLESH, [(0, 0, 0, 0.032, 0.026), (0.08, 0, 0, 0.044, 0.026), (0.15, -0.01, 0, 0.028, 0.02)], cap=(0.005, 0.014))
f.soft("100", "shorts-shade", "thigh-l", NYLON, SHORTS_DEEP, [(0.03, 0.052, 0.03, 0.034, 0.034), (0.18, 0.06, 0.034, 0.06, 0.054), (0.37, 0.052, 0.026, 0.034, 0.032)], role="texture", on="shorts-leg-l")
f.soft("100", "jersey-waist", "torso", NYLON, JERSEY, [(-0.045, -0.045, 0, 0.128, 0.178), (0.2, -0.05, 0, 0.136, 0.18)], cap=(0.012, 0.02))
f.soft("100", "jersey", "chest", NYLON, JERSEY, [(-0.02, -0.05, 0, 0.135, 0.176), (0.14, -0.052, 0, 0.142, 0.194), (0.28, -0.042, 0, 0.122, 0.198), (0.335, -0.03, 0, 0.085, 0.15)], cap=(0.02, 0.02))
f.soft("100", "jersey-shade", "chest", NYLON, JERSEY_DEEP, [(-0.01, -0.1, 0.07, 0.054, 0.066), (0.14, -0.108, 0.08, 0.078, 0.096), (0.3, -0.082, 0.07, 0.04, 0.054)], role="texture")
f.soft("100", "neck", "neck", SKIN, FLESH, [(-0.02, 0, 0, 0.06, 0.06), (0.1, 0, 0, 0.055, 0.054)], cap=(0.01, 0.008))
f.soft("100", "head", "head", SKIN, FLESH, [(-0.085, -0.03, 0, 0.05, 0.046), (-0.02, -0.024, 0, 0.09, 0.072), (0.08, -0.02, 0, 0.104, 0.083), (0.158, -0.016, 0, 0.064, 0.058)], cap=(0.02, 0.012))
f.soft("100", "hair", "head", HAIR, SEPIA, [(0.06, 0.012, 0, 0.082, 0.082), (0.12, -0.002, 0, 0.098, 0.085), (0.168, -0.014, 0, 0.05, 0.05)], cap=(0.02, 0.014), views=EP)
f.soft("100", "hair-front", "head", HAIR, SEPIA, [(0.112, -0.016, 0, 0.1, 0.085), (0.168, -0.014, 0, 0.05, 0.05)], cap=(0.01, 0.014), views=("front",), d3=False)
f.soft("100", "headband", "head", NYLON, "paper", [(0.09, -0.018, 0, 0.107, 0.088), (0.128, -0.018, 0, 0.105, 0.087)], cap=(0.004, 0.004), lift={"elevation": 0.01, "front": 0.01}, views=("elevation", "front"))
for side, m in SIDES:
    f.blob("100", f"eye-{side}", "head", SKIN, SEPIA, (0.046, -0.112, 0.033 * m), (0.009, 0.009, 0.01), role="texture", on="head")
f.blob("100", "ball", "ball", BALL, FLESH, (0, 0, 0), (0.118, 0.118, 0.118))
f.blob("100", "ball-shade", "ball", BALL, FLESH_DEEP, (0.022, -0.03, 0.02), (0.09, 0.086, 0.09), role="texture")
f.pencil("100", "ball-seam-side", "ball", BALL, [(-0.1, 0.02, -0.065), (0.0, 0.034, -0.116), (0.1, 0.02, -0.065)], r=0.0025)
f.pencil("100", "ball-seam-front", "ball", BALL, [(0.065, 0.02, -0.1), (0.116, 0.034, 0.0), (0.065, 0.02, 0.1)], r=0.0025)

# ── 1:200 ─────────────────────────────────────────────────────────────────────
f.soft("200", "shorts", "pelvis", NYLON, SHORTS, [(-0.12, 0.02, 0, 0.122, 0.178), (0.11, 0.016, 0, 0.128, 0.18)], cap=(0.03, 0.02))
for side, m in SIDES:
    f.soft("200", f"thigh-{side}", f"thigh-{side}", NYLON, SHORTS, [(-0.02, 0.002, 0.008 * m, 0.112, 0.098), (0.36, 0, 0.004 * m, 0.1, 0.092), (0.5, 0.002, 0, 0.064, 0.06)], cap=(0.02, 0.02))
    f.soft("200", f"shank-{side}", f"shank-{side}", SKIN, FLESH, [(-0.02, -0.008, 0, 0.066, 0.062), (0.44, -0.002, 0, 0.044, 0.042)], cap=(0.02, 0.01))
    f.soft("200", f"shoe-{side}", f"foot-{side}", SHOE, "paper", [(-0.07, -0.046, 0, 0.044, 0.052), (0.1, -0.054, 0, 0.036, 0.057), (0.23, -0.066, 0, 0.024, 0.05)], cap=(0.012, 0.012))
    f.soft("200", f"upper-arm-{side}", f"upper-arm-{side}", SKIN, FLESH, [(-0.02, 0.004, 0, 0.062, 0.06), (0.35, 0.004, 0, 0.048, 0.046)], cap=(0.03, 0.02))
    f.soft("200", f"forearm-{side}", f"forearm-{side}", SKIN, FLESH, [(0, 0.004, 0, 0.05, 0.047), (0.29, 0, 0, 0.036, 0.034), (0.42, -0.006, 0, 0.032, 0.026)], cap=(0.02, 0.014))
f.soft("200", "leg-shade", "thigh-l", NYLON, SHORTS_DEEP, [(0.04, 0.056, 0.03, 0.04, 0.04), (0.2, 0.064, 0.034, 0.06, 0.056), (0.36, 0.054, 0.026, 0.038, 0.036)], role="texture", on="thigh-l")
f.soft("200", "jersey", "chest", NYLON, JERSEY, [(-0.26, -0.05, 0, 0.13, 0.178), (0.0, -0.05, 0, 0.138, 0.18), (0.24, -0.048, 0, 0.138, 0.2), (0.335, -0.03, 0, 0.085, 0.15)], cap=(0.012, 0.02), weights=TRUNK)
f.soft("200", "jersey-shade", "chest", NYLON, JERSEY_DEEP, [(-0.22, -0.1, 0.072, 0.05, 0.06), (0.04, -0.108, 0.08, 0.076, 0.094), (0.28, -0.09, 0.074, 0.044, 0.06)], role="texture", weights=TRUNK)
f.soft("200", "head", "head", SKIN, FLESH, [(-0.1, -0.02, 0, 0.056, 0.054), (0.04, -0.022, 0, 0.104, 0.082), (0.155, -0.016, 0, 0.068, 0.062)], cap=(0.02, 0.014))
f.soft("200", "hair", "head", HAIR, SEPIA, [(0.07, 0.01, 0, 0.086, 0.083), (0.13, -0.004, 0, 0.096, 0.083), (0.168, -0.014, 0, 0.052, 0.052)], role="texture", cap=(0.02, 0.014), views=EP)
f.soft("200", "hair-front", "head", HAIR, SEPIA, [(0.125, -0.016, 0, 0.098, 0.084), (0.168, -0.014, 0, 0.052, 0.052)], role="texture", cap=(0.01, 0.014), views=("front",), d3=False)
f.soft("200", "headband", "head", NYLON, "paper", [(0.085, -0.018, 0, 0.108, 0.089), (0.135, -0.018, 0, 0.106, 0.088)], role="texture", cap=(0.004, 0.004), lift={"elevation": 0.01, "front": 0.01}, views=("elevation", "front"))
f.blob("200", "ball", "ball", BALL, FLESH, (0, 0, 0), (0.118, 0.118, 0.118))
f.blob("200", "ball-shade", "ball", BALL, FLESH_DEEP, (0.024, -0.034, 0.022), (0.092, 0.088, 0.092), role="texture")

# ── 1:500 ─────────────────────────────────────────────────────────────────────
f.soft("500", "shorts", "pelvis", NYLON, SHORTS, [(-0.12, 0.02, 0, 0.122, 0.18), (0.11, 0.016, 0, 0.128, 0.18)], cap=(0.03, 0.02))
for side, m in SIDES:
    f.soft("500", f"thigh-{side}", f"thigh-{side}", NYLON, SHORTS, [(-0.02, 0.002, 0.008 * m, 0.112, 0.1), (0.5, 0.002, 0, 0.074, 0.07)], cap=(0.02, 0.02))
    f.soft("500", f"shank-{side}", f"shank-{side}", SKIN, FLESH, [(-0.02, -0.008, 0, 0.068, 0.064), (0.44, -0.002, 0, 0.05, 0.048)], cap=(0.02, 0.01))
    f.soft("500", f"shoe-{side}", f"foot-{side}", SHOE, "neutral-tint-pale", [(-0.07, -0.046, 0, 0.044, 0.054), (0.23, -0.064, 0, 0.026, 0.052)], role="texture", cap=(0.012, 0.012))
    f.soft("500", f"upper-arm-{side}", f"upper-arm-{side}", SKIN, FLESH, [(-0.02, 0.004, 0, 0.062, 0.06), (0.35, 0.004, 0, 0.05, 0.048)], role="texture", cap=(0.03, 0.02))
    f.soft("500", f"forearm-{side}", f"forearm-{side}", SKIN, FLESH, [(0, 0.004, 0, 0.05, 0.048), (0.42, -0.004, 0, 0.036, 0.032)], role="texture", cap=(0.02, 0.014))
f.soft("500", "drop", "thigh-l", NYLON, SHORTS_DEEP, [(0.02, 0.06, 0.03, 0.05, 0.05), (0.2, 0.068, 0.034, 0.066, 0.062), (0.4, 0.056, 0.026, 0.044, 0.042)], role="texture", on="thigh-l")
f.soft("500", "jersey", "chest", NYLON, JERSEY, [(-0.26, -0.05, 0, 0.13, 0.18), (0.0, -0.05, 0, 0.138, 0.184), (0.26, -0.046, 0, 0.134, 0.204), (0.335, -0.03, 0, 0.085, 0.15)], cap=(0.012, 0.02), weights=TRUNK)
f.soft("500", "head", "head", SKIN, FLESH, [(-0.1, -0.02, 0, 0.058, 0.056), (0.04, -0.022, 0, 0.104, 0.084), (0.155, -0.016, 0, 0.07, 0.064)], cap=(0.02, 0.014))
f.soft("500", "hair", "head", HAIR, SEPIA, [(0.08, 0.008, 0, 0.09, 0.084), (0.14, -0.006, 0, 0.094, 0.082), (0.168, -0.014, 0, 0.056, 0.056)], role="texture", cap=(0.02, 0.014), views=EP)
f.soft("500", "hair-front", "head", HAIR, SEPIA, [(0.115, -0.016, 0, 0.1, 0.085), (0.168, -0.014, 0, 0.056, 0.056)], role="texture", cap=(0.01, 0.014), views=("front",), d3=False)
f.blob("500", "ball", "ball", BALL, FLESH_DEEP, (0, 0, 0), (0.118, 0.118, 0.118))

# ── the ultramarine stroke on the court ───────────────────────────────────────
f.ground("50", "court", [(-0.3, 0.004), (-0.05, 0.012), (0.28, 0.007), (0.52, -0.004), (0.3, -0.02), (0.0, -0.025), (-0.28, -0.012)], [(-0.52, 0.004), (-0.1, 0.012), (0.3, 0.006), (0.42, -0.004), (0.2, -0.021), (-0.2, -0.025), (-0.5, -0.012)], [(-0.15, -0.3), (0.15, -0.42), (0.45, -0.36), (0.56, -0.12), (0.46, 0.0), (0.36, -0.16), (0.1, -0.26)])
f.ground("100", "court", [(-0.3, 0.004), (0.1, 0.013), (0.52, -0.004), (0.28, -0.022), (-0.02, -0.025), (-0.28, -0.012)], [(-0.52, 0.004), (0.0, 0.013), (0.42, -0.004), (0.16, -0.023), (-0.24, -0.025), (-0.5, -0.012)], [(-0.15, -0.3), (0.18, -0.43), (0.54, -0.26), (0.46, 0.0), (0.34, -0.17), (0.08, -0.26)])
f.ground("200", "court", [(-0.3, 0.004), (0.1, 0.016), (0.54, -0.004), (0.18, -0.03), (-0.28, -0.016)], [(-0.54, 0.004), (0.0, 0.016), (0.44, -0.004), (0.0, -0.03), (-0.5, -0.016)], [(-0.15, -0.3), (0.2, -0.44), (0.56, -0.22), (0.44, 0.0), (0.2, -0.22)])
f.ground("500", "court", [(-0.32, 0.0), (0.1, 0.024), (0.56, 0.0), (0.1, -0.044)], [(-0.56, 0.0), (-0.04, 0.024), (0.46, 0.0), (-0.04, -0.044)], [(-0.15, -0.3), (0.24, -0.46), (0.58, -0.2), (0.22, -0.16)])

f.notes = ("Drawn and modelled by hand for the aquarell style on the rig of the basketball player, every scale on its own; the realistic asset was only read for the body height, the widths, the joint positions and the size and place of the ball.", "Von Hand für den Aquarell-Stil auf dem Rig des Basketballspielers gezeichnet und modelliert, jeder Massstab für sich; das realistische Asset wurde nur für Körperhöhe, Breiten, Gelenklagen sowie Grösse und Lage des Balls gelesen.")
f.says("50", "rep",
       ("A loosely washed athlete in the dribble: a yellow-ochre jersey and ultramarine shorts, each a pale first wash inside the pencil with a spindle of full pigment on the shadow side; bare arms and legs in pale burnt sienna with a warm second wash down the front of forearm, upper arm and shank; cropped sepia hair under a reserved paper headband; paper high-tops with an alizarin flash; the ball a pale sienna disc with a full burnt-sienna crescent and three graphite seams.", "Ein locker lavierter Athlet im Dribbling: ockergelbes Trikot und ultramarine Shorts, je eine helle Erstlavierung im Bleistift mit einer Spindel vollen Pigments auf der Schattenseite; nackte Arme und Beine in heller gebrannter Siena mit warmer Zweitlavierung vorn an Unterarm, Oberarm und Unterschenkel; kurz geschorenes Sepia-Haar unter einem ausgesparten papierweissen Stirnband; papierweisse Basketballschuhe mit Alizarin-Akzent; der Ball eine hellsienafarbene Scheibe mit einer Sichel voller gebrannter Siena und drei Graphitnähten."),
       ("Height 1.85 m standing (about 1.85 m in the crouch of the dribble with the head up), shoulders 0.50 m across the arms, ball 0.24 m; realistic head ratio of about 1:7.5, long limbs. Joints sit on the bones, so dribble, bounce and jump shot keep the anatomy.", "Höhe 1,85 m im Stand, Schultern 0,50 m über die Arme, Ball 0,24 m; realistisches Kopfverhältnis von etwa 1:7,5, lange Glieder. Die Gelenke liegen auf den Knochen, so dass Dribbling, Aufprall und Sprungwurf die Anatomie behalten."),
       ("Every limb segment is one soft body, the same in the three views; the hand is a mitten; the jersey is a chest body and a waist body, the shorts a seat and two wide legs; the shoe is a high-top on the foot bone and a cap on the toe bone; number, mouth and seams are graphite strokes; the face is two sepia dots and a nose.", "Jedes Gliedsegment ist ein weicher Körper, derselbe in den drei Ansichten; die Hand ist ein Fäustling; das Trikot ist ein Brust- und ein Taillenkörper, die Shorts ein Gesäss und zwei weite Beine; der Schuh ist ein hoher Schaft am Fussknochen und eine Kappe am Zehenknochen; Nummer, Mund und Nähte sind Graphitstriche; das Gesicht besteht aus zwei Sepia-Punkten und einer Nase."),
       ("Fingers and thumbs, ears, brows, kneecaps, socks, collar and hem ribs, laces, the stripes of jersey and shorts.", "Finger und Daumen, Ohren, Brauen, Kniescheiben, Socken, Kragen- und Saumbündchen, Schnürsenkel, die Streifen von Trikot und Shorts."))
f.says("50", "vol",
       ("The body of the drawing: one loaded brush stroke per limb segment in the pale first wash, the spindles of full pigment as bodies of their own that swell out of the front of jersey, shorts, arms and shanks, the ball a sphere with a proud darker cap and seams as thin strands.", "Der Körper der Zeichnung: ein Strich mit vollem Pinsel je Gliedsegment in der hellen Erstlavierung, die Spindeln vollen Pigments als eigene Körper, die vorn aus Trikot, Shorts, Armen und Unterschenkeln quellen, der Ball eine Kugel mit vorstehender dunklerer Kappe und Nähten als dünnen Strängen."),
       ("1.99 m from sole to crown at rest, 0.50 m across the arms, 0.31 m deep; ball 0.24 m.", "1,99 m von der Sohle bis zum Scheitel in Ruhe, 0,50 m über die Arme, 0,31 m tief; Ball 0,24 m."),
       ("Each limb segment is one body; the hand is a mitten on the hand bone; shoe and toe cap ride on foot and toe bone with a grey sole; the headband is a paper ring round the head.", "Jedes Gliedsegment ist ein Körper; die Hand ist ein Fäustling am Handknochen; Schuh und Zehenkappe sitzen an Fuss- und Zehenknochen mit grauer Sohle; das Stirnband ist ein Papierring um den Kopf."),
       ("Fingers, ears, skeleton, socks, seams of the clothes; the ground stroke of the drawing (paint on the paper).", "Finger, Ohren, Skelett, Socken, Kleidernähte; der Bodenstrich der Zeichnung (Farbe auf dem Papier)."))
f.says("100", "rep",
       ("The same athlete with a bigger brush: jersey, shorts, bare limbs, paper shoes with the alizarin flash, hair under the headband, one spindle of full pigment on the jersey, the left leg of the shorts and each shank, the ball with its crescent and two seams.", "Derselbe Athlet mit grösserem Pinsel: Trikot, Shorts, nackte Glieder, papierweisse Schuhe mit Alizarin-Akzent, Haar unter dem Stirnband, je eine Spindel vollen Pigments auf dem Trikot, dem linken Shortsbein und jedem Unterschenkel, der Ball mit Sichel und zwei Nähten."),
       ("As at 1:50; the bodies are laid through two to four placed sections.", "Wie bei 1:50; die Körper sind durch zwei bis vier gesetzte Schnitte gelegt."),
       ("Sole merged into the shoe; the face is two sepia dots; two graphite strokes remain, both on the ball.", "Sohle im Schuh aufgegangen; das Gesicht besteht aus zwei Sepia-Punkten; zwei Graphitstriche bleiben, beide am Ball."),
       ("Nose, mouth, number, the shades of arms, waist and right shorts leg, the third seam.", "Nase, Mund, Nummer, die Schatten von Armen, Taille und rechtem Shortsbein, die dritte Naht."))
f.says("100", "vol",
       ("The bodies of the 1:100 drawing: one soft body per form, proud spindles on jersey, left shorts leg and shanks, eyes as two sepia drops, the ball with its cap and two seam strands.", "Die Körper der Zeichnung 1:100: ein weicher Körper je Form, vorstehende Spindeln auf Trikot, linkem Shortsbein und Unterschenkeln, die Augen als zwei Sepia-Tropfen, der Ball mit Kappe und zwei Nahtsträngen."),
       ("1.99 m from sole to crown at rest, 0.50 m across the arms; ball 0.24 m.", "1,99 m von der Sohle bis zum Scheitel in Ruhe, 0,50 m über die Arme; Ball 0,24 m."),
       ("Shoe and sole are one body; sleeve and upper arm stay two bodies on the upper-arm bone.", "Schuh und Sohle sind ein Körper; Ärmel und Oberarm bleiben zwei Körper am Oberarmknochen."),
       ("Nose, mouth, number, the smaller shades; the ground stroke.", "Nase, Mund, Nummer, die kleineren Schatten; der Bodenstrich."))
f.says("200", "rep",
       ("A few wet touches: head with a sepia touch and the paper band, one ochre jersey wash with a loose second wash down its left, ultramarine thighs with one deep touch, sienna shanks and arms, paper shoes, the ball with its crescent.", "Wenige nasse Tupfer: Kopf mit Sepia-Tupfer und Papierband, eine ockerfarbene Trikotlavierung mit lockerer Zweitlavierung links daran hinunter, ultramarine Oberschenkel mit einem tiefen Tupfer, sienafarbene Unterschenkel und Arme, papierweisse Schuhe, der Ball mit Sichel."),
       ("1.85 m tall, 0.50 m across the arms; every body through two to four placed sections.", "1,85 m gross, 0,50 m über die Arme; jeder Körper durch zwei bis vier gesetzte Schnitte."),
       ("Chest and waist are one jersey wash skinned to both, the thigh is the shorts leg down to the knee, the hand is the end of the forearm stroke, shoe and toe cap are one touch on the foot bone, the neck is the end of the head.", "Brust und Taille sind eine an beide gebundene Trikotlavierung, der Oberschenkel ist das Shortsbein bis zum Knie, die Hand ist das Ende des Unterarmstrichs, Schuh und Zehenkappe sind ein Tupfer am Fussknochen, der Hals ist das Ende des Kopfes."),
       ("The face, every graphite stroke, sleeves, the alizarin flash, the shades of the limbs.", "Das Gesicht, jeder Graphitstrich, Ärmel, der Alizarin-Akzent, die Schatten der Glieder."))
f.says("200", "vol",
       ("One soft body per mass of the 1:200 drawing, two proud second-wash bodies (jersey, left thigh) and the darker cap of the ball.", "Ein weicher Körper je Masse der Zeichnung 1:200, zwei vorstehende Zweitlavierungskörper (Trikot, linker Oberschenkel) und die dunklere Kappe des Balls."),
       ("1.99 m from sole to crown at rest, 0.50 m across the arms; ball 0.24 m.", "1,99 m von der Sohle bis zum Scheitel in Ruhe, 0,50 m über die Arme; Ball 0,24 m."),
       ("Forearm and hand are one body on the forearm bone, shoe and toe one body on the foot bone, the jersey one body skinned to chest and torso.", "Unterarm und Hand sind ein Körper am Unterarmknochen, Schuh und Zehe ein Körper am Fussknochen, das Trikot ein an Brust und Torso gebundener Körper."),
       ("Face, graphite, sleeves, neck as a body of its own; the ground stroke.", "Gesicht, Graphit, Ärmel, Hals als eigener Körper; der Bodenstrich."))
f.says("500", "rep",
       ("A blot that is still a watercolour dribbler: a skin dot with a sepia touch, an ochre jersey wash, ultramarine shorts and thighs with one deep drop on the left thigh, sienna strokes for shanks and unlined ones for the arms and a full burnt-sienna dot for the ball beside him.", "Ein Fleck, der noch ein Aquarell-Dribbler ist: ein Hautpunkt mit Sepia-Tupfer, eine ockerfarbene Trikotlavierung, ultramarine Shorts und Oberschenkel mit einem tiefen Tropfen am linken Oberschenkel, Sienastriche für die Unterschenkel und linienlose für die Arme und ein Punkt voller gebrannter Siena für den Ball neben ihm."),
       ("1.85 m tall, 0.40 m across the jersey wash; two to four placed sections per body.", "1,85 m gross, 0,40 m über die Trikotlavierung; zwei bis vier gesetzte Schnitte je Körper."),
       ("Head, jersey, shorts, legs and ball carry a pencil contour, arms and shoes none; the limbs stay single strokes on their bones because the dribble spreads them far from the trunk; forearm and hand, shoe and toe are one stroke each.", "Kopf, Trikot, Shorts, Beine und Ball tragen eine Bleistiftkontur, Arme und Schuhe keine; die Glieder bleiben einzelne Striche an ihren Knochen, weil das Dribbling sie weit vom Rumpf spreizt; Unterarm und Hand, Schuh und Zehe sind je ein Strich."),
       ("Face, headband, graphite, every second wash but the one drop, the crescent of the ball.", "Gesicht, Stirnband, Graphit, jede Zweitlavierung ausser dem einen Tropfen, die Sichel des Balls."))
f.says("500", "vol",
       ("The few bodies of the 1:500 blot: head with hair touch, jersey, shorts, a stroke per limb segment, a shoe touch per foot, the proud drop on the left thigh and the ball.", "Die wenigen Körper des Flecks 1:500: Kopf mit Haartupfer, Trikot, Shorts, ein Strich je Gliedsegment, ein Schuhtupfer je Fuss, der vorstehende Tropfen am linken Oberschenkel und der Ball."),
       ("1.99 m from sole to crown at rest, 0.50 m across the arms; ball 0.24 m.", "1,99 m von der Sohle bis zum Scheitel in Ruhe, 0,50 m über die Arme; Ball 0,24 m."),
       ("Thigh and shank, upper arm and forearm stay two strokes so knee and elbow bend in the dribble.", "Ober- und Unterschenkel, Ober- und Unterarm bleiben zwei Striche, damit Knie und Ellbogen im Dribbling beugen."),
       ("Hands, neck, headband as bodies of their own; the ground stroke.", "Hände, Hals, Stirnband als eigene Körper; der Bodenstrich."))
f.write()
