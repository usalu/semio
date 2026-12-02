"""⌚ Retro person checking the watch: every number set by hand per scale (world rest metres: x ahead, y up from the ground, z left; turned limbs in the frame of their bone).

Touching parts never share a spot colour: teal body, burnt-orange raglan sleeves and hood, brown-black drainpipes, mustard watch and headphones.
Run: python3 person-checking-watch.py [50 100 200 500]
"""
import sys

from retro_c_kit import Fig, arc, bez, decisions, taper

SLUG, FOLDER = "person-checking-watch", "👤️humans/person-checking-watch"
E, F, P = "elevation", "front", "plan"
NOTES = {"en": "Drawn as a mid-century college figure waiting at the corner: a teal sweatshirt wedge with burnt-orange raglan sleeves, hem band and hood, brown-black drainpipe jeans, cream socks in burnt-orange sneakers with cream toe caps, a pebble head with a brown-black crop and ponytail, mustard headphones round the neck and a mustard wristwatch with a cream dial.", "de": "Als College-Figur der Jahrhundertmitte gezeichnet, die an der Ecke wartet: petrolfarbener Sweatshirt-Keil mit gebranntorangen Raglanärmeln, Saumband und Kapuze, braunschwarze Röhrenjeans, cremefarbene Socken in gebranntorangen Turnschuhen mit cremefarbenen Kappen, Kieselkopf mit braunschwarzem Schopf und Pferdeschwanz, senfgelbe Kopfhörer um den Hals und eine senfgelbe Armbanduhr mit cremefarbenem Zifferblatt."}
PEN = {50: None, 100: None, 200: 0.1, 500: 0.07}
N = {50: 4, 100: 3, 200: 2, 500: 2}
LEG = {50: (0.085, 0.06, 0.04), 100: (0.085, 0.06, 0.04), 200: (0.085, 0.061, 0.042), 500: (0.086, 0.064, 0.046)}
ARM = {50: (0.07, 0.052, 0.04), 100: (0.07, 0.052, 0.04), 200: (0.07, 0.052, 0.041), 500: (0.071, 0.054, 0.043)}
SHOE = {
    50: [(-0.074, 0.044, 0.044, 0.03, 3), (-0.04, 0.049, 0.049, 0.042, 4), (0.02, 0.05, 0.05, 0.05, 4), (0.09, 0.04, 0.04, 0.052, 4), (0.155, 0.03, 0.03, 0.051, 4)],
    100: [(-0.074, 0.045, 0.045, 0.034, 3), (0.01, 0.05, 0.05, 0.05, 4), (0.155, 0.03, 0.03, 0.051, 4)],
    200: [(-0.074, 0.046, 0.046, 0.04, 3), (0.155, 0.031, 0.031, 0.051, 4)],
    500: [(-0.074, 0.046, 0.046, 0.044, 3), (0.155, 0.034, 0.034, 0.051, 3)],
}
CAP = {
    50: [(0.15, 0.03, 0.03, 0.051, 4), (0.188, 0.025, 0.025, 0.045, 3.5), (0.2123, 0.014, 0.014, 0.024, 2)],
    100: [(0.15, 0.03, 0.03, 0.051, 4), (0.2123, 0.016, 0.016, 0.028, 2)],
    200: [(0.15, 0.031, 0.031, 0.051, 4), (0.2123, 0.02, 0.02, 0.032, 2)],
    500: [(0.15, 0.034, 0.034, 0.051, 3), (0.2123, 0.028, 0.028, 0.04, 3)],
}
HAND = {
    50: [(-0.02, 0), (-0.02, 0.022), (0.0, 0.026), (0.06, 0.034), (0.12, 0.028), (0.165, 0.0)],
    100: [(-0.02, 0), (-0.02, 0.024), (0.06, 0.035), (0.12, 0.029), (0.165, 0.0)],
    200: [(-0.02, 0), (-0.02, 0.032), (0.1, 0.034), (0.165, 0.0)],
    500: [(-0.02, 0), (-0.02, 0.04), (0.1, 0.04), (0.165, 0.0)],
}
SEAT = {
    50: [(0.83, -0.006, 0.106, 0.166, 4), (0.94, -0.009, 0.113, 0.172, 4), (1.04, -0.012, 0.104, 0.158, 4)],
    100: [(0.83, -0.006, 0.106, 0.166, 4), (0.94, -0.009, 0.113, 0.172, 4), (1.04, -0.012, 0.104, 0.158, 4)],
    200: [(0.83, -0.006, 0.108, 0.168, 4), (1.04, -0.012, 0.106, 0.162, 4)],
    500: [(0.83, -0.006, 0.108, 0.168, 4), (1.04, -0.012, 0.106, 0.162, 4)],
}
BODY = {
    50: [(0.94, -0.008, 0.112, 0.168, 3.5), (1.2, -0.012, 0.118, 0.176, 3.5), (1.4, -0.014, 0.128, 0.192, 3.5), (1.47, -0.014, 0.122, 0.195, 3.5), (1.512, -0.012, 0.09, 0.16, 3.5), (1.537, -0.01, 0.05, 0.08, 3)],
    100: [(0.94, -0.008, 0.112, 0.168, 3.5), (1.4, -0.014, 0.128, 0.192, 3.5), (1.49, -0.014, 0.11, 0.193, 3.5), (1.537, -0.01, 0.05, 0.08, 3)],
    200: [(0.9, -0.008, 0.112, 0.168, 3.5), (1.42, -0.014, 0.128, 0.194, 3.5), (1.54, -0.01, 0.06, 0.12, 3.5)],
    500: [(0.9, -0.01, 0.114, 0.168, 3.5), (1.4, -0.024, 0.14, 0.196, 3.5), (1.545, -0.02, 0.07, 0.12, 3.5)],
}
HEAD = {50: ((0.02, 1.652, 0.0), (0.098, 0.112, 0.077), 9), 100: ((0.02, 1.652, 0.0), (0.098, 0.112, 0.077), 7), 200: ((0.02, 1.652, 0.0), (0.099, 0.113, 0.078), 5), 500: ((0.018, 1.648, 0.0), (0.1, 0.118, 0.079), 5)}
HAIR = {50: ((-0.004, 1.7, 0.0), (0.086, 0.0785, 0.084), 7), 100: ((-0.004, 1.7, 0.0), (0.086, 0.079, 0.085), 7), 200: ((-0.004, 1.702, 0.0), (0.087, 0.08, 0.087), 5), 500: ((-0.002, 1.702, 0.0), (0.092, 0.083, 0.09), 5)}
TAIL = {50: [(-0.025, 0), (-0.015, 0.022), (0.04, 0.034), (0.09, 0.024), (0.127, 0.0)], 100: [(-0.025, 0), (-0.012, 0.026), (0.045, 0.035), (0.127, 0.0)], 200: [(-0.02, 0), (0.03, 0.036), (0.12, 0.0)]}
BAND = {50: (0.223, 0.247, 0.048), 100: (0.218, 0.25, 0.049), 200: (0.2, 0.256, 0.05)}
CUP = {50: (0.03, 0.046, 0.034), 100: (0.032, 0.048, 0.036), 200: (0.034, 0.05, 0.04)}


