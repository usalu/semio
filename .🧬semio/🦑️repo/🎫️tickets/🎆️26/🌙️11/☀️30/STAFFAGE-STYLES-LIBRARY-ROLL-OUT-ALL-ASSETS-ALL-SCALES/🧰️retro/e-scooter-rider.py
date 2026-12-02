"""🛴 Retro e-scooter rider: every number set by hand, one function per scale (world rest metres: x ahead, y up, z left).

Run: python3 e-scooter-rider.py [50 100 200 500]
"""
import sys

from retro_c_kit import Fig, arc, bez, blob, decisions, taper, turn

SLUG, FOLDER = "e-scooter-rider", "👤️humans/e-scooter-rider"
E, F, P = "elevation", "front", "plan"
NOTES = {"en": "Drawn as a mid-century travel poster figure: a mustard scooter with a surfboard deck, a boomerang neck and a dark needle stem on two dark discs with mustard hubs, a leaning burnt-orange jacket wedge on tapered teal legs, dark gloves and pointed shoes, a pebble head under a mustard helmet dome.", "de": "Als Reiseplakatfigur der Jahrhundertmitte gezeichnet: senfgelber Roller mit Surfbrettdeck, Bumerang-Hals und dunkler Nadelstange auf zwei dunklen Scheiben mit senfgelben Naben, ein geneigter gebranntoranger Jackenkeil auf konischen petrolfarbenen Beinen, dunkle Handschuhe und spitze Schuhe, Kieselkopf unter einer senfgelben Helmkuppel."}
DECK = [(-0.452, 0.0), (-0.4, 0.07), (-0.1, 0.075), (0.2, 0.06), (0.266, 0.0), (0.2, -0.06), (-0.1, -0.075), (-0.4, -0.07)]
TILT = turn("z", -12)


def scooter(f, n, hubs=True, flat=False, thick=0.0):
    """🛴 The scooter: surfboard deck, boomerang neck, fork plate, needle stem with a knob, bar and two discs."""
    yellow = "mustard-flat" if flat else "mustard"
    f.board("deck", "deck", blob(DECK, n, 0.4) if n else [(-0.452, -0.075), (-0.452, 0.075), (0.266, 0.06), (0.266, -0.06)], 0.1, 0.15, "mustard-flat", "anodised", (0.5, 0.5, 0.3))
    f.slab("scooter-neck", "deck", [(0.2, 0.1), (0.262, 0.11), (0.36, 0.22), (0.42, 0.33), (0.37, 0.34), (0.31, 0.25), (0.24, 0.15)], -0.04 - thick, 0.04 + thick, yellow, "anodised", (0.52, 7, 0.4))
    f.slab("fork", "fork", [(0.36, 0.385), (0.415, 0.385), (0.452, 0.1), (0.41 - thick, 0.1)], -0.045, 0.045, "brown-black", "anodised", (0.25, 7.5, 0.35))
    for wheel, x in (("wheel-r", -0.43), ("wheel-f", 0.43)):
        f.wheel(f"tyre-{wheel[-1]}", wheel, 0.108, 0, -0.025 - thick / 2, 0.025 + thick / 2, "brown-black", "rubber", (0.3, 0.2 if x < 0 else 7.8, 0.2), n=n * 4 if n else 10)
        if hubs:
            f.wheel(f"hub-{wheel[-1]}", wheel, 0.05, 0, -0.045, 0.045, "mustard-flat", "motor-alloy" if x > 0 else "anodised", (0.31, 0.21 if x < 0 else 7.85, 0.21), n=10)
    r0 = max(0.03, thick + 0.022)
    f.turned("stem", "stem", [(0, 0), (0, r0), (0.719, max(0.02, thick + 0.02)), (0.719, 0)], "brown-black", "anodised", (0.75, 8, 4.85))
    rb = max(0.017, thick + 0.018)
    f.slab("bars", "stem", arc(0.289, 1.092, rb, rb, n=8), -0.215, 0.215, "brown-black", "rubber", (0.76, 8.1, 4.9))


