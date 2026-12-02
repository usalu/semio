"""☕ Retro person with a paper cup: every number set by hand per scale (world rest metres: x ahead, y up from the ground, z left; turned limbs and the cup in the frame of their bone).

Touching parts never share a spot colour: burnt-orange jacket, teal sleeves and hood, mustard cords, teal suede shoes; the cream cup carries an orange band where the cream hand holds it.
Run: python3 person-drinking-coffee.py [50 100 200 500]
"""
import sys

from retro_c_kit import Fig, arc, bez, decisions, taper

SLUG, FOLDER = "person-drinking-coffee", "👤️humans/person-drinking-coffee"
E, F, P = "elevation", "front", "plan"
NOTES = {"en": "Drawn as a mid-century coffee-break figure: a boxy burnt-orange wool jacket with teal sleeves and hood, a dark collar and three mustard buttons, mustard corduroys, cream socks in teal suede shoes, a pebble head with a brown-black quiff, a cream paper cup with a burnt-orange band and a dark coffee top.", "de": "Als Kaffeepausenfigur der Jahrhundertmitte gezeichnet: kantige gebranntorange Wolljacke mit petrolfarbenen Ärmeln und Kapuze, dunklem Kragen und drei senfgelben Knöpfen, senfgelbe Cordhose, cremefarbene Socken in petrolfarbenen Wildlederschuhen, Kieselkopf mit braunschwarzer Tolle, cremefarbener Pappbecher mit gebranntoranger Manschette und dunklem Kaffeespiegel."}
PEN = {50: None, 100: None, 200: 0.1, 500: 0.07}
N = {50: 4, 100: 3, 200: 2, 500: 2}
LEG = {50: (0.083, 0.058, 0.04), 100: (0.083, 0.058, 0.04), 200: (0.083, 0.059, 0.042), 500: (0.084, 0.062, 0.045)}
ARM = {50: (0.066, 0.05, 0.04), 100: (0.066, 0.05, 0.04), 200: (0.066, 0.05, 0.041), 500: (0.062, 0.05, 0.042)}
SHOE = {
    50: [(-0.063, 0.04, 0.04, 0.03, 3), (-0.03, 0.043, 0.043, 0.04, 4), (0.03, 0.042, 0.042, 0.049, 4), (0.09, 0.036, 0.036, 0.051, 4), (0.152, 0.027, 0.027, 0.05, 4)],
    100: [(-0.063, 0.041, 0.041, 0.033, 3), (0.02, 0.043, 0.043, 0.049, 4), (0.152, 0.027, 0.027, 0.05, 4)],
    200: [(-0.063, 0.041, 0.041, 0.04, 3), (0.152, 0.028, 0.028, 0.05, 4)],
    500: [(-0.062, 0.039, 0.039, 0.042, 3), (0.09, 0.036, 0.036, 0.043, 3), (0.2163, 0.026, 0.026, 0.036, 3)],
}
TIP = {
    50: [(0.147, 0.027, 0.027, 0.05, 4), (0.19, 0.022, 0.022, 0.043, 3.5), (0.2165, 0.012, 0.012, 0.022, 2)],
    100: [(0.147, 0.027, 0.027, 0.05, 4), (0.2165, 0.014, 0.014, 0.026, 2)],
    200: [(0.147, 0.028, 0.028, 0.05, 4), (0.2175, 0.018, 0.018, 0.03, 2)],
}
HAND = {
    50: [(-0.02, 0), (-0.02, 0.022), (0.0, 0.026), (0.05, 0.034), (0.095, 0.027), (0.126, 0.0)],
    100: [(-0.02, 0), (-0.02, 0.024), (0.05, 0.035), (0.095, 0.028), (0.126, 0.0)],
    200: [(-0.02, 0), (-0.02, 0.032), (0.08, 0.034), (0.126, 0.0)],
    500: [(-0.02, 0), (-0.02, 0.04), (0.08, 0.04), (0.122, 0.0)],
}
SEAT = {
    50: [(0.8, -0.006, 0.102, 0.164, 4), (0.91, -0.009, 0.108, 0.169, 4), (0.99, -0.012, 0.1, 0.156, 4)],
    100: [(0.8, -0.006, 0.102, 0.164, 4), (0.91, -0.009, 0.108, 0.169, 4), (0.99, -0.012, 0.1, 0.156, 4)],
    200: [(0.8, -0.008, 0.104, 0.166, 4), (0.99, -0.012, 0.104, 0.16, 4)],
    500: [(0.816, -0.008, 0.104, 0.166, 4), (0.99, -0.012, 0.104, 0.16, 4)],
}
WAIST = {
    50: [(0.93, -0.006, 0.108, 0.166, 3.5), (1.06, -0.006, 0.11, 0.168, 3.5), (1.2, -0.006, 0.114, 0.174, 3.5)],
    100: [(0.93, -0.006, 0.108, 0.166, 3.5), (1.2, -0.006, 0.114, 0.174, 3.5)],
    200: [(0.92, -0.006, 0.108, 0.167, 3.5), (1.2, -0.006, 0.114, 0.175, 3.5)],
    500: [(0.922, -0.01, 0.11, 0.167, 3.5), (1.2, -0.012, 0.118, 0.175, 3.5)],
}
TOP = {
    50: [(1.17, -0.006, 0.113, 0.172, 3.5), (1.37, -0.005, 0.123, 0.19, 3.5), (1.44, -0.005, 0.119, 0.194, 3.5), (1.48, -0.005, 0.088, 0.16, 3.5), (1.506, -0.005, 0.05, 0.08, 3)],
    100: [(1.17, -0.006, 0.113, 0.172, 3.5), (1.38, -0.005, 0.123, 0.191, 3.5), (1.46, -0.005, 0.108, 0.193, 3.5), (1.506, -0.005, 0.05, 0.08, 3)],
    200: [(1.17, -0.006, 0.113, 0.173, 3.5), (1.4, -0.005, 0.124, 0.196, 3.5), (1.51, -0.005, 0.06, 0.12, 3.5)],
    500: [(1.17, -0.012, 0.117, 0.173, 3.5), (1.4, -0.016, 0.135, 0.194, 3.5), (1.515, -0.012, 0.07, 0.12, 3.5)],
}
HEAD = {50: ((0.018, 1.625, 0.0), (0.098, 0.112, 0.076), 9), 100: ((0.018, 1.625, 0.0), (0.098, 0.112, 0.076), 7), 200: ((0.018, 1.626, 0.0), (0.099, 0.112, 0.076), 5), 500: ((0.017, 1.622, 0.0), (0.097, 0.116, 0.076), 5)}
HAIR = {50: ((-0.006, 1.672, 0.0), (0.078, 0.077, 0.082), 7), 100: ((-0.006, 1.672, 0.0), (0.078, 0.0745, 0.082), 7), 200: ((0.0, 1.668, 0.0), (0.083, 0.0785, 0.083), 5), 500: ((0.0, 1.668, 0.0), (0.084, 0.0785, 0.083), 5)}
QUIFF = {50: ((0.05, 1.722, 0.0), (0.04, 0.027, 0.05)), 100: ((0.048, 1.716, 0.0), (0.044, 0.03, 0.054))}
CUP = {
    50: [(0.0, 0), (0.0, 0.031), (0.104, 0.045), (0.104, 0)],
    100: [(0.0, 0), (0.0, 0.032), (0.098, 0.045), (0.098, 0)],
    200: [(0.0, 0), (0.0, 0.034), (0.112, 0.046), (0.112, 0)],
    500: [(0.0, 0), (0.0, 0.04), (0.112, 0.046), (0.112, 0)],
}
BAND = {50: [(0.03, 0), (0.03, 0.038), (0.08, 0.0446), (0.08, 0)], 100: [(0.026, 0), (0.026, 0.039), (0.08, 0.0458), (0.08, 0)], 200: [(0.02, 0), (0.02, 0.04), (0.085, 0.047), (0.085, 0)]}
COFFEE = {50: [(0.1, 0), (0.1, 0.047), (0.112, 0.047), (0.112, 0)], 100: [(0.09, 0), (0.09, 0.047), (0.112, 0.047), (0.112, 0)]}


