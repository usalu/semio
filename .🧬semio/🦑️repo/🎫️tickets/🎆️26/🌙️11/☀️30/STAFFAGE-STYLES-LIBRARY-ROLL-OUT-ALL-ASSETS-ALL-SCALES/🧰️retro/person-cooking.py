"""🍲 Retro cook at the counter: every number set by hand per scale (world rest metres: x ahead, y up from the ground, z left; turned limbs in the frame of their bone).

Touching parts never share a spot colour: mustard sweater, burnt-orange sleeves, cream apron, teal slacks; the counter is a cream block under a teal top, the pot mustard, the spoon brown-black.
Run: python3 person-cooking.py [50 100 200 500]
"""
import sys

from retro_c_kit import Fig, arc, bez, decisions, taper

SLUG, FOLDER = "person-cooking", "👤️humans/person-cooking"
E, F, P = "elevation", "front", "plan"
NOTES = {"en": "Drawn as a mid-century kitchen advertisement: a mustard sweater wedge with burnt-orange sleeves under a cream apron with a dark neck loop, tapered teal slacks on brown-black pointed shoes, a pebble head with a brown-black bob, at a cream counter block on a recessed dark plinth with a teal worktop, a dark hob, a mustard enamel pot with a cream surface and a dark wooden spoon.", "de": "Als Küchenwerbung der Jahrhundertmitte gezeichnet: senfgelber Pulloverkeil mit gebranntorangen Ärmeln unter cremefarbener Schürze mit dunkler Halsschlaufe, konische petrolfarbene Hose auf braunschwarzen spitzen Schuhen, Kieselkopf mit braunschwarzem Bob, an einem cremefarbenen Korpusblock auf zurückgesetztem dunklem Sockel mit petrolfarbener Arbeitsplatte, dunklem Kochfeld, senfgelbem Emailtopf mit cremefarbenem Spiegel und dunklem Holzlöffel."}
PEN = {50: None, 100: None, 200: 0.1, 500: 0.07}
N = {50: 4, 100: 3, 200: 2, 500: 2}
LEG = {50: (0.084, 0.058, 0.04), 100: (0.084, 0.058, 0.04), 200: (0.084, 0.059, 0.042), 500: (0.085, 0.062, 0.045)}
ARM = {50: (0.064, 0.05, 0.04), 100: (0.064, 0.05, 0.04), 200: (0.064, 0.05, 0.041), 500: (0.064, 0.052, 0.043)}
SHOE = {
    50: [(-0.064, 0.046, 0.046, 0.03, 3), (-0.03, 0.051, 0.051, 0.04, 4), (0.03, 0.052, 0.052, 0.046, 4), (0.09, 0.04, 0.04, 0.047, 4), (0.125, 0.032, 0.032, 0.047, 4)],
    100: [(-0.064, 0.047, 0.047, 0.033, 3), (0.02, 0.052, 0.052, 0.046, 4), (0.125, 0.032, 0.032, 0.047, 4)],
    200: [(-0.064, 0.05, 0.05, 0.04, 3), (0.125, 0.033, 0.033, 0.047, 4)],
    500: [(-0.064, 0.052, 0.052, 0.044, 3), (0.125, 0.038, 0.038, 0.047, 3)],
}
TIP = {
    50: [(0.12, 0.032, 0.032, 0.047, 4), (0.17, 0.025, 0.025, 0.04, 3.5), (0.202, 0.013, 0.013, 0.02, 2)],
    100: [(0.12, 0.032, 0.032, 0.047, 4), (0.203, 0.015, 0.015, 0.024, 2)],
    200: [(0.12, 0.033, 0.033, 0.047, 4), (0.204, 0.019, 0.019, 0.03, 2)],
    500: [(0.12, 0.038, 0.038, 0.047, 3), (0.205, 0.03, 0.03, 0.04, 3)],
}
HAND = {
    50: [(-0.02, 0), (-0.02, 0.022), (0.0, 0.026), (0.055, 0.034), (0.115, 0.028), (0.158, 0.0)],
    100: [(-0.02, 0), (-0.02, 0.024), (0.055, 0.035), (0.115, 0.029), (0.158, 0.0)],
    200: [(-0.02, 0), (-0.02, 0.032), (0.1, 0.034), (0.158, 0.0)],
    500: [(-0.02, 0), (-0.02, 0.04), (0.1, 0.04), (0.158, 0.0)],
}
FIST = {
    50: [(-0.02, 0), (-0.02, 0.024), (0.02, 0.034), (0.085, 0.037), (0.11, 0.028), (0.126, 0.0)],
    100: [(-0.02, 0), (-0.02, 0.026), (0.03, 0.037), (0.09, 0.037), (0.126, 0.0)],
    200: [(-0.02, 0), (-0.02, 0.034), (0.09, 0.038), (0.126, 0.0)],
    500: [(-0.02, 0), (-0.02, 0.04), (0.09, 0.042), (0.126, 0.0)],
}
SPOON = {
    50: [(-0.087, 0), (-0.087, 0.008), (0.15, 0.01), (0.165, 0.024), (0.195, 0.026), (0.218, 0.0)],
    100: [(-0.087, 0), (-0.087, 0.01), (0.145, 0.012), (0.165, 0.027), (0.195, 0.028), (0.218, 0.0)],
    200: [(-0.087, 0), (-0.087, 0.018), (0.2, 0.02), (0.218, 0.0)],
    500: [(-0.087, 0), (-0.087, 0.04), (0.2, 0.04), (0.212, 0.0)],
}
SEAT = {
    50: [(0.78, -0.015, 0.104, 0.164, 4), (0.86, -0.018, 0.11, 0.17, 4), (0.93, -0.02, 0.106, 0.166, 4)],
    100: [(0.78, -0.015, 0.104, 0.164, 4), (0.86, -0.018, 0.11, 0.17, 4), (0.93, -0.02, 0.106, 0.166, 4)],
    200: [(0.78, -0.015, 0.106, 0.166, 4), (0.93, -0.02, 0.108, 0.168, 4)],
    500: [(0.78, -0.015, 0.106, 0.168, 4), (0.93, -0.02, 0.108, 0.168, 4)],
}
BODY = {
    50: [(0.825, -0.012, 0.112, 0.172, 3.5), (1.15, -0.012, 0.118, 0.178, 3.5), (1.34, -0.012, 0.128, 0.192, 3.5), (1.415, -0.012, 0.121, 0.196, 3.5), (1.455, -0.012, 0.09, 0.16, 3.5), (1.48, -0.01, 0.05, 0.08, 3)],
    100: [(0.825, -0.012, 0.112, 0.172, 3.5), (1.34, -0.012, 0.128, 0.192, 3.5), (1.43, -0.012, 0.11, 0.195, 3.5), (1.48, -0.01, 0.05, 0.08, 3)],
    200: [(0.827, -0.012, 0.113, 0.172, 3.5), (1.36, -0.012, 0.128, 0.196, 3.5), (1.482, -0.01, 0.06, 0.12, 3.5)],
    500: [(0.83, -0.014, 0.114, 0.172, 3.5), (1.36, -0.016, 0.132, 0.196, 3.5), (1.495, -0.012, 0.07, 0.12, 3.5)],
}
BIB = {
    50: [(0.98, 0.107, 0.012, 0.122, 4), (1.2, 0.112, 0.012, 0.118, 4), (1.3, 0.118, 0.012, 0.1, 4), (1.365, 0.122, 0.012, 0.062, 4)],
    100: [(0.98, 0.107, 0.012, 0.122, 4), (1.28, 0.116, 0.012, 0.108, 4), (1.365, 0.122, 0.012, 0.064, 4)],
    200: [(0.98, 0.101, 0.018, 0.122, 4), (1.365, 0.116, 0.018, 0.07, 4)],
    500: [(0.62, 0.082, 0.04, 0.124, 4), (0.98, 0.082, 0.04, 0.124, 4), (1.36, 0.096, 0.04, 0.08, 4)],
}
SKIRT = {
    50: [(0.6, 0.112, 0.012, 0.126, 4), (0.8, 0.11, 0.012, 0.125, 4), (0.99, 0.107, 0.012, 0.122, 4)],
    100: [(0.6, 0.112, 0.012, 0.126, 4), (0.99, 0.107, 0.012, 0.122, 4)],
    200: [(0.6, 0.106, 0.018, 0.126, 4), (0.99, 0.101, 0.018, 0.122, 4)],
}
HEAD = {50: ((0.021, 1.605, 0.0), (0.091, 0.108, 0.073), 9), 100: ((0.021, 1.605, 0.0), (0.091, 0.108, 0.073), 7), 200: ((0.021, 1.604, 0.0), (0.092, 0.108, 0.074), 5), 500: ((0.019, 1.6, 0.0), (0.093, 0.113, 0.075), 5)}
HAIR = {50: ((-0.004, 1.648, 0.0), (0.076, 0.077, 0.079), 7), 100: ((-0.004, 1.648, 0.0), (0.076, 0.076, 0.08), 7), 200: ((-0.004, 1.647, 0.0), (0.077, 0.077, 0.081), 5), 500: ((-0.002, 1.647, 0.0), (0.082, 0.08, 0.083), 5)}
POT = {
    50: [(0.9065, 0.441, 0.092, 0.092, 2), (0.925, 0.441, 0.106, 0.106, 2), (1.0, 0.441, 0.113, 0.113, 2), (1.03, 0.441, 0.115, 0.115, 2)],
    100: [(0.9065, 0.441, 0.094, 0.094, 2), (0.93, 0.441, 0.108, 0.108, 2), (1.01, 0.441, 0.115, 0.115, 2)],
    200: [(0.9065, 0.441, 0.098, 0.098, 2), (1.01, 0.441, 0.114, 0.114, 2)],
    500: [(0.9065, 0.441, 0.1, 0.1, 2), (1.0365, 0.441, 0.112, 0.112, 2)],
}
SOUP = {50: [(1.03, 0.441, 0.104, 0.104, 2), (1.0377, 0.441, 0.104, 0.104, 2)], 100: [(1.01, 0.441, 0.104, 0.104, 2), (1.0375, 0.441, 0.104, 0.104, 2)], 200: [(1.01, 0.441, 0.103, 0.103, 2), (1.0365, 0.441, 0.103, 0.103, 2)]}
HANDLES = {50: ((0.392, 0.682, 0.792), 0.008), 100: ((0.392, 0.792), 0.01)}
ZONES = {50: ((0.44, 0.14, 0.07), (0.66, 0.14, 0.105), (0.66, -0.14, 0.07)), 100: ((0.44, 0.14, 0.075), (0.66, 0.14, 0.105))}