def s50():
    f = Fig(SLUG, FOLDER, 50)
    scooter(f, 5)
    f.orb("knob", "stem", (0.268, 1.105, 0.0), (0.03, 0.03, 0.03), "mustard-flat", "plastic", (0.77, 8.2, 4.95), steps=5)
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.091
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.418, 0.084, 0.058), "teal", "stretch-trouser", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.36, 0.058, 0.037), "teal", "stretch-trouser", 1.1 + d)
        f.turned(f"sock-{side}", f"shank-{side}", [(0.35, 0), (0.35, 0.028), (0.438, 0.028), (0.438, 0)], "cream", "sock", 1.05 + d, role="detail")
        f.run(f"shoe-{side}", f"foot-{side}", [(-0.165, 0.19, 0.04, 0.026, 3), (-0.145, 0.197, 0.047, 0.036, 4), (-0.1, 0.198, 0.048, 0.044, 4), (-0.05, 0.19, 0.04, 0.044, 4), (0.0, 0.178, 0.028, 0.043, 4), (0.03, 0.17, 0.02, 0.042, 4)], "brown-black", "canvas-sneaker", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"shoe-tip-{side}", f"toe-{side}", [(0.026, 0.17, 0.02, 0.042, 4), (0.075, 0.162, 0.012, 0.022, 3), (0.105, 0.155, 0.005, 0.006, 2)], "brown-black", "canvas-sneaker", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"sleeve-{side}", f"arm-{side}", taper(0.33, 0.052, 0.04), "burnt-orange", "softshell", (0.7 if s > 0 else 6, 5, 5), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.26, 0.04, 0.031), "burnt-orange", "softshell", (0.71 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        f.turned(f"glove-{side}", f"hand-{side}", [(-0.022, 0), (-0.022, 0.03), (0.0, 0.034), (0.05, 0.04), (0.09, 0.032), (0.105, 0.0)], "brown-black", "leather-glove", (0.78 if s > 0 else 6.2, 8.3, 5.2), flat=0.7)
        f.flat(F, f"eye-{side}", "head", arc(s * 0.03, 1.765, 0.009, 0.012, n=10), "brown-black", 6.2)
        f.ball(f"eye-{side}", "head", (0.272, 1.765, s * 0.03), (0.006, 0.012, 0.009), "brown-black", "hair")
    f.limb("hips", "pelvis", [(-0.11, 0, 0.1, 0.168, 4), (0.0, 0, 0.105, 0.17, 4), (0.09, 0, 0.098, 0.15, 4)], "teal", "stretch-trouser", 3)
    f.limb("jacket", "torso", [(-0.06, 0, 0.095, 0.13, 3.5), (0.15, -0.005, 0.11, 0.16, 3.5), (0.33, -0.01, 0.128, 0.19, 3.5), (0.4, -0.012, 0.12, 0.195, 3.5), (0.445, -0.014, 0.09, 0.17, 3.5), (0.475, -0.014, 0.045, 0.075, 3)], "burnt-orange", "softshell", 4)
    f.limb("hem", "torso", [(-0.065, 0, 0.098, 0.134, 3.5), (-0.03, 0, 0.099, 0.136, 3.5)], "brown-black", "softshell", 4.05)
    f.turned("neck", "neck", [(-0.02, 0), (-0.02, 0.04), (0.12, 0.038), (0.12, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    f.orb("head", "head", (0.19, 1.75, 0.0), (0.095, 0.108, 0.076), "cream", "skin", (5, 6, 7), role="detail", rotation=TILT, steps=9)
    f.slab("nose", "head", [(0.278, 1.775), (0.31, 1.735), (0.276, 1.722)], -0.012, 0.012, "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
    f.flat(F, "nose", "head", [(0.0, 1.762), (0.012, 1.722), (-0.008, 1.722)], "cream", 6.15)
    f.orb("hair-tail", "head", (0.075, 1.705, 0.0), (0.04, 0.075, 0.03), "brown-black", "hair", (4.9, 5.8, 6.9), role="detail", rotation=turn("z", 20), steps=5)
    f.limb("helmet", "head", [(0.065, 0.012, 0.13, 0.104, 2.5), (0.1, 0.012, 0.132, 0.106, 2.5), (0.15, 0.012, 0.11, 0.09, 2), (0.18, 0.012, 0.07, 0.058, 2), (0.195, 0.012, 0.025, 0.02, 2)], "mustard", "eps-helmet", (5.2, 6.3, 7.3))
    f.limb("helmet-band", "head", [(0.062, 0.012, 0.133, 0.107, 2.5), (0.085, 0.012, 0.134, 0.108, 2.5)], "brown-black", "eps-helmet", (5.25, 6.35, 7.25))
    f.flat(E, "eye", "head", arc(0.262, 1.765, 0.009, 0.012, n=10), "brown-black", 5.1)
    f.flat(E, "mouth", "head", [(0.25, 1.695), (0.276, 1.702)], "brown-black", 5.1, closed=False, pen=0.13)
    f.flat(E, "strap", "head", [(0.215, 1.79), (0.235, 1.66)], "brown-black", 5.11, closed=False, pen=0.13)
    f.flat(F, "mouth", "head", bez((-0.022, 1.695), (-0.01, 1.683), (0.01, 1.683), (0.022, 1.695), 5, last=True), "brown-black", 6.2, closed=False, pen=0.13)
    f.rod("mouth", "head", (0.268, 1.695, -0.018), (0.268, 1.695, 0.018), 0.005, 0.005, "brown-black", "skin")
    f.write(
        decisions(
            ("Mid-century scooter poster: a leaning wedge jacket on tapered legs, a helmet dome on a pebble head, a surfboard deck with a boomerang neck and a needle stem on two discs.", "Rollerplakat der Jahrhundertmitte: geneigter Keil als Jacke auf konischen Beinen, Helmkuppel auf Kieselkopf, Surfbrettdeck mit Bumerang-Hals und Nadelstange auf zwei Scheiben."),
            ("Stature on the deck 1.91 m at rest, joints and limb lengths as measured; shoulders 0.39 m, waist 0.26 m; wheels 0.216 m, deck 0.72 by 0.15 m, bar 0.43 m at 1.09 m; limbs and stem taper by a third.", "Höhe auf dem Deck in Ruhe 1,91 m, Gelenke und Gliederlängen wie gemessen; Schultern 0,39 m, Taille 0,26 m; Räder 0,216 m, Deck 0,72 auf 0,15 m, Lenker 0,43 m auf 1,09 m; Glieder und Stange verjüngen sich um ein Drittel."),
            ("Every part is one body that reads the same in all three views and every pose: turned limbs and stem, boxy lofts along pelvis and torso, a lofted helmet dome, plates for deck, neck and fork, discs for the wheels; the glove is one fist; the face is an eye, a nose wedge and a mouth stroke.", "Jeder Teil ist ein Körper, der in allen drei Ansichten und jeder Pose gleich gelesen wird: gedrechselte Glieder und Stange, kantige Lofts entlang Becken und Oberkörper, Helmkuppel als Loft, Platten für Deck, Hals und Gabel, Scheiben für die Räder; der Handschuh ist eine Faust; das Gesicht besteht aus Auge, Nasenkeil und Mundstrich."),
            ("Fingers, ears, helmet vents, brake levers, bell, lights, mudguards, side stand, rim and rotor detail.", "Finger, Ohren, Helmschlitze, Bremshebel, Klingel, Lichter, Schutzbleche, Seitenständer, Felgen- und Scheibendetails."),
        ),
        decisions(
            ("The poster figure in the round: mustard deck plate cut like a surfboard, boomerang neck, dark fork plate, turned needle stem with a mustard knob and a round bar, two discs with proud mustard hubs; the rider a boxy leaning jacket loft with a dark hem, turned limbs, fist gloves, pointed shoes, pebble head, ponytail and helmet dome with a dark band.", "Die Plakatfigur als Körper: senfgelbe Deckplatte im Surfbrettschnitt, Bumerang-Hals, dunkle Gabelplatte, gedrechselte Nadelstange mit senfgelbem Knauf und rundem Lenker, zwei Scheiben mit vorstehenden senfgelben Naben; die Person ein kantiger geneigter Jacken-Loft mit dunklem Saum, gedrechselte Glieder, Fausthandschuhe, spitze Schuhe, Kieselkopf, Pferdeschwanz und Helmkuppel mit dunklem Band."),
            ("The bodies of the drawing, number for number.", "Die Körper der Zeichnung, Zahl für Zahl."),
            ("Eyes and mouth are beads and a rod; tyres are plain discs.", "Augen und Mund sind Perlen und ein Stab; die Reifen sind glatte Scheiben."),
            ("Fingers, ears and the chin strap stroke of the drawing.", "Finger, Ohren und der Kinnriemenstrich der Zeichnung."),
        ),
        NOTES,
    )


def s100():
    f = Fig(SLUG, FOLDER, 100)
    scooter(f, 4, flat=True)
    f.orb("knob", "stem", (0.268, 1.105, 0.0), (0.032, 0.032, 0.032), "mustard-flat", "plastic", (0.77, 8.2, 4.95), steps=3)
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.091
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.418, 0.084, 0.058, n=3), "teal-flat", "stretch-trouser", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.36, 0.058, 0.038, n=3), "teal-flat", "stretch-trouser", 1.1 + d)
        f.turned(f"sock-{side}", f"shank-{side}", [(0.345, 0), (0.345, 0.03), (0.438, 0.03), (0.438, 0)], "cream", "sock", 1.05 + d, role="detail")
        f.run(f"shoe-{side}", f"foot-{side}", [(-0.165, 0.193, 0.043, 0.03, 3), (-0.1, 0.198, 0.048, 0.044, 4), (-0.03, 0.186, 0.036, 0.044, 4), (0.03, 0.172, 0.022, 0.042, 4)], "brown-black", "canvas-sneaker", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"shoe-tip-{side}", f"toe-{side}", [(0.026, 0.172, 0.022, 0.042, 4), (0.105, 0.158, 0.008, 0.012, 2)], "brown-black", "canvas-sneaker", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"sleeve-{side}", f"arm-{side}", taper(0.33, 0.052, 0.041, n=3), "burnt-orange-flat", "softshell", (0.7 if s > 0 else 6, 5, 5), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.26, 0.041, 0.033, n=3), "burnt-orange-flat", "softshell", (0.71 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        f.turned(f"glove-{side}", f"hand-{side}", [(-0.022, 0), (-0.022, 0.032), (0.05, 0.04), (0.105, 0.0)], "brown-black", "leather-glove", (0.78 if s > 0 else 6.2, 8.3, 5.2), flat=0.7)
        f.flat(F, f"eye-{side}", "head", arc(s * 0.03, 1.765, 0.011, 0.013, n=8), "brown-black", 6.2)
        f.ball(f"eye-{side}", "head", (0.27, 1.765, s * 0.03), (0.007, 0.013, 0.011), "brown-black", "hair")
    f.limb("hips", "pelvis", [(-0.11, 0, 0.1, 0.168, 4), (0.0, 0, 0.105, 0.17, 4), (0.09, 0, 0.098, 0.15, 4)], "teal-flat", "stretch-trouser", 3)
    f.limb("jacket", "torso", [(-0.06, 0, 0.095, 0.13, 3.5), (0.33, -0.01, 0.128, 0.19, 3.5), (0.41, -0.012, 0.118, 0.194, 3.5), (0.475, -0.014, 0.05, 0.085, 3)], "burnt-orange", "softshell", 4)
    f.turned("neck", "neck", [(-0.02, 0), (-0.02, 0.04), (0.12, 0.038), (0.12, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    f.orb("head", "head", (0.19, 1.75, 0.0), (0.095, 0.108, 0.076), "cream", "skin", (5, 6, 7), role="detail", rotation=TILT, steps=7)
    f.slab("nose", "head", [(0.276, 1.778), (0.312, 1.735), (0.274, 1.72)], -0.015, 0.015, "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
    f.orb("hair-tail", "head", (0.075, 1.705, 0.0), (0.04, 0.075, 0.03), "brown-black", "hair", (4.9, 5.8, 6.9), role="detail", rotation=turn("z", 20), steps=3)
    f.limb("helmet", "head", [(0.065, 0.012, 0.13, 0.104, 2.5), (0.1, 0.012, 0.132, 0.106, 2.5), (0.16, 0.012, 0.1, 0.082, 2), (0.195, 0.012, 0.03, 0.025, 2)], "mustard-flat", "eps-helmet", (5.2, 6.3, 7.3))
    f.flat(E, "eye", "head", arc(0.262, 1.765, 0.011, 0.013, n=8), "brown-black", 5.1)
    f.write(
        decisions(
            ("The scooter poster at half size: leaning wedge jacket, tapered legs, helmet dome, surfboard deck, boomerang neck, needle stem, two discs with hubs.", "Das Rollerplakat in halber Grösse: geneigter Jackenkeil, konische Beine, Helmkuppel, Surfbrettdeck, Bumerang-Hals, Nadelstange, zwei Scheiben mit Naben."),
            ("Stature, joints, limb lengths and the scooter as measured; eyes drawn 24 mm so they print.", "Körperhöhe, Gelenke, Gliederlängen und der Roller wie gemessen; die Augen sind 24 mm gross gezeichnet, damit sie drucken."),
            ("Against 1:50 the dark hem is merged into the jacket and the helmet band into the dome; limbs, hips, deck, neck and helmet are printed solid without halftone.", "Gegenüber 1:50 ist der dunkle Saum in die Jacke und das Helmband in die Kuppel eingerechnet; Glieder, Hüfte, Deck, Hals und Helm sind im Vollton ohne Raster gedruckt."),
            ("Mouth, chin strap, hem and helmet band.", "Mund, Kinnriemen, Saum und Helmband."),
        ),
        decisions(
            ("The half-size figure in the round: deck plate, boomerang neck, fork plate, stem with knob and bar, two discs with hubs; jacket and hip lofts, turned limbs, fist gloves, pointed shoes, head, ponytail and helmet dome.", "Die Figur halber Grösse als Körper: Deckplatte, Bumerang-Hals, Gabelplatte, Stange mit Knauf und Lenker, zwei Scheiben mit Naben; Jacken- und Hüft-Loft, gedrechselte Glieder, Fausthandschuhe, spitze Schuhe, Kopf, Pferdeschwanz und Helmkuppel."),
            ("The bodies of the 1:100 drawing, number for number.", "Die Körper der Zeichnung 1:100, Zahl für Zahl."),
            ("Fewer sections per loft and three points per ball end; eyes are beads.", "Weniger Schnitte je Loft und drei Punkte je Kugelende; die Augen sind Perlen."),
            ("Mouth, hem and helmet band.", "Mund, Saum und Helmband."),
        ),
    )


def s200():
    f = Fig(SLUG, FOLDER, 200)
    scooter(f, 3, flat=True)
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.091
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.418, 0.084, 0.06, n=2), "teal-flat", "stretch-trouser", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.438, 0.06, 0.04, n=2), "teal-flat", "stretch-trouser", 1.1 + d)
        f.run(f"shoe-{side}", f"foot-{side}", [(-0.165, 0.196, 0.046, 0.036, 3), (0.03, 0.176, 0.026, 0.044, 4)], "brown-black", "canvas-sneaker", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"shoe-tip-{side}", f"toe-{side}", [(0.026, 0.176, 0.026, 0.044, 4), (0.105, 0.164, 0.014, 0.02, 2)], "brown-black", "canvas-sneaker", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"sleeve-{side}", f"arm-{side}", taper(0.33, 0.052, 0.042, n=2), "burnt-orange-flat", "softshell", (0.7 if s > 0 else 6, 5, 5), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.26, 0.042, 0.036, n=2), "burnt-orange-flat", "softshell", (0.71 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        f.turned(f"glove-{side}", f"hand-{side}", [(-0.02, 0), (-0.02, 0.038), (0.06, 0.04), (0.105, 0.0)], "brown-black", "leather-glove", (0.78 if s > 0 else 6.2, 8.3, 5.2))
    f.limb("hips", "pelvis", [(-0.11, 0, 0.1, 0.168, 4), (0.09, 0, 0.1, 0.152, 4)], "teal-flat", "stretch-trouser", 3)
    f.limb("jacket", "torso", [(-0.06, 0, 0.095, 0.13, 3.5), (0.38, -0.01, 0.126, 0.194, 3.5), (0.475, -0.014, 0.05, 0.085, 3)], "burnt-orange-flat", "softshell", 4)
    f.turned("neck", "neck", [(-0.02, 0), (-0.02, 0.044), (0.12, 0.042), (0.12, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    f.orb("head", "head", (0.19, 1.75, 0.0), (0.095, 0.108, 0.076), "cream", "skin", (5, 6, 7), role="detail", rotation=TILT, steps=5)
    f.limb("helmet", "head", [(0.065, 0.012, 0.13, 0.104, 2.5), (0.12, 0.012, 0.128, 0.104, 2.5), (0.195, 0.012, 0.04, 0.032, 2)], "mustard-flat", "eps-helmet", (5.2, 6.3, 7.3))
    f.write(
        decisions(
            ("Stencil figure 10 mm tall: orange leaning wedge, teal legs, dark gloves and shoes, mustard helmet; mustard deck with boomerang neck, dark stem, bar, fork and two discs with mustard hubs.", "Schablonenfigur von 10 mm Höhe: oranger geneigter Keil, petrolfarbene Beine, dunkle Handschuhe und Schuhe, senfgelber Helm; senfgelbes Deck mit Bumerang-Hals, dunkle Stange, Lenker, Gabel und zwei Scheiben mit senfgelben Naben."),
            ("Stature, joints and the scooter as measured; stem at least 40 mm and bar 36 mm thick so they print.", "Körperhöhe, Gelenke und der Roller wie gemessen; Stange mindestens 40 mm und Lenker 36 mm dick, damit sie drucken."),
            ("Against 1:100 sock is merged into the shank, the knob into the stem, the ponytail into the head; the glove is a round fist; every ink is solid.", "Gegenüber 1:100 ist die Socke in den Unterschenkel, der Knauf in die Stange, der Pferdeschwanz in den Kopf eingerechnet; der Handschuh ist eine runde Faust; alle Farben im Vollton."),
            ("Eyes, nose, sock, ponytail and stem knob.", "Augen, Nase, Socke, Pferdeschwanz und Stangenknauf."),
        ),
        decisions(
            ("The stencil figure in the round: deck plate, neck, fork plate, stem, bar, two discs with hubs; hip and jacket lofts, one taper per limb bone, fist gloves, shoe and toe wedges, head ellipsoid and helmet dome.", "Die Schablonenfigur als Körper: Deckplatte, Hals, Gabelplatte, Stange, Lenker, zwei Scheiben mit Naben; Hüft- und Jacken-Loft, ein Kegel je Gliedknochen, Fausthandschuhe, Schuh- und Zehenkeil, Kopfellipsoid und Helmkuppel."),
            ("The bodies of the 1:200 drawing, number for number.", "Die Körper der Zeichnung 1:200, Zahl für Zahl."),
            ("Two or three sections per loft, two points per ball end.", "Zwei bis drei Schnitte je Loft, zwei Punkte je Kugelende."),
            ("Face, sock, ponytail and knob.", "Gesicht, Socke, Pferdeschwanz und Knauf."),
        ),
    )


def s500():
    f = Fig(SLUG, FOLDER, 500)
    scooter(f, 0, hubs=False, flat=True, thick=0.02)
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.091
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.418, 0.084, 0.062, n=2), "teal-flat", "stretch-trouser", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.438, 0.062, 0.044, n=2), "teal-flat", "stretch-trouser", 1.1 + d)
        f.run(f"shoe-{side}", f"foot-{side}", [(-0.165, 0.196, 0.046, 0.04, 3), (0.03, 0.186, 0.036, 0.044, 3)], "brown-black", "canvas-sneaker", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"shoe-tip-{side}", f"toe-{side}", [(0.026, 0.186, 0.036, 0.044, 3), (0.105, 0.18, 0.03, 0.04, 3)], "brown-black", "canvas-sneaker", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"sleeve-{side}", f"arm-{side}", taper(0.33, 0.052, 0.044, n=2), "burnt-orange-flat", "softshell", (0.7 if s > 0 else 6, 5, 5), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.26, 0.044, 0.04, n=2), "burnt-orange-flat", "softshell", (0.71 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        f.turned(f"glove-{side}", f"hand-{side}", [(-0.02, 0), (-0.02, 0.042), (0.06, 0.042), (0.105, 0.0)], "brown-black", "leather-glove", (0.78 if s > 0 else 6.2, 8.3, 5.2))
    f.limb("hips", "pelvis", [(-0.11, 0, 0.1, 0.168, 4), (0.09, 0, 0.1, 0.152, 4)], "teal-flat", "stretch-trouser", 3)
    f.limb("jacket", "torso", [(-0.06, 0, 0.095, 0.13, 3.5), (0.38, -0.01, 0.126, 0.194, 3.5), (0.5, -0.014, 0.06, 0.09, 3)], "burnt-orange-flat", "softshell", 4)
    f.orb("head", "head", (0.19, 1.742, 0.0), (0.095, 0.116, 0.078), "cream", "skin", (5, 6, 7), role="detail", rotation=TILT, steps=5)
    f.limb("helmet", "head", [(0.065, 0.012, 0.13, 0.104, 2.5), (0.12, 0.012, 0.128, 0.104, 2.5), (0.195, 0.012, 0.05, 0.04, 2)], "mustard-flat", "eps-helmet", (5.2, 6.3, 7.3))
    f.write(
        decisions(
            ("Pictogram 3.9 mm tall: orange leaning wedge on teal legs, mustard helmet, a mustard deck slab with its neck, a dark stem with bar and two dark discs.", "Piktogramm von 3,9 mm Höhe: oranger geneigter Keil auf petrolfarbenen Beinen, senfgelber Helm, senfgelbe Deckplatte mit Hals, dunkle Stange mit Lenker und zwei dunkle Scheiben."),
            ("Stature, joints and the scooter as measured; stem, bar, neck, tyres and limbs at least 80 mm thick so they print.", "Körperhöhe, Gelenke und der Roller wie gemessen; Stange, Lenker, Hals, Reifen und Glieder mindestens 80 mm dick, damit sie drucken."),
            ("Against 1:200 the hubs are merged into the discs, the neck of the rider into head and jacket; the deck is a straight slab.", "Gegenüber 1:200 sind die Naben in die Scheiben, der Hals der Person in Kopf und Jacke eingerechnet; das Deck ist eine gerade Platte."),
            ("Hubs and neck.", "Naben und Hals."),
        ),
        decisions(
            ("The pictogram in the round: deck slab, neck, fork plate, stem, bar, two discs; hip and jacket lofts, one taper per limb bone, fist gloves, shoe and toe wedges, head ellipsoid and helmet dome.", "Das Piktogramm als Körper: Deckplatte, Hals, Gabelplatte, Stange, Lenker, zwei Scheiben; Hüft- und Jacken-Loft, ein Kegel je Gliedknochen, Fausthandschuhe, Schuh- und Zehenkeil, Kopfellipsoid und Helmkuppel."),
            ("The bodies of the 1:500 drawing, number for number; everything at least 80 mm thick.", "Die Körper der Zeichnung 1:500, Zahl für Zahl; alles mindestens 80 mm dick."),
            ("Two or three sections per loft.", "Zwei bis drei Schnitte je Loft."),
            ("Hubs, neck and every detail of the finer scales.", "Naben, Hals und jedes Detail der feineren Massstäbe."),
        ),
    )


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        {"50": s50, "100": s100, "200": s200, "500": s500}[scale]()