def build(S):
    f = Fig(SLUG, FOLDER, S, pen=PEN[S])
    n, fine = N[S], S <= 100
    teal = "teal" if S == 50 else "teal-flat"
    orange = "burnt-orange" if S == 50 else "burnt-orange-flat"
    r0, r1, r2 = LEG[S]
    a0, a1, a2 = ARM[S]
    mustard = "mustard" if S == 50 else "mustard-flat"
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.0865
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.421, r0, r1, n=n), mustard, "corduroy", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.41, r1, r2, n=n), mustard, "corduroy", 1.1 + d)
        if fine:
            f.turned(f"sock-{side}", f"shank-{side}", [(0.335, 0), (0.335, 0.049), (0.4, 0.044), (0.4, 0)], "cream", "cotton-sock", 1.15 + d, role="detail")
        f.run(f"shoe-{side}", f"foot-{side}", SHOE[S], "teal-flat", "suede-sneaker", (1.2 + d, 2.5, 0.9), zc=zc)
        if S < 500:
            f.run(f"shoe-tip-{side}", f"toe-{side}", TIP[S], "teal-flat", "suede-sneaker", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"sleeve-{side}", f"arm-{side}", taper(0.319, a0, a1, n=n), teal, "wool-jacket", (0.5 if s > 0 else 6, 5, 5))
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.251, a1, a2, n=n), teal, "wool-jacket", (0.51 if s > 0 else 6.1, 5.1, 5.1))
        f.turned(f"hand-{side}", f"hand-{side}", HAND[S], "cream", "skin", (0.49 if s > 0 else 6.4, 5.4, 5.4), role="detail", flat={50: 0.5, 100: 0.55, 200: 0.7, 500: None}[S])
        if fine:
            e = 0.009 if S == 50 else 0.0095
            f.flat(F, f"eye-{side}", "head", arc(s * 0.03, 1.627, e, e + 0.003, n=10 if S == 50 else 8), "brown-black", 6.2)
            f.ball(f"eye-{side}", "head", (0.105, 1.627, s * 0.03), (0.006, e + 0.003, e), "brown-black", "hair")
    f.stack("cords-seat", "pelvis", SEAT[S], mustard, "corduroy", 3)
    f.stack("jacket-waist", "lumbar", WAIST[S], orange, "wool-jacket", 3.9)
    f.stack("jacket", "torso", TOP[S], orange, "wool-jacket", 4)
    if fine:
        f.stack("collar", "torso", [(1.484, -0.005, 0.07, 0.086, 3), (1.522, -0.005, 0.06, 0.074, 3)], "brown-black", "wool-jacket", (4.06, 4.06, 4.55), role="detail")
        centre, radii = QUIFF[S]
        f.orb("quiff", "head", centre, radii, "brown-black", "hair", (5.15, 6.1, 7.15), role="detail", steps=3)
    if S < 500:
        f.orb("hood", "torso", (-0.105, 1.425, 0.0), (0.052, 0.074, 0.118), "teal-flat", "wool-jacket", (4.05, 3.4, 4.6), steps=5 if fine else 3)
        f.turned("neck", "neck", [(-0.02, 0), (-0.02, 0.044 if fine else 0.047), (0.115, 0.039 if fine else 0.044), (0.115, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    f.turned("cup", "cup", CUP[S], "cream" if S < 500 else "burnt-orange-flat", "paper-cup", (6.3, 5.3, 5.3), role="detail" if S < 500 else "body")
    if S < 500:
        f.turned("cup-band", "cup", BAND[S], "burnt-orange-flat", "cardboard-sleeve", (6.31, 5.31, 5.31))
    if fine:
        f.turned("coffee", "cup", COFFEE[S], "brown-black", "coffee", (6.32, 5.32, 5.32), role="detail")
    centre, radii, steps = HEAD[S]
    f.orb("head", "head", centre, radii, "cream", "skin", (5, 6, 7), role="detail", steps=steps)
    centre, radii, steps = HAIR[S]
    f.orb("hair", "head", centre, radii, "brown-black", "hair", (5.1, 5.9, 7.1), role="detail" if S < 500 else "body", steps=steps)
    if S < 500:
        nose = {50: ([(0.108, 1.643), (0.14, 1.6), (0.106, 1.592)], 0.013), 100: ([(0.106, 1.645), (0.141, 1.6), (0.104, 1.589)], 0.015), 200: ([(0.104, 1.649), (0.141, 1.6), (0.101, 1.584)], 0.02)}[S]
        f.slab("nose", "head", nose[0], -nose[1], nose[1], "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
    if fine:
        f.flat(F, "nose", "head", [(0.0, 1.627), (0.013, 1.588), (-0.009, 1.588)], "cream", 6.15)
        f.flat(F, "fringe", "head", bez((-0.073, 1.655), (-0.06, 1.7), (-0.01, 1.668), (0.074, 1.672), 6 if S == 50 else 4, last=True) + arc(0.0, 1.664, 0.075, 0.075, 6, 174, n=8 if S == 50 else 6), "brown-black", 6.05)
        f.flat(E, "eye", "head", arc(0.092, 1.627, 0.009 if S == 50 else 0.011, 0.012 if S == 50 else 0.013, n=10 if S == 50 else 8), "brown-black", 5.2)
    if S == 50:
        f.flat(E, "mouth", "head", [(0.074, 1.562), (0.098, 1.567)], "brown-black", 5.2, closed=False, pen=0.13)
        f.flat(F, "mouth", "head", bez((-0.021, 1.565), (-0.01, 1.553), (0.01, 1.553), (0.021, 1.565), 5, last=True), "brown-black", 6.2, closed=False, pen=0.13)
        f.rod("mouth", "head", (0.095, 1.563, -0.017), (0.095, 1.563, 0.017), 0.005, 0.005, "brown-black", "skin")
        for i, (bone, y) in enumerate((("torso", 1.38), ("torso", 1.25), ("lumbar", 1.1))):
            f.flat(F, f"button-{i + 1}", bone, arc(0.0, y, 0.014, 0.014, n=10), "mustard-flat", 4.3, role="body")
            f.ball(f"button-{i + 1}", bone, (0.116 if i else 0.118, y, 0.0), (0.008, 0.014, 0.014), "mustard-flat", "wool-jacket")
    texts = {
        50: (("Mid-century coffee-break figure: a boxy jacket in two inks with hood, collar and buttons, corduroys turned like table legs, suede shoes, a pebble head with a quiff, a paper cup with a band.", "Kaffeepausenfigur der Jahrhundertmitte: kantige Jacke in zwei Farben mit Kapuze, Kragen und Knöpfen, Cordhose wie gedrechselte Tischbeine, Wildlederschuhe, Kieselkopf mit Tolle, Pappbecher mit Manschette."), ("Fingers, ears, brows, cuffs, pocket, seams, corduroy ribs, laces, soles, the cup bottom and the hollow of the cup.", "Finger, Ohren, Brauen, Bündchen, Tasche, Nähte, Cordrippen, Schnürsenkel, Sohlen, der Becherboden und die Höhlung des Bechers."), "the face is an eye, a nose wedge and a mouth stroke; the buttons are three mustard beads; the cup is a turned cone with an orange band under the hand and a dark coffee disc as its top", "das Gesicht besteht aus Auge, Nasenkeil und Mundstrich; die Knöpfe sind drei senfgelbe Perlen; der Becher ist ein gedrechselter Kegel mit oranger Manschette unter der Hand und dunkler Kaffeescheibe als Abschluss"),
        100: (("The coffee-break figure at half size: orange box, teal sleeves and hood, dark collar, mustard legs, teal shoes, quiff, cup with band and coffee top.", "Die Kaffeepausenfigur in halber Grösse: oranger Kasten, petrolfarbene Ärmel und Kapuze, dunkler Kragen, senfgelbe Beine, petrolfarbene Schuhe, Tolle, Becher mit Manschette und Kaffeespiegel."), ("Mouth and buttons.", "Mund und Knöpfe."), "against 1:50 mouth and buttons are dropped; every ink is solid; the coffee top is 22 mm thick, the cup band 54 mm wide", "gegenüber 1:50 entfallen Mund und Knöpfe; alle Farben im Vollton; der Kaffeespiegel ist 22 mm dick, die Manschette 54 mm breit"),
        200: (("Stencil figure 9 mm tall: orange box with teal sleeves and hood, mustard legs, teal shoes, cream head with a dark cap, the cream cup with its orange band.", "Schablonenfigur von 9 mm Höhe: oranger Kasten mit petrolfarbenen Ärmeln und Kapuze, senfgelbe Beine, petrolfarbene Schuhe, cremefarbener Kopf mit dunkler Kappe, der cremefarbene Becher mit oranger Manschette."), ("Eyes, fringe, quiff, collar, socks and the coffee top.", "Augen, Stirnhaar, Tolle, Kragen, Socken und der Kaffeespiegel."), "against 1:100 the quiff is merged into the hair cap, the collar into the jacket, the sock into the shank, the coffee into the cup; the band is 65 mm wide and stays as the accent", "gegenüber 1:100 ist die Tolle in die Haarkappe, der Kragen in die Jacke, die Socke in den Unterschenkel, der Kaffee in den Becher eingerechnet; die Manschette ist 65 mm breit und bleibt der Akzent"),
        500: (("Pictogram 3.5 mm tall: orange box on mustard legs, teal arms and shoes, cream head with a dark cap, an orange cup.", "Piktogramm von 3,5 mm Höhe: oranger Kasten auf senfgelben Beinen, petrolfarbene Arme und Schuhe, cremefarbener Kopf mit dunkler Kappe, ein oranger Becher."), ("Hood, neck, nose and the cup's cream.", "Kapuze, Hals, Nase und das Becherweiss."), "against 1:200 the hood is merged into the back of the jacket, the neck into head and jacket, the toe into the shoe (the asset moves no toe at this scale), the cup into its band colour (112 mm long, 80 to 92 mm thick); limbs are at least 80 mm thick", "gegenüber 1:200 ist die Kapuze in den Jackenrücken, der Hals in Kopf und Jacke, die Zehe in den Schuh (das Asset bewegt in diesem Massstab keine Zehe), der Becher in die Farbe seiner Manschette eingerechnet (112 mm lang, 80 bis 92 mm dick); die Glieder sind mindestens 80 mm dick"),
    }[S]
    essence, omitted, simple_en, simple_de = texts
    f.write(
        decisions(essence, ("Stature 1.75 m, joints and limb lengths as measured; shoulders 0.39 m, with sleeves 0.44 m; hips 0.34 m; cup 0.11 m tall, 0.09 m across.", "Körperhöhe 1,75 m, Gelenke und Gliederlängen wie gemessen; Schultern 0,39 m, mit Ärmeln 0,44 m; Hüfte 0,34 m; Becher 0,11 m hoch, 0,09 m Durchmesser."), (f"Every part is one body that reads the same in all three views and every pose: turned limbs, boxy lofts on pelvis, lumbar and torso, lofted shoes, ellipsoid head and hair, a turned cup on its own bone; {simple_en}.", f"Jeder Teil ist ein Körper, der in allen drei Ansichten und jeder Pose gleich gelesen wird: gedrechselte Glieder, kantige Lofts auf Becken, Lende und Oberkörper, Schuhe als Lofts, Kopf und Haar als Ellipsoide, ein gedrechselter Becher auf eigenem Knochen; {simple_de}."), omitted),
        decisions((f"The figure of the 1:{S} drawing in the round: seat, waist and jacket lofts, one taper per limb bone, mitten hands, shoe lofts, head and hair ellipsoids, the cup as a turned cone.", f"Die Figur der Zeichnung 1:{S} als Körper: Gesäss-, Taillen- und Jacken-Loft, ein Kegel je Gliedknochen, Fäustlinge, Schuh-Lofts, Kopf- und Haarellipsoid, der Becher als gedrechselter Kegel."), (f"The bodies of the 1:{S} drawing, number for number.", f"Die Körper der Zeichnung 1:{S}, Zahl für Zahl."), ("Touching parts have different spot colours, so the unlit body separates sleeves, hood and hands from the trunk and the cup from the hand; eyes, mouth and buttons, where drawn, are beads and a rod.", "Sich berührende Teile haben verschiedene Schmuckfarben, sodass der unbeleuchtete Körper Ärmel, Kapuze und Hände vom Rumpf und den Becher von der Hand trennt; Augen, Mund und Knöpfe sind, wo gezeichnet, Perlen und ein Stab."), omitted),
        NOTES if S == 50 else None,
    )


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        build(int(scale))
