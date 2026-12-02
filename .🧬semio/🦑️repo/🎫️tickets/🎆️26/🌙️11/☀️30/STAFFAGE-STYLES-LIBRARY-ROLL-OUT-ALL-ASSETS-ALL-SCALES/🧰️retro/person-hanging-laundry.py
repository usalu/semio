"""🧺 Retro person hanging laundry: every number set by hand per scale (world rest metres: x ahead, y up from the hip joints, z left, soles at y -0.925; turned limbs in the frame of their bone; the shirt is an outline in the (normal, lateral) plane of its bone).

Touching parts never share a spot colour: burnt-orange jacket, mustard sleeves and collar, brown-black trousers, teal shoes and cap; the wet shirt is teal so the cream hand stands off it, the basket mustard under a cream mound.
Run: python3 person-hanging-laundry.py [50 100 200 500]
"""
import sys

from retro_c_kit import VIEWS, Fig, arc, bez, decisions, pts, r4, r5, taper

SLUG, FOLDER = "person-hanging-laundry", "👤️humans/person-hanging-laundry"
E, F, P = "elevation", "front", "plan"
NOTES = {"en": "Drawn as a mid-century washing-powder advertisement: a boxy burnt-orange jacket with mustard sleeves and stand-up collar, tapered brown-black trousers on teal pointed shoes, a pebble head under a teal cap with a duckbill peak and a mustard button, a teal T-shirt with a cream chest stripe and boomerang sleeves on two mustard pegs, a dark line and a tapered mustard basket tub under a cream laundry dome.", "de": "Als Waschmittelwerbung der Jahrhundertmitte gezeichnet: kantige gebranntorange Jacke mit senfgelben Ärmeln und Stehkragen, konische braunschwarze Hose auf petrolfarbenen spitzen Schuhen, Kieselkopf unter petrolfarbener Kappe mit Entenschnabelschirm und senfgelbem Knopf, petrolfarbenes T-Shirt mit cremefarbenem Bruststreifen und Bumerangärmeln an zwei senfgelben Klammern, dunkle Leine und konische senfgelbe Korbwanne unter cremefarbener Wäschekuppel."}
PEN = {50: None, 100: None, 200: 0.1, 500: 0.07}
N = {50: 4, 100: 3, 200: 2, 500: 2}
LEG = {50: (0.087, 0.062, 0.042), 100: (0.087, 0.062, 0.042), 200: (0.087, 0.063, 0.044), 500: (0.088, 0.065, 0.047)}
ARM = {50: (0.066, 0.052, 0.042), 100: (0.066, 0.052, 0.042), 200: (0.066, 0.052, 0.043), 500: (0.066, 0.054, 0.045)}
SHOE = {
    50: [(-0.073, -0.878, 0.047, 0.03, 3), (-0.04, -0.875, 0.05, 0.042, 4), (0.02, -0.875, 0.05, 0.05, 4), (0.09, -0.885, 0.04, 0.053, 4), (0.14, -0.893, 0.032, 0.052, 4)],
    100: [(-0.073, -0.877, 0.048, 0.034, 3), (0.01, -0.875, 0.05, 0.05, 4), (0.14, -0.893, 0.032, 0.052, 4)],
    200: [(-0.073, -0.876, 0.049, 0.04, 3), (0.14, -0.892, 0.033, 0.052, 4)],
    500: [(-0.073, -0.876, 0.049, 0.045, 3), (0.1, -0.885, 0.04, 0.052, 3), (0.24, -0.897, 0.028, 0.04, 3)],
}
TIP = {
    50: [(0.135, -0.893, 0.032, 0.052, 4), (0.2, -0.9, 0.025, 0.045, 3.5), (0.238, -0.911, 0.014, 0.024, 2)],
    100: [(0.135, -0.893, 0.032, 0.052, 4), (0.238, -0.909, 0.016, 0.028, 2)],
    200: [(0.135, -0.892, 0.033, 0.052, 4), (0.238, -0.905, 0.02, 0.032, 2)],
}
HAND = {
    50: [(-0.02, 0), (-0.02, 0.022), (0.0, 0.026), (0.05, 0.034), (0.085, 0.028), (0.105, 0.0)],
    100: [(-0.02, 0), (-0.02, 0.024), (0.05, 0.035), (0.085, 0.029), (0.105, 0.0)],
    200: [(-0.02, 0), (-0.02, 0.032), (0.07, 0.034), (0.105, 0.0)],
    500: [(-0.02, 0), (-0.02, 0.04), (0.07, 0.04), (0.112, 0.0)],
}
SEAT = {
    50: [(-0.135, -0.012, 0.11, 0.17, 4), (-0.06, -0.012, 0.113, 0.174, 4)],
    100: [(-0.135, -0.012, 0.11, 0.17, 4), (-0.06, -0.012, 0.113, 0.174, 4)],
    200: [(-0.135, -0.012, 0.111, 0.172, 4), (-0.06, -0.012, 0.113, 0.174, 4)],
    500: [(-0.135, -0.012, 0.112, 0.174, 4), (-0.06, -0.012, 0.113, 0.174, 4)],
}
SKIRT = {
    50: [(-0.09, -0.012, 0.122, 0.186, 3.5), (0.03, -0.012, 0.12, 0.182, 3.5), (0.14, -0.006, 0.116, 0.176, 3.5)],
    100: [(-0.09, -0.012, 0.122, 0.186, 3.5), (0.14, -0.006, 0.116, 0.176, 3.5)],
    200: [(-0.09, -0.012, 0.123, 0.186, 3.5), (0.14, -0.006, 0.117, 0.177, 3.5)],
}
TOP = {
    50: [(0.11, -0.004, 0.116, 0.176, 3.5), (0.36, 0.0, 0.126, 0.19, 3.5), (0.46, 0.0, 0.132, 0.198, 3.5), (0.52, 0.0, 0.12, 0.198, 3.5), (0.555, 0.0, 0.09, 0.16, 3.5), (0.578, 0.0, 0.05, 0.085, 3)],
    100: [(0.11, -0.004, 0.116, 0.176, 3.5), (0.45, 0.0, 0.132, 0.197, 3.5), (0.535, 0.0, 0.11, 0.196, 3.5), (0.578, 0.0, 0.05, 0.085, 3)],
    200: [(0.11, -0.004, 0.117, 0.177, 3.5), (0.47, 0.0, 0.132, 0.198, 3.5), (0.578, 0.0, 0.06, 0.12, 3.5)],
    500: [(-0.09, -0.012, 0.124, 0.188, 3.5), (0.12, -0.004, 0.118, 0.178, 3.5), (0.47, 0.0, 0.133, 0.198, 3.5), (0.585, 0.0, 0.07, 0.12, 3.5)],
}
HEAD = {50: ((0.004, 0.722, 0.0), (0.1, 0.114, 0.077), 9), 100: ((0.004, 0.722, 0.0), (0.1, 0.114, 0.077), 7), 200: ((0.004, 0.722, 0.0), (0.1, 0.114, 0.076), 5), 500: ((0.004, 0.72, 0.0), (0.101, 0.118, 0.078), 5)}
HAIR = {50: ((-0.012, 0.74, 0.0), (0.092, 0.07, 0.084), 7), 100: ((-0.012, 0.74, 0.0), (0.092, 0.07, 0.084), 5), 200: ((-0.012, 0.74, 0.0), (0.092, 0.068, 0.084), 5)}
CAP = {
    50: [(0.752, 0.002, 0.112, 0.09, 2.5), (0.79, 0.002, 0.11, 0.089, 2.5), (0.832, 0.0, 0.08, 0.066, 2), (0.8545, 0.0, 0.03, 0.026, 2)],
    100: [(0.752, 0.002, 0.112, 0.09, 2.5), (0.795, 0.002, 0.108, 0.088, 2.5), (0.8545, 0.0, 0.04, 0.034, 2)],
    200: [(0.75, 0.002, 0.113, 0.091, 2.5), (0.8, 0.002, 0.105, 0.086, 2.5), (0.855, 0.0, 0.045, 0.038, 2)],
    500: [(0.742, 0.003, 0.113, 0.092, 2.5), (0.8, 0.003, 0.108, 0.088, 2.5), (0.86, 0.0, 0.055, 0.046, 2)],
}
PEAK = {
    50: [(0.08, 0.752, 0.012, 0.085, 3), (0.14, 0.75, 0.011, 0.075, 3), (0.186, 0.748, 0.008, 0.04, 2)],
    100: [(0.08, 0.754, 0.015, 0.085, 3), (0.14, 0.752, 0.015, 0.075, 3), (0.186, 0.75, 0.012, 0.045, 2)],
    200: [(0.08, 0.76, 0.022, 0.085, 3), (0.185, 0.756, 0.018, 0.055, 2.5)],
    500: [(0.08, 0.78, 0.04, 0.088, 3), (0.185, 0.776, 0.04, 0.07, 3)],
}
SHIRT = {
    50: [(0.0, 0.0), (-0.035, -0.07), (-0.09, -0.16), (-0.17, -0.15), (-0.2, -0.12), (-0.2, -0.022), (-0.45, -0.014), (-0.7, -0.01), (-0.7, 0.45), (-0.45, 0.454), (-0.2, 0.462), (-0.2, 0.56), (-0.17, 0.59), (-0.09, 0.6), (-0.035, 0.51), (0.0, 0.44), (0.0, 0.31), (-0.035, 0.28), (-0.05, 0.22), (-0.035, 0.16), (0.0, 0.13)],
    100: [(0.0, 0.0), (-0.09, -0.16), (-0.19, -0.13), (-0.2, -0.022), (-0.7, -0.01), (-0.7, 0.45), (-0.2, 0.462), (-0.19, 0.57), (-0.09, 0.6), (0.0, 0.44), (0.0, 0.31), (-0.045, 0.265), (-0.045, 0.175), (0.0, 0.13)],
    200: [(0.0, 0.0), (-0.09, -0.16), (-0.21, -0.13), (-0.21, -0.02), (-0.7, -0.01), (-0.7, 0.45), (-0.21, 0.46), (-0.21, 0.57), (-0.09, 0.6), (0.0, 0.44), (0.0, 0.3), (-0.05, 0.22), (0.0, 0.14)],
    500: [(0.0, -0.01), (-0.06, -0.16), (-0.24, -0.16), (-0.7, -0.03), (-0.7, 0.47), (-0.24, 0.6), (-0.06, 0.6), (0.0, 0.45)],
}
SHEET = {50: 0.005, 100: 0.01, 200: 0.018, 500: 0.04}
STRIPE = {50: (-0.33, -0.25, 0.008), 100: (-0.34, -0.25, 0.013)}
PEG = {50: (-0.05, 0.03, 0.024, 0.012), 100: (-0.055, 0.035, 0.03, 0.016), 200: (-0.06, 0.04, 0.05, 0.024)}
LINE = {50: 0.005, 100: 0.01, 200: 0.018, 500: 0.04}
TUB = {
    50: [(-0.925, 0.543, 0.155, 0.245, 4), (-0.9, 0.543, 0.168, 0.258, 4), (-0.67, 0.543, 0.189, 0.279, 4), (-0.655, 0.543, 0.19, 0.28, 4)],
    100: [(-0.925, 0.543, 0.157, 0.247, 4), (-0.89, 0.543, 0.17, 0.26, 4), (-0.655, 0.543, 0.19, 0.28, 4)],
    200: [(-0.925, 0.543, 0.16, 0.25, 4), (-0.655, 0.543, 0.19, 0.28, 4)],
    500: [(-0.925, 0.543, 0.165, 0.255, 4), (-0.655, 0.543, 0.19, 0.28, 4)],
}
MOUND = {
    50: [(-0.67, 0.543, 0.172, 0.262, 3), (-0.645, 0.54, 0.16, 0.245, 2.5), (-0.625, 0.538, 0.13, 0.2, 2.2), (-0.613, 0.538, 0.07, 0.12, 2)],
    100: [(-0.67, 0.543, 0.172, 0.262, 3), (-0.635, 0.54, 0.15, 0.23, 2.5), (-0.613, 0.538, 0.08, 0.13, 2)],
    200: [(-0.67, 0.543, 0.172, 0.262, 3), (-0.615, 0.54, 0.11, 0.17, 2.2)],
    500: [(-0.67, 0.543, 0.176, 0.266, 3), (-0.615, 0.543, 0.13, 0.2, 2.5)],
}


