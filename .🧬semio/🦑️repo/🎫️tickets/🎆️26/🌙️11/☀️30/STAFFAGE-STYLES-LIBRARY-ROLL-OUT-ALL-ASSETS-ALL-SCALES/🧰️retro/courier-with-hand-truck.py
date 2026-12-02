"""📦 Retro courier with hand truck: the hand-set drawing and body of `👤️humans/courier-with-hand-truck` at 1:50, 1:100, 1:200 and 1:500.

Every number is set by hand for this figure (rest-pose model metres: x ahead, y up, z left). The hand truck and the
parcels are drawn in the frame of their bone (u up the rails from the axle at x 0.95, y 0.13, leaning back at 45
degrees; v towards the courier's feet, so the load lies at negative v), one function per scale.
Run: python3 courier-with-hand-truck.py (needs `🗑️generated/retro/b/study-courier-with-hand-truck.json` of `retro-b-study.ts`).
"""
from retro_b_board import Board, arc, taper

b = Board("courier-with-hand-truck", "👤️humans/courier-with-hand-truck")
SIDES = (("l", 1, True), ("r", -1, False))
AXLE = (0.95, 0.13)


def box(u0, u1, v0, v1):
    return [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]


def s50():
    b.sheet(50)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.095
        b.turned(f"thigh-{side}", f"thigh-{side}", taper(0.444, 0.088, 0.062), "teal", "cotton-workwear", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", taper(0.36, 0.062, 0.048), "teal", "cotton-workwear", (1.1 + d, 1.1, 1.4))
        b.turned(f"boot-shaft-{side}", f"shank-{side}", [(0.3, 0), (0.3, 0.053), (0.445, 0.049), (0.445, 0)], "brown-black", "leather-work-boot", (1.15 + d, 1.15, 1.45))
        b.loft(f"boot-{side}", f"foot-{side}", "along", [(-0.066, 0.05, 0.05, 0.03, 3), (-0.03, 0.054, 0.054, 0.045, 4), (0.05, 0.05, 0.05, 0.053, 4), (0.12, 0.04, 0.04, 0.053, 4), (0.186, 0.034, 0.034, 0.052, 4)], "brown-black", "leather-work-boot", (1.2 + d, 2.5, 1), side=z)
        b.loft(f"boot-toe-{side}", f"toe-{side}", "along", [(0.18, 0.034, 0.034, 0.052, 4), (0.225, 0.028, 0.028, 0.044, 3.5), (0.252, 0.018, 0.018, 0.025, 3)], "brown-black", "leather-work-boot", (1.21 + d, 2.6, 1.01), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", taper(0.337, 0.06, 0.046), "burnt-orange", "hivis-softshell", (0.5 if far else 6, 5, 5), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", taper(0.265, 0.046, 0.036), "burnt-orange", "hivis-softshell", (0.51 if far else 6.1, 5.5, 5.1), role="detail")
        b.turned(f"glove-{side}", f"hand-{side}", [(-0.03, 0), (-0.03, 0.036), (0.0, 0.034), (0.04, 0.044), (0.09, 0.04), (0.122, 0.02), (0.128, 0)], "brown-black", "fabric-glove", (0.49 if far else 6.2, 5.6, 5.3), flat=0.7)
        b.loft(f"eye-{side}", "head", "own", [(0.036, -0.085, 0.002, 0.003, 2), (0.049, -0.088, 0.006, 0.009, 2), (0.062, -0.085, 0.002, 0.003, 2)], "brown-black", "hair", (5.2, 6.3, 6.8), role="detail", side=s * 0.032)
        b.loft(f"rail-{side}", "hand-truck", "own", [(-0.115, -0.14, 0.018, 0.018, 2), (1.0065, -0.14, 0.012, 0.012, 2)], "brown-black", "steel-tube", (0.35 if far else 6.5, 7.1, 2), side=s * 0.1465)
        b.slab(f"strut-{side}", "hand-truck", [(0.085, -0.15), (0.115, -0.13), (0.012, 0.012), (-0.012, -0.012)], *sorted((s * 0.135, s * 0.165)), "brown-black", "steel-tube", (0.36 if far else 6.55, 7.3, 0.55), world=False)
        b.slab(f"wheel-{side}", "truck-lift", arc(AXLE[0], AXLE[1], 0.13, 0.13, n=32), *sorted((s * 0.2, s * 0.285)), "brown-black", "tyre-rubber", (0.3 if far else 6.6, 7.4, 0.4))
        b.slab(f"hub-{side}", "truck-lift", arc(AXLE[0], AXLE[1], 0.062, 0.062, n=18), *sorted((s * 0.196, s * 0.289)), "cream", "steel-tube", (0.31 if far else 6.65, 7.45, 0.45), role="detail")
    b.loft("seat", "pelvis", "upright", [(0.85, -0.008, 0.118, 0.17, 4), (0.95, -0.008, 0.118, 0.168, 4), (1.0, -0.008, 0.1, 0.14, 4)], "teal", "cotton-workwear", (3, 2, 3))
    b.loft("torso", "torso", "upright", [(0.93, 0.0, 0.105, 0.15, 3.5), (1.1, 0.002, 0.115, 0.16, 3.5), (1.4, 0.004, 0.135, 0.2, 3.5), (1.47, 0.004, 0.13, 0.203, 3.5), (1.52, 0.0, 0.1, 0.18, 3.5), (1.55, -0.004, 0.06, 0.09, 3)], "burnt-orange", "hivis-softshell", 4)
    b.loft("band-low", "torso", "upright", [(1.065, 0.0015, 0.116, 0.161, 3.5), (1.115, 0.002, 0.119, 0.165, 3.5)], "cream", "hivis-softshell", (4.1, 4.1, 3.9))
    b.loft("band-high", "torso", "upright", [(1.165, 0.003, 0.1223, 0.1717, 3.5), (1.215, 0.0035, 0.1257, 0.1783, 3.5)], "cream", "hivis-softshell", (4.1, 4.1, 3.9))
    b.turned("neck", "neck", [(-0.04, 0), (-0.04, 0.05), (0.12, 0.045), (0.12, 0)], "cream", "skin", (3.8, 3.5, 4.5), role="detail")
    b.turned("collar", "neck", [(-0.01, 0), (-0.01, 0.078), (0.02, 0.072), (0.05, 0.052), (0.05, 0)], "burnt-orange-flat", "hivis-softshell", (4.05, 4.2, 4.6), role="detail")
    b.turned("head", "head", [(-0.058, 0), (-0.05, 0.045), (-0.015, 0.08), (0.04, 0.097), (0.09, 0.09), (0.14, 0.06), (0.165, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.8)
    b.loft("nose", "head", "own", [(0.045, -0.093, 0.003, 0.003, 3), (0.02, -0.102, 0.012, 0.008, 3), (0.006, -0.104, 0.016, 0.011, 3)], "cream", "skin", (5.05, 6.2, 7.05), role="detail")
    b.loft("mouth", "head", "own", [(-0.03, -0.072, 0.004, 0.018, 2), (-0.022, -0.074, 0.004, 0.021, 2)], "brown-black", "skin", (5.2, 6.3, 6.8), role="detail")
    b.loft("hair", "head", "upright", [(1.63, -0.03, 0.045, 0.07, 2.5), (1.7, -0.025, 0.058, 0.078, 2.5)], "brown-black", "hair", (5.1, 5.8, 7.05), role="detail")
    b.loft("cap", "head", "upright", [(1.715, 0.016, 0.1, 0.086, 2.8), (1.77, 0.016, 0.098, 0.085, 3), (1.819, 0.012, 0.08, 0.07, 3.2)], "teal", "wool-cap", (5.3, 6.4, 7.3))
    b.loft("cap-cuff", "head", "upright", [(1.702, 0.016, 0.103, 0.088, 2.8), (1.728, 0.016, 0.103, 0.088, 2.8)], "mustard-flat", "wool-cap", (5.35, 6.45, 7.25))
    b.loft("cap-peak", "head", "along", [(0.09, 1.703, 0.009, 0.07, 3), (0.15, 1.699, 0.008, 0.066, 3), (0.19, 1.695, 0.006, 0.04, 2.5)], "brown-black", "wool-cap", (5.4, 6.5, 7.2))
    b.slab("handle", "hand-truck", arc(1.005, -0.14, 0.016, 0.016, n=10), -0.16, 0.16, "brown-black", "steel-tube", (0.97, 7, 5.2), world=False)
    b.loft("board", "hand-truck", "own", [(0.3, -0.14, 0.008, 0.1, 3), (0.5, -0.14, 0.008, 0.14, 3), (0.75, -0.14, 0.008, 0.14, 3), (0.9, -0.14, 0.008, 0.1, 3)], "teal-flat", "steel-tube", (0.9, 7.2, 2.1))
    b.slab("plate", "hand-truck", [(-0.135, -0.12), (-0.125, -0.405), (-0.11, -0.405), (-0.095, -0.12)], -0.16, 0.16, "brown-black", "steel-tube", (0.92, 7.5, 0.5), world=False)
    b.slab("axle", "truck-lift", arc(AXLE[0], AXLE[1], 0.012, 0.012, n=8), -0.2, 0.2, "brown-black", "steel-tube", (0.25, 7.35, 0.3))
    for id, (u0, u1, v0, half), swatch, role, (ze, zf, zp) in (("a", (-0.122, 0.278, -0.5615, 0.23), "mustard", "body", (1, 8.2, 2.2)), ("b", (0.278, 0.578, -0.5215, 0.2), "cream", "detail", (1.02, 8.1, 2.4)), ("c", (0.578, 0.812, -0.4455, 0.18), "mustard", "body", (1.04, 8, 2.6))):
        b.slab(f"parcel-{id}", "parcels", box(u0, u1, v0, -0.1535), -half, half, swatch, "cardboard", (ze, zf, zp), role=role, world=False)
        b.slab(f"tape-{id}", "parcels", box(u0 - 0.003, u1 + 0.003, v0 - 0.003, -0.1535), -0.025, 0.025, "brown-black", "cardboard", (ze - 0.01, zf + 0.05, zp + 0.05), world=False)
    b.close(
        {
            "essence": {"en": "A delivery man from a mid-century parcel-service poster: a burnt-orange inverted-wedge jacket with two cream bands over teal tapered trousers in brown-black boots, dark mitten gloves, an egg head under a teal peaked cap with a mustard band, pushing a brown-black hand truck with tapered rails, a teal oval back board, whitewall wheels and three taped parcels in mustard, cream and mustard.", "de": "Ein Paketbote von einem Paketdienstplakat der Jahrhundertmitte: gebranntorange Keiljacke mit zwei cremefarbenen Bändern über petrolfarbenen konischen Hosen in braunschwarzen Stiefeln, dunkle Fäustlinge, Eierkopf unter petrolfarbener Schirmmütze mit senfgelbem Band, vor sich eine braunschwarze Sackkarre mit konischen Holmen, petrolfarbenem ovalem Rückenbrett, Weisswandrädern und drei verklebten Paketen in Senfgelb, Creme und Senfgelb."},
            "proportions": {"en": "Stature 1.82 m with cap, joints and limb lengths of the rig; shoulders 0.41 m, hem 0.30 m; limbs taper by about a third; hand truck 1.12 m along the rails, 0.58 m over the axle, wheels 260 by 85 mm, parcels 0.46, 0.40 and 0.36 m wide, as measured.", "de": "Körperhöhe 1,82 m mit Mütze, Gelenke und Gliederlängen des Rigs; Schultern 0,41 m, Saum 0,30 m; die Glieder verjüngen sich um etwa ein Drittel; Sackkarre 1,12 m entlang der Holme, 0,58 m über der Achse, Räder 260 mal 85 mm, Pakete 0,46, 0,40 und 0,36 m breit, wie gemessen."},
            "simplified": {"en": "Every limb segment is one lathe-turned taper, the glove one flat mitten, the head a turned egg; jacket, seat, boots and cap are boxy bodies; the hand truck is two tapered rails, plates swept across the frame and discs for the wheels, the parcels are boxes with a tape loop, so the three views and the body are one figure in every pose.", "de": "Jedes Gliedsegment ist ein gedrechselter Kegel, der Handschuh ein flacher Fäustling, der Kopf ein gedrechseltes Ei; Jacke, Hosenboden, Stiefel und Mütze sind kantige Körper; die Sackkarre besteht aus zwei konischen Holmen, quer gezogenen Platten und Scheiben als Räder, die Pakete sind Quader mit Klebebandschlaufe, sodass die drei Ansichten und der Körper in jeder Pose eine Figur sind."},
            "omitted": {"en": "Fingers, ears, brows, cargo pockets, cuff straps, boot soles, the bows of the handle, the three cross braces (replaced by the back board) and the snap rings of the axle.", "de": "Finger, Ohren, Brauen, Beintaschen, Ärmelriegel, Stiefelsohlen, die Bügel des Griffs, die drei Querstreben (durch das Rückenbrett ersetzt) und die Sicherungsringe der Achse."},
        }
    )


def s100():
    b.sheet(100)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.095
        b.turned(f"thigh-{side}", f"thigh-{side}", taper(0.444, 0.088, 0.062, n=3), "teal-flat", "cotton-workwear", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", taper(0.36, 0.062, 0.05, n=3), "teal-flat", "cotton-workwear", (1.1 + d, 1.1, 1.4))
        b.loft(f"boot-{side}", f"foot-{side}", "along", [(-0.066, 0.085, 0.085, 0.036, 3), (-0.02, 0.088, 0.088, 0.048, 3.5), (0.06, 0.05, 0.05, 0.053, 4), (0.186, 0.034, 0.034, 0.052, 4)], "brown-black", "leather-work-boot", (1.2 + d, 2.5, 1), side=z)
        b.loft(f"boot-toe-{side}", f"toe-{side}", "along", [(0.18, 0.034, 0.034, 0.052, 4), (0.252, 0.02, 0.02, 0.03, 3)], "brown-black", "leather-work-boot", (1.21 + d, 2.6, 1.01), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", taper(0.337, 0.06, 0.047, n=3), "burnt-orange-flat", "hivis-softshell", (0.5 if far else 6, 5, 5), role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", taper(0.265, 0.047, 0.037, n=3), "burnt-orange-flat", "hivis-softshell", (0.51 if far else 6.1, 5.5, 5.1), role="detail")
        b.turned(f"glove-{side}", f"hand-{side}", [(-0.03, 0), (-0.03, 0.038), (0.04, 0.045), (0.095, 0.04), (0.128, 0)], "brown-black", "fabric-glove", (0.49 if far else 6.2, 5.6, 5.3), flat=0.75)
        b.loft(f"eye-{side}", "head", "own", [(0.034, -0.083, 0.003, 0.004, 2), (0.049, -0.087, 0.007, 0.012, 2), (0.064, -0.083, 0.003, 0.004, 2)], "brown-black", "hair", (5.2, 6.3, 6.8), role="detail", side=s * 0.034)
        b.loft(f"rail-{side}", "hand-truck", "own", [(-0.115, -0.14, 0.018, 0.018, 2), (1.0065, -0.14, 0.012, 0.012, 2)], "brown-black", "steel-tube", (0.35 if far else 6.5, 7.1, 2), side=s * 0.1465)
        b.slab(f"wheel-{side}", "truck-lift", arc(AXLE[0], AXLE[1], 0.13, 0.13, n=22), *sorted((s * 0.2, s * 0.285)), "brown-black", "tyre-rubber", (0.3 if far else 6.6, 7.4, 0.4))
        b.slab(f"hub-{side}", "truck-lift", arc(AXLE[0], AXLE[1], 0.064, 0.064, n=12), *sorted((s * 0.196, s * 0.289)), "cream", "steel-tube", (0.31 if far else 6.65, 7.45, 0.45), role="detail")
    b.loft("seat", "pelvis", "upright", [(0.85, -0.008, 0.118, 0.17, 4), (1.0, -0.008, 0.1, 0.14, 4)], "teal", "cotton-workwear", (3, 2, 3))
    b.loft("torso", "torso", "upright", [(0.93, 0.0, 0.105, 0.15, 3.5), (1.4, 0.004, 0.135, 0.2, 3.5), (1.48, 0.004, 0.128, 0.202, 3.5), (1.55, -0.004, 0.065, 0.1, 3)], "burnt-orange", "hivis-softshell", 4)
    b.loft("band", "torso", "upright", [(1.11, 0.002, 0.119, 0.165, 3.5), (1.19, 0.003, 0.124, 0.175, 3.5)], "cream", "hivis-softshell", (4.1, 4.1, 3.9))
    b.turned("head", "head", [(-0.13, 0), (-0.13, 0.05), (-0.06, 0.055), (-0.015, 0.08), (0.04, 0.097), (0.1, 0.086), (0.165, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.8)
    b.loft("hair", "head", "upright", [(1.63, -0.03, 0.045, 0.07, 2.5), (1.7, -0.025, 0.058, 0.078, 2.5)], "brown-black", "hair", (5.1, 5.8, 7.05), role="detail")
    b.loft("cap", "head", "upright", [(1.705, 0.016, 0.102, 0.088, 2.8), (1.77, 0.016, 0.098, 0.085, 3), (1.819, 0.012, 0.08, 0.07, 3.2)], "teal", "wool-cap", (5.3, 6.4, 7.3))
    b.loft("cap-peak", "head", "along", [(0.09, 1.703, 0.015, 0.07, 3), (0.19, 1.697, 0.015, 0.045, 2.5)], "brown-black", "wool-cap", (5.4, 6.5, 7.2))
    b.slab("handle", "hand-truck", arc(1.005, -0.14, 0.016, 0.016, n=8), -0.16, 0.16, "brown-black", "steel-tube", (0.97, 7, 5.2), world=False)
    b.loft("board", "hand-truck", "own", [(0.3, -0.14, 0.01, 0.1, 3), (0.6, -0.14, 0.01, 0.14, 3), (0.9, -0.14, 0.01, 0.1, 3)], "teal-flat", "steel-tube", (0.9, 7.2, 2.1))
    b.slab("plate", "hand-truck", [(-0.135, -0.12), (-0.135, -0.405), (-0.105, -0.405), (-0.095, -0.12)], -0.16, 0.16, "brown-black", "steel-tube", (0.92, 7.5, 0.5), world=False)
    b.slab("axle", "truck-lift", arc(AXLE[0], AXLE[1], 0.014, 0.014, n=6), -0.2, 0.2, "brown-black", "steel-tube", (0.25, 7.35, 0.3))
    for id, (u0, u1, v0, half), swatch, role, (ze, zf, zp) in (("a", (-0.122, 0.278, -0.5615, 0.23), "mustard", "body", (1, 8.2, 2.2)), ("b", (0.278, 0.578, -0.5215, 0.2), "cream", "detail", (1.02, 8.1, 2.4)), ("c", (0.578, 0.812, -0.4455, 0.18), "mustard-flat", "body", (1.04, 8, 2.6))):
        b.slab(f"parcel-{id}", "parcels", box(u0, u1, v0, -0.1535), -half, half, swatch, "cardboard", (ze, zf, zp), role=role, world=False)
    b.close(
        {
            "essence": {"en": "The poster delivery man of 1:50 with a coarser cut: burnt-orange wedge jacket with one cream band, teal tapers for the legs, brown-black boots and mittens, egg head under the teal peaked cap; the hand truck keeps tapered rails, back board, whitewall wheels and its three parcels in mustard, cream and mustard.", "de": "Der Plakat-Paketbote von 1:50 mit gröberem Schnitt: gebranntorange Keiljacke mit einem cremefarbenen Band, petrolfarbene Kegel für die Beine, braunschwarze Stiefel und Fäustlinge, Eierkopf unter der petrolfarbenen Schirmmütze; die Sackkarre behält konische Holme, Rückenbrett, Weisswandräder und ihre drei Pakete in Senfgelb, Creme und Senfgelb."},
            "proportions": {"en": "Stature, joints and the measures of the hand truck as 1:50; the cap peak is drawn 30 mm thick, the back board 20 mm and the axle 28 mm so they print; the eye lozenges are enlarged to 24 by 30 mm.", "de": "Körperhöhe, Gelenke und die Masse der Sackkarre wie 1:50; der Mützenschirm ist 30 mm, das Rückenbrett 20 mm und die Achse 28 mm dick gezeichnet, damit sie drucken; die Augenrauten sind auf 24 mal 30 mm vergrössert."},
            "simplified": {"en": "Against 1:50: nose, neck and collar merged into the egg of the head, boot shaft into one high boot wedge, two bands into one, cap band into the cap; legs and sleeves are printed solid without halftone.", "de": "Gegenüber 1:50: Nase, Hals und Kragen im Ei des Kopfes aufgegangen, Stiefelschaft in einem hohen Stiefelkeil, zwei Bänder in einem, Mützenband in der Mütze; Beine und Ärmel sind ohne Raster im Vollton gedruckt."},
            "omitted": {"en": "Against 1:50: mouth, the tape of the parcels and the struts between rails and axle.", "de": "Gegenüber 1:50: Mund, das Klebeband der Pakete und die Streben zwischen Holmen und Achse."},
        }
    )


def s200():
    b.sheet(200)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.095
        b.turned(f"thigh-{side}", f"thigh-{side}", [(-0.08, 0), (0.0, 0.088), (0.444, 0.062), (0.444, 0)], "teal-flat", "cotton-workwear", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", [(-0.06, 0), (0.0, 0.062), (0.36, 0.05), (0.36, 0)], "teal-flat", "cotton-workwear", (1.1 + d, 1.1, 1.4))
        b.loft(f"boot-{side}", f"foot-{side}", "along", [(-0.066, 0.085, 0.085, 0.036, 3), (-0.02, 0.088, 0.088, 0.048, 3.5), (0.08, 0.048, 0.048, 0.053, 4), (0.252, 0.022, 0.022, 0.034, 3)], "brown-black", "leather-work-boot", (1.2 + d, 2.5, 1), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", [(-0.05, 0), (0.0, 0.06), (0.337, 0.048), (0.337, 0)], "burnt-orange-flat", "hivis-softshell", (0.5 if far else 6, 5, 5))
        b.turned(f"forearm-{side}", f"forearm-{side}", [(-0.04, 0), (0.0, 0.048), (0.265, 0.038), (0.265, 0)], "burnt-orange-flat", "hivis-softshell", (0.51 if far else 6.1, 5.5, 5.1))
        b.turned(f"glove-{side}", f"hand-{side}", [(-0.03, 0), (-0.03, 0.04), (0.05, 0.046), (0.128, 0)], "brown-black", "fabric-glove", (0.49 if far else 6.2, 5.6, 5.3), flat=0.8)
        b.loft(f"rail-{side}", "hand-truck", "own", [(-0.115, -0.14, 0.02, 0.02, 2), (1.0065, -0.14, 0.018, 0.018, 2)], "brown-black", "steel-tube", (0.35 if far else 6.5, 7.1, 2), side=s * 0.1465)
        b.slab(f"wheel-{side}", "truck-lift", arc(AXLE[0], AXLE[1], 0.13, 0.13, n=14), *sorted((s * 0.2, s * 0.289)), "brown-black", "tyre-rubber", (0.3 if far else 6.6, 7.4, 0.4))
    b.loft("seat", "pelvis", "upright", [(0.85, -0.008, 0.118, 0.17, 4), (1.0, -0.008, 0.1, 0.14, 4)], "teal-flat", "cotton-workwear", (3, 2, 3))
    b.loft("torso", "torso", "upright", [(0.93, 0.0, 0.105, 0.15, 3.5), (1.45, 0.004, 0.135, 0.203, 3.5), (1.55, -0.004, 0.075, 0.12, 3.5)], "burnt-orange-flat", "hivis-softshell", 4)
    b.turned("head", "head", [(-0.13, 0), (-0.13, 0.05), (-0.03, 0.075), (0.05, 0.097), (0.165, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.8)
    b.loft("cap", "head", "upright", [(1.7, 0.05, 0.14, 0.088, 2.8), (1.74, 0.016, 0.102, 0.088, 2.8), (1.819, 0.012, 0.08, 0.07, 3.2)], "teal-flat", "wool-cap", (5.3, 6.4, 7.3))
    b.slab("handle", "hand-truck", arc(1.005, -0.14, 0.018, 0.018, n=6), -0.165, 0.165, "brown-black", "steel-tube", (0.97, 7, 5.2), world=False)
    b.slab("parcel-a", "parcels", box(-0.135, 0.278, -0.5615, -0.12), -0.23, 0.23, "mustard-flat", "cardboard", (1, 8.2, 2.2), world=False)
    b.slab("parcel-b", "parcels", box(0.278, 0.812, -0.5, -0.1535), -0.19, 0.19, "cream", "cardboard", (1.02, 8.1, 2.4), role="detail", world=False)
    b.close(
        {
            "essence": {"en": "A stencil of the courier: burnt-orange wedge jacket, teal leg tapers, brown-black boot wedges and mittens, cream egg head under a teal peaked cap; the hand truck is two brown-black rails with a handle and two wheel discs, loaded with a mustard and a cream box.", "de": "Der Kurier als Schablone: gebranntorange Keiljacke, petrolfarbene Beinkegel, braunschwarze Stiefelkeile und Fäustlinge, cremefarbener Eierkopf unter petrolfarbener Schirmmütze; die Sackkarre besteht aus zwei braunschwarzen Holmen mit Griff und zwei Radscheiben, beladen mit einer senfgelben und einer cremefarbenen Kiste."},
            "proportions": {"en": "Stature, joints and the measures of the hand truck as 1:50; thin carriers are thickened to at least 36 mm so they print: rails 36 to 40 mm, handle 36 mm; the upper two parcels are one box of 0.53 by 0.35 by 0.38 m.", "de": "Körperhöhe, Gelenke und die Masse der Sackkarre wie 1:50; dünne Träger sind auf mindestens 36 mm verstärkt, damit sie drucken: Holme 36 bis 40 mm, Griff 36 mm; die oberen zwei Pakete sind eine Kiste von 0,53 mal 0,35 mal 0,38 m."},
            "simplified": {"en": "Against 1:100: boot and toe as one wedge on the foot, peak merged into the cap, the upper two parcels into one, the toe plate into the lowest parcel, hubs into the wheels; every colour is printed solid; only the head and the cream box keep a key line.", "de": "Gegenüber 1:100: Stiefel und Kappe als ein Keil am Fuss, Schirm in der Mütze aufgegangen, die oberen zwei Pakete in einem, die Schaufel im untersten Paket, Naben in den Rädern; jede Farbe ist im Vollton gedruckt; nur der Kopf und die cremefarbene Kiste behalten eine Konturlinie."},
            "omitted": {"en": "Against 1:100: eyes, hair, the cream band, the back board, the axle and the key lines of the sleeves.", "de": "Gegenüber 1:100: Augen, Haar, das cremefarbene Band, das Rückenbrett, die Achse und die Konturlinien der Ärmel."},
        }
    )


def s500():
    b.sheet(500)
    for side, s, far in SIDES:
        d = 0 if far else 1
        z = s * 0.095
        b.turned(f"thigh-{side}", f"thigh-{side}", [(-0.08, 0), (0.0, 0.088), (0.444, 0.064), (0.444, 0)], "teal-flat", "cotton-workwear", (1 + d, 1, 1.6))
        b.turned(f"shank-{side}", f"shank-{side}", [(-0.06, 0), (0.0, 0.064), (0.36, 0.05), (0.36, 0)], "teal-flat", "cotton-workwear", (1.1 + d, 1.1, 1.4))
        b.loft(f"boot-{side}", f"foot-{side}", "along", [(-0.066, 0.085, 0.085, 0.045, 3), (0.02, 0.07, 0.07, 0.053, 4), (0.252, 0.03, 0.03, 0.045, 3)], "brown-black", "leather-work-boot", (1.2 + d, 2.5, 1), side=z)
        b.turned(f"sleeve-{side}", f"arm-{side}", [(-0.05, 0), (0.0, 0.06), (0.337, 0.05), (0.337, 0)], "burnt-orange-flat", "hivis-softshell", (0.5 if far else 6, 5, 5))
        b.turned(f"forearm-{side}", f"forearm-{side}", [(-0.04, 0), (0.0, 0.05), (0.34, 0.042), (0.385, 0)], "burnt-orange-flat", "hivis-softshell", (0.51 if far else 6.1, 5.5, 5.1))
        b.loft(f"rail-{side}", "hand-truck", "own", [(-0.115, -0.14, 0.04, 0.04, 2), (1.0065, -0.14, 0.04, 0.04, 2)], "brown-black", "steel-tube", (0.35 if far else 6.5, 7.1, 2), side=s * 0.1465)
        b.slab(f"wheel-{side}", "truck-lift", arc(AXLE[0], AXLE[1], 0.13, 0.13, n=10), *sorted((s * 0.2, s * 0.289)), "brown-black", "tyre-rubber", (0.3 if far else 6.6, 7.4, 0.4))
    b.loft("torso", "torso", "upright", [(0.86, -0.004, 0.115, 0.165, 4), (0.96, 0.0, 0.105, 0.15, 3.5), (1.45, 0.004, 0.137, 0.203, 3.5), (1.55, -0.004, 0.075, 0.12, 3.5)], "burnt-orange-flat", "hivis-softshell", 4)
    b.turned("head", "head", [(-0.13, 0), (-0.13, 0.055), (-0.02, 0.08), (0.05, 0.097), (0.165, 0)], "cream", "skin", (5, 6, 7), role="detail", flat=0.8)
    b.loft("cap", "head", "upright", [(1.7, 0.05, 0.14, 0.088, 2.8), (1.819, 0.014, 0.085, 0.075, 3)], "brown-black", "wool-cap", (5.3, 6.4, 7.3))
    b.slab("handle", "hand-truck", arc(1.005, -0.14, 0.04, 0.04, n=6), -0.165, 0.165, "brown-black", "steel-tube", (0.97, 7, 5.2), world=False)
    b.slab("parcel-a", "parcels", box(-0.135, 0.278, -0.5615, -0.12), -0.23, 0.23, "mustard-flat", "cardboard", (1, 8.2, 2.2), world=False)
    b.slab("parcel-b", "parcels", box(0.278, 0.812, -0.5, -0.1535), -0.19, 0.19, "mustard-flat", "cardboard", (1.02, 8.1, 2.4), world=False)
    b.close(
        {
            "essence": {"en": "A pictogram of the courier, 3.6 mm tall: a burnt-orange wedge on teal legs, brown-black boot wedges and cap, a cream head, and ahead of it two brown-black rails on two wheel discs carrying two mustard boxes.", "de": "Der Kurier als Piktogramm, 3,6 mm hoch: gebranntoranger Keil auf petrolfarbenen Beinen, braunschwarze Stiefelkeile und Mütze, cremefarbener Kopf und davor zwei braunschwarze Holme auf zwei Radscheiben mit zwei senfgelben Kisten."},
            "proportions": {"en": "Stature, joints and the measures of the hand truck as 1:50; everything thin is drawn 80 mm thick so it prints: rails and handle 80 mm, forearm 84 mm at the wrist, sleeve 100 mm; the forearm runs on as the glove, 0.39 m from the elbow.", "de": "Körperhöhe, Gelenke und die Masse der Sackkarre wie 1:50; alles Dünne ist 80 mm dick gezeichnet, damit es druckt: Holme und Griff 80 mm, Unterarm 84 mm am Handgelenk, Ärmel 100 mm; der Unterarm läuft als Handschuh weiter, 0,39 m ab Ellbogen."},
            "simplified": {"en": "Against 1:200: seat merged into the jacket wedge, glove into the forearm; the cap takes the brown-black of the boots and the second box the mustard of the first, so three inks remain on cream besides the mustard load (the one accent large enough for a pictogram), all solid; only the head keeps a key line.", "de": "Gegenüber 1:200: Hosenboden im Jackenkeil aufgegangen, Handschuh im Unterarm; die Mütze nimmt das Braunschwarz der Stiefel und die zweite Kiste das Senfgelb der ersten an, sodass neben der senfgelben Ladung (dem einzigen Akzent, der für ein Piktogramm gross genug ist) drei Farben auf Creme bleiben, alle im Vollton; nur der Kopf behält eine Konturlinie."},
            "omitted": {"en": "Against 1:200: the teal of the cap and the cream of the upper box; nothing else.", "de": "Gegenüber 1:200: das Petrol der Mütze und das Creme der oberen Kiste; sonst nichts."},
        }
    )


s50()
s100()
s200()
s500()
b.write({"en": "Drawn as a delivery man of a mid-century parcel-service poster in four spot inks on cream: burnt-orange wedge jacket with cream bands, teal trousers and cap, brown-black boots, gloves and hand truck, mustard and cream parcels; one figure for the drawing and the body at every scale.", "de": "Als Paketbote eines Paketdienstplakats der Jahrhundertmitte in vier Schmuckfarben auf Creme gezeichnet: gebranntorange Keiljacke mit cremefarbenen Bändern, petrolfarbene Hosen und Mütze, braunschwarze Stiefel, Handschuhe und Sackkarre, senfgelbe und cremefarbene Pakete; eine Figur für Zeichnung und Körper in jedem Maßstab."})