def counter(f, S):
    box = lambda x0, x1, y0, y1: [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    if S == 500:
        f.slab("carcass", "counter", box(0.25, 0.85, 0.0, 0.8315), -0.3, 0.3, "cream", "laminate-chipboard", (7, 8, 0.2), role="detail")
        f.slab("worktop", "counter", box(0.25, 0.85, 0.8315, 0.9065), -0.3, 0.3, "teal-flat", "laminate-chipboard", (7.1, 8.1, 0.3))
        return
    f.slab("plinth", "counter", box(0.32, 0.85, 0.0, 0.142), -0.3, 0.3, "brown-black", "laminate-chipboard", (6.9, 7.9, 0.1))
    f.slab("carcass", "counter", box(0.27, 0.85, 0.142, 0.862), -0.3, 0.3, "cream", "laminate-chipboard", (7, 8, 0.2), role="detail")
    f.slab("worktop", "counter", box(0.25, 0.85, 0.862, 0.9), -0.3, 0.3, "teal" if S == 50 else "teal-flat", "laminate-chipboard", (7.1, 8.1, 0.3))
    hob = {50: 0.8965, 100: 0.8765, 200: 0.862}[S]
    f.slab("hob", "counter", box(0.295, 0.805, hob, 0.9065), -0.29, 0.29, "brown-black", "glass-ceramic", (7.2, 8.2, 0.4))
    if S in HANDLES:
        heights, r = HANDLES[S]
        for i, y in enumerate(heights):
            f.path(f"handle-{i + 1}", "counter", [(0.27 - 2.4 * r, y, -0.166, r), (0.27 - 2.4 * r, y, 0.166, r)], "mustard-flat", "stainless-steel-pot", (7.3, 7.95, 0.25))
        for i, (x, z, r) in enumerate(ZONES[S]):
            f.flat(P, f"zone-{i + 1}", "counter", arc(x, z, r, r, n=20 if S == 50 else 14), "cream", 0.45, role="texture", filled=False, pen=0.13 if S == 50 else 0.1)


def build(S):
    f = Fig(SLUG, FOLDER, S, pen=PEN[S])
    n, fine = N[S], S <= 100
    teal = "teal" if S == 50 else "teal-flat"
    orange = "burnt-orange" if S == 50 else "burnt-orange-flat"
    mustard = "mustard" if S == 50 else "mustard-flat"
    r0, r1, r2 = LEG[S]
    a0, a1, a2 = ARM[S]
    counter(f, S)
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.0875
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.413, r0, r1, n=n), teal, "denim", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.404, r1, r2, n=n), teal, "denim", 1.1 + d)
        f.run(f"shoe-{side}", f"foot-{side}", SHOE[S], "brown-black", "canvas-sneaker", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"shoe-tip-{side}", f"toe-{side}", TIP[S], "brown-black", "canvas-sneaker", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"sleeve-{side}", f"arm-{side}", taper(0.314, a0, a1, n=n), orange, "fleece-sweatshirt", (0.5 if s > 0 else 6, 5, 5))
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.247, a1, a2, n=n), orange, "fleece-sweatshirt", (0.51 if s > 0 else 6.1, 5.1, 5.1))
        f.turned(f"hand-{side}", f"hand-{side}", (HAND if s > 0 else FIST)[S], "cream", "skin", (0.49 if s > 0 else 6.2, 5.2, 5.2), role="detail", flat={50: 0.5, 100: 0.55, 200: 0.7, 500: None}[S] if s > 0 else {50: 0.8, 100: 0.8, 200: 0.9, 500: None}[S])
        if fine:
            e = 0.009 if S == 50 else 0.0095
            f.flat(F, f"eye-{side}", "head", arc(s * 0.028, 1.607, e, e + 0.003, n=10 if S == 50 else 8), "brown-black", 6.2)
            f.ball(f"eye-{side}", "head", (0.102, 1.607, s * 0.028), (0.006, e + 0.003, e), "brown-black", "hair")
            f.orb(f"pot-ear-{side}", "pot", (0.441, 1.012, -0.14 + s * 0.128), (0.04, 0.009 if S == 50 else 0.014, 0.024), "brown-black", "stainless-steel-pot", (7.6, 9.1, 0.6), steps=3)
    f.stack("slacks-seat", "pelvis", SEAT[S], teal, "denim", 3)
    f.stack("sweater", "torso", BODY[S], mustard, "fleece-sweatshirt", 4)
    f.stack("apron", "torso", BIB[S], "cream", "cotton-underwear", 4.4, role="detail")
    if S < 500:
        f.stack("apron-skirt", "pelvis", SKIRT[S], "cream", "cotton-underwear", 4.35, role="detail")
        f.turned("neck", "neck", [(-0.02, 0), (-0.02, 0.042 if fine else 0.046), (0.115, 0.038 if fine else 0.043), (0.115, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
        f.stack("soup", "pot", SOUP[S], "cream", "water", (7.55, 9.05, 0.55), zc=-0.14, role="detail")
    if fine:
        r = 0.008 if S == 50 else 0.012
        f.path("apron-loop", "torso", [(0.124, 1.355, 0.056, r), (0.07, 1.468, 0.066, r), (-0.05, 1.49, 0.05, r), (-0.078, 1.488, 0.0, r), (-0.05, 1.49, -0.05, r), (0.07, 1.468, -0.066, r), (0.124, 1.355, -0.056, r)], "brown-black", "cotton-underwear", (4.45, 4.45, 4.6), role="detail")
    f.stack("pot", "pot", POT[S], "mustard-flat", "stainless-steel-pot", (7.5, 9, 0.5), zc=-0.14)
    f.turned("spoon", "spoon", SPOON[S], "brown-black", "beech-wood", (6.3, 5.3, 5.3), role="detail")
    centre, radii, steps = HEAD[S]
    f.orb("head", "head", centre, radii, "cream", "skin", (5, 6, 7), role="detail", steps=steps)
    centre, radii, steps = HAIR[S]
    f.orb("hair", "head", centre, radii, "brown-black", "hair", (5.1, 5.9, 7.1), role="detail" if S < 500 else "body", steps=steps)
    if S < 500:
        nose = {50: ([(0.104, 1.622), (0.133, 1.58), (0.102, 1.572)], 0.012), 100: ([(0.102, 1.624), (0.134, 1.58), (0.1, 1.569)], 0.015), 200: ([(0.1, 1.628), (0.134, 1.58), (0.097, 1.564)], 0.02)}[S]
        f.slab("nose", "head", nose[0], -nose[1], nose[1], "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
    if fine:
        f.flat(F, "nose", "head", [(0.0, 1.607), (0.012, 1.569), (-0.008, 1.569)], "cream", 6.15)
        f.flat(F, "fringe", "head", bez((-0.071, 1.632), (-0.03, 1.668), (0.03, 1.668), (0.071, 1.632), 6 if S == 50 else 4, last=True) + arc(0.0, 1.642, 0.072, 0.072, 8, 172, n=8 if S == 50 else 6), "brown-black", 6.1)
        f.flat(E, "eye", "head", arc(0.09, 1.607, 0.009 if S == 50 else 0.011, 0.012 if S == 50 else 0.013, n=10 if S == 50 else 8), "brown-black", 5.2)
    if S == 50:
        f.flat(E, "mouth", "head", [(0.072, 1.544), (0.095, 1.549)], "brown-black", 5.2, closed=False, pen=0.13)
        f.flat(F, "mouth", "head", bez((-0.02, 1.547), (-0.009, 1.536), (0.009, 1.536), (0.02, 1.547), 5, last=True), "brown-black", 6.2, closed=False, pen=0.13)
        f.rod("mouth", "head", (0.092, 1.545, -0.016), (0.092, 1.545, 0.016), 0.005, 0.005, "brown-black", "skin")
        f.flat(F, "apron-pocket", "pelvis", bez((-0.06, 0.86), (-0.06, 0.76), (0.06, 0.76), (0.06, 0.86), 6, last=True), "brown-black", 4.5, closed=False, pen=0.13)
    texts = {
        50: (("Mid-century kitchen figure: a sweater wedge with sleeves in a second ink under a cream apron, limbs turned like table legs, pointed shoes, a pebble head with a bob, a counter block with a top that oversails, a hob, an enamel pot, a wooden spoon.", "Küchenfigur der Jahrhundertmitte: Pulloverkeil mit Ärmeln in zweiter Farbe unter cremefarbener Schürze, Glieder wie gedrechselte Tischbeine, spitze Schuhe, Kieselkopf mit Bob, Korpusblock mit überstehender Platte, Kochfeld, Emailtopf, Holzlöffel."), ("Fingers, ears, brows, the hood, cuffs, seams, laces, drawer joints, handle posts, hob controls, the hollow of pot and spoon.", "Finger, Ohren, Brauen, die Kapuze, Bündchen, Nähte, Schnürsenkel, Schubladenfugen, Griffstützen, Kochfeldbedienung, die Höhlung von Topf und Löffel."), "the face is an eye, a nose wedge and a mouth stroke; the apron is a bib on the torso and a skirt on the pelvis with a round neck loop; the three drawer handles are mustard bars, three cooking zones are cream rings of the plan; the soup is a cream disc on the pot; the right hand is a fist round the spoon", "das Gesicht besteht aus Auge, Nasenkeil und Mundstrich; die Schürze ist ein Latz am Oberkörper und ein Schurz am Becken mit runder Halsschlaufe; die drei Schubladengriffe sind senfgelbe Stäbe, drei Kochzonen cremefarbene Ringe des Grundrisses; die Suppe ist eine cremefarbene Scheibe auf dem Topf; die rechte Hand ist eine Faust um den Löffel"),
        100: (("The kitchen figure at half size: mustard wedge, orange sleeves, cream apron with loop, teal slacks, counter block with teal top and dark hob, mustard pot, dark spoon.", "Die Küchenfigur in halber Grösse: senfgelber Keil, orange Ärmel, cremefarbene Schürze mit Schlaufe, petrolfarbene Hose, Korpusblock mit petrolfarbener Platte und dunklem Kochfeld, senfgelber Topf, dunkler Löffel."), ("Mouth, apron pocket, the middle drawer handle and the small rear cooking zone.", "Mund, Schürzentasche, der mittlere Schubladengriff und die kleine hintere Kochzone."), "against 1:50 mouth and pocket are dropped, handles 3 to 2 (20 mm thick), zones 3 to 2; the hob is let 30 mm into the worktop so it prints, the spoon handle is 24 mm, the neck loop 24 mm; every ink is solid", "gegenüber 1:50 entfallen Mund und Tasche, Griffe 3 zu 2 (20 mm dick), Zonen 3 zu 2; das Kochfeld ist 30 mm in die Platte eingelassen, damit es druckt, der Löffelstiel ist 24 mm, die Halsschlaufe 24 mm; alle Farben im Vollton"),
        200: (("Stencil figure 9 mm tall: mustard wedge with orange sleeves and the cream apron, teal legs, dark shoes, cream head with a dark cap, at the cream block with teal top, dark hob and mustard pot.", "Schablonenfigur von 9 mm Höhe: senfgelber Keil mit orangen Ärmeln und cremefarbener Schürze, petrolfarbene Beine, dunkle Schuhe, cremefarbener Kopf mit dunkler Kappe, am cremefarbenen Block mit petrolfarbener Platte, dunklem Kochfeld und senfgelbem Topf."), ("Eyes, fringe, neck loop, pot ears, drawer handles and cooking zones.", "Augen, Stirnhaar, Halsschlaufe, Topfgriffe, Schubladengriffe und Kochzonen."), "against 1:100 loop, ears, handles and zones are dropped; the apron is 36 mm thick, the spoon a 36 to 40 mm stick without bowl, the hob as deep as the worktop", "gegenüber 1:100 entfallen Schlaufe, Topfgriffe, Griffe und Zonen; die Schürze ist 36 mm dick, der Löffel ein Stab von 36 bis 40 mm ohne Laffe, das Kochfeld so tief wie die Platte"),
        500: (("Pictogram 3.5 mm tall: mustard wedge with a cream front on teal legs, orange arms, cream head with a dark cap, at a cream block with a teal top and the mustard pot.", "Piktogramm von 3,5 mm Höhe: senfgelber Keil mit cremefarbener Front auf petrolfarbenen Beinen, orange Arme, cremefarbener Kopf mit dunkler Kappe, an einem cremefarbenen Block mit petrolfarbener Platte und dem senfgelben Topf."), ("Neck, nose, plinth recess, hob and soup.", "Hals, Nase, Sockelrücksprung, Kochfeld und Suppe."), "against 1:200 the neck is merged into head and body, bib and skirt into one apron plate 80 mm thick on the torso, plinth and carcass into one block, worktop and hob into one teal top 75 mm thick; the spoon is an 80 mm stick; limbs are at least 80 mm thick", "gegenüber 1:200 ist der Hals in Kopf und Rumpf, Latz und Schurz in eine 80 mm dicke Schürzenplatte am Oberkörper, Sockel und Korpus in einen Block, Platte und Kochfeld in eine 75 mm dicke petrolfarbene Platte eingerechnet; der Löffel ist ein 80-mm-Stab; die Glieder sind mindestens 80 mm dick"),
    }[S]
    essence, omitted, simple_en, simple_de = texts
    f.write(
        decisions(essence, ("Stature 1.72 m, joints and limb lengths as measured; shoulders 0.39 m; counter 0.6 m wide, 0.6 m deep, 0.9 m high, 0.25 m ahead of the hips; pot 0.23 m across.", "Körperhöhe 1,72 m, Gelenke und Gliederlängen wie gemessen; Schultern 0,39 m; Zeile 0,6 m breit, 0,6 m tief, 0,9 m hoch, 0,25 m vor der Hüfte; Topf 0,23 m Durchmesser."), (f"Every part is one body that reads the same in all three views and every pose: turned limbs, boxy lofts on pelvis and torso, lofted shoes on foot and toe, ellipsoid head and hair, counter plates, a round lofted pot, a turned spoon; {simple_en}.", f"Jeder Teil ist ein Körper, der in allen drei Ansichten und jeder Pose gleich gelesen wird: gedrechselte Glieder, kantige Lofts auf Becken und Oberkörper, Schuhe als Lofts auf Fuss und Zehe, Kopf und Haar als Ellipsoide, Korpusplatten, ein runder Topf-Loft, ein gedrechselter Löffel; {simple_de}."), omitted),
        decisions((f"The figure of the 1:{S} drawing in the round: seat and sweater lofts, the apron as thin lofts in front, one taper per limb bone, mitten and fist, shoe and toe lofts, head and hair ellipsoids, the counter as plates, pot and spoon.", f"Die Figur der Zeichnung 1:{S} als Körper: Gesäss- und Pullover-Loft, die Schürze als dünne Lofts davor, ein Kegel je Gliedknochen, Fäustling und Faust, Schuh- und Zehen-Loft, Kopf- und Haarellipsoid, die Zeile als Platten, Topf und Löffel."), (f"The bodies of the 1:{S} drawing, number for number.", f"Die Körper der Zeichnung 1:{S}, Zahl für Zahl."), ("Touching parts have different spot colours, so the unlit body separates sleeves, apron and hands from the trunk and the pot from the top; eyes and mouth, where drawn, are beads and a rod; the cooking zones are print only.", "Sich berührende Teile haben verschiedene Schmuckfarben, sodass der unbeleuchtete Körper Ärmel, Schürze und Hände vom Rumpf und den Topf von der Platte trennt; Augen und Mund sind, wo gezeichnet, Perlen und ein Stab; die Kochzonen sind nur Druck."), omitted),
        NOTES if S == 50 else None,
    )


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        build(int(scale))
