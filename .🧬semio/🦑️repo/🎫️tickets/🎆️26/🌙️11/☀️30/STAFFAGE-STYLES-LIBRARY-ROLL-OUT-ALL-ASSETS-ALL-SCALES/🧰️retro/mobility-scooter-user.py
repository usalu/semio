"""🛵 Retro mobility scooter user: the hand-set drawing and body of `👤️humans/mobility-scooter-user` at 1:50, 1:100, 1:200 and 1:500.

Every number is set by hand for this figure (rest-pose model metres: x ahead, y up, z left; the driver rests seated,
the rear axle at x 0, the front axle at x 0.92, both at y 0.125). Trunk, head and cap are drawn in the frame of their
leaning bone (along the bone, on its normal towards the back), one function per scale.
Run: python3 mobility-scooter-user.py (needs `🗑️generated/retro/b/study-mobility-scooter-user.json` of `retro-b-study.ts`).
"""
from retro_b_board import Board, arc, taper

b = Board("mobility-scooter-user", "👤️humans/mobility-scooter-user")
SIDES = (("l", 1, True), ("r", -1, False))
AXLES = (("rear", 0.0), ("front", 0.92))
BAR = (0.6, 0.865)


def star(x, y, r0, r1):
    return [(x + r0, y), (x + r1, y + r1), (x, y + r0), (x - r1, y + r1), (x - r0, y), (x - r1, y - r1), (x, y - r0), (x + r1, y - r1)]