def build(S):
    f = Fig(SLUG, FOLDER, S, pen=PEN[S])
    n, fine = N[S], S <= 100
    teal = "teal" if S == 50 else "teal-flat"
    orange = "burnt-orange" if S == 50 else "burnt-orange-flat"
    r0, r1, r2 = LEG[S]
    a0, a1, a2 = ARM[S]
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.091
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.428, r0, r1, n=n), "brown-black", "denim", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.418, r1, r2, n=n), "brown-black", "denim", 1.1 + d)
        if fine:
            f.turned(f"sock-{side}", f"shank-{side}", [(0.325, 0), (0.325, 0.05), (0.405, 0.045), (0.405, 0)], "cream", "cotton-sock", 1.15 + d, role="detail")
        f.run(f"shoe-{side}", f"foot-{side}", SHOE[S], "burnt-orange-flat", "canvas-sneaker", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"toe-cap-{side}", f"toe-{side}", CAP[S], "cream" if fine else "burnt-orange-flat", "canvas-sneaker", (1.21 + d, 2.6, 0.91), zc=zc, role="detail" if fine else "body")
        f.turned(f"sleeve-{side}", f"arm-{side}", taper(0.325, a0, a1, n=n), orange, "fleece-sweatshirt", (0.5 if s > 0 else 6, 5, 5))
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.256, a1, a2, n=n), orange, "fleece-sweatshirt", (0.51 if s > 0 else 6.1, 5.1, 5.1))
        f.turned(f"hand-{side}", f"hand-{side}", HAND[S], "cream", "skin", (0.49 if s > 0 else 6.2, 5.2, 5.2), role="detail", flat={50: 0.5, 100: 0.55, 200: 0.7, 500: None}[S])
        if S < 500:
            f.orb(f"headphone-cup-{side}", "torso", (0.1, 1.462, s * 0.098), CUP[S], "mustard-flat", "headphone-polymer", (4.2, 4.2, 4.7), steps=5 if fine else 3)
        if fine:
            e = 0.009 if S == 50 else 0.0095
            f.flat(F, f"eye-{side}", "head", arc(s * 0.03, 1.652, e, e + 0.003, n=10 if S == 50 else 8), "brown-black", 6.2)
            f.ball(f"eye-{side}", "head", (0.107, 1.652, s * 0.03), (0.006, e + 0.003, e), "brown-black", "hair")
        if S == 50:
            f.flat(F, f"drawstring-{side}", "torso", [(s * 0.028, 1.5), (s * 0.034, 1.36)], "cream", 4.3, closed=False, pen=0.13)
    f.stack("jeans-seat", "pelvis", SEAT[S], "brown-black", "denim", 3)
    f.stack("sweatshirt", "torso", BODY[S], teal, "fleece-sweatshirt", 4)
    if fine:
        f.stack("hem-band", "torso", [(0.893, -0.008, 0.115, 0.172, 3.5), (0.948, -0.008, 0.116, 0.173, 3.5)], "burnt-orange-flat", "fleece-sweatshirt", 4.02)
        f.path("headphone-band", "torso", [(0.085, 1.5, 0.097, 0.012), (0.0, 1.53, 0.094, 0.012), (-0.07, 1.545, 0.055, 0.012), (-0.088, 1.548, 0.0, 0.012), (-0.07, 1.545, -0.055, 0.012), (0.0, 1.53, -0.094, 0.012), (0.085, 1.5, -0.097, 0.012)], "brown-black", "headphone-polymer", (4.1, 3.45, 4.65), role="detail")
    if S < 500:
        f.orb("hood", "torso", (-0.108, 1.44, 0.0), (0.063, 0.095, 0.11), "burnt-orange-flat", "fleece-sweatshirt", (4.05, 3.4, 4.6), steps=5 if fine else 3)
        f.turned("neck", "neck", [(-0.02, 0), (-0.02, 0.045 if fine else 0.048), (0.12, 0.04 if fine else 0.045), (0.12, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
        b0, b1, br = BAND[S]
        f.turned("watch-strap", "forearm-l", [(b0, 0), (b0, br), (b1, br - 0.001), (b1, 0)], "mustard-flat", "leather-strap", (0.52, 5.3, 5.3))
        f.turned("ponytail", "ponytail", TAIL[S], "brown-black", "hair", (4.9, 5.8, 7.2), role="detail")
    if fine:
        f.orb("watch-case", "forearm-l", (0.0, 0.887 if S == 50 else 0.888, 0.207), (0.02, 0.02, 0.008) if S == 50 else (0.022, 0.022, 0.01), "cream", "brushed-steel", (0.53, 5.4, 5.4), role="detail", steps=5)
    centre, radii, steps = HEAD[S]
    f.orb("head", "head", centre, radii, "cream", "skin", (5, 6, 7), role="detail", steps=steps)
    centre, radii, steps = HAIR[S]
    f.orb("hair", "head", centre, radii, "brown-black", "hair", (5.1, 5.9, 7.1), role="detail" if S < 500 else "body", steps=steps)
    if S < 500:
        nose = {50: ([(0.11, 1.668), (0.142, 1.624), (0.108, 1.616)], 0.013), 100: ([(0.108, 1.67), (0.143, 1.624), (0.106, 1.613)], 0.015), 200: ([(0.106, 1.674), (0.143, 1.624), (0.103, 1.608)], 0.02)}[S]
        f.slab("nose", "head", nose[0], -nose[1], nose[1], "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
    if fine:
        f.flat(F, "nose", "head", [(0.0, 1.652), (0.013, 1.612), (-0.009, 1.612)], "cream", 6.15)
        f.flat(F, "fringe", "head", bez((-0.073, 1.69), (-0.05, 1.735), (0.02, 1.7), (0.075, 1.685), 6 if S == 50 else 4, last=True) + arc(0.0, 1.69, 0.076, 0.076, 10, 170, n=8 if S == 50 else 6), "brown-black", 6.1)
        f.flat(E, "eye", "head", arc(0.094, 1.652, 0.009 if S == 50 else 0.011, 0.012 if S == 50 else 0.013, n=10 if S == 50 else 8), "brown-black", 5.2)
    if S == 50:
        f.orb("pony-tie", "head", (-0.088, 1.672, 0.0), (0.016, 0.02, 0.024), "mustard-flat", "hair", (4.95, 5.85, 7.25), steps=3)
        f.flat(E, "mouth", "head", [(0.076, 1.588), (0.1, 1.593)], "brown-black", 5.2, closed=False, pen=0.13)
        f.flat(F, "mouth", "head", bez((-0.022, 1.59), (-0.01, 1.578), (0.01, 1.578), (0.022, 1.59), 5, last=True), "brown-black", 6.2, closed=False, pen=0.13)
        f.rod("mouth", "head", (0.097, 1.588, -0.018), (0.097, 1.588, 0.018), 0.005, 0.005, "brown-black", "skin")
        f.flat(F, "pocket", "torso", bez((-0.105, 1.0), (-0.085, 1.11), (0.085, 1.11), (0.105, 1.0), 6, last=True), "brown-black", 4.25, closed=False, pen=0.13)
    texts = {
        50: (("Mid-century college figure: a sweatshirt wedge with raglan sleeves and hood in a second ink, limbs turned like table legs, sneakers with toe caps, a pebble head with crop and ponytail, headphones round the neck, a wristwatch.", "College-Figur der Jahrhundertmitte: Sweatshirt-Keil mit Raglanärmeln und Kapuze in zweiter Farbe, Glieder wie gedrechselte Tischbeine, Turnschuhe mit Kappen, Kieselkopf mit Schopf und Pferdeschwanz, Kopfhörer um den Hals, eine Armbanduhr."), ("Fingers, ears, brows, cuffs, seams, laces, headphone yokes and cushions, the watch hands.", "Finger, Ohren, Brauen, Bündchen, Nähte, Schnürsenkel, Kopfhörerbügelgelenke und Polster, die Uhrzeiger."), "the face is an eye, a nose wedge and a mouth stroke; pocket and drawstrings are strokes of the front view; the watch is a mustard strap with a cream dial bead; sleeves, hood and hem are burnt orange so they stand off the teal body in every view and in the body", "das Gesicht besteht aus Auge, Nasenkeil und Mundstrich; Tasche und Kordeln sind Striche der Vorderansicht; die Uhr ist ein senfgelbes Band mit cremefarbener Zifferblattperle; Ärmel, Kapuze und Saum sind gebranntorange, damit sie sich in jeder Ansicht und im Körper vom petrolfarbenen Rumpf abheben"),
        100: (("The college figure at half size: teal wedge, orange sleeves, hood and hem band, turned limbs, sneakers with toe caps, crop and ponytail, headphones, watch.", "Die College-Figur in halber Grösse: petrolfarbener Keil, orange Ärmel, Kapuze und Saumband, gedrechselte Glieder, Turnschuhe mit Kappen, Schopf und Pferdeschwanz, Kopfhörer, Uhr."), ("Mouth, pocket, drawstrings and the ponytail tie.", "Mund, Tasche, Kordeln und das Haargummi."), "against 1:50 mouth, pocket, drawstrings and tie are dropped; every ink is printed solid; the watch strap is 32 mm wide, the headphone band 24 mm thick", "gegenüber 1:50 entfallen Mund, Tasche, Kordeln und Haargummi; alle Farben im Vollton; das Uhrband ist 32 mm breit, der Kopfhörerbügel 24 mm dick"),
        200: (("Stencil figure 9 mm tall: teal wedge with orange sleeves and hood, dark legs, orange shoes, cream head with dark cap and ponytail, two mustard headphone dots and the mustard watch band.", "Schablonenfigur von 9 mm Höhe: petrolfarbener Keil mit orangen Ärmeln und Kapuze, dunkle Beine, orange Schuhe, cremefarbener Kopf mit dunkler Kappe und Pferdeschwanz, zwei senfgelbe Kopfhörerpunkte und das senfgelbe Uhrband."), ("Eyes, fringe, socks, hem band, headphone band, watch dial and the cream toe caps.", "Augen, Stirnhaar, Socken, Saumband, Kopfhörerbügel, Zifferblatt und die cremefarbenen Kappen."), "against 1:100 the sock is merged into the shank, the hem into the body, the toe cap into the shoe colour, the dial into the strap; the watch strap is 56 mm wide and stays as the accent", "gegenüber 1:100 ist die Socke in den Unterschenkel, der Saum in den Rumpf, die Kappe in die Schuhfarbe, das Zifferblatt ins Band eingerechnet; das Uhrband ist 56 mm breit und bleibt der Akzent"),
        500: (("Pictogram 3.5 mm tall: teal wedge on dark legs, orange arms and shoes, cream head with a dark cap.", "Piktogramm von 3,5 mm Höhe: petrolfarbener Keil auf dunklen Beinen, orange Arme und Schuhe, cremefarbener Kopf mit dunkler Kappe."), ("Hood, neck, nose, ponytail, headphones and the watch.", "Kapuze, Hals, Nase, Pferdeschwanz, Kopfhörer und die Uhr."), "against 1:200 the hood is merged into the back of the body, the neck into head and body, the ponytail into the hair cap; the watch (40 mm) and the headphones are below 100 mm and go; limbs are at least 80 mm thick", "gegenüber 1:200 ist die Kapuze in den Rücken, der Hals in Kopf und Rumpf, der Pferdeschwanz in die Haarkappe eingerechnet; Uhr (40 mm) und Kopfhörer liegen unter 100 mm und entfallen; die Glieder sind mindestens 80 mm dick"),
    }[S]
    essence, omitted, simple_en, simple_de = texts
    f.write(
        decisions(essence, ("Stature 1.78 m, joints and limb lengths as measured; shoulders 0.39 m, with sleeves 0.46 m; hips 0.34 m; shoe 0.29 m.", "Körperhöhe 1,78 m, Gelenke und Gliederlängen wie gemessen; Schultern 0,39 m, mit Ärmeln 0,46 m; Hüfte 0,34 m; Schuh 0,29 m."), (f"Every part is one body that reads the same in all three views and every pose: turned limbs, boxy lofts on pelvis and torso, lofted shoes on foot and toe, ellipsoid head and hair; {simple_en}.", f"Jeder Teil ist ein Körper, der in allen drei Ansichten und jeder Pose gleich gelesen wird: gedrechselte Glieder, kantige Lofts auf Becken und Oberkörper, Schuhe als Lofts auf Fuss und Zehe, Kopf und Haar als Ellipsoide; {simple_de}."), omitted),
        decisions((f"The figure of the 1:{S} drawing in the round: seat and sweatshirt lofts, one taper per limb bone, mitten hands, shoe and toe lofts, head and hair ellipsoids.", f"Die Figur der Zeichnung 1:{S} als Körper: Gesäss- und Sweatshirt-Loft, ein Kegel je Gliedknochen, Fäustlinge, Schuh- und Zehen-Loft, Kopf- und Haarellipsoid."), (f"The bodies of the 1:{S} drawing, number for number.", f"Die Körper der Zeichnung 1:{S}, Zahl für Zahl."), ("Touching parts have different spot colours, so the unlit body separates sleeves, hood and hands from the trunk; eyes and mouth, where drawn, are beads and a rod; the headphone band is a round bar.", "Sich berührende Teile haben verschiedene Schmuckfarben, sodass der unbeleuchtete Körper Ärmel, Kapuze und Hände vom Rumpf trennt; Augen und Mund sind, wo gezeichnet, Perlen und ein Stab; der Kopfhörerbügel ist ein Rundstab."), omitted),
        NOTES if S == 50 else None,
    )


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        build(int(scale))
