"""🛴 Retro child on kick scooter: the hand-set drawing and body of `👤️humans/child-on-kick-scooter` at 1:50, 1:100, 1:200 and 1:500.

Every number is set by hand for this figure (rest-pose model metres: x ahead, y up, z left; wheel axles at x -0.14 and
0.42, y 0.0725), one function per scale.
Run: python3 child-on-kick-scooter.py (needs `🗑️generated/retro/b/study-child-on-kick-scooter.json` of `retro-b-study.ts`).
"""
from retro_b_board import Board, arc, taper

b = Board("child-on-kick-scooter", "👤️humans/child-on-kick-scooter")
SIDES = (("l", 1, True), ("r", -1, False))
WHEELS = (("rear", -0.14), ("front", 0.42))
BAR = (0.2956, 0.78)


def s50():
    b.sheet(50)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.065
        b.turned(f"thigh-{side}", f"thigh-{side}", taper(0.302, 0.055, 0.04), "brown-black", "leggings-knit", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", taper(0.288, 0.04, 0.026), "brown-black", "leggings-knit", (1.1 + d, 1.1, 1.4))
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(-0.058, 0.03, 0.03, 0.018, 3), (-0.045, 0.035, 0.035, 0.028, 4), (0.0, 0.035, 0.035, 0.036, 4), (0.05, 0.03, 0.03, 0.037, 4), (0.095, 0.02, 0.02, 0.036, 4)], "mustard-flat", "sneaker-textile", (1.2 + d, 2.5, 1), side=z)
        b.loft(f"shoe-tip-{side}", f"toe-{side}", "along", [(0.09, 0.02, 0.02, 0.036, 4), (0.13, 0.012, 0.012, 0.02, 3), (0.155, 0.005, 0.005, 0.006, 2)], "mustard-flat", "sneaker-textile", (1.21 + d, 2.6, 1.01), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", taper(0.2286, 0.042, 0.032), "teal", "zip-jacket", (0.5 if far else 6, 5, 5), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", taper(0.1794, 0.032, 0.025), "teal", "zip-jacket", (0.51 if far else 6.1, 7, 5.1), role="detail")
        b.turned(f"hand-{side}", f"hand-{side}", [(-0.018, 0), (-0.018, 0.017), (0.0, 0.02), (0.035, 0.027), (0.07, 0.021), (0.088, 0.008), (0.092, 0)], "cream", "skin-child", (0.49 if far else 6.2, 7.2, 5.2), role="detail", flat=0.55)
        b.loft(f"eye-{side}", "head", "own", [(0.019, -0.079, 0.002, 0.003, 2), (0.03, -0.081, 0.006, 0.008, 2), (0.041, -0.079, 0.002, 0.003, 2)], "brown-black", "hair-blond", (5.2, 6.3, 6.8), role="detail", side=s * 0.028)
        b.loft(f"cheek-{side}", "head", "own", [(-0.022, -0.052, 0.003, 0.004, 2), (-0.01, -0.058, 0.006, 0.011, 2), (0.002, -0.054, 0.003, 0.004, 2)], "burnt-orange-flat", "skin-child", (5.15, 6.15, 6.7), role="texture", side=s * 0.042)
        b.slab(f"grip-{side}", "frame", arc(BAR[0], BAR[1], 0.019, 0.019, n=12), *sorted((s * 0.06, s * 0.172)), "mustard-flat", "rubber-grip", (0.45 if far else 6.15, 7.15, 4.5))
        b.slab(f"fork-{side}", "frame", [(0.39, 0.19), (0.425, 0.19), (0.44, 0.075), (0.42, 0.055), (0.405, 0.075)], *sorted((s * 0.0195, s * 0.0295)), "brown-black", "alu-stem", (1.5 if far else 1.9, 8.3, 0.6))
        b.slab(f"strut-{side}", "frame", [(-0.165, 0.06), (-0.04, 0.058), (-0.03, 0.085), (-0.12, 0.092)], *sorted((s * 0.0195, s * 0.0295)), "brown-black", "alu-deck", (1.5 if far else 1.9, 0.7, 0.58))
    for end, x in WHEELS:
        b.slab(f"wheel-{end}", f"wheel-{end}", arc(x, 0.0725, 0.0725, 0.0725, n=28), -0.015, 0.015, "brown-black", "pu-wheel", (1.6, 8.2 if end == "front" else 0.5, 0.4))
        b.slab(f"hub-{end}", f"wheel-{end}", arc(x, 0.0725, 0.032, 0.032, n=16), -0.0185, 0.0185, "mustard-flat", "pu-wheel", (1.95, 8.21 if end == "front" else 0.51, 0.41))
        b.slab(f"hub-star-{end}", f"wheel-{end}", [(x + 0.026, 0.0725), (x + 0.007, 0.0795), (x, 0.0985), (x - 0.007, 0.0795), (x - 0.026, 0.0725), (x - 0.007, 0.0655), (x, 0.0465), (x + 0.007, 0.0655)], -0.0195, 0.0195, "brown-black", "pu-wheel", (1.96, 8.22 if end == "front" else 0.52, 0.42), role="detail")
    b.loft("deck", "frame", "along", [(-0.06, 0.07, 0.015, 0.03, 4), (-0.02, 0.07, 0.015, 0.056, 4), (0.2, 0.07, 0.015, 0.06, 4), (0.285, 0.07, 0.015, 0.03, 4)], "burnt-orange", "alu-deck", (1.5, 8, 0.5))
    b.slab("fender", "frame", arc(-0.14, 0.0725, 0.09, 0.09, 12, 156, n=10) + arc(-0.14, 0.0725, 0.078, 0.078, 156, 12, n=10), -0.022, 0.022, "burnt-orange-flat", "alu-deck", (1.55, 0.6, 0.55))
    b.slab("neck-arm", "frame", [(0.25, 0.06), (0.3, 0.058), (0.38, 0.1), (0.425, 0.17), (0.418, 0.25), (0.388, 0.25), (0.385, 0.18), (0.35, 0.125), (0.29, 0.09), (0.25, 0.085)], -0.017, 0.017, "brown-black", "alu-stem", (1.7, 8.1, 0.6))
    b.loft("stem", "frame", "path", [(0.405, 0.16, 0.021, 0.021, 2), (0.35, 0.47, 0.017, 0.017, 2), (0.294, 0.792, 0.013, 0.013, 2)], "brown-black", "alu-stem", (1.75, 8.4, 0.7))
    b.loft("clamp", "frame", "path", [(0.353, 0.455, 0.024, 0.024, 2), (0.3455, 0.497, 0.024, 0.024, 2)], "mustard-flat", "alu-stem", (1.76, 8.41, 0.71))
    b.slab("handlebar", "frame", arc(BAR[0], BAR[1], 0.013, 0.013, n=10), -0.07, 0.07, "brown-black", "alu-stem", (1.8, 7.1, 4.4))
    b.loft("hem", "pelvis", "upright", [(0.6, 0.0, 0.095, 0.128, 4), (0.68, 0.0, 0.088, 0.115, 4), (0.75, 0.0, 0.075, 0.092, 4)], "teal", "zip-jacket", (3, 3, 3))
    b.loft("torso", "torso", "upright", [(0.7, 0.0, 0.07, 0.088, 3.5), (0.85, 0.002, 0.082, 0.108, 3.5), (1.0, 0.004, 0.092, 0.126, 3.5), (1.04, 0.004, 0.086, 0.128, 3.5), (1.07, 0.0, 0.06, 0.09, 3.5), (1.085, 0.0, 0.035, 0.055, 3)], "teal", "zip-jacket", 4)
    b.loft("zip", "torso", "upright", [(0.72, 0.068, 0.006, 0.01, 4), (0.86, 0.08, 0.006, 0.01, 4), (1.0, 0.092, 0.006, 0.01, 4)], "mustard-flat", "zip-jacket", (3.95, 4.1, 3.95))
    b.loft("backpack", "torso", "upright", [(0.75, -0.13, 0.06, 0.1, 3), (0.82, -0.135, 0.066, 0.115, 3), (0.98, -0.132, 0.062, 0.112, 3), (1.05, -0.12, 0.045, 0.09, 3)], "burnt-orange", "nylon-backpack", (3.9, 1.9, 3.8))
    b.loft("backpack-pocket", "torso", "upright", [(0.77, -0.196, 0.022, 0.07, 3), (0.86, -0.2, 0.024, 0.082, 3), (0.92, -0.196, 0.018, 0.07, 3)], "burnt-orange-flat", "nylon-backpack", (3.95, 1.85, 3.75), role="detail")
    b.turned("neck", "neck", [(-0.02, 0), (-0.02, 0.034), (0.1, 0.032), (0.1, 0)], "cream", "skin-child", (3.8, 3.5, 4.5), role="detail")
    b.turned("collar", "neck", [(-0.03, 0), (-0.03, 0.06), (0.0, 0.058), (0.035, 0.042), (0.035, 0)], "teal-flat", "zip-jacket", (4.05, 4.2, 4.6), role="detail")
    b.turned("head", "head", [(-0.07, 0), (-0.06, 0.045), (-0.03, 0.075), (0.02, 0.09), (0.07, 0.085), (0.105, 0.055), (0.12, 0)], "cream", "skin-child", (5, 6, 7), role="detail", flat=0.78)
    b.loft("nose", "head", "own", [(0.02, -0.086, 0.003, 0.003, 3), (0.002, -0.093, 0.009, 0.007, 3), (-0.006, -0.094, 0.011, 0.008, 3)], "cream", "skin-child", (5.05, 6.2, 7.05), role="detail")
    b.loft("mouth", "head", "own", [(-0.04, -0.068, 0.004, 0.014, 2), (-0.033, -0.07, 0.004, 0.016, 2)], "brown-black", "skin-child", (5.2, 6.3, 6.8), role="detail")
    b.loft("hair-nape", "head", "upright", [(1.15, -0.052, 0.036, 0.062, 2.5), (1.205, -0.048, 0.046, 0.072, 2.5)], "brown-black", "hair-blond", (5.05, 5.8, 6.9), role="detail")
    b.loft("ponytail", "head", "path", [(-0.078, 1.2, 0.012, 0.012, 2), (-0.106, 1.15, 0.026, 0.022, 2), (-0.12, 1.09, 0.022, 0.018, 2), (-0.128, 1.03, 0.006, 0.006, 2)], "brown-black", "hair-blond", (5.1, 5.7, 6.8), role="detail")
    b.loft("helmet", "head", "upright", [(1.208, 0.008, 0.122, 0.097, 2.5), (1.26, 0.002, 0.116, 0.094, 2.5), (1.3, 0.0, 0.085, 0.07, 2.5), (1.3145, 0.0, 0.04, 0.035, 2)], "mustard", "helmet-eps", (5.3, 6.4, 7.3))
    b.close(
        {
            "essence": {"en": "A schoolchild from a mid-century road-safety poster: a teal jacket wedge with a flared hem and a mustard zip, brown-black leggings tapers in pointed mustard sneakers, an egg head with rouge dots under a mustard helmet dome, a ponytail, a burnt-orange satchel; the scooter is a burnt-orange surfboard deck with a round fender, a brown-black boomerang neck and needle stem with a mustard clamp, mustard grips and hubcaps with a star.", "de": "Ein Schulkind von einem Verkehrssicherheitsplakat der Jahrhundertmitte: petrolfarbener Jackenkeil mit ausgestelltem Saum und senfgelbem Reissverschluss, braunschwarze Leggingskegel in spitzen senfgelben Turnschuhen, Eierkopf mit Rougepunkten unter senfgelber Helmkuppel, Pferdeschwanz, gebranntoranger Schulranzen; der Roller ist ein gebranntoranges Surfbrett mit rundem Schutzblech, braunschwarzem Bumeranghals und Nadelstange mit senfgelber Klemme, senfgelben Griffen und Radkappen mit Stern."},
            "proportions": {"en": "Stature 1.31 m with helmet, joints and limb lengths of the rig; shoulders 0.26 m, waist 0.18 m; limbs taper by about a third; wheels 145 mm, wheelbase 0.56 m, bar 0.34 m wide at 0.78 m, as measured.", "de": "Körperhöhe 1,31 m mit Helm, Gelenke und Gliederlängen des Rigs; Schultern 0,26 m, Taille 0,18 m; die Glieder verjüngen sich um etwa ein Drittel; Räder 145 mm, Radstand 0,56 m, Lenker 0,34 m breit auf 0,78 m, wie gemessen."},
            "simplified": {"en": "Every limb segment is one lathe-turned taper, the hand one flat mitten, the head a turned egg; jacket, hem, satchel, helmet and shoes are boxy or soft bodies; the scooter is plates swept across the frame and a tapered needle, so the three views and the body are one figure in every pose.", "de": "Jedes Gliedsegment ist ein gedrechselter Kegel, die Hand ein flacher Fäustling, der Kopf ein gedrechseltes Ei; Jacke, Saum, Ranzen, Helm und Schuhe sind kantige oder weiche Körper; der Roller besteht aus quer gezogenen Platten und einer konischen Nadel, sodass die drei Ansichten und der Körper in jeder Pose eine Figur sind."},
            "omitted": {"en": "Fingers, ears, helmet straps, backpack straps, buttons, laces, grip tape, axles, hinge pin, brake pad and clamp lever.", "de": "Finger, Ohren, Helmriemen, Rucksackträger, Knöpfe, Schnürsenkel, Griptape, Achsen, Gelenkbolzen, Bremsbelag und Klemmhebel."},
        }
    )


