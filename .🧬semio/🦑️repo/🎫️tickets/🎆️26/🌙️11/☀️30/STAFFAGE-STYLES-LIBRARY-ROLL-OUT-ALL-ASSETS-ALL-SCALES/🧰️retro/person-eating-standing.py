"""🥪 Retro person eating on the go: every number set by hand per scale (world rest metres: x ahead, y up from the ground, z left; turned limbs, roll and bottle in the frame of their bone).

Touching parts never share a spot colour: cream sweatshirt with an orange chest stripe, teal sleeves, hood, collar and hem, burnt-orange slacks, a mustard roll and a teal bottle in cream fists.
Run: python3 person-eating-standing.py [50 100 200 500]
"""
import sys

from retro_c_kit import Fig, arc, bez, decisions, taper

SLUG, FOLDER = "person-eating-standing", "👤️humans/person-eating-standing"
E, F, P = "elevation", "front", "plan"
NOTES = {"en": "Drawn as a mid-century lunch-break figure: a key-lined cream sweatshirt wedge with a burnt-orange chest stripe and teal sleeves, hood, collar and hem band, tapered burnt-orange slacks, cream socks in brown-black pointed sneakers, a pebble head with a side-swept brown-black crop and ponytail with a mustard tie, a mustard bread roll with an orange filling leaf in the right fist and a teal bottle with a mustard cap in the left.", "de": "Als Mittagspausenfigur der Jahrhundertmitte gezeichnet: konturierter cremefarbener Sweatshirt-Keil mit gebranntorangem Bruststreifen und petrolfarbenen Ärmeln, Kapuze, Kragen und Saumband, konische gebranntorange Hose, cremefarbene Socken in braunschwarzen spitzen Turnschuhen, Kieselkopf mit seitlich gekämmtem braunschwarzem Schopf und Pferdeschwanz mit senfgelbem Haargummi, ein senfgelbes Brötchen mit orangem Belagblatt in der rechten Faust und eine petrolfarbene Flasche mit senfgelbem Deckel in der linken."}
PEN = {50: None, 100: None, 200: 0.1, 500: 0.07}
N = {50: 4, 100: 3, 200: 2, 500: 2}
LEG = {50: (0.087, 0.06, 0.041), 100: (0.087, 0.06, 0.041), 200: (0.087, 0.061, 0.043), 500: (0.088, 0.064, 0.046)}
ARM = {50: (0.072, 0.053, 0.041), 100: (0.072, 0.053, 0.041), 200: (0.072, 0.053, 0.042), 500: (0.073, 0.055, 0.044)}
SHOE = {
    50: [(-0.076, 0.045, 0.045, 0.03, 3), (-0.04, 0.05, 0.05, 0.043, 4), (0.02, 0.051, 0.051, 0.051, 4), (0.095, 0.04, 0.04, 0.053, 4), (0.158, 0.03, 0.03, 0.052, 4)],
    100: [(-0.076, 0.046, 0.046, 0.034, 3), (0.01, 0.051, 0.051, 0.051, 4), (0.158, 0.03, 0.03, 0.052, 4)],
    200: [(-0.076, 0.047, 0.047, 0.04, 3), (0.158, 0.031, 0.031, 0.052, 4)],
    500: [(-0.076, 0.047, 0.047, 0.045, 3), (0.158, 0.034, 0.034, 0.052, 3)],
}
TIP = {
    50: [(0.153, 0.03, 0.03, 0.052, 4), (0.192, 0.025, 0.025, 0.045, 3.5), (0.2159, 0.014, 0.014, 0.024, 2)],
    100: [(0.153, 0.03, 0.03, 0.052, 4), (0.2159, 0.016, 0.016, 0.028, 2)],
    200: [(0.153, 0.031, 0.031, 0.052, 4), (0.2159, 0.02, 0.02, 0.032, 2)],
    500: [(0.153, 0.034, 0.034, 0.052, 3), (0.2159, 0.028, 0.028, 0.04, 3)],
}
FIST = {
    50: [(-0.02, 0), (-0.02, 0.024), (0.02, 0.034), (0.085, 0.037), (0.112, 0.028), (0.128, 0.0)],
    100: [(-0.02, 0), (-0.02, 0.026), (0.03, 0.037), (0.09, 0.037), (0.128, 0.0)],
    200: [(-0.02, 0), (-0.02, 0.034), (0.09, 0.038), (0.128, 0.0)],
    500: [(-0.02, 0), (-0.02, 0.04), (0.09, 0.042), (0.128, 0.0)],
}
SEAT = {
    50: [(0.845, -0.006, 0.108, 0.169, 4), (0.955, -0.009, 0.115, 0.175, 4), (1.055, -0.012, 0.106, 0.16, 4)],
    100: [(0.845, -0.006, 0.108, 0.169, 4), (0.955, -0.009, 0.115, 0.175, 4), (1.055, -0.012, 0.106, 0.16, 4)],
    200: [(0.845, -0.006, 0.11, 0.171, 4), (1.055, -0.012, 0.108, 0.164, 4)],
    500: [(0.845, -0.006, 0.11, 0.171, 4), (1.055, -0.012, 0.108, 0.164, 4)],
}
BODY = {
    50: [(0.955, -0.008, 0.114, 0.17, 3.5), (1.22, -0.012, 0.12, 0.178, 3.5), (1.42, -0.014, 0.13, 0.194, 3.5), (1.495, -0.014, 0.124, 0.197, 3.5), (1.538, -0.012, 0.09, 0.16, 3.5), (1.563, -0.01, 0.05, 0.08, 3)],
    100: [(0.955, -0.008, 0.114, 0.17, 3.5), (1.42, -0.014, 0.13, 0.194, 3.5), (1.515, -0.014, 0.112, 0.196, 3.5), (1.563, -0.01, 0.05, 0.08, 3)],
    200: [(0.915, -0.008, 0.114, 0.17, 3.5), (1.44, -0.014, 0.13, 0.197, 3.5), (1.566, -0.01, 0.06, 0.12, 3.5)],
    500: [(0.915, -0.01, 0.116, 0.17, 3.5), (1.42, -0.024, 0.142, 0.198, 3.5), (1.572, -0.02, 0.07, 0.12, 3.5)],
}
STRIPE = {50: [(1.3, -0.013, 0.127, 0.1875, 3.5), (1.37, -0.014, 0.1305, 0.193, 3.5)], 100: [(1.3, -0.011, 0.126, 0.187, 3.5), (1.37, -0.013, 0.131, 0.194, 3.5)], 200: [(1.3, -0.012, 0.13, 0.19, 3.5), (1.38, -0.013, 0.132, 0.196, 3.5)]}
HEAD = {50: ((0.021, 1.681, 0.0), (0.1, 0.114, 0.078), 9), 100: ((0.021, 1.681, 0.0), (0.1, 0.114, 0.078), 7), 200: ((0.021, 1.681, 0.0), (0.101, 0.115, 0.078), 5), 500: ((0.019, 1.677, 0.0), (0.102, 0.12, 0.078), 5)}
HAIR = {50: ((-0.004, 1.73, 0.0), (0.087, 0.0792, 0.085), 7), 100: ((-0.004, 1.731, 0.0), (0.087, 0.08, 0.086), 7), 200: ((-0.004, 1.733, 0.0), (0.088, 0.081, 0.089), 5), 500: ((-0.002, 1.733, 0.0), (0.094, 0.084, 0.092), 5)}
TAIL = {50: [(-0.025, 0), (-0.015, 0.022), (0.04, 0.035), (0.09, 0.025), (0.129, 0.0)], 100: [(-0.025, 0), (-0.012, 0.026), (0.045, 0.036), (0.129, 0.0)], 200: [(-0.02, 0), (0.03, 0.037), (0.121, 0.0)]}
ROLL = {
    50: [(-0.072, 0), (-0.05, 0.03), (0.0, 0.04), (0.07, 0.04), (0.115, 0.03), (0.137, 0.0)],
    100: [(-0.072, 0), (-0.045, 0.033), (0.035, 0.041), (0.11, 0.033), (0.137, 0.0)],
    200: [(-0.072, 0), (-0.04, 0.038), (0.105, 0.038), (0.137, 0.0)],
    500: [(-0.072, 0), (-0.045, 0.044), (0.11, 0.044), (0.137, 0.0)],
}
LEAF = {50: [(-0.06, 0), (-0.04, 0.04), (0.035, 0.05), (0.105, 0.04), (0.125, 0.0)], 100: [(-0.06, 0), (-0.03, 0.045), (0.095, 0.045), (0.125, 0.0)]}
BOTTLE = {
    50: [(-0.098, 0), (-0.098, 0.03), (0.03, 0.033), (0.07, 0.03), (0.09, 0.014), (0.102, 0.013), (0.102, 0)],
    100: [(-0.098, 0), (-0.098, 0.031), (0.04, 0.033), (0.085, 0.016), (0.1, 0.015), (0.1, 0)],
    200: [(-0.098, 0), (-0.098, 0.032), (0.05, 0.034), (0.116, 0.018), (0.116, 0)],
    500: [(-0.098, 0), (-0.098, 0.04), (0.06, 0.04), (0.118, 0.03), (0.118, 0)],
}
CAP = {50: [(0.098, 0), (0.098, 0.017), (0.117, 0.017), (0.117, 0)], 100: [(0.09, 0), (0.09, 0.019), (0.117, 0.019), (0.117, 0)]}


