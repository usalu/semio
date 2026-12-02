"""👶 Retro parent with a stroller: every number set by hand per scale (parent in world rest metres: x ahead, y up from the hip axis, z left, ground at y = -0.9247; turned limbs in the frame of their bone).

The stroller hangs at rest from the right hand, tipped 30 degrees nose-down; its numbers are set in its own upright frame (a ahead, b up from the handle, ground at b = -1.0,
rear axle at a = 0.28, front axle at a = 0.80) and `S` lays them into the rest position. The child rides in the same frame.
Run: python3 parent-with-stroller.py [50 100 200 500]
"""
import sys

from retro_a_fig import Fig, arc, decisions, taper, turn

SLUG, FOLDER = "parent-with-stroller", "👤️humans/parent-with-stroller"
E, F, P = "elevation", "front", "plan"
NOTES = {"en": "Drawn as a mid-century pram advertisement: a burnt-orange swing jacket cut as a wedge with mustard sleeves, a teal scarf, teal cigarette trousers on pointed shoes, a brown-black flip hairdo; the stroller a dark needle bow on whitewall wheels with mustard caps, a burnt-orange boomerang seat, a mustard basket and a teal fan hood with a cream front band, the child a mustard egg with teal limbs.", "de": "Als Kinderwagenwerbung der Jahrhundertmitte gezeichnet: gebranntorange Swingjacke als Keil mit senfgelben Ärmeln, petrolfarbener Schal, petrolfarbene Zigarettenhose auf spitzen Schuhen, braunschwarze Aussenrolle; der Wagen ein dunkler Nadelbogen auf Weisswandrädern mit senfgelben Kappen, gebranntoranger Bumerangsitz, senfgelber Korb und petrolfarbenes Fächerverdeck mit cremefarbenem Vorderband, das Kind ein senfgelbes Ei mit petrolfarbenen Gliedern."}
SIDES = (("l", 1, 0), ("r", -1, 1))
TIP = turn("z", -30)


def S(a, b, z=0.0, r=None):
    """🛒 A point of the upright stroller frame laid into the rest position (the stroller bone starts at the handle and is tipped 30 degrees)."""
    p = (0.86603 * a + 0.5 * b, -0.186 - 0.5 * a + 0.86603 * b, z)
    return p if r is None else (*p, r)