def s100():
    b.sheet(100)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.065
        b.turned(f"thigh-{side}", f"thigh-{side}", taper(0.302, 0.055, 0.04, n=3), "brown-black", "leggings-knit", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", taper(0.288, 0.04, 0.027, n=3), "brown-black", "leggings-knit", (1.1 + d, 1.1, 1.4))
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(-0.058, 0.03, 0.03, 0.02, 3), (-0.02, 0.035, 0.035, 0.034, 4), (0.04, 0.032, 0.032, 0.037, 4), (0.095, 0.02, 0.02, 0.036, 4)], "mustard-flat", "sneaker-textile", (1.2 + d, 2.5, 1), side=z)
        b.loft(f"shoe-tip-{side}", f"toe-{side}", "along", [(0.09, 0.02, 0.02, 0.036, 4), (0.155, 0.008, 0.008, 0.012, 3)], "mustard-flat", "sneaker-textile", (1.21 + d, 2.6, 1.01), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", taper(0.2286, 0.042, 0.033, n=3), "teal-flat", "zip-jacket", (0.5 if far else 6, 5, 5), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", taper(0.1794, 0.033, 0.026, n=3), "teal-flat", "zip-jacket", (0.51 if far else 6.1, 7, 5.1), role="detail")
        b.turned(f"hand-{side}", f"hand-{side}", [(-0.018, 0), (-0.018, 0.019), (0.035, 0.028), (0.072, 0.022), (0.092, 0)], "cream", "skin-child", (0.49 if far else 6.2, 7.2, 5.2), role="detail", flat=0.6)
        b.loft(f"eye-{side}", "head", "own", [(0.015, -0.077, 0.003, 0.004, 2), (0.03, -0.08, 0.007, 0.012, 2), (0.045, -0.077, 0.003, 0.004, 2)], "brown-black", "hair-blond", (5.2, 6.3, 6.8), role="detail", side=s * 0.03)
        b.slab(f"grip-{side}", "frame", arc(BAR[0], BAR[1], 0.02, 0.02, n=8), *sorted((s * 0.06, s * 0.172)), "mustard-flat", "rubber-grip", (0.45 if far else 6.15, 7.15, 4.5))
        b.slab(f"fork-{side}", "frame", [(0.39, 0.19), (0.425, 0.19), (0.44, 0.075), (0.42, 0.055), (0.405, 0.075)], *sorted((s * 0.0195, s * 0.0395)), "brown-black", "alu-stem", (1.5 if far else 1.9, 8.3, 0.6))
    for end, x in WHEELS:
        b.slab(f"wheel-{end}", f"wheel-{end}", arc(x, 0.0725, 0.0725, 0.0725, n=20), -0.015, 0.015, "brown-black", "pu-wheel", (1.6, 8.2 if end == "front" else 0.5, 0.4))
        b.slab(f"hub-{end}", f"wheel-{end}", arc(x, 0.0725, 0.034, 0.034, n=12), -0.0185, 0.0185, "mustard-flat", "pu-wheel", (1.95, 8.21 if end == "front" else 0.51, 0.41))
    b.loft("deck", "frame", "along", [(-0.06, 0.07, 0.015, 0.03, 4), (-0.02, 0.07, 0.015, 0.056, 4), (0.2, 0.07, 0.015, 0.06, 4), (0.285, 0.07, 0.015, 0.03, 4)], "burnt-orange", "alu-deck", (1.5, 8, 0.5))
    b.slab("fender", "frame", arc(-0.14, 0.0725, 0.094, 0.094, 12, 156, n=6) + arc(-0.14, 0.0725, 0.076, 0.076, 156, 12, n=6), -0.022, 0.022, "burnt-orange-flat", "alu-deck", (1.55, 0.6, 0.55))
    b.slab("neck-arm", "frame", [(0.25, 0.06), (0.3, 0.058), (0.38, 0.1), (0.425, 0.17), (0.418, 0.25), (0.388, 0.25), (0.35, 0.125), (0.25, 0.085)], -0.017, 0.017, "brown-black", "alu-stem", (1.7, 8.1, 0.6))
    b.loft("stem", "frame", "path", [(0.405, 0.16, 0.021, 0.021, 2), (0.294, 0.792, 0.014, 0.014, 2)], "brown-black", "alu-stem", (1.75, 8.4, 0.7))
    b.slab("handlebar", "frame", arc(BAR[0], BAR[1], 0.014, 0.014, n=8), -0.07, 0.07, "brown-black", "alu-stem", (1.8, 7.1, 4.4))
    b.loft("hem", "pelvis", "upright", [(0.6, 0.0, 0.095, 0.128, 4), (0.75, 0.0, 0.075, 0.092, 4)], "teal-flat", "zip-jacket", (3, 3, 3))
    b.loft("torso", "torso", "upright", [(0.7, 0.0, 0.07, 0.088, 3.5), (1.0, 0.004, 0.092, 0.126, 3.5), (1.045, 0.004, 0.086, 0.128, 3.5), (1.085, 0.0, 0.04, 0.06, 3)], "teal", "zip-jacket", 4)
    b.loft("backpack", "torso", "upright", [(0.75, -0.14, 0.07, 0.1, 3), (0.86, -0.15, 0.076, 0.115, 3), (1.05, -0.125, 0.05, 0.09, 3)], "burnt-orange", "nylon-backpack", (3.9, 1.9, 3.8))
    b.turned("head", "head", [(-0.11, 0), (-0.11, 0.034), (-0.06, 0.04), (-0.03, 0.075), (0.02, 0.09), (0.07, 0.085), (0.12, 0)], "cream", "skin-child", (5, 6, 7), role="detail", flat=0.78)
    b.loft("hair-nape", "head", "upright", [(1.15, -0.052, 0.036, 0.062, 2.5), (1.205, -0.048, 0.046, 0.072, 2.5)], "brown-black", "hair-blond", (5.05, 5.8, 6.9), role="detail")
    b.loft("ponytail", "head", "path", [(-0.078, 1.2, 0.014, 0.014, 2), (-0.108, 1.14, 0.028, 0.024, 2), (-0.128, 1.03, 0.008, 0.008, 2)], "brown-black", "hair-blond", (5.1, 5.7, 6.8), role="detail")
    b.loft("helmet", "head", "upright", [(1.208, 0.008, 0.122, 0.097, 2.5), (1.265, 0.002, 0.112, 0.092, 2.5), (1.3145, 0.0, 0.045, 0.04, 2)], "mustard", "helmet-eps", (5.3, 6.4, 7.3))
    b.close(
        {
            "essence": {"en": "The poster child of 1:50 with a coarser cut: teal jacket wedge and flared hem, brown-black leggings tapers in pointed mustard sneakers, egg head under the mustard helmet dome with the ponytail, burnt-orange satchel; the scooter keeps its surfboard deck, round fender, boomerang neck, needle stem, mustard grips and hubcaps.", "de": "Das Plakatkind von 1:50 mit gröberem Schnitt: petrolfarbener Jackenkeil und ausgestellter Saum, braunschwarze Leggingskegel in spitzen senfgelben Turnschuhen, Eierkopf unter der senfgelben Helmkuppel mit Pferdeschwanz, gebranntoranger Ranzen; der Roller behält Surfbrett, rundes Schutzblech, Bumeranghals, Nadelstange, senfgelbe Griffe und Radkappen."},
            "proportions": {"en": "Stature, joints and wheel positions as 1:50; the fork plates are drawn 20 mm thick and the fender 18 mm so they print; the eye lozenges are enlarged to 24 by 30 mm.", "de": "Körperhöhe, Gelenke und Radpositionen wie 1:50; die Gabelplatten sind 20 mm und das Schutzblech 18 mm dick gezeichnet, damit sie drucken; die Augenrauten sind auf 24 mal 30 mm vergrössert."},
            "simplified": {"en": "Against 1:50: nose and neck merged into the egg of the head, collar into the jacket, the satchel pocket into the satchel, the clamp into the stem; sleeves and hem are printed solid without halftone.", "de": "Gegenüber 1:50: Nase und Hals im Ei des Kopfes aufgegangen, Kragen in der Jacke, Ranzentasche im Ranzen, Klemme in der Stange; Ärmel und Saum sind ohne Raster im Vollton gedruckt."},
            "omitted": {"en": "Against 1:50: mouth, rouge dots, zip, hub stars and the rear struts.", "de": "Gegenüber 1:50: Mund, Rougepunkte, Reissverschluss, Nabensterne und die hinteren Streben."},
        }
    )