def build(S):
    f = Fig(SLUG, FOLDER, S, pen=PEN[S])
    n, fine = N[S], S <= 100
    teal = "teal" if S == 50 else "teal-flat"
    orange = "burnt-orange" if S == 50 else "burnt-orange-flat"
    r0, r1, r2 = LEG[S]
    a0, a1, a2 = ARM[S]
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.0927
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.435, r0, r1, n=n), orange, "cotton-twill", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.425, r1, r2, n=n), orange, "cotton-twill", 1.1 + d)
        if fine:
            f.turned(f"sock-{side}", f"shank-{side}", [(0.33, 0), (0.33, 0.051), (0.41, 0.046), (0.41, 0)], "cream", "cotton-sock", 1.15 + d, role="detail")
        f.run(f"shoe-{side}", f"foot-{side}", SHOE[S], "brown-black", "leather-sneaker", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"shoe-tip-{side}", f"toe-{side}", TIP[S], "brown-black", "leather-sneaker", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"sleeve-{side}", f"arm-{side}", taper(0.33, a0, a1, n=n), teal, "cotton-sweatshirt", (0.5 if s > 0 else 6, 5, 5))
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.26, a1, a2, n=n), teal, "cotton-sweatshirt", (0.51 if s > 0 else 6.1, 5.1, 5.1))
        f.turned(f"hand-{side}", f"hand-{side}", FIST[S], "cream", "skin", (0.49 if s > 0 else 6.4, 5.4, 5.4), role="detail", flat={50: 0.8, 100: 0.8, 200: 0.9, 500: None}[S])
        if fine:
            e = 0.009 if S == 50 else 0.0095
            f.flat(F, f"eye-{side}", "head", arc(s * 0.03, 1.681, e, e + 0.003, n=10 if S == 50 else 8), "brown-black", 6.2)
            f.ball(f"eye-{side}", "head", (0.11, 1.681, s * 0.03), (0.006, e + 0.003, e), "brown-black", "hair")
    f.stack("slacks-seat", "pelvis", SEAT[S], orange, "cotton-twill", 3)
    f.stack("sweatshirt", "torso", BODY[S], "cream", "cotton-sweatshirt", 4, role="detail")
    if S < 500:
        f.stack("chest-stripe", "torso", STRIPE[S], "burnt-orange-flat", "cotton-sweatshirt", 4.03)
        f.orb("hood", "torso", (-0.11, 1.465, 0.0), (0.064, 0.098, 0.112), "teal-flat", "cotton-sweatshirt", (4.05, 3.4, 4.6), steps=5 if fine else 3)
        f.turned("neck", "neck", [(-0.02, 0), (-0.02, 0.046 if fine else 0.049), (0.122, 0.041 if fine else 0.046), (0.122, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
        f.turned("ponytail", "ponytail", TAIL[S], "brown-black", "hair", (4.9, 5.8, 7.2), role="detail")
    if fine:
        f.stack("hem-band", "torso", [(0.908, -0.008, 0.117, 0.174, 3.5), (0.963, -0.008, 0.118, 0.175, 3.5)], "teal-flat", "cotton-sweatshirt", 4.02)
        f.stack("collar", "torso", [(1.54, -0.011, 0.07, 0.09, 3), (1.576, -0.008, 0.06, 0.076, 3)], "teal-flat", "cotton-sweatshirt", (4.06, 4.06, 4.55))
        f.orb("pony-tie", "head", (-0.09, 1.7, 0.0), (0.016, 0.02, 0.024) if S == 50 else (0.018, 0.022, 0.027), "mustard-flat", "hair", (4.95, 5.85, 7.25), steps=3)
        f.turned("filling", "sandwich", LEAF[S], "burnt-orange-flat", "sandwich-filling", (6.29, 5.29, 5.29), flat=0.25 if S == 50 else 0.35)
        f.turned("bottle-cap", "bottle", CAP[S], "mustard-flat", "pet-bottle", (0.47, 5.31, 5.31))
    f.turned("roll", "sandwich", ROLL[S], "mustard-flat", "bread-roll", (6.3, 5.3, 5.3))
    f.turned("bottle", "bottle", BOTTLE[S], "teal-flat", "pet-bottle", (0.48, 5.3, 5.3))
    centre, radii, steps = HEAD[S]
    f.orb("head", "head", centre, radii, "cream", "skin", (5, 6, 7), role="detail", steps=steps)
    centre, radii, steps = HAIR[S]
    f.orb("hair", "head", centre, radii, "brown-black", "hair", (5.1, 5.9, 7.1), role="detail" if S < 500 else "body", steps=steps)
    if S < 500:
        nose = {50: ([(0.113, 1.697), (0.146, 1.652), (0.111, 1.644)], 0.013), 100: ([(0.111, 1.699), (0.147, 1.652), (0.109, 1.641)], 0.015), 200: ([(0.109, 1.703), (0.147, 1.652), (0.106, 1.636)], 0.02)}[S]
        f.slab("nose", "head", nose[0], -nose[1], nose[1], "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
    if fine:
        f.flat(F, "nose", "head", [(0.0, 1.681), (0.013, 1.64), (-0.009, 1.64)], "cream", 6.15)
        f.flat(F, "fringe", "head", bez((-0.075, 1.71), (-0.02, 1.752), (0.03, 1.74), (0.076, 1.705), 6 if S == 50 else 4, last=True) + arc(0.0, 1.716, 0.077, 0.077, 6, 174, n=8 if S == 50 else 6), "brown-black", 6.1)
        f.flat(E, "eye", "head", arc(0.096, 1.681, 0.009 if S == 50 else 0.011, 0.012 if S == 50 else 0.013, n=10 if S == 50 else 8), "brown-black", 5.2)
    if S == 50:
        f.flat(E, "mouth", "head", [(0.078, 1.616), (0.102, 1.621)], "brown-black", 5.2, closed=False, pen=0.13)
        f.flat(F, "mouth", "head", bez((-0.022, 1.619), (-0.01, 1.607), (0.01, 1.607), (0.022, 1.619), 5, last=True), "brown-black", 6.2, closed=False, pen=0.13)
        f.rod("mouth", "head", (0.099, 1.617, -0.018), (0.099, 1.617, 0.018), 0.005, 0.005, "brown-black", "skin")
        f.flat(F, "pocket", "torso", bez((-0.105, 1.015), (-0.085, 1.125), (0.085, 1.125), (0.105, 1.015), 6, last=True), "brown-black", 4.25, closed=False, pen=0.13)
    texts = {
        50: (("Mid-century lunch-break figure: a cream sweatshirt wedge with a chest stripe and sleeves, hood, collar and hem in a second ink, limbs turned like table legs, pointed sneakers, a pebble head with crop and ponytail, a bread roll and a bottle in two fists.", "Mittagspausenfigur der Jahrhundertmitte: cremefarbener Sweatshirt-Keil mit Bruststreifen und Ärmeln, Kapuze, Kragen und Saum in zweiter Farbe, Glieder wie gedrechselte Tischbeine, spitze Turnschuhe, Kieselkopf mit Schopf und Pferdeschwanz, ein Brötchen und eine Flasche in zwei Fäusten."), ("Fingers, ears, brows, cuffs, drawstrings, seams, laces, the bottle label and the bite in the roll.", "Finger, Ohren, Brauen, Bündchen, Kordeln, Nähte, Schnürsenkel, das Flaschenetikett und der Biss im Brötchen."), "the face is an eye, a nose wedge and a mouth stroke; the pocket is a stroke of the front view; the roll is a turned spindle with a flat orange filling leaf through it, the bottle a turned skittle with a mustard cap; both hands are fists", "das Gesicht besteht aus Auge, Nasenkeil und Mundstrich; die Tasche ist ein Strich der Vorderansicht; das Brötchen ist eine gedrechselte Spindel mit flachem orangem Belagblatt, die Flasche ein gedrechselter Kegel mit senfgelbem Deckel; beide Hände sind Fäuste"),
        100: (("The lunch-break figure at half size: cream wedge with orange stripe, teal sleeves, hood, collar and hem, orange legs, dark sneakers, crop and ponytail with tie, roll with filling, bottle with cap.", "Die Mittagspausenfigur in halber Grösse: cremefarbener Keil mit orangem Streifen, petrolfarbene Ärmel, Kapuze, Kragen und Saum, orange Beine, dunkle Turnschuhe, Schopf und Pferdeschwanz mit Haargummi, Brötchen mit Belag, Flasche mit Deckel."), ("Mouth and pocket.", "Mund und Tasche."), "against 1:50 mouth and pocket are dropped; every ink is solid; the bottle cap is 38 mm across and 27 mm tall, the filling leaf 32 mm thick", "gegenüber 1:50 entfallen Mund und Tasche; alle Farben im Vollton; der Flaschendeckel ist 38 mm breit und 27 mm hoch, das Belagblatt 32 mm dick"),
        200: (("Stencil figure 9 mm tall: cream wedge with the orange stripe, teal sleeves and hood, orange legs, dark shoes, cream head with dark cap and ponytail, a mustard roll and a teal bottle.", "Schablonenfigur von 9 mm Höhe: cremefarbener Keil mit orangem Streifen, petrolfarbene Ärmel und Kapuze, orange Beine, dunkle Schuhe, cremefarbener Kopf mit dunkler Kappe und Pferdeschwanz, ein senfgelbes Brötchen und eine petrolfarbene Flasche."), ("Eyes, fringe, socks, hem band, collar, ponytail tie, filling and bottle cap.", "Augen, Stirnhaar, Socken, Saumband, Kragen, Haargummi, Belag und Flaschendeckel."), "against 1:100 the sock is merged into the shank, hem and collar into the body, the filling into the roll, the cap into the bottle neck; the chest stripe is 80 mm wide and stays as the accent", "gegenüber 1:100 ist die Socke in den Unterschenkel, Saum und Kragen in den Rumpf, der Belag ins Brötchen, der Deckel in den Flaschenhals eingerechnet; der Bruststreifen ist 80 mm breit und bleibt der Akzent"),
        500: (("Pictogram 3.6 mm tall: cream wedge on orange legs, teal arms, dark shoes, cream head with a dark cap, a mustard roll and a teal bottle.", "Piktogramm von 3,6 mm Höhe: cremefarbener Keil auf orangen Beinen, petrolfarbene Arme, dunkle Schuhe, cremefarbener Kopf mit dunkler Kappe, ein senfgelbes Brötchen und eine petrolfarbene Flasche."), ("Hood, neck, nose, ponytail and chest stripe.", "Kapuze, Hals, Nase, Pferdeschwanz und Bruststreifen."), "against 1:200 the hood is merged into the back of the body, the neck into head and body, the ponytail into the hair cap, the stripe into the cream; roll and bottle are 80 to 88 mm thick; limbs are at least 80 mm thick", "gegenüber 1:200 ist die Kapuze in den Rücken, der Hals in Kopf und Rumpf, der Pferdeschwanz in die Haarkappe, der Streifen ins Creme eingerechnet; Brötchen und Flasche sind 80 bis 88 mm dick; die Glieder sind mindestens 80 mm dick"),
    }[S]
    essence, omitted, simple_en, simple_de = texts
    f.write(
        decisions(essence, ("Stature 1.81 m, joints and limb lengths as measured; shoulders 0.39 m, with sleeves 0.47 m; hips 0.35 m; roll 0.21 m long, bottle 0.22 m.", "Körperhöhe 1,81 m, Gelenke und Gliederlängen wie gemessen; Schultern 0,39 m, mit Ärmeln 0,47 m; Hüfte 0,35 m; Brötchen 0,21 m lang, Flasche 0,22 m."), (f"Every part is one body that reads the same in all three views and every pose: turned limbs, boxy lofts on pelvis and torso, lofted shoes on foot and toe, ellipsoid head and hair, roll and bottle turned on their own bones; {simple_en}.", f"Jeder Teil ist ein Körper, der in allen drei Ansichten und jeder Pose gleich gelesen wird: gedrechselte Glieder, kantige Lofts auf Becken und Oberkörper, Schuhe als Lofts auf Fuss und Zehe, Kopf und Haar als Ellipsoide, Brötchen und Flasche auf eigenen Knochen gedrechselt; {simple_de}."), omitted),
        decisions((f"The figure of the 1:{S} drawing in the round: seat and sweatshirt lofts, one taper per limb bone, two fists, shoe and toe lofts, head and hair ellipsoids, the roll and the bottle as turned bodies.", f"Die Figur der Zeichnung 1:{S} als Körper: Gesäss- und Sweatshirt-Loft, ein Kegel je Gliedknochen, zwei Fäuste, Schuh- und Zehen-Loft, Kopf- und Haarellipsoid, Brötchen und Flasche als Drehkörper."), (f"The bodies of the 1:{S} drawing, number for number.", f"Die Körper der Zeichnung 1:{S}, Zahl für Zahl."), ("Touching parts have different spot colours, so the unlit body separates sleeves, hood and fists from the cream trunk and roll and bottle from the fists; eyes and mouth, where drawn, are beads and a rod.", "Sich berührende Teile haben verschiedene Schmuckfarben, sodass der unbeleuchtete Körper Ärmel, Kapuze und Fäuste vom cremefarbenen Rumpf und Brötchen und Flasche von den Fäusten trennt; Augen und Mund sind, wo gezeichnet, Perlen und ein Stab."), omitted),
        NOTES if S == 50 else None,
    )


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        build(int(scale))