def s50():
    b.sheet(50)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.086
        for end, x in AXLES:
            zf = 8.1 if end == "front" else 0.4
            b.slab(f"tyre-{end}-{side}", f"{end}-wheel", arc(x, 0.125, 0.125, 0.125, n=32), *sorted((s * 0.195, s * 0.275)), "brown-black", "pu-tyre", (0.2 if far else 7.5, zf, 0.4))
            b.slab(f"hub-{end}-{side}", f"{end}-wheel", arc(x, 0.125, 0.07, 0.07, n=18), *sorted((s * 0.19, s * 0.281)), "mustard-flat", "aluminium-rim", (0.21 if far else 7.55, zf + 0.01, 0.41))
            b.slab(f"hub-star-{end}-{side}", f"{end}-wheel", star(x, 0.125, 0.058, 0.014), *sorted((s * 0.189, s * 0.282)), "brown-black", "aluminium-rim", (0.22 if far else 7.56, zf + 0.02, 0.42), role="detail")
        b.slab(f"armrest-post-{side}", "chassis", [(0.01, 0.46), (0.05, 0.46), (0.08, 0.65), (0.04, 0.65)], *sorted((s * 0.225, s * 0.265)), "brown-black", "steel-tube", (0.3 if far else 6.9, 0.7, 0.95))
        b.slab(f"armrest-{side}", "chassis", [(-0.08, 0.643), (0.28, 0.643), (0.3, 0.668), (0.28, 0.693), (-0.08, 0.693)], *sorted((s * 0.238, s * 0.298)), "brown-black", "vinyl", (0.31 if far else 7, 0.71, 1.0))
        b.slab(f"fin-{side}", "chassis", [(-0.215, 0.33), (-0.06, 0.355), (-0.245, 0.44)], *sorted((s * 0.24, s * 0.28)), "burnt-orange-flat", "abs-shell", (0.32 if far else 7.05, 0.45, 0.7))
        b.slab(f"grip-{side}", "chassis", arc(BAR[0], BAR[1], 0.02, 0.02, n=12), *sorted((s * 0.14, s * 0.254)), "mustard-flat", "rubber-grip", (0.45 if far else 6.15, 7.15, 4.5))
        b.turned(f"thigh-{side}", f"thigh-{side}", taper(0.419, 0.085, 0.062), "brown-black", "denim", (1 + d, 4.5, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", taper(0.35, 0.062, 0.042), "brown-black", "denim", (1.1 + d, 4.6, 1.4))
        b.turned(f"sock-{side}", f"shank-{side}", [(0.34, 0), (0.34, 0.034), (0.41, 0.034), (0.41, 0)], "mustard-flat", "cotton-sock", (1.05 + d, 4.55, 1.45))
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(0.474, 0.2, 0.045, 0.026, 3), (0.5, 0.203, 0.048, 0.04, 4), (0.56, 0.2, 0.045, 0.047, 4), (0.63, 0.188, 0.033, 0.047, 4), (0.685, 0.178, 0.023, 0.045, 4)], "brown-black", "canvas-sneaker", (1.2 + d, 4.7, 1.2), side=z)
        b.loft(f"shoe-tip-{side}", f"toe-{side}", "along", [(0.678, 0.178, 0.023, 0.045, 4), (0.725, 0.168, 0.013, 0.024, 3), (0.757, 0.161, 0.006, 0.007, 2)], "brown-black", "canvas-sneaker", (1.21 + d, 4.71, 1.21), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", taper(0.318, 0.058, 0.044), "burnt-orange", "fleece", (0.9 if far else 6, 5, 5), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", taper(0.25, 0.044, 0.034), "burnt-orange", "fleece", (0.91 if far else 6.1, 7, 5.1), role="detail")
        b.turned(f"glove-{side}", f"hand-{side}", [(-0.03, 0), (-0.03, 0.034), (0.0, 0.032), (0.04, 0.042), (0.1, 0.036), (0.14, 0.016), (0.148, 0)], "cream", "leather-glove", (0.89 if far else 6.2, 7.2, 5.2), role="detail", flat=0.6)
        b.loft(f"eye-{side}", "head", "own", [(-0.008, -0.083, 0.002, 0.003, 2), (0.005, -0.086, 0.006, 0.009, 2), (0.018, -0.083, 0.002, 0.003, 2)], "brown-black", "hair", (5.2, 6.3, 6.8), role="detail", side=s * 0.03)
    b.loft("rear-body", "chassis", "along", [(-0.215, 0.22, 0.1, 0.24, 4), (-0.1, 0.23, 0.13, 0.3, 4), (0.2, 0.23, 0.13, 0.3, 4), (0.29, 0.2, 0.08, 0.24, 4)], "teal", "abs-shell", (0.6, 0.5, 0.6))
    b.loft("deck", "chassis", "along", [(0.2, 0.13, 0.025, 0.16, 4), (0.86, 0.13, 0.025, 0.16, 4)], "brown-black", "abs-shell", (0.55, 4.4, 0.5))
    b.loft("front-nose", "chassis", "along", [(0.78, 0.2, 0.1, 0.2, 4), (0.9, 0.24, 0.14, 0.285, 4), (1.03, 0.24, 0.13, 0.27, 4), (1.07, 0.2, 0.07, 0.2, 3.5)], "teal", "abs-shell", (0.6, 8.2, 0.6))
    b.slab("bumper", "chassis", arc(1.07, 0.16, 0.025, 0.025, n=10), -0.215, 0.215, "cream", "pu-tyre", (0.62, 8.4, 0.65), role="detail")
    b.loft("headlight", "chassis", "along", [(1.05, 0.33, 0.03, 0.045, 2), (1.093, 0.33, 0.02, 0.032, 2)], "mustard-flat", "lamp-lens", (0.63, 8.5, 0.66))
    b.loft("seat-post", "chassis", "path", [(0.1, 0.3, 0.03, 0.03, 2), (0.1, 0.5, 0.03, 0.03, 2)], "brown-black", "steel-tube", (0.5, 0.55, 0.55))
    b.loft("seat-cushion", "chassis", "along", [(-0.15, 0.52, 0.037, 0.22, 4), (0.1, 0.52, 0.037, 0.24, 4), (0.37, 0.52, 0.03, 0.2, 4)], "teal-flat", "vinyl", (0.7, 0.6, 0.8), role="detail")
    b.loft("backrest", "chassis", "path", [(-0.1, 0.53, 0.04, 0.17, 3), (-0.14, 0.7, 0.045, 0.23, 3), (-0.19, 0.92, 0.045, 0.23, 3), (-0.215, 1.06, 0.03, 0.15, 3)], "teal-flat", "vinyl", (0.72, 0.3, 0.9), role="detail")
    b.loft("tiller", "chassis", "path", [(0.925, 0.3, 0.03, 0.03, 2), (0.6, 0.9, 0.02, 0.02, 2)], "brown-black", "steel-tube", (0.8, 7.5, 2.2))
    b.loft("console", "chassis", "along", [(0.586, 0.9, 0.045, 0.1, 3), (0.7, 0.9, 0.04, 0.12, 3)], "teal-flat", "abs-shell", (0.85, 7.6, 2.4), role="detail")
    b.slab("handlebar", "chassis", arc(BAR[0], BAR[1], 0.014, 0.014, n=10), -0.15, 0.15, "brown-black", "steel-tube", (0.84, 7.1, 4.4))
    b.slab("basket", "chassis", [(0.72, 0.75), (0.96, 0.75), (0.94, 0.49), (0.74, 0.49)], -0.18, 0.18, "mustard", "steel-wire", (0.82, 8, 2), hatch="rule")
    b.loft("seat", "pelvis", "upright", [(0.56, 0.035, 0.11, 0.185, 4), (0.66, 0.035, 0.112, 0.19, 4), (0.76, 0.02, 0.09, 0.16, 4)], "brown-black", "denim", (3, 2, 3))
    b.loft("torso", "torso", "own", [(-0.2, -0.055, 0.105, 0.15, 3.5), (0.0, -0.045, 0.115, 0.165, 3.5), (0.2, -0.03, 0.13, 0.195, 3.5), (0.27, -0.028, 0.122, 0.2, 3.5), (0.32, -0.025, 0.09, 0.17, 3.5), (0.35, -0.02, 0.05, 0.085, 3)], "burnt-orange", "fleece", 4)
    b.turned("neck", "neck", [(-0.04, 0), (-0.04, 0.046), (0.12, 0.042), (0.12, 0)], "cream", "skin", (3.8, 3.5, 4.5), role="detail")
    b.turned("collar", "neck", [(-0.03, 0), (-0.03, 0.075), (0.0, 0.07), (0.035, 0.05), (0.035, 0)], "burnt-orange-flat", "fleece", (4.05, 4.2, 4.6), role="detail")
    b.turned("head", "head", [(-0.095, 0), (-0.085, 0.045), (-0.045, 0.08), (0.02, 0.097), (0.07, 0.092), (0.112, 0.06), (0.13, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.78)
    b.loft("nose", "head", "own", [(0.002, -0.092, 0.003, 0.003, 3), (-0.022, -0.1, 0.012, 0.008, 3), (-0.036, -0.1, 0.016, 0.011, 3)], "cream", "skin", (5.05, 6.2, 7.05), role="detail")
    b.loft("moustache", "head", "own", [(-0.056, -0.072, 0.005, 0.028, 2.5), (-0.042, -0.079, 0.006, 0.032, 2.5)], "brown-black", "hair", (5.2, 6.3, 6.8), role="detail")
    b.loft("cap", "head", "own", [(0.05, 0.004, 0.103, 0.085, 2.5), (0.095, 0.004, 0.1, 0.083, 2.5), (0.128, 0.003, 0.075, 0.062, 2.5), (0.145, 0.002, 0.035, 0.03, 2)], "mustard-flat", "knit-wool", (5.3, 6.4, 7.3))
    b.loft("cap-cuff", "head", "own", [(0.028, 0.004, 0.107, 0.088, 2.5), (0.064, 0.004, 0.107, 0.088, 2.5)], "brown-black", "knit-wool", (5.35, 6.45, 7.25))
    b.loft("pompom", "head", "own", [(0.136, 0.0, 0.012, 0.012, 2), (0.16, 0.0, 0.03, 0.03, 2), (0.184, 0.0, 0.01, 0.01, 2)], "burnt-orange-flat", "knit-wool", (5.4, 6.5, 7.4))
    b.close(
        {
            "essence": {"en": "A pensioner on his runabout from a mid-century motor-show poster: a burnt-orange wedge jacket leaning back, brown-black tapered legs with mustard socks, cream mittens on mustard grips, an egg head with a moustache bar under a mustard bobble cap; the scooter is a teal rounded hull in two pods with tail fins, a cream bumper, a mustard headlight and wicker basket, a teal kidney backrest, a needle tiller and four wheels with mustard star hubcaps.", "de": "Ein Rentner auf seinem Flitzer von einem Autosalonplakat der Jahrhundertmitte: zurückgelehnte gebranntorange Keiljacke, braunschwarze konische Beine mit senfgelben Socken, cremefarbene Fäustlinge an senfgelben Griffen, Eierkopf mit Schnurrbartbalken unter senfgelber Bommelmütze; der Scooter ist ein petrolfarbener runder Rumpf in zwei Gondeln mit Heckflossen, cremefarbener Stossstange, senfgelbem Scheinwerfer und Weidenkorb, petrolfarbener Nierenlehne, Nadel-Lenksäule und vier Rädern mit senfgelben Sternradkappen."},
            "proportions": {"en": "Seated driver with the joints and limb lengths of the rig, cap top at 1.48 m; scooter 1.34 m long, 0.60 m wide, wheelbase 0.92 m, wheels 250 by 80 mm, seat at 0.56 m, handlebar at 0.87 m, as measured; limbs taper by about a third.", "de": "Sitzender Fahrer mit den Gelenken und Gliederlängen des Rigs, Mützenspitze auf 1,48 m; Scooter 1,34 m lang, 0,60 m breit, Radstand 0,92 m, Räder 250 mal 80 mm, Sitz auf 0,56 m, Lenker auf 0,87 m, wie gemessen; die Glieder verjüngen sich um etwa ein Drittel."},
            "simplified": {"en": "Every limb segment is one lathe-turned taper, the glove one flat mitten, the head a turned egg; jacket, seat and cap are boxy bodies in the frame of their leaning bone; the scooter is two hull pods, a deck, plates swept across the chassis, a kidney backrest along its lean and disc wheels, so the three views and the body are one figure in every pose; the basket is one ruled block.", "de": "Jedes Gliedsegment ist ein gedrechselter Kegel, der Handschuh ein flacher Fäustling, der Kopf ein gedrechseltes Ei; Jacke, Hosenboden und Mütze sind kantige Körper im Rahmen ihres geneigten Knochens; der Scooter besteht aus zwei Rumpfgondeln, Trittbrett, quer gezogenen Platten, einer Nierenlehne entlang ihrer Neigung und Scheibenrädern, sodass die drei Ansichten und der Körper in jeder Pose eine Figur sind; der Korb ist ein linierter Block."},
            "omitted": {"en": "Fingers, ears, brows, hood, drawstrings, jacket pocket, cuffs, soles, battery box, motor, front axle, heel rest, tiller cover and the wire mesh of the basket.", "de": "Finger, Ohren, Brauen, Kapuze, Kordeln, Jackentasche, Bündchen, Sohlen, Batteriekasten, Motor, Vorderachse, Fersenstütze, Lenksäulenverkleidung und das Drahtgitter des Korbs."},
        }
    )


def s100():
    b.sheet(100)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.086
        for end, x in AXLES:
            zf = 8.1 if end == "front" else 0.4
            b.slab(f"tyre-{end}-{side}", f"{end}-wheel", arc(x, 0.125, 0.125, 0.125, n=22), *sorted((s * 0.195, s * 0.275)), "brown-black", "pu-tyre", (0.2 if far else 7.5, zf, 0.4))
            b.slab(f"hub-{end}-{side}", f"{end}-wheel", arc(x, 0.125, 0.07, 0.07, n=12), *sorted((s * 0.19, s * 0.281)), "mustard-flat", "aluminium-rim", (0.21 if far else 7.55, zf + 0.01, 0.41))
        b.slab(f"armrest-{side}", "chassis", [(-0.08, 0.643), (0.28, 0.643), (0.3, 0.668), (0.28, 0.693), (-0.08, 0.693)], *sorted((s * 0.238, s * 0.298)), "brown-black", "vinyl", (0.31 if far else 7, 0.71, 1.0))
        b.slab(f"fin-{side}", "chassis", [(-0.215, 0.33), (-0.06, 0.355), (-0.245, 0.44)], *sorted((s * 0.24, s * 0.28)), "burnt-orange-flat", "abs-shell", (0.32 if far else 7.05, 0.45, 0.7))
        b.slab(f"grip-{side}", "chassis", arc(BAR[0], BAR[1], 0.02, 0.02, n=8), *sorted((s * 0.14, s * 0.254)), "mustard-flat", "rubber-grip", (0.45 if far else 6.15, 7.15, 4.5))
        b.turned(f"thigh-{side}", f"thigh-{side}", taper(0.419, 0.085, 0.062, n=3), "brown-black", "denim", (1 + d, 4.5, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", taper(0.41, 0.062, 0.04, n=3), "brown-black", "denim", (1.1 + d, 4.6, 1.4))
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(0.474, 0.2, 0.045, 0.028, 3), (0.52, 0.203, 0.048, 0.044, 4), (0.6, 0.194, 0.039, 0.047, 4), (0.685, 0.178, 0.023, 0.045, 4)], "brown-black", "canvas-sneaker", (1.2 + d, 4.7, 1.2), side=z)
        b.loft(f"shoe-tip-{side}", f"toe-{side}", "along", [(0.678, 0.178, 0.023, 0.045, 4), (0.757, 0.165, 0.01, 0.014, 3)], "brown-black", "canvas-sneaker", (1.21 + d, 4.71, 1.21), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", taper(0.318, 0.058, 0.045, n=3), "burnt-orange-flat", "fleece", (0.9 if far else 6, 5, 5), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", taper(0.25, 0.045, 0.035, n=3), "burnt-orange-flat", "fleece", (0.91 if far else 6.1, 7, 5.1), role="detail")
        b.turned(f"glove-{side}", f"hand-{side}", [(-0.03, 0), (-0.03, 0.034), (0.04, 0.042), (0.105, 0.036), (0.148, 0)], "cream", "leather-glove", (0.89 if far else 6.2, 7.2, 5.2), role="detail", flat=0.65)
        b.loft(f"eye-{side}", "head", "own", [(-0.01, -0.081, 0.003, 0.004, 2), (0.005, -0.085, 0.007, 0.012, 2), (0.02, -0.081, 0.003, 0.004, 2)], "brown-black", "hair", (5.2, 6.3, 6.8), role="detail", side=s * 0.032)
    b.loft("rear-body", "chassis", "along", [(-0.215, 0.22, 0.1, 0.24, 4), (-0.1, 0.23, 0.13, 0.3, 4), (0.2, 0.23, 0.13, 0.3, 4), (0.29, 0.2, 0.08, 0.24, 4)], "teal", "abs-shell", (0.6, 0.5, 0.6))
    b.loft("deck", "chassis", "along", [(0.2, 0.13, 0.025, 0.16, 4), (0.86, 0.13, 0.025, 0.16, 4)], "brown-black", "abs-shell", (0.55, 4.4, 0.5))
    b.loft("front-nose", "chassis", "along", [(0.78, 0.2, 0.1, 0.2, 4), (0.9, 0.24, 0.14, 0.285, 4), (1.03, 0.24, 0.13, 0.27, 4), (1.07, 0.2, 0.07, 0.2, 3.5)], "teal", "abs-shell", (0.6, 8.2, 0.6))
    b.slab("bumper", "chassis", arc(1.07, 0.16, 0.025, 0.025, n=8), -0.215, 0.215, "cream", "pu-tyre", (0.62, 8.4, 0.65), role="detail")
    b.loft("headlight", "chassis", "along", [(1.05, 0.33, 0.03, 0.045, 2), (1.093, 0.33, 0.02, 0.032, 2)], "mustard-flat", "lamp-lens", (0.63, 8.5, 0.66))
    b.loft("seat-cushion", "chassis", "along", [(-0.15, 0.48, 0.077, 0.22, 4), (0.37, 0.49, 0.06, 0.2, 4)], "teal-flat", "vinyl", (0.7, 0.6, 0.8), role="detail")
    b.loft("backrest", "chassis", "path", [(-0.1, 0.53, 0.04, 0.17, 3), (-0.15, 0.75, 0.045, 0.23, 3), (-0.215, 1.06, 0.03, 0.15, 3)], "teal-flat", "vinyl", (0.72, 0.3, 0.9), role="detail")
    b.loft("tiller", "chassis", "path", [(0.925, 0.3, 0.03, 0.03, 2), (0.6, 0.9, 0.02, 0.02, 2)], "brown-black", "steel-tube", (0.8, 7.5, 2.2))
    b.loft("console", "chassis", "along", [(0.586, 0.9, 0.045, 0.1, 3), (0.7, 0.9, 0.04, 0.12, 3)], "teal-flat", "abs-shell", (0.85, 7.6, 2.4), role="detail")
    b.slab("handlebar", "chassis", arc(BAR[0], BAR[1], 0.014, 0.014, n=8), -0.15, 0.15, "brown-black", "steel-tube", (0.84, 7.1, 4.4))
    b.slab("basket", "chassis", [(0.72, 0.75), (0.96, 0.75), (0.94, 0.49), (0.74, 0.49)], -0.18, 0.18, "mustard", "steel-wire", (0.82, 8, 2))
    b.loft("seat", "pelvis", "upright", [(0.56, 0.035, 0.11, 0.185, 4), (0.76, 0.02, 0.09, 0.16, 4)], "brown-black", "denim", (3, 2, 3))
    b.loft("torso", "torso", "own", [(-0.2, -0.055, 0.105, 0.15, 3.5), (0.2, -0.03, 0.13, 0.195, 3.5), (0.28, -0.028, 0.12, 0.2, 3.5), (0.35, -0.02, 0.055, 0.09, 3)], "burnt-orange", "fleece", 4)
    b.turned("head", "head", [(-0.17, 0), (-0.17, 0.046), (-0.09, 0.05), (-0.045, 0.08), (0.02, 0.097), (0.07, 0.092), (0.13, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.78)
    b.loft("cap", "head", "own", [(0.028, 0.004, 0.107, 0.088, 2.5), (0.095, 0.004, 0.1, 0.083, 2.5), (0.145, 0.002, 0.04, 0.034, 2)], "mustard-flat", "knit-wool", (5.3, 6.4, 7.3))
    b.loft("pompom", "head", "own", [(0.136, 0.0, 0.014, 0.014, 2), (0.16, 0.0, 0.03, 0.03, 2), (0.184, 0.0, 0.012, 0.012, 2)], "burnt-orange-flat", "knit-wool", (5.4, 6.5, 7.4))
    b.close(
        {
            "essence": {"en": "The poster pensioner of 1:50 with a coarser cut: burnt-orange wedge jacket leaning back, brown-black tapered legs, cream mittens on mustard grips, egg head under the mustard bobble cap; the scooter keeps its two teal hull pods with tail fins, cream bumper, mustard headlight, basket and hubcaps, teal kidney backrest and needle tiller.", "de": "Der Plakatrentner von 1:50 mit gröberem Schnitt: zurückgelehnte gebranntorange Keiljacke, braunschwarze konische Beine, cremefarbene Fäustlinge an senfgelben Griffen, Eierkopf unter der senfgelben Bommelmütze; der Scooter behält seine zwei petrolfarbenen Rumpfgondeln mit Heckflossen, cremefarbene Stossstange, senfgelben Scheinwerfer, Korb und Radkappen, petrolfarbene Nierenlehne und Nadel-Lenksäule."},
            "proportions": {"en": "Driver and scooter measures as 1:50; the seat cushion is drawn down to the hull (the seat post is inside it); the eye lozenges are enlarged to 24 by 30 mm so they print.", "de": "Masse von Fahrer und Scooter wie 1:50; das Sitzpolster ist bis zum Rumpf hinab gezeichnet (die Sitzsäule steckt darin); die Augenrauten sind auf 24 mal 30 mm vergrössert, damit sie drucken."},
            "simplified": {"en": "Against 1:50: nose, neck and collar merged into the egg of the head, sock into the shank, cap cuff into the cap, seat post into the cushion, armrest posts into the armrests; sleeves are printed solid without halftone and the basket without its ruled tint.", "de": "Gegenüber 1:50: Nase, Hals und Kragen im Ei des Kopfes aufgegangen, Socke im Unterschenkel, Mützenrand in der Mütze, Sitzsäule im Polster, Armlehnenstützen in den Armlehnen; die Ärmel sind ohne Raster im Vollton gedruckt und der Korb ohne Linienraster."},
            "omitted": {"en": "Against 1:50: moustache, the stars of the hubcaps and the mustard socks.", "de": "Gegenüber 1:50: Schnurrbart, die Sterne der Radkappen und die senfgelben Socken."},
        }
    )


def s200():
    b.sheet(200)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.086
        for end, x in AXLES:
            b.slab(f"tyre-{end}-{side}", f"{end}-wheel", arc(x, 0.125, 0.125, 0.125, n=14), *sorted((s * 0.195, s * 0.281)), "brown-black", "pu-tyre", (0.2 if far else 7.5, 8.1 if end == "front" else 0.4, 0.4))
        b.turned(f"thigh-{side}", f"thigh-{side}", [(-0.07, 0), (0.0, 0.085), (0.419, 0.062), (0.419, 0)], "brown-black", "denim", (1 + d, 4.5, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", [(-0.06, 0), (0.0, 0.062), (0.41, 0.04), (0.41, 0)], "brown-black", "denim", (1.1 + d, 4.6, 1.4))
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(0.474, 0.2, 0.045, 0.03, 3), (0.54, 0.203, 0.048, 0.047, 4), (0.66, 0.183, 0.028, 0.046, 4), (0.757, 0.167, 0.012, 0.02, 3)], "brown-black", "canvas-sneaker", (1.2 + d, 4.7, 1.2), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", [(-0.05, 0), (0.0, 0.058), (0.318, 0.046), (0.318, 0)], "burnt-orange-flat", "fleece", (0.9 if far else 6, 5, 5))
        b.turned(f"forearm-{side}", f"forearm-{side}", [(-0.04, 0), (0.0, 0.046), (0.25, 0.036), (0.25, 0)], "burnt-orange-flat", "fleece", (0.91 if far else 6.1, 7, 5.1))
        b.turned(f"glove-{side}", f"hand-{side}", [(-0.03, 0), (-0.03, 0.036), (0.05, 0.042), (0.148, 0)], "cream", "leather-glove", (0.89 if far else 6.2, 7.2, 5.2), flat=0.7)
    b.loft("rear-body", "chassis", "along", [(-0.215, 0.22, 0.1, 0.25, 4), (0.0, 0.23, 0.13, 0.3, 4), (0.29, 0.21, 0.09, 0.26, 4)], "teal-flat", "abs-shell", (0.6, 0.5, 0.6))
    b.loft("deck", "chassis", "along", [(0.2, 0.13, 0.025, 0.16, 4), (0.86, 0.13, 0.025, 0.16, 4)], "brown-black", "abs-shell", (0.55, 4.4, 0.5))
    b.loft("front-nose", "chassis", "along", [(0.78, 0.2, 0.1, 0.2, 4), (0.95, 0.24, 0.14, 0.285, 4), (1.093, 0.2, 0.07, 0.2, 3.5)], "teal-flat", "abs-shell", (0.6, 8.2, 0.6))
    b.loft("seat-cushion", "chassis", "along", [(-0.15, 0.48, 0.077, 0.22, 4), (0.37, 0.49, 0.06, 0.2, 4)], "teal-flat", "vinyl", (0.7, 0.6, 0.8))
    b.loft("backrest", "chassis", "path", [(-0.1, 0.53, 0.04, 0.18, 3), (-0.15, 0.75, 0.045, 0.23, 3), (-0.215, 1.06, 0.03, 0.16, 3)], "teal-flat", "vinyl", (0.72, 0.3, 0.9))
    b.loft("tiller", "chassis", "path", [(0.925, 0.3, 0.03, 0.03, 2), (0.6, 0.9, 0.02, 0.02, 2)], "brown-black", "steel-tube", (0.8, 7.5, 2.2))
    b.slab("handlebar", "chassis", arc(BAR[0], BAR[1], 0.018, 0.018, n=6), -0.25, 0.25, "brown-black", "steel-tube", (0.84, 7.1, 4.4))
    b.slab("basket", "chassis", [(0.72, 0.75), (0.96, 0.75), (0.94, 0.49), (0.74, 0.49)], -0.18, 0.18, "mustard-flat", "steel-wire", (0.82, 8, 2))
    b.loft("seat", "pelvis", "upright", [(0.56, 0.035, 0.11, 0.185, 4), (0.76, 0.02, 0.09, 0.16, 4)], "brown-black", "denim", (3, 2, 3))
    b.loft("torso", "torso", "own", [(-0.2, -0.055, 0.105, 0.15, 3.5), (0.25, -0.03, 0.13, 0.2, 3.5), (0.35, -0.02, 0.07, 0.11, 3.5)], "burnt-orange-flat", "fleece", 4)
    b.turned("head", "head", [(-0.17, 0), (-0.17, 0.046), (-0.06, 0.07), (0.02, 0.097), (0.13, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.78)
    b.loft("cap", "head", "own", [(0.028, 0.004, 0.107, 0.088, 2.5), (0.095, 0.004, 0.1, 0.083, 2.5), (0.16, 0.002, 0.04, 0.036, 2)], "mustard-flat", "knit-wool", (5.3, 6.4, 7.3))
    b.close(
        {
            "essence": {"en": "A stencil of the pensioner on his scooter: burnt-orange wedge jacket leaning back, brown-black legs, cream mittens, cream egg head under the mustard cap; two teal hull pods, a teal seat with its kidney backrest, a brown-black deck, tiller, T-bar and four wheel discs, the mustard basket as the accent.", "de": "Der Rentner auf seinem Scooter als Schablone: zurückgelehnte gebranntorange Keiljacke, braunschwarze Beine, cremefarbene Fäustlinge, cremefarbener Eierkopf unter der senfgelben Mütze; zwei petrolfarbene Rumpfgondeln, petrolfarbener Sitz mit Nierenlehne, braunschwarzes Trittbrett, Lenksäule, T-Lenker und vier Radscheiben, der senfgelbe Korb als Akzent."},
            "proportions": {"en": "Driver and scooter measures as 1:50; thin carriers are at least 36 mm: handlebar 36 mm, tiller 40 to 60 mm, deck 50 mm; the cap ends in a point where the bobble was.", "de": "Masse von Fahrer und Scooter wie 1:50; dünne Träger sind mindestens 36 mm stark: Lenker 36 mm, Lenksäule 40 bis 60 mm, Trittbrett 50 mm; die Mütze endet in einer Spitze, wo die Bommel sass."},
            "simplified": {"en": "Against 1:100: shoe and toe as one wedge on the foot, bobble merged into the cap, grips into the handlebar, hubcaps into the wheels, bumper and headlight into the front pod; every colour is printed solid; only the head keeps a key line.", "de": "Gegenüber 1:100: Schuh und Spitze als ein Keil am Fuss, Bommel in der Mütze aufgegangen, Griffe im Lenker, Radkappen in den Rädern, Stossstange und Scheinwerfer in der Vordergondel; jede Farbe ist im Vollton gedruckt; nur der Kopf behält eine Konturlinie."},
            "omitted": {"en": "Against 1:100: eyes, tail fins, armrests, console and the key lines of sleeves, gloves and seat.", "de": "Gegenüber 1:100: Augen, Heckflossen, Armlehnen, Konsole und die Konturlinien von Ärmeln, Handschuhen und Sitz."},
        }
    )


def s500():
    b.sheet(500)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.086
        for end, x in AXLES:
            b.slab(f"tyre-{end}-{side}", f"{end}-wheel", arc(x, 0.125, 0.125, 0.125, n=10), *sorted((s * 0.195, s * 0.281)), "brown-black", "pu-tyre", (0.2 if far else 7.5, 8.1 if end == "front" else 0.4, 0.4))
        b.turned(f"thigh-{side}", f"thigh-{side}", [(-0.07, 0), (0.0, 0.085), (0.419, 0.064), (0.419, 0)], "brown-black", "denim", (1 + d, 4.5, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", [(-0.06, 0), (0.0, 0.064), (0.41, 0.042), (0.41, 0)], "brown-black", "denim", (1.1 + d, 4.6, 1.4))
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(0.474, 0.2, 0.045, 0.04, 3), (0.6, 0.197, 0.042, 0.047, 4), (0.757, 0.18, 0.025, 0.04, 3)], "brown-black", "canvas-sneaker", (1.2 + d, 4.7, 1.2), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", [(-0.05, 0), (0.0, 0.058), (0.318, 0.048), (0.318, 0)], "burnt-orange-flat", "fleece", (0.9 if far else 6, 5, 5))
        b.turned(f"forearm-{side}", f"forearm-{side}", [(-0.04, 0), (0.0, 0.048), (0.35, 0.04), (0.395, 0)], "burnt-orange-flat", "fleece", (0.91 if far else 6.1, 7, 5.1))
    b.loft("rear-body", "chassis", "along", [(-0.215, 0.22, 0.1, 0.25, 4), (0.0, 0.23, 0.13, 0.3, 4), (0.29, 0.21, 0.09, 0.26, 4)], "teal-flat", "abs-shell", (0.6, 0.5, 0.6))
    b.loft("front-nose", "chassis", "along", [(0.25, 0.125, 0.04, 0.16, 4), (0.78, 0.14, 0.055, 0.2, 4), (0.95, 0.24, 0.14, 0.285, 4), (1.1, 0.2, 0.075, 0.2, 3.5)], "teal-flat", "abs-shell", (0.6, 8.2, 0.6))
    b.loft("seat-cushion", "chassis", "along", [(-0.15, 0.48, 0.077, 0.22, 4), (0.37, 0.49, 0.06, 0.2, 4)], "teal-flat", "vinyl", (0.7, 0.6, 0.8))
    b.loft("backrest", "chassis", "path", [(-0.1, 0.53, 0.045, 0.18, 3), (-0.15, 0.75, 0.05, 0.2, 3), (-0.215, 1.06, 0.04, 0.16, 3)], "teal-flat", "vinyl", (0.72, 0.3, 0.9))
    b.loft("tiller", "chassis", "path", [(0.925, 0.3, 0.04, 0.04, 2), (0.6, 0.9, 0.04, 0.04, 2)], "brown-black", "steel-tube", (0.8, 7.5, 2.2))
    b.slab("handlebar", "chassis", arc(BAR[0], BAR[1], 0.04, 0.04, n=6), -0.24, 0.24, "brown-black", "steel-tube", (0.84, 7.1, 4.4))
    b.slab("basket", "chassis", [(0.72, 0.75), (0.96, 0.75), (0.94, 0.49), (0.74, 0.49)], -0.18, 0.18, "mustard-flat", "steel-wire", (0.82, 8, 2))
    b.loft("torso", "torso", "own", [(-0.33, -0.06, 0.11, 0.18, 4), (-0.18, -0.055, 0.105, 0.15, 3.5), (0.25, -0.03, 0.13, 0.2, 3.5), (0.35, -0.02, 0.07, 0.11, 3.5)], "burnt-orange-flat", "fleece", 4)
    b.turned("head", "head", [(-0.17, 0), (-0.17, 0.05), (-0.05, 0.075), (0.02, 0.097), (0.13, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.78)
    b.loft("cap", "head", "own", [(0.028, 0.004, 0.107, 0.088, 2.5), (0.145, 0.003, 0.06, 0.052, 2.5)], "brown-black", "knit-wool", (5.3, 6.4, 7.3))
    b.close(
        {
            "essence": {"en": "A pictogram of the scooter driver, 3 mm tall: a burnt-orange wedge leaning back with its forearms on the bar, brown-black legs and cap, a cream head; a teal hull of two pods with seat and backrest on four wheel discs, a brown-black tiller with a T-bar and the mustard basket.", "de": "Der Scooterfahrer als Piktogramm, 3 mm hoch: zurückgelehnter gebranntoranger Keil mit den Unterarmen am Lenker, braunschwarze Beine und Mütze, cremefarbener Kopf; petrolfarbener Rumpf aus zwei Gondeln mit Sitz und Lehne auf vier Radscheiben, braunschwarze Lenksäule mit T-Lenker und der senfgelbe Korb."},
            "proportions": {"en": "Driver and scooter measures as 1:50; everything thin is drawn 80 mm thick so it prints: tiller and handlebar 80 mm, shank 84 mm at the ankle, forearm 80 mm at the wrist, deck 80 mm (as the tail of the front pod); the forearm runs on as the glove, 0.40 m from the elbow.", "de": "Masse von Fahrer und Scooter wie 1:50; alles Dünne ist 80 mm dick gezeichnet, damit es druckt: Lenksäule und Lenker 80 mm, Unterschenkel 84 mm am Knöchel, Unterarm 80 mm am Handgelenk, Trittbrett 80 mm (als Ausläufer der Vordergondel); der Unterarm läuft als Handschuh weiter, 0,40 m ab Ellbogen."},
            "simplified": {"en": "Against 1:200: trouser seat merged into the jacket wedge, glove into the forearm, deck into the front pod; the cap takes the brown-black of the legs, so three inks remain on cream besides the mustard basket (240 by 360 mm, the one accent large enough for a pictogram), all solid.", "de": "Gegenüber 1:200: Hosenboden im Jackenkeil aufgegangen, Handschuh im Unterarm, Trittbrett in der Vordergondel; die Mütze nimmt das Braunschwarz der Beine an, sodass neben dem senfgelben Korb (240 mal 360 mm, der einzige Akzent, der für ein Piktogramm gross genug ist) drei Farben auf Creme bleiben, alle im Vollton."},
            "omitted": {"en": "Against 1:200: the mustard of the cap and the cream of the gloves; nothing else.", "de": "Gegenüber 1:200: das Senfgelb der Mütze und das Creme der Handschuhe; sonst nichts."},
        }
    )


s50()
s100()
s200()
s500()
b.write({"en": "Drawn as a pensioner on his runabout from a mid-century motor-show poster in four spot inks on cream: burnt-orange wedge jacket, brown-black legs, mustard bobble cap, grips, basket and hubcaps, a teal finned hull with a kidney backrest; one figure for the drawing and the body at every scale.", "de": "Als Rentner auf seinem Flitzer von einem Autosalonplakat der Jahrhundertmitte in vier Schmuckfarben auf Creme gezeichnet: gebranntorange Keiljacke, braunschwarze Beine, senfgelbe Bommelmütze, Griffe, Korb und Radkappen, petrolfarbener Rumpf mit Flossen und Nierenlehne; eine Figur für Zeichnung und Körper in jedem Maßstab."})