def sheet(f, id, bone, outline, u0, u1, swatch, material, z, role="body"):
    """👕 A plate with an outline in the (normal, lateral) plane of its bone, as thick as u0 to u1 along the bone."""
    f.shape(VIEWS, {**f.base(id, bone, swatch, z, role), "kind": "poly", "points": pts(outline, r4), "closed": True, "solid": {"kind": "extruded", "sweep": "u", "z0": r5(u0), "z1": r5(u1)}})
    f.solid(id, "extrude", bone, swatch, material, role, {"profile": pts(list(reversed(outline))), "plane": "yz", "from": r5(u0), "to": r5(u1)})


def build(S):
    f = Fig(SLUG, FOLDER, S, pen=PEN[S])
    n, fine = N[S], S <= 100
    teal = "teal" if S == 50 else "teal-flat"
    orange = "burnt-orange" if S == 50 else "burnt-orange-flat"
    mustard = "mustard" if S == 50 else "mustard-flat"
    r0, r1, r2 = LEG[S]
    a0, a1, a2 = ARM[S]
    f.stack("basket", "basket", TUB[S], "mustard-flat", "pp-basket", (1, 9, 0.5))
    f.stack("laundry-mound", "basket", MOUND[S], "cream", "wet-cotton", (0.9, 8.9, 0.6), role="detail")
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.088
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.411, r0, r1, n=n), "brown-black", "cotton-clothing", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.431, r1, r2, n=n), "brown-black", "cotton-clothing", 1.1 + d)
        f.run(f"shoe-{side}", f"foot-{side}", SHOE[S], "teal-flat", "leather-shoe", (1.2 + d, 2.5, 0.9), zc=zc)
        if S < 500:
            f.run(f"shoe-tip-{side}", f"toe-{side}", TIP[S], "teal-flat", "leather-shoe", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"sleeve-{side}", f"upper-arm-{side}", taper(0.326, a0, a1, n=n), mustard, "softshell", (0.5 if s > 0 else 6, 5, 5))
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.256, a1, a2, n=n), mustard, "softshell", (0.51 if s > 0 else 6.1, 5.1, 5.1))
        f.turned(f"hand-{side}", f"hand-{side}", HAND[S], "cream", "skin", (0.49 if s > 0 else 7.3, 7.3, 7.3), role="detail", flat={50: 0.6, 100: 0.6, 200: 0.75, 500: None}[S])
        if fine:
            e = 0.009 if S == 50 else 0.0095
            f.flat(F, f"eye-{side}", "head", arc(s * 0.03, 0.722, e, e + 0.003, n=10 if S == 50 else 8), "brown-black", 6.2)
            f.ball(f"eye-{side}", "head", (0.093, 0.722, s * 0.03), (0.006, e + 0.003, e), "brown-black", "hair")
            f.orb(f"basket-grip-{side}", "basket", (0.543, -0.69, s * 0.287), (0.07, 0.022, 0.014 if S == 50 else 0.016), "brown-black", "pp-basket", (1.05, 9.05, 0.55), steps=3)
        if S < 500:
            v0, v1, w, u = PEG[S]
            at = 0.02 if s < 0 else 0.42
            sheet(f, f"peg-{side}", "shirt", [(v1, at - w / 2), (v1, at + w / 2), (v0, at + w / 2), (v0, at - w / 2)], -u, u, "mustard-flat", "beech-peg", 7.2)
    f.stack("trousers-seat", "pelvis", SEAT[S], "brown-black", "cotton-clothing", 3)
    if S < 500:
        f.stack("jacket-skirt", "pelvis", SKIRT[S], orange, "softshell", 3.9)
        f.stack("jacket-collar", "neck", [(0.54, -0.006, 0.076, 0.08, 3), (0.612, -0.006, 0.07, 0.074, 3)], "mustard-flat", "softshell", (4.06, 4.06, 4.55))
        f.turned("neck", "neck", [(-0.02, 0), (-0.02, 0.046 if fine else 0.049), (0.115, 0.042 if fine else 0.046), (0.115, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
        centre, radii, steps = HAIR[S]
        f.orb("hair", "head", centre, radii, "brown-black", "hair", (5.1, 5.9, 6.9), role="detail", steps=steps)
    f.stack("jacket", "torso", TOP[S], orange, "softshell", 4)
    centre, radii, steps = HEAD[S]
    f.orb("head", "head", centre, radii, "cream", "skin", (5, 6, 7), role="detail", steps=steps)
    f.stack("cap", "head", CAP[S], "teal-flat", "cap-fabric", (5.3, 6.3, 7.3))
    f.run("cap-peak", "head", PEAK[S], "teal-flat", "cap-fabric", (5.31, 6.31, 7.25))
    f.turned("clothesline", "clothesline", [(0, 0), (0, LINE[S]), (1.2, LINE[S]), (1.2, 0)], "brown-black", "pp-line", (6.9, 7.1, 6.9))
    f.body[-1]["slender"] = True
    sheet(f, "shirt", "shirt", SHIRT[S], -SHEET[S], SHEET[S], "teal-flat", "wet-cotton", 7)
    if fine:
        v0, v1, t = STRIPE[S]
        sheet(f, "shirt-stripe", "shirt", [(v1, -0.021), (v1, 0.461), (v0, 0.457), (v0, -0.018)], -t, t, "cream", "wet-cotton", 7.05, role="detail")
        nose = {50: ([(0.096, 0.738), (0.128, 0.694), (0.094, 0.686)], 0.013), 100: ([(0.094, 0.74), (0.129, 0.694), (0.092, 0.683)], 0.015)}[S]
        f.slab("nose", "head", nose[0], -nose[1], nose[1], "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
        f.flat(F, "nose", "head", [(0.0, 0.722), (0.013, 0.682), (-0.009, 0.682)], "cream", 6.15)
        f.flat(E, "eye", "head", arc(0.079, 0.722, 0.009 if S == 50 else 0.011, 0.012 if S == 50 else 0.013, n=10 if S == 50 else 8), "brown-black", 5.2)
    if S == 200:
        f.slab("nose", "head", [(0.092, 0.744), (0.129, 0.694), (0.089, 0.678)], -0.02, 0.02, "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
    if S == 50:
        f.orb("cap-button", "head", (0.0, 0.857, 0.0), (0.014, 0.008, 0.014), "mustard-flat", "cap-fabric", (5.32, 6.32, 7.32), steps=3)
        f.flat(E, "mouth", "head", [(0.062, 0.657), (0.085, 0.662)], "brown-black", 5.2, closed=False, pen=0.13)
        f.flat(F, "mouth", "head", bez((-0.022, 0.66), (-0.01, 0.648), (0.01, 0.648), (0.022, 0.66), 5, last=True), "brown-black", 6.2, closed=False, pen=0.13)
        f.rod("mouth", "head", (0.082, 0.658, -0.018), (0.082, 0.658, 0.018), 0.005, 0.005, "brown-black", "skin")
        f.flat(F, "zip", "torso", [(0.0, 0.545), (0.0, 0.115)], "brown-black", 4.3, closed=False, pen=0.13)
        f.flat(F, "zip-skirt", "pelvis", [(0.0, 0.135), (0.0, -0.085)], "brown-black", 4.3, closed=False, pen=0.13)
    texts = {
        50: (("Mid-century washing-day figure: a boxy jacket with sleeves and stand-up collar in a second ink, limbs turned like table legs, pointed shoes, a pebble head under a cap with a duckbill peak, a T-shirt with boomerang sleeves on two pegs, a line, a tapered basket tub with a laundry dome.", "Waschtagsfigur der Jahrhundertmitte: kantige Jacke mit Ärmeln und Stehkragen in zweiter Farbe, Glieder wie gedrechselte Tischbeine, spitze Schuhe, Kieselkopf unter Kappe mit Entenschnabelschirm, T-Shirt mit Bumerangärmeln an zwei Klammern, eine Leine, konische Korbwanne mit Wäschekuppel."), ("Fingers, ears, brows, cuffs, pockets, hem, seams, laces, soles, peg springs, the basket's hollow and lattice.", "Finger, Ohren, Brauen, Bündchen, Taschen, Saum, Nähte, Schnürsenkel, Sohlen, Klammerfedern, die Höhlung und das Gitter des Korbs."), "the face is an eye, a nose wedge and a mouth stroke; the zip is a stroke of the front view; the shirt is a plate 10 mm thick with a cream stripe plate, the pegs are mustard blocks, the line is a 10 mm rod; the shirt is teal so the cream hand that holds it stands off", "das Gesicht besteht aus Auge, Nasenkeil und Mundstrich; der Reissverschluss ist ein Strich der Vorderansicht; das Hemd ist eine 10 mm dicke Platte mit cremefarbener Streifenplatte, die Klammern sind senfgelbe Klötze, die Leine ein 10-mm-Stab; das Hemd ist petrol, damit sich die haltende cremefarbene Hand abhebt"),
        100: (("The washing-day figure at half size: orange box, mustard sleeves and collar, dark legs, teal shoes and cap, teal shirt with cream stripe on mustard pegs, line, mustard tub with cream dome.", "Die Waschtagsfigur in halber Grösse: oranger Kasten, senfgelbe Ärmel und Kragen, dunkle Beine, petrolfarbene Schuhe und Kappe, petrolfarbenes Hemd mit cremefarbenem Streifen an senfgelben Klammern, Leine, senfgelbe Wanne mit cremefarbener Kuppel."), ("Mouth, zip and the cap button.", "Mund, Reissverschluss und der Kappenknopf."), "against 1:50 mouth, zip and cap button are dropped; every ink is solid; shirt and line are 20 mm thick, the pegs 30 mm wide, the cap peak 30 mm", "gegenüber 1:50 entfallen Mund, Reissverschluss und Kappenknopf; alle Farben im Vollton; Hemd und Leine sind 20 mm dick, die Klammern 30 mm breit, der Kappenschirm 30 mm"),
        200: (("Stencil figure 9 mm tall: orange box with mustard sleeves and collar, dark legs, teal shoes, cream head under the teal cap, the teal shirt on two mustard pegs, the line, the mustard tub with its cream dome.", "Schablonenfigur von 9 mm Höhe: oranger Kasten mit senfgelben Ärmeln und Kragen, dunkle Beine, petrolfarbene Schuhe, cremefarbener Kopf unter petrolfarbener Kappe, das petrolfarbene Hemd an zwei senfgelben Klammern, die Leine, die senfgelbe Wanne mit cremefarbener Kuppel."), ("Eyes, shirt stripe and basket grips.", "Augen, Hemdstreifen und Korbgriffe."), "against 1:100 the stripe is merged into the shirt, the grips into the tub; shirt and line are 36 mm thick, the pegs 50 mm wide and stay as the accent, the cap peak 40 mm", "gegenüber 1:100 ist der Streifen ins Hemd, die Griffe in die Wanne eingerechnet; Hemd und Leine sind 36 mm dick, die Klammern 50 mm breit und bleiben der Akzent, der Kappenschirm 40 mm"),
        500: (("Pictogram 3.8 mm tall: orange box on dark legs, mustard arms, teal shoes, cream head under a teal cap, a teal shirt on the line, a mustard tub with a cream top.", "Piktogramm von 3,8 mm Höhe: oranger Kasten auf dunklen Beinen, senfgelbe Arme, petrolfarbene Schuhe, cremefarbener Kopf unter petrolfarbener Kappe, ein petrolfarbenes Hemd an der Leine, eine senfgelbe Wanne mit cremefarbenem Abschluss."), ("Jacket skirt, collar, neck, nose, hair and pegs.", "Jackenschoss, Kragen, Hals, Nase, Haare und Klammern."), "against 1:200 the skirt is merged into the jacket, collar and neck into head and jacket, the hair into the cap, the toe into the shoe (the asset moves no toe at this scale), the pegs (50 mm) go; the shirt is an eight-cornered plate, shirt, line and cap peak are 80 mm thick; limbs are at least 80 mm thick", "gegenüber 1:200 ist der Schoss in die Jacke, Kragen und Hals in Kopf und Jacke, das Haar in die Kappe, die Zehe in den Schuh (das Asset bewegt in diesem Massstab keine Zehe) eingerechnet, die Klammern (50 mm) entfallen; das Hemd ist eine achteckige Platte, Hemd, Leine und Kappenschirm sind 80 mm dick; die Glieder sind mindestens 80 mm dick"),
    }[S]
    essence, omitted, simple_en, simple_de = texts
    f.write(
        decisions(essence, ("Stature 1.78 m with cap, joints and limb lengths as measured; shoulders 0.4 m; shirt 0.76 m across the sleeves and 0.7 m long; line 1.2 m at 1.8 m above the ground; basket 0.56 m by 0.38 m by 0.27 m.", "Körperhöhe mit Kappe 1,78 m, Gelenke und Gliederlängen wie gemessen; Schultern 0,4 m; Hemd 0,76 m über die Ärmel und 0,7 m lang; Leine 1,2 m auf 1,8 m über Boden; Korb 0,56 m mal 0,38 m mal 0,27 m."), (f"Every part is one body that reads the same in all three views and every pose: turned limbs, boxy lofts on pelvis and torso, lofted shoes, ellipsoid head, lofted cap and peak, the shirt as a plate on its own bone, a turned line, a lofted tub; {simple_en}.", f"Jeder Teil ist ein Körper, der in allen drei Ansichten und jeder Pose gleich gelesen wird: gedrechselte Glieder, kantige Lofts auf Becken und Oberkörper, Schuhe als Lofts, Kopfellipsoid, Kappe und Schirm als Lofts, das Hemd als Platte auf eigenem Knochen, eine gedrechselte Leine, eine Wanne als Loft; {simple_de}."), omitted),
        decisions((f"The figure of the 1:{S} drawing in the round: seat and jacket lofts, one taper per limb bone, mitten hands, shoe lofts, head ellipsoid, cap dome and peak, the shirt plate, the line rod, the tub and its dome.", f"Die Figur der Zeichnung 1:{S} als Körper: Gesäss- und Jacken-Loft, ein Kegel je Gliedknochen, Fäustlinge, Schuh-Lofts, Kopfellipsoid, Kappenkuppel und Schirm, die Hemdplatte, der Leinenstab, die Wanne und ihre Kuppel."), (f"The bodies of the 1:{S} drawing, number for number.", f"Die Körper der Zeichnung 1:{S}, Zahl für Zahl."), ("Touching parts have different spot colours, so the unlit body separates sleeves, collar and hands from the trunk, the hand from the shirt and the laundry from the tub; eyes and mouth, where drawn, are beads and a rod.", "Sich berührende Teile haben verschiedene Schmuckfarben, sodass der unbeleuchtete Körper Ärmel, Kragen und Hände vom Rumpf, die Hand vom Hemd und die Wäsche von der Wanne trennt; Augen und Mund sind, wo gezeichnet, Perlen und ein Stab."), omitted),
        NOTES if S == 50 else None,
    )


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        build(int(scale))