def s200():
    b.sheet(200)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.065
        b.turned(f"thigh-{side}", f"thigh-{side}", [(-0.05, 0), (0.0, 0.055), (0.302, 0.04), (0.302, 0)], "brown-black", "leggings-knit", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", [(-0.036, 0), (0.0, 0.04), (0.288, 0.028), (0.288, 0)], "brown-black", "leggings-knit", (1.1 + d, 1.1, 1.4))
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(-0.058, 0.03, 0.03, 0.024, 3), (0.0, 0.035, 0.035, 0.037, 4), (0.08, 0.025, 0.025, 0.037, 4), (0.155, 0.012, 0.012, 0.02, 3)], "mustard-flat", "sneaker-textile", (1.2 + d, 2.5, 1), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", [(-0.036, 0), (0.0, 0.042), (0.2286, 0.034), (0.2286, 0)], "teal-flat", "zip-jacket", (0.5 if far else 6, 5, 5))
        b.turned(f"forearm-{side}", f"forearm-{side}", [(-0.03, 0), (0.0, 0.034), (0.1794, 0.028), (0.1794, 0)], "teal-flat", "zip-jacket", (0.51 if far else 6.1, 7, 5.1))
        b.turned(f"hand-{side}", f"hand-{side}", [(-0.015, 0), (-0.015, 0.024), (0.04, 0.03), (0.092, 0)], "cream", "skin-child", (0.49 if far else 6.2, 7.2, 5.2), flat=0.85)
    for end, x in WHEELS:
        b.slab(f"wheel-{end}", f"wheel-{end}", arc(x, 0.0725, 0.0725, 0.0725, n=14), -0.018, 0.018, "brown-black", "pu-wheel", (1.6, 8.2 if end == "front" else 0.5, 0.4))
    b.loft("deck", "frame", "along", [(-0.06, 0.07, 0.018, 0.04, 4), (0.0, 0.07, 0.018, 0.06, 4), (0.285, 0.07, 0.018, 0.045, 4)], "burnt-orange-flat", "alu-deck", (1.5, 8, 0.5))
    b.loft("stem", "frame", "path", [(0.27, 0.07, 0.02, 0.02, 2), (0.405, 0.16, 0.02, 0.02, 2), (0.294, 0.792, 0.018, 0.018, 2)], "brown-black", "alu-stem", (1.75, 8.4, 0.7))
    b.slab("handlebar", "frame", arc(BAR[0], BAR[1], 0.018, 0.018, n=6), -0.172, 0.172, "brown-black", "alu-stem", (1.8, 7.1, 4.4))
    b.loft("hem", "pelvis", "upright", [(0.6, 0.0, 0.095, 0.128, 4), (0.75, 0.0, 0.075, 0.092, 4)], "teal-flat", "zip-jacket", (3, 3, 3))
    b.loft("torso", "torso", "upright", [(0.7, 0.0, 0.07, 0.088, 3.5), (1.03, 0.004, 0.092, 0.128, 3.5), (1.085, 0.0, 0.05, 0.07, 3.5)], "teal-flat", "zip-jacket", 4)
    b.loft("backpack", "torso", "upright", [(0.75, -0.14, 0.07, 0.1, 3), (0.86, -0.15, 0.076, 0.115, 3), (1.05, -0.125, 0.05, 0.09, 3)], "burnt-orange-flat", "nylon-backpack", (3.9, 1.9, 3.8))
    b.turned("head", "head", [(-0.11, 0), (-0.11, 0.036), (-0.04, 0.07), (0.03, 0.09), (0.12, 0)], "cream", "skin-child", (5, 6, 7), role="detail", flat=0.78)
    b.loft("helmet", "head", "upright", [(1.185, 0.006, 0.122, 0.097, 2.5), (1.26, 0.002, 0.112, 0.092, 2.5), (1.3145, 0.0, 0.05, 0.045, 2)], "mustard-flat", "helmet-eps", (5.3, 6.4, 7.3))
    b.close(
        {
            "essence": {"en": "A stencil of the child on the scooter: teal jacket wedge with flared hem, brown-black leg tapers on mustard shoe wedges, cream egg head under the mustard helmet, burnt-orange satchel and deck, a brown-black bent stem with a T-bar and two wheel discs.", "de": "Das Kind auf dem Roller als Schablone: petrolfarbener Jackenkeil mit ausgestelltem Saum, braunschwarze Beinkegel auf senfgelben Schuhkeilen, cremefarbener Eierkopf unter dem senfgelben Helm, gebranntoranger Ranzen und Trittbrett, braunschwarze geknickte Stange mit T-Lenker und zwei Radscheiben."},
            "proportions": {"en": "Stature, joints and wheel positions as 1:50; thin carriers are thickened to at least 36 mm so they print: stem 36 to 40 mm, handlebar 36 mm, wheels 36 mm wide, deck 36 mm thick; the mitten is 51 mm thick.", "de": "Körperhöhe, Gelenke und Radpositionen wie 1:50; dünne Träger sind auf mindestens 36 mm verstärkt, damit sie drucken: Stange 36 bis 40 mm, Lenker 36 mm, Räder 36 mm breit, Trittbrett 36 mm dick; der Fäustling ist 51 mm dick."},
            "simplified": {"en": "Against 1:100: shoe and toe as one wedge on the foot, neck arm and fork merged into one bent stem from the deck, grips into the handlebar, hubcaps into the wheels; every colour is printed solid; only the head keeps a key line.", "de": "Gegenüber 1:100: Schuh und Spitze als ein Keil am Fuss, Hals und Gabel in einer geknickten Stange ab Trittbrett aufgegangen, Griffe im Lenker, Radkappen in den Rädern; jede Farbe ist im Vollton gedruckt; nur der Kopf behält eine Konturlinie."},
            "omitted": {"en": "Against 1:100: eyes, ponytail, nape hair, fender and the key lines of sleeves and hands.", "de": "Gegenüber 1:100: Augen, Pferdeschwanz, Nackenhaar, Schutzblech und die Konturlinien von Ärmeln und Händen."},
        }
    )