def build(k):
    f = Fig(SLUG, FOLDER, k, pen={50: None, 100: None, 200: 0.1, 500: 0.07}[k])
    teal, orange = ("teal", "burnt-orange") if k == 50 else ("teal-flat", "burnt-orange-flat")
    n = {50: 4, 100: 3, 200: 2, 500: 2}[k]
    m = {50: 6, 100: 4, 200: 3, 500: 2}[k]
    thigh = {50: taper(0.428, 0.08, 0.056, n=n), 100: taper(0.428, 0.08, 0.056, n=n), 200: [(-0.05, 0), (0, 0.08), (0.428, 0.056), (0.428, 0)], 500: [(-0.05, 0), (0, 0.082), (0.428, 0.056), (0.428, 0)]}[k]
    shank = {50: taper(0.418, 0.056, 0.036, n=n), 100: taper(0.418, 0.056, 0.036, n=n), 200: [(-0.04, 0), (0, 0.056), (0.418, 0.038), (0.418, 0)], 500: [(-0.04, 0), (0, 0.056), (0.418, 0.042), (0.418, 0)]}[k]
    shoe = {
        50: [(-0.07, -0.8897, 0.035, 0.036, 3), (-0.02, -0.8797, 0.045, 0.046, 4), (0.05, -0.8897, 0.035, 0.05, 4), (0.13, -0.9047, 0.02, 0.046, 4)],
        100: [(-0.07, -0.8897, 0.035, 0.038, 3), (-0.01, -0.8797, 0.045, 0.048, 4), (0.13, -0.9047, 0.02, 0.046, 4)],
        200: [(-0.07, -0.8847, 0.04, 0.042, 3), (-0.01, -0.8747, 0.05, 0.05, 4), (0.11, -0.8997, 0.025, 0.048, 4), (0.219, -0.9147, 0.01, 0.014, 3)],
        500: [(-0.07, -0.8797, 0.045, 0.048, 4), (0.02, -0.8747, 0.05, 0.052, 4), (0.219, -0.9097, 0.015, 0.02, 3)],
    }[k]
    tip = {50: [(0.126, -0.9047, 0.02, 0.046, 4), (0.18, -0.9107, 0.014, 0.03, 3.5), (0.219, -0.9177, 0.007, 0.01, 3)], 100: [(0.126, -0.9047, 0.02, 0.046, 4), (0.219, -0.9177, 0.007, 0.012, 3)]}.get(k)
    sleeve = {50: taper(0.308, 0.064, 0.048, n=n), 100: taper(0.308, 0.064, 0.048, n=n), 200: [(-0.04, 0), (0, 0.064), (0.308, 0.048), (0.308, 0)], 500: [(-0.04, 0), (0, 0.064), (0.308, 0.05), (0.308, 0)]}[k]
    forearm = {50: taper(0.269, 0.048, 0.036, n=n), 100: taper(0.269, 0.048, 0.036, n=n), 200: [(-0.03, 0), (0, 0.048), (0.269, 0.038), (0.269, 0)], 500: [(-0.03, 0), (0, 0.05), (0.31, 0.042), (0.355, 0)]}[k]
    hand = {50: [(-0.02, 0), (-0.02, 0.022), (0.0, 0.026), (0.06, 0.036), (0.115, 0.03), (0.15, 0.0)], 100: [(-0.02, 0), (-0.02, 0.025), (0.06, 0.038), (0.115, 0.032), (0.15, 0.0)], 200: [(-0.01, 0), (0.0, 0.032), (0.08, 0.036), (0.14, 0.0)]}.get(k)
    c_thigh = {50: taper(0.172, 0.05, 0.042, n=n), 100: taper(0.172, 0.05, 0.042, n=n), 200: [(-0.04, 0), (0, 0.05), (0.172, 0.042), (0.172, 0)], 500: [(-0.04, 0), (0, 0.05), (0.172, 0.044), (0.172, 0)]}[k]
    c_shin = {50: taper(0.151, 0.042, 0.035, n=n), 100: taper(0.151, 0.042, 0.035, n=n), 200: [(-0.03, 0), (0, 0.042), (0.151, 0.036), (0.151, 0)], 500: [(-0.03, 0), (0, 0.044), (0.151, 0.04), (0.151, 0)]}[k]
    c_boot = {50: [(-0.03, 0), (-0.022, 0.03), (0.03, 0.036), (0.07, 0.027), (0.088, 0.0)], 100: [(-0.03, 0), (-0.02, 0.032), (0.04, 0.036), (0.088, 0.0)], 200: [(-0.03, 0), (-0.015, 0.034), (0.045, 0.036), (0.088, 0.0)], 500: [(-0.03, 0), (-0.01, 0.04), (0.05, 0.04), (0.09, 0.0)]}[k]
    c_arm = {50: taper(0.11, 0.036, 0.03, n=n), 100: taper(0.11, 0.036, 0.03, n=n), 200: [(-0.025, 0), (0, 0.036), (0.11, 0.032), (0.11, 0)], 500: [(-0.03, 0), (0, 0.04), (0.11, 0.04), (0.11, 0)]}[k]
    c_fore = {50: taper(0.105, 0.03, 0.025, n=n), 100: taper(0.105, 0.03, 0.026, n=n), 200: [(-0.02, 0), (0, 0.032), (0.105, 0.028), (0.105, 0)], 500: [(-0.03, 0), (0, 0.04), (0.12, 0.04), (0.155, 0)]}[k]
    c_hand = {50: [(-0.006, 0), (0.0, 0.021), (0.03, 0.025), (0.052, 0.0)], 100: [(-0.006, 0), (0.0, 0.023), (0.03, 0.026), (0.052, 0.0)], 200: [(-0.006, 0), (0.0, 0.026), (0.03, 0.027), (0.054, 0.0)]}.get(k)
    bar = {50: 0.0125, 100: 0.0125, 200: 0.018, 500: 0.04}[k]
    bow = {50: [(0.0, 0.0), (0.17, -0.25), (0.36, -0.52), (0.58, -0.66), (0.8, -0.745)], 100: [(0.0, 0.0), (0.36, -0.52), (0.58, -0.66), (0.8, -0.745)], 200: [(0.0, 0.0), (0.36, -0.53), (0.78, -0.76), (0.8, -0.92)], 500: [(0.0, 0.0), (0.36, -0.53), (0.78, -0.76), (0.8, -0.92)]}[k]
    for side, s, d in SIDES:
        zc = s * 0.092
        f.turned(f"thigh-{side}", f"thigh-{side}", thigh, teal, "denim", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", shank, teal, "denim", 1.1 + d)
        f.run(f"shoe-{side}", f"foot-{side}", shoe, "brown-black", "leather-shoe", (1.2 + d, 2.5, 0.8), zc=zc)
        if tip:
            f.run(f"shoe-tip-{side}", f"toe-{side}", tip, "brown-black", "leather-shoe", (1.21 + d, 2.6, 0.81), zc=zc)
        f.turned(f"sleeve-{side}", f"upper-arm-{side}", sleeve, "mustard-flat", "winter-jacket", (6 if d else 0.5, 5, 5))
        f.turned(f"forearm-{side}", f"forearm-{side}", forearm, "mustard-flat", "winter-jacket", (6.1 if d else 0.51, 5.1, 5.1))
        if hand:
            f.turned(f"hand-{side}", f"hand-{side}", hand, "cream", "skin", (6.4 if d else 0.49, 7.3, 6.3), role="detail", flat=0.5 if k < 200 else 0.6)
        if k <= 100:
            f.flat(F, f"eye-{side}", "head", arc(s * 0.03, 0.708, 0.009 if k == 50 else 0.011, 0.012 if k == 50 else 0.013, n=10 if k == 50 else 8), "brown-black", 6.2)
            f.ball(f"eye-{side}", "head", (0.083, 0.708, s * 0.03), (0.006, 0.012, 0.009) if k == 50 else (0.008, 0.014, 0.012), "brown-black", "hair")
            f.orb(f"child-eye-{side}", "child-head", S(0.364, -0.115, s * 0.025), (0.005, 0.011, 0.009) if k == 50 else (0.006, 0.013, 0.011), "brown-black", "hair", (5.76, 8.55, 8.82), role="detail", rotation=TIP, steps=3)
        f.turned(f"child-thigh-{side}", f"child-thigh-{side}", c_thigh, "teal-flat", "snowsuit", (5.8 if d else 5.62, 8.75, 8.3))
        f.turned(f"child-shin-{side}", f"child-shin-{side}", c_shin, "teal-flat", "snowsuit", (5.81 if d else 5.63, 8.85, 8.31))
        f.turned(f"child-boot-{side}", f"child-foot-{side}", c_boot, "brown-black", "snowsuit", (5.82 if d else 5.64, 8.9, 8.32))
        f.turned(f"child-arm-{side}", f"child-upper-arm-{side}", c_arm, "teal-flat", "snowsuit", (5.83 if d else 5.65, 8.7, 8.6))
        f.turned(f"child-forearm-{side}", f"child-forearm-{side}", c_fore, "teal-flat", "snowsuit", (5.84 if d else 5.66, 8.71, 8.61))
        if c_hand:
            f.turned(f"child-hand-{side}", f"child-hand-{side}", c_hand, "cream", "skin", (5.85 if d else 5.67, 8.72, 8.62), role="detail")
        zb = s * 0.245
        f.path(f"bow-{side}", "stroller", [S(a, b, zb, bar) for a, b in bow], "brown-black", "aluminium", (6.6 if d else 0.2, 9.1, 0.4))
        f.path(f"rear-leg-{side}", "stroller", [S(0.36, -0.52, zb, bar), S(0.28, -0.841, zb, bar)], "brown-black", "aluminium", (6.61 if d else 0.21, 8.05, 0.35))
        if k <= 100:
            f.path(f"fork-{side}", "stroller", [S(0.8, -0.745, zb, bar), S(0.8, -0.92, zb, bar)], "brown-black", "rubber", (6.62 if d else 0.22, 9.2, 0.38))
            f.orb(f"hub-{side}", "stroller", S(0.36, -0.52, zb), (0.03, 0.03, 0.024), "mustard-flat", "rubber", (6.65 if d else 0.23, 9.12, 0.42), steps=5 if k == 50 else 3)
        z0, z1 = sorted((s * 0.255, s * 0.299))
        zr = (6.7 if d else 0.1, 8.0, 0.1)
        if k == 50:
            f.wheel(f"tyre-rear-{side}", "wheel-rear", 0.159, 0.118, z0, z1, "brown-black", "rubber", zr, n=28)
            f.wheel(f"whitewall-rear-{side}", "wheel-rear", 0.118, 0.078, z0, z1, "cream", "rubber", (zr[0] + 0.01, 8.01, 0.11), role="detail", n=24)
        else:
            f.wheel(f"tyre-rear-{side}", "wheel-rear", 0.159, 0.0, z0, z1, "brown-black", "rubber", zr, n={100: 22, 200: 14, 500: 10}[k])
        c0, c1 = sorted((s * 0.249, s * 0.305))
        f.wheel(f"cap-rear-{side}", "wheel-rear", {50: 0.078, 100: 0.08, 200: 0.08, 500: 0.085}[k], 0.0, c0, c1, "mustard-flat", "aluminium", (zr[0] + 0.02, 8.02, 0.12), n={50: 16, 100: 12, 200: 8, 500: 6}[k])
        z0, z1 = sorted((s * 0.19, s * 0.225))
        zf = (6.72 if d else 0.12, 9.3, 0.14)
        if k <= 100:
            f.wheel(f"tyre-front-{side}", "wheel-front", 0.08, 0.044, z0, z1, "brown-black", "rubber", zf, n=20 if k == 50 else 16)
            c0, c1 = sorted((s * 0.186, s * 0.229))
            f.wheel(f"cap-front-{side}", "wheel-front", 0.044, 0.0, c0, c1, "mustard-flat", "aluminium", (zf[0] + 0.01, 9.31, 0.15), n=12 if k == 50 else 8)
        else:
            f.wheel(f"tyre-front-{side}", "wheel-front", 0.08, 0.0, z0, z1, "brown-black", "rubber", zf, n=12 if k == 200 else 8)
        if k <= 200:
            cheek = {50: 0.015, 100: 0.02, 200: 0.036}[k]
            z0, z1 = sorted((s * (0.195 - cheek), s * 0.195))
            f.slab(f"hood-cheek-{side}", "stroller", [(0.19, -0.215)] + arc(0.19, -0.215, 0.275, 0.275, 80, 108, n=m), z0, z1, teal, "stroller-textile", (6.5 if d else 0.3, 8.12, 9.0), world=False)
            f.slab(f"hood-band-cheek-{side}", "stroller-hood", [(0.0, 0.01)] + arc(0.0, 0.01, 0.275, 0.275, 52, 80, n=m), z0, z1, "cream", "stroller-textile", (6.51 if d else 0.31, 8.96, 9.01), role="detail", world=False)
    peplum = {
        50: [(-0.075, -0.004, 0.146, 0.192, 4), (0.02, -0.004, 0.13, 0.172, 4), (0.1, 0.0, 0.108, 0.146, 4)],
        100: [(-0.075, -0.004, 0.146, 0.192, 4), (0.1, 0.0, 0.108, 0.148, 4)],
        200: [(-0.075, -0.004, 0.146, 0.192, 4), (0.1, 0.0, 0.108, 0.15, 4)],
        500: [(-0.08, -0.004, 0.146, 0.192, 4), (0.1, 0.0, 0.108, 0.15, 4)],
    }[k]
    jacket = {
        50: [(0.06, 0.004, 0.1, 0.136, 3.5), (0.3, 0.006, 0.122, 0.17, 3.5), (0.47, 0.006, 0.138, 0.2, 3.5), (0.52, 0.006, 0.132, 0.205, 3.5), (0.565, 0.004, 0.1, 0.185, 3.5), (0.592, 0.0, 0.05, 0.08, 3)],
        100: [(0.06, 0.004, 0.1, 0.136, 3.5), (0.47, 0.006, 0.138, 0.2, 3.5), (0.55, 0.005, 0.114, 0.2, 3.5), (0.592, 0.0, 0.05, 0.08, 3)],
        200: [(0.06, 0.004, 0.1, 0.136, 3.5), (0.49, 0.006, 0.138, 0.204, 3.5), (0.595, 0.0, 0.07, 0.135, 3.5)],
        500: [(0.06, 0.004, 0.102, 0.138, 3.5), (0.5, 0.006, 0.138, 0.205, 3.5), (0.61, 0.0, 0.06, 0.115, 3.5)],
    }[k]
    f.stack("jacket-peplum", "pelvis", peplum, orange, "winter-jacket", 3)
    f.stack("jacket", "torso", jacket, orange, "winter-jacket", 4)
    if k <= 200:
        scarf = {50: [(-0.035, 0), (-0.035, 0.078), (0.0, 0.09), (0.05, 0.09), (0.09, 0.07), (0.09, 0)], 100: [(-0.035, 0), (-0.035, 0.08), (0.02, 0.092), (0.09, 0.072), (0.09, 0)], 200: [(-0.035, 0), (-0.035, 0.084), (0.03, 0.094), (0.09, 0)]}[k]
        f.turned("scarf", "neck", scarf, "teal-flat", "sweater-wool", (4.4, 4.05, 4.6))
    if k == 50:
        for i, (y, x) in enumerate(((0.38, 0.133), (0.22, 0.118))):
            f.flat(F, f"button-{i + 1}", "torso", arc(0.0, y, 0.015, 0.015, n=10), "brown-black", 4.35)
            f.ball(f"button-{i + 1}", "torso", (x, y, 0.0), (0.007, 0.015, 0.015), "brown-black", "winter-jacket")
    head = {50: ((-0.004, 0.708, 0.0), (0.097, 0.114, 0.077), 9), 100: ((-0.004, 0.708, 0.0), (0.097, 0.114, 0.077), 7), 200: ((-0.004, 0.706, 0.0), (0.098, 0.116, 0.078), 5), 500: ((-0.004, 0.704, 0.0), (0.098, 0.118, 0.079), 5)}[k]
    f.orb("head", "head", head[0], head[1], "cream", "skin", (5, 6, 7), role="detail", steps=head[2])
    if k <= 200:
        nose = {50: ([(0.085, 0.722), (0.115, 0.676), (0.083, 0.668)], 0.013), 100: ([(0.085, 0.724), (0.115, 0.676), (0.081, 0.665)], 0.015), 200: ([(0.083, 0.728), (0.115, 0.676), (0.077, 0.66)], 0.02)}[k]
        f.slab("nose", "head", nose[0], -nose[1], nose[1], "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
        f.flat(F, "nose", "head", [(0.0, 0.716), (0.013, 0.674), (-0.009, 0.674)], "cream", 6.15)
        flip = {
            50: [(-0.03, 0.8), (-0.105, 0.76), (-0.112, 0.66), (-0.1, 0.57), (-0.125, 0.515), (-0.075, 0.525), (-0.045, 0.6), (-0.04, 0.7)],
            100: [(-0.03, 0.8), (-0.108, 0.75), (-0.104, 0.58), (-0.125, 0.515), (-0.07, 0.527), (-0.04, 0.68)],
            200: [(-0.03, 0.8), (-0.11, 0.74), (-0.125, 0.515), (-0.065, 0.53), (-0.04, 0.7)],
        }[k]
        f.slab("hair-flip", "head", flip, -0.088, 0.088, "brown-black", "hair", (5.08, 5.85, 7.08))
    cap = {50: ((-0.018, 0.752, 0.0), (0.098, 0.082, 0.088), 7), 100: ((-0.018, 0.752, 0.0), (0.098, 0.082, 0.088), 7), 200: ((-0.018, 0.752, 0.0), (0.098, 0.082, 0.089), 5), 500: ((-0.02, 0.74, 0.0), (0.098, 0.098, 0.09), 5)}[k]
    f.orb("hair", "head", cap[0], cap[1], "brown-black", "hair", (5.1, 5.9, 7.1), steps=cap[2])
    if k <= 100:
        f.flat(E, "eye", "head", arc(0.074, 0.708, 0.009 if k == 50 else 0.011, 0.012 if k == 50 else 0.013, n=10 if k == 50 else 8), "brown-black", 5.2)
    if k == 50:
        f.flat(E, "mouth", "head", [(0.066, 0.64), (0.088, 0.645)], "brown-black", 5.2, closed=False, pen=0.13)
        f.flat(F, "mouth", "head", [(-0.02, 0.644), (0.0, 0.635), (0.02, 0.644)], "brown-black", 6.2, closed=False, pen=0.13)
        f.rod("mouth", "head", (0.072, 0.64, -0.018), (0.072, 0.64, 0.018), 0.005, 0.005, "brown-black", "skin")
    cross = {50: 0.0125, 100: 0.0125, 200: 0.018, 500: 0.04}[k]
    f.path("rear-axle", "stroller", [S(0.28, -0.841, -0.262, cross), S(0.28, -0.841, 0.262, cross)], "brown-black", "aluminium", (5.5, 8.02, 0.15))
    f.path("front-axle", "stroller", [S(0.8, -0.92, -0.245, cross), S(0.8, -0.92, 0.245, cross)], "brown-black", "aluminium", (5.51, 9.25, 0.16))
    grip = {50: 0.017, 100: 0.017, 200: 0.02, 500: 0.04}[k]
    f.path("handle-grip", "stroller", [S(0.0, 0.0, -0.245, grip), S(0.0, 0.0, 0.245, grip)], "burnt-orange-flat" if k <= 100 else "brown-black", "rubber", (5.9, 7.25, 6.25))
    bump = {50: 0.015, 100: 0.016, 200: 0.02, 500: 0.04}[k]
    f.path("bumper-bar", "stroller", [S(0.44, -0.37, -0.2, bump), S(0.44, -0.37, 0.2, bump)], "brown-black", "rubber", (5.86, 8.8, 8.65))
    basket = {50: [(0.31, -0.83), (0.74, -0.83), (0.765, -0.7), (0.3, -0.675)], 100: [(0.31, -0.83), (0.74, -0.83), (0.765, -0.7), (0.3, -0.675)], 200: [(0.31, -0.83), (0.74, -0.83), (0.765, -0.695), (0.3, -0.67)], 500: [(0.31, -0.83), (0.74, -0.83), (0.765, -0.69), (0.3, -0.66)]}[k]
    f.slab("basket", "stroller", basket, -0.19, 0.19, "mustard-flat", "stroller-textile", (5.55, 9.0, 0.3), world=False)
    seat = {
        50: [(0.14, -0.07), (0.175, -0.06), (0.24, -0.48), (0.46, -0.53), (0.565, -0.69), (0.53, -0.71), (0.435, -0.565), (0.21, -0.51)],
        100: [(0.14, -0.07), (0.175, -0.06), (0.24, -0.48), (0.46, -0.53), (0.565, -0.69), (0.53, -0.71), (0.435, -0.565), (0.21, -0.51)],
        200: [(0.135, -0.07), (0.18, -0.06), (0.245, -0.475), (0.46, -0.525), (0.57, -0.69), (0.525, -0.715), (0.43, -0.575), (0.2, -0.52)],
        500: [(0.12, -0.07), (0.2, -0.06), (0.26, -0.46), (0.46, -0.51), (0.585, -0.68), (0.52, -0.72), (0.42, -0.59), (0.18, -0.535)],
    }[k]
    f.slab("seat", "stroller", seat, -0.178, 0.178, "burnt-orange-flat", "stroller-textile", (5.6, 8.2, 8.0), world=False)
    if k <= 200:
        roof = {50: 0.02, 100: 0.022, 200: 0.036}[k]
        f.slab("hood-roof", "stroller", arc(0.19, -0.215, 0.275, 0.275, 80, 108, n=m) + arc(0.19, -0.215, 0.275 - roof, 0.275 - roof, 108, 80, n=m), -0.195, 0.195, teal, "stroller-textile", (5.88, 8.1, 9.1), world=False)
        f.slab("hood-band", "stroller-hood", arc(0.0, 0.01, 0.275, 0.275, 52, 80, n=m) + arc(0.0, 0.01, 0.275 - roof, 0.275 - roof, 80, 52, n=m), -0.195, 0.195, "cream", "stroller-textile", (5.89, 8.95, 9.15), role="detail", world=False)
    else:
        f.slab("hood-roof", "stroller", [(0.19, -0.215)] + arc(0.19, -0.215, 0.275, 0.275, 62, 108, n=4), -0.195, 0.195, teal, "stroller-textile", (5.88, 8.1, 9.1), world=False)
    egg = {50: ((0.305, -0.31), (0.085, 0.135, 0.094), 7), 100: ((0.305, -0.31), (0.085, 0.135, 0.094), 5), 200: ((0.305, -0.31), (0.086, 0.136, 0.095), 5), 500: ((0.305, -0.31), (0.088, 0.138, 0.096), 3)}[k]
    f.orb("child-suit", "child", S(*egg[0]), egg[1], "mustard" if k == 50 else "mustard-flat", "snowsuit", (5.7, 8.4, 8.5), rotation=turn("z", -21), steps=egg[2])
    f.orb("child-head", "child-head", S(0.29, -0.115), (0.08, 0.084, 0.066) if k <= 200 else (0.082, 0.086, 0.07), "cream", "skin", (5.75, 8.5, 8.8), role="detail", rotation=TIP, steps=7 if k <= 100 else 5)
    f.orb("child-hat", "child-head", S(0.275, -0.085), (0.084, 0.07, 0.072) if k <= 200 else (0.086, 0.074, 0.076), "mustard-flat", "snowsuit", (5.78, 8.6, 8.9), rotation=TIP, steps=5 if k <= 100 else 3)
    if k <= 200:
        f.orb("child-pompom", "child-head", S(0.265, -0.003), (0.026, 0.026, 0.026), "burnt-orange-flat", "snowsuit", (5.79, 8.65, 8.95), steps=5 if k <= 100 else 3)
    scale = f"1:{k}"
    drawn = {
        50: decisions(
            ("A pram advertisement: the parent a burnt-orange wedge with mustard sleeves and a teal scarf on teal cigarette legs, a brown-black flip of hair; the stroller a dark needle bow on whitewall wheels with mustard caps, an orange boomerang seat, a mustard basket and a teal fan hood with a cream front band over a mustard egg of a child with teal limbs.", "Eine Kinderwagenwerbung: das Elternteil ein gebranntoranger Keil mit senfgelben Ärmeln und petrolfarbenem Schal auf petrolfarbenen Zigarettenbeinen, eine braunschwarze Aussenrolle; der Wagen ein dunkler Nadelbogen auf Weisswandrädern mit senfgelben Kappen, ein oranger Bumerangsitz, ein senfgelber Korb und ein petrolfarbenes Fächerverdeck mit cremefarbenem Vorderband über einem senfgelben Ei von einem Kind mit petrolfarbenen Gliedern."),
            ("Stature 1.76 m, joints and limb lengths as measured; handle 1.00 m above the ground, rear wheels 0.32 m, front wheels 0.16 m, wheelbase 0.52 m, track 0.55 m, hood radius 0.275 m as measured.", "Körperhöhe 1,76 m, Gelenke und Gliederlängen wie gemessen; Griff 1,00 m über Boden, Hinterräder 0,32 m, Vorderräder 0,16 m, Radstand 0,52 m, Spur 0,55 m, Verdeckradius 0,275 m wie gemessen."),
            ("Each side of the chassis is one bow from the handle to the front fork with a rear leg and a mustard bead at the joint; the hood is a roof band with two fan cheeks, its front band folds on the hood bone; the seat sling is one boomerang plate, the basket one tray; sleeves are cut in mustard and the child's limbs in teal so that no limb lies on a body of its own colour.", "Jede Seite des Gestells ist ein Bogen vom Griff zur Vordergabel mit einem Hinterbein und einer senfgelben Perle am Gelenk; das Verdeck ist ein Dachband mit zwei Fächerwangen, sein Vorderband klappt am Verdeckknochen; der Sitz ist eine Bumerangplatte, der Korb eine Wanne; die Ärmel sind senfgelb, die Glieder des Kindes petrolfarben geschnitten, damit kein Glied auf einem Körper der eigenen Farbe liegt."),
            ("Spokes, swivels, clamps, seat rails, footrest, basket straps, hood bows, collar, cuffs, soles, ears, fingers, the child's neck and nose.", "Speichen, Schwenklager, Klemmen, Sitzholme, Fussstütze, Korbbänder, Verdeckbügel, Kragen, Bündchen, Sohlen, Ohren, Finger, Hals und Nase des Kindes."),
        ),
        100: decisions(
            ("Parent and stroller as a poster cut-out: orange wedge with mustard sleeves on teal legs, a dark bow on dark wheels with mustard caps, orange seat, mustard basket, teal hood with a cream band, the mustard child inside.", "Elternteil und Wagen als Plakatschnitt: oranger Keil mit senfgelben Ärmeln auf petrolfarbenen Beinen, ein dunkler Bogen auf dunklen Rädern mit senfgelben Kappen, oranger Sitz, senfgelber Korb, petrolfarbenes Verdeck mit cremefarbenem Band, darin das senfgelbe Kind."),
            ("Stature 1.76 m and stroller as measured; tubes 25 mm, hood roof 22 mm and cheeks 20 mm so they print.", "Körperhöhe 1,76 m und Wagen wie gemessen; Rohre 25 mm, Verdeckdach 22 mm und Wangen 20 mm, damit sie drucken."),
            ("Against 1:50: the tyres are plain discs under their caps, the bow has four stations, jacket and peplum fewer stations, larger eye dots; every ink solid.", "Gegenüber 1:50: die Reifen sind schlichte Scheiben unter ihren Kappen, der Bogen hat vier Stationen, Jacke und Schoss weniger Spanten, grössere Augenpunkte; jede Farbe im Vollton."),
            ("Whitewalls, mouth, jacket buttons; everything finer.", "Weisswände, Mund, Jackenknöpfe; alles Feinere."),
        ),
        200: decisions(
            ("Parent and stroller as a stencil of 9 mm: an orange wedge with mustard arms on teal legs behind a dark bow on four dark discs, an orange seat, a mustard basket and a teal and cream hood.", "Elternteil und Wagen als Schablone von 9 mm: oranger Keil mit senfgelben Armen auf petrolfarbenen Beinen hinter einem dunklen Bogen auf vier dunklen Scheiben, oranger Sitz, senfgelber Korb und petrol-cremefarbenes Verdeck."),
            ("Stature 1.76 m and stroller as measured; tubes, axles and hood shell 36 mm, handle and bumper 40 mm so they print.", "Körperhöhe 1,76 m und Wagen wie gemessen; Rohre, Achsen und Verdeckschale 36 mm, Griff und Bügel 40 mm, damit sie drucken."),
            ("Against 1:100: the fork is merged into the bow, the handle grip into the frame colour, front tyre and cap into one disc, shoe and toe into one wedge; the mustard hubcaps of the rear wheels are the accent.", "Gegenüber 1:100: die Gabel ist im Bogen aufgegangen, der Griff in der Gestellfarbe, Vorderreifen und Kappe in einer Scheibe, Schuh und Spitze in einem Keil; die senfgelben Radkappen der Hinterräder sind der Akzent."),
            ("Eyes of both figures, joint beads, front hubcaps; everything finer.", "Augen beider Figuren, Gelenkperlen, vordere Radkappen; alles Feinere."),
        ),
        500: decisions(
            ("Parent and stroller as a pictogram of 4 mm: an orange wedge on two teal tapers pushing a dark bow on discs with a teal fan, an orange seat and a mustard basket.", "Elternteil und Wagen als Piktogramm von 4 mm: oranger Keil auf zwei petrolfarbenen Kegeln schiebt einen dunklen Bogen auf Scheiben mit petrolfarbenem Fächer, orangem Sitz und senfgelbem Korb."),
            ("Stature 1.76 m and stroller as measured; tubes, axles, handle and bumper 80 mm, no limb thinner than 80 mm.", "Körperhöhe 1,76 m und Wagen wie gemessen; Rohre, Achsen, Griff und Bügel 80 mm, kein Glied dünner als 80 mm."),
            ("Against 1:200: the hood is one solid fan, hands are the rounded ends of the forearms, hair is one cap, scarf and nose are merged into jacket and head.", "Gegenüber 1:200: das Verdeck ist ein voller Fächer, die Hände sind die gerundeten Enden der Unterarme, das Haar ist eine Kappe, Schal und Nase sind in Jacke und Kopf aufgegangen."),
            ("Cream hood band, pompom, hands, scarf, faces.", "Cremefarbenes Verdeckband, Bommel, Hände, Schal, Gesichter."),
        ),
    }[k]
    modelled = decisions(
        (f"Parent and stroller of {scale} in the round: jacket and peplum as boxy lofts, limbs as turned tapers, heads and the child's trunk as ellipsoids, the chassis as round bars, wheels as turned discs, seat, basket and hood as plates.", f"Elternteil und Wagen von {scale} als Körper: Jacke und Schoss als kantige Lofts, Glieder als gedrechselte Kegel, Köpfe und Kinderrumpf als Ellipsoide, das Gestell als Rundstäbe, Räder als gedrehte Scheiben, Sitz, Korb und Verdeck als Platten."),
        ("Stature 1.76 m, handle 1.00 m, wheels 0.32 m and 0.16 m, joints of the rig; the bodies are those of the drawing, number for number.", "Körperhöhe 1,76 m, Griff 1,00 m, Räder 0,32 m und 0,16 m, Gelenke des Rigs; die Körper sind Zahl für Zahl die der Zeichnung."),
        ("The hood is a hollow shell (roof band and two cheeks) so the child stays visible; mustard sleeves on the orange jacket, teal limbs on the mustard child: touching bodies of different parts never share a spot colour." if k <= 200 else "The hood is one solid fan; mustard sleeves on the orange jacket, teal limbs on the mustard child: touching bodies of different parts never share a spot colour.", "Das Verdeck ist eine hohle Schale (Dachband und zwei Wangen), damit das Kind sichtbar bleibt; senfgelbe Ärmel an der orangen Jacke, petrolfarbene Glieder am senfgelben Kind: sich berührende Körper verschiedener Teile teilen nie eine Schmuckfarbe." if k <= 200 else "Das Verdeck ist ein voller Fächer; senfgelbe Ärmel an der orangen Jacke, petrolfarbene Glieder am senfgelben Kind: sich berührende Körper verschiedener Teile teilen nie eine Schmuckfarbe."),
        ("Spokes, swivels, clamps, rails, straps, hood bows, fingers, ears, folds.", "Speichen, Schwenklager, Klemmen, Holme, Bänder, Verdeckbügel, Finger, Ohren, Falten."),
    )
    f.write(drawn, modelled, NOTES)


if __name__ == "__main__":
    for name in sys.argv[1:] or ["50", "100", "200", "500"]:
        build(int(name))