def s500():
    b.sheet(500)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.065
        b.turned(f"thigh-{side}", f"thigh-{side}", [(-0.05, 0), (0.0, 0.055), (0.302, 0.044), (0.302, 0)], "brown-black", "leggings-knit", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", [(-0.036, 0), (0.0, 0.044), (0.293, 0.04), (0.293, 0)], "brown-black", "leggings-knit", (1.1 + d, 1.1, 1.4))
        b.loft(f"shoe-{side}", f"foot-{side}", "along", [(-0.058, 0.04, 0.04, 0.04, 3), (0.03, 0.04, 0.04, 0.04, 4), (0.155, 0.02, 0.02, 0.036, 3)], "brown-black", "sneaker-textile", (1.2 + d, 2.5, 1), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", [(-0.036, 0), (0.0, 0.044), (0.2286, 0.04), (0.2286, 0)], "teal-flat", "zip-jacket", (0.5 if far else 6, 5, 5))
        b.turned(f"forearm-{side}", f"forearm-{side}", [(-0.03, 0), (0.0, 0.04), (0.23, 0.04), (0.265, 0)], "teal-flat", "zip-jacket", (0.51 if far else 6.1, 7, 5.1))
    for end, x in WHEELS:
        b.slab(f"wheel-{end}", f"wheel-{end}", arc(x, 0.0725, 0.0725, 0.0725, n=10), -0.04, 0.04, "brown-black", "pu-wheel", (1.6, 8.2 if end == "front" else 0.5, 0.4))
    b.loft("deck", "frame", "along", [(-0.06, 0.052, 0.04, 0.05, 4), (0.285, 0.052, 0.04, 0.06, 4)], "burnt-orange-flat", "alu-deck", (1.5, 8, 0.5))
    b.loft("stem", "frame", "path", [(0.27, 0.07, 0.04, 0.04, 2), (0.405, 0.16, 0.04, 0.04, 2), (0.294, 0.792, 0.04, 0.04, 2)], "brown-black", "alu-stem", (1.75, 8.4, 0.7))
    b.slab("handlebar", "frame", arc(BAR[0], BAR[1], 0.04, 0.04, n=6), -0.172, 0.172, "brown-black", "alu-stem", (1.8, 7.1, 4.4))
    b.loft("torso", "torso", "upright", [(0.6, 0.0, 0.092, 0.126, 4), (0.72, 0.0, 0.074, 0.092, 3.5), (1.03, 0.004, 0.092, 0.128, 3.5), (1.085, 0.0, 0.05, 0.07, 3.5)], "teal-flat", "zip-jacket", 4)
    b.loft("backpack", "torso", "upright", [(0.75, -0.14, 0.07, 0.105, 3), (1.05, -0.135, 0.07, 0.105, 3)], "burnt-orange-flat", "nylon-backpack", (3.9, 1.9, 3.8))
    b.turned("head", "head", [(-0.11, 0), (-0.11, 0.04), (-0.03, 0.075), (0.03, 0.09), (0.12, 0)], "cream", "skin-child", (5, 6, 7), role="detail", flat=0.78)
    b.loft("helmet", "head", "upright", [(1.185, 0.004, 0.12, 0.097, 2.5), (1.3145, 0.0, 0.06, 0.055, 2.5)], "mustard-flat", "helmet-eps", (5.3, 6.4, 7.3))
    b.close(
        {
            "essence": {"en": "A pictogram of the child on the scooter, 2.6 mm tall: a teal wedge with a flared hem, brown-black legs, a cream head under the mustard helmet, a burnt-orange satchel and deck, a brown-black stem with a T-bar and two wheel discs.", "de": "Das Kind auf dem Roller als Piktogramm, 2,6 mm hoch: petrolfarbener Keil mit ausgestelltem Saum, braunschwarze Beine, cremefarbener Kopf unter dem senfgelben Helm, gebranntoranger Ranzen und Trittbrett, braunschwarze Stange mit T-Lenker und zwei Radscheiben."},
            "proportions": {"en": "Stature, joints and wheel positions as 1:50; everything thin is drawn 80 mm thick so it prints: shanks, sleeves and forearms 80 mm, stem and handlebar 80 mm, wheels 80 mm wide, deck 80 mm thick (its top 7 mm higher), shoes 80 mm high; the forearm runs on as the hand, 0.27 m from the elbow.", "de": "Körperhöhe, Gelenke und Radpositionen wie 1:50; alles Dünne ist 80 mm dick gezeichnet, damit es druckt: Unterschenkel, Ärmel und Unterarme 80 mm, Stange und Lenker 80 mm, Räder 80 mm breit, Trittbrett 80 mm dick (Oberkante 7 mm höher), Schuhe 80 mm hoch; der Unterarm läuft als Hand weiter, 0,27 m ab Ellbogen."},
            "simplified": {"en": "Against 1:200: hem merged into the jacket wedge, hand into the forearm; the shoes take the brown-black of the legs, so three inks remain on cream besides the mustard helmet (230 mm, the one accent large enough for a pictogram), all solid.", "de": "Gegenüber 1:200: Saum im Jackenkeil aufgegangen, Hand im Unterarm; die Schuhe nehmen das Braunschwarz der Beine an, sodass neben dem senfgelben Helm (230 mm, der einzige Akzent, der für ein Piktogramm gross genug ist) drei Farben auf Creme bleiben, alle im Vollton."},
            "omitted": {"en": "Against 1:200: the mustard of the shoes; nothing else.", "de": "Gegenüber 1:200: das Senfgelb der Schuhe; sonst nichts."},
        }
    )


s50()
s100()
s200()
s500()
b.write({"en": "Drawn as a schoolchild of a mid-century road-safety poster in four spot inks on cream: teal jacket wedge, mustard helmet and sneakers, burnt-orange satchel and scooter deck, brown-black leggings, stem and wheels; one figure for the drawing and the body at every scale.", "de": "Als Schulkind eines Verkehrssicherheitsplakats der Jahrhundertmitte in vier Schmuckfarben auf Creme gezeichnet: petrolfarbener Jackenkeil, senfgelber Helm und Turnschuhe, gebranntoranger Ranzen und Trittbrett, braunschwarze Leggings, Stange und Räder; eine Figur für Zeichnung und Körper in jedem Maßstab."})
