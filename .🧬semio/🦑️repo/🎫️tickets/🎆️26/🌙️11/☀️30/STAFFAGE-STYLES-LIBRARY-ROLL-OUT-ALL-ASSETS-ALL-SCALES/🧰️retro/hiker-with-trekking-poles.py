"""🥾 Retro hiker with trekking poles: every number set by hand per scale (world rest metres: x ahead, y up, z left).

Run: python3 hiker-with-trekking-poles.py [50 100 200 500]
"""
import sys

from retro_c_kit import Fig, arc, bez, decisions, taper

SLUG, FOLDER = "hiker-with-trekking-poles", "👤️humans/hiker-with-trekking-poles"
E, F, P = "elevation", "front", "plan"
NOTES = {"en": "Drawn as a mid-century alpine poster figure: a teal jacket wedge over tapered burnt-orange trousers in dark boots with rolled cream socks, a mustard daypack with a dark flap, a pebble head under a mustard bobble cap with an orange cuff, two dark needle poles with mustard grips.", "de": "Als Alpenplakatfigur der Jahrhundertmitte gezeichnet: petrolfarbener Jackenkeil über konischer gebranntoranger Hose in dunklen Stiefeln mit umgeschlagenen cremefarbenen Socken, senfgelber Tagesrucksack mit dunkler Klappe, Kieselkopf unter senfgelber Bommelmütze mit orangem Bund, zwei dunkle Nadelstöcke mit senfgelben Griffen."}
N = {50: 4, 100: 3, 200: 2, 500: 2}
LEG = {50: (0.084, 0.058, 0.04), 100: (0.084, 0.058, 0.041), 200: (0.084, 0.06, 0.042), 500: (0.084, 0.062, 0.046)}
ARM = {50: (0.056, 0.043, 0.034), 100: (0.056, 0.044, 0.035), 200: (0.056, 0.045, 0.037), 500: (0.056, 0.046, 0.04)}
POLE = {50: (0.009, 0.006), 100: (0.011, 0.01), 200: (0.018, 0.018), 500: (0.04, 0.04)}


def build(S):
    f = Fig(SLUG, FOLDER, S)
    n, fine = N[S], S <= 100
    teal, orange, mustard = ("teal", "burnt-orange", "mustard") if S == 50 else ("teal-flat", "burnt-orange-flat", "mustard-flat")
    big_teal = "teal" if S <= 100 else "teal-flat"
    r0, r1, r2 = LEG[S]
    a0, a1, a2 = ARM[S]
    p0, p1 = POLE[S]
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.095
        f.turned(f"pole-{side}", f"pole-{side}", [(0.0, 0), (0.0, p0), (1.1, p1), (1.1, 0)], "brown-black", "pole-aluminium", (0.4 if s > 0 else 6.5, 0.4, 0.4))
        if S <= 200:
            g = {50: 0.02, 100: 0.022, 200: 0.026}[S]
            f.turned(f"pole-grip-{side}", f"pole-{side}", [(-0.07, 0), (-0.07, g), (0.07, g), (0.07, 0)], "mustard-flat", "cork-grip", (0.41 if s > 0 else 6.51, 0.41, 0.41))
        if S == 50:
            f.turned(f"pole-basket-{side}", f"pole-{side}", [(1.02, 0), (1.02, 0.03), (1.04, 0.03), (1.04, 0)], "brown-black", "carbide-tip", (0.42 if s > 0 else 6.52, 0.42, 0.42))
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.444, r0, r1, n=n), orange, "trekking-trouser", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.36, r1, r2, n=n), orange, "trekking-trouser", 1.1 + d)
        f.turned(f"boot-shaft-{side}", f"shank-{side}", [(0.335, 0), (0.335, 0.044), (0.433, 0.048), (0.433, 0)], "brown-black", "leather-hiking-boot", 1.12 + d)
        if fine:
            f.turned(f"sock-{side}", f"shank-{side}", [(0.29, 0), (0.29, 0.047), (0.34, 0.048), (0.34, 0)], "cream", "cotton-sock", 1.14 + d, role="detail")
        boot = {50: [(-0.072, 0.07, 0.07, 0.03, 3), (-0.05, 0.075, 0.075, 0.04, 4), (0.0, 0.075, 0.075, 0.048, 4), (0.06, 0.055, 0.055, 0.05, 4), (0.12, 0.04, 0.04, 0.05, 4), (0.186, 0.03, 0.03, 0.048, 4)], 100: [(-0.072, 0.072, 0.072, 0.034, 3), (0.0, 0.075, 0.075, 0.048, 4), (0.08, 0.05, 0.05, 0.05, 4), (0.186, 0.03, 0.03, 0.048, 4)], 200: [(-0.072, 0.074, 0.074, 0.04, 3), (0.186, 0.034, 0.034, 0.05, 4)], 500: [(-0.072, 0.074, 0.074, 0.044, 3), (0.186, 0.04, 0.04, 0.05, 3)]}[S]
        tip = {50: [(0.18, 0.03, 0.03, 0.048, 4), (0.225, 0.024, 0.024, 0.04, 3), (0.252, 0.014, 0.014, 0.02, 2)], 100: [(0.18, 0.03, 0.03, 0.048, 4), (0.252, 0.016, 0.016, 0.024, 2)], 200: [(0.18, 0.034, 0.034, 0.05, 4), (0.252, 0.02, 0.02, 0.03, 2)], 500: [(0.18, 0.04, 0.04, 0.05, 3), (0.252, 0.032, 0.032, 0.04, 3)]}[S]
        f.run(f"boot-{side}", f"foot-{side}", boot, "brown-black", "leather-hiking-boot", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"boot-tip-{side}", f"toe-{side}", tip, "brown-black", "leather-hiking-boot", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"sleeve-{side}", f"arm-{side}", taper(0.337, a0, a1, n=n), teal, "softshell", (0.5 if s > 0 else 6, 5, 5), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.265, a1, a2, n=n), teal, "softshell", (0.51 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        glove = {50: [(-0.02, 0), (-0.02, 0.03), (0.0, 0.034), (0.05, 0.04), (0.1, 0.032), (0.118, 0.0)], 100: [(-0.02, 0), (-0.02, 0.032), (0.05, 0.04), (0.118, 0.0)], 200: [(-0.02, 0), (-0.02, 0.038), (0.07, 0.04), (0.118, 0.0)], 500: [(-0.02, 0), (-0.02, 0.042), (0.07, 0.042), (0.118, 0.0)]}[S]
        f.turned(f"glove-{side}", f"hand-{side}", glove, "brown-black", "liner-glove", (0.52 if s > 0 else 6.6, 5.2, 5.2), flat=0.7 if fine else None)
        if fine:
            e = 0.009 if S == 50 else 0.011
            f.flat(F, f"eye-{side}", "head", arc(s * 0.031, 1.69, e, e + 0.003, n=10 if S == 50 else 8), "brown-black", 6.2)
            f.ball(f"eye-{side}", "head", (0.115, 1.69, s * 0.031), (0.006, e + 0.003, e), "brown-black", "skin")
        if S == 50:
            f.flat(F, f"strap-{side}", "torso", [(s * 0.09, 1.535), (s * 0.125, 1.535), (s * 0.15, 1.2), (s * 0.12, 1.2)], "brown-black", 4.2, role="body")
    f.stack("hips", "pelvis", [(0.85, 0.0, 0.105, 0.16, 4), (0.96, 0.0, 0.108, 0.162, 4), (1.06, 0.0, 0.1, 0.15, 4)][:: 1 if fine else 2], orange if S != 50 else "burnt-orange", "trekking-trouser", 3)
    jacket = {50: [(0.93, -0.005, 0.105, 0.15, 3.5), (1.1, -0.008, 0.105, 0.15, 3.5), (1.36, -0.012, 0.13, 0.2, 3.5), (1.45, -0.014, 0.126, 0.205, 3.5), (1.51, -0.016, 0.1, 0.185, 3.5), (1.545, -0.016, 0.05, 0.08, 3)], 100: [(0.93, -0.005, 0.105, 0.15, 3.5), (1.1, -0.008, 0.105, 0.15, 3.5), (1.42, -0.013, 0.128, 0.204, 3.5), (1.545, -0.016, 0.055, 0.09, 3)], 200: [(0.93, -0.005, 0.105, 0.15, 3.5), (1.42, -0.013, 0.128, 0.204, 3.5), (1.545, -0.016, 0.055, 0.09, 3)], 500: [(0.93, -0.005, 0.105, 0.15, 3.5), (1.42, -0.013, 0.128, 0.204, 3.5), (1.57, -0.016, 0.06, 0.09, 3)]}[S]
    f.stack("jacket", "torso", jacket, big_teal, "softshell", 4)
    pack = {50: [(1.08, -0.2, 0.07, 0.13, 4), (1.2, -0.215, 0.09, 0.15, 4), (1.45, -0.21, 0.085, 0.145, 4), (1.56, -0.19, 0.05, 0.11, 3.5)], 100: [(1.08, -0.2, 0.07, 0.13, 4), (1.2, -0.215, 0.09, 0.15, 4), (1.45, -0.21, 0.085, 0.145, 4), (1.56, -0.19, 0.05, 0.11, 3.5)], 200: [(1.08, -0.2, 0.075, 0.135, 4), (1.3, -0.215, 0.09, 0.15, 4), (1.56, -0.195, 0.06, 0.12, 3.5)], 500: [(1.08, -0.205, 0.08, 0.14, 4), (1.56, -0.2, 0.07, 0.13, 4)]}[S]
    f.stack("daypack", "daypack", pack, "mustard-flat" if S >= 200 else "mustard", "pack-nylon", (3.8, 0.5, 4.2))
    if fine:
        f.stack("pack-flap", "daypack", [(1.49, -0.207, 0.088, 0.148, 4), (1.575, -0.192, 0.055, 0.115, 3.5)], "brown-black", "pack-nylon", (3.85, 0.55, 4.25))
    if S < 500:
        f.turned("neck", "neck", [(-0.02, 0), (-0.02, 0.042 if fine else 0.046), (0.115, 0.04 if fine else 0.044), (0.115, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    f.orb("head", "head", (0.025, 1.7 if S < 500 else 1.692, 0.0), (0.1, 0.115 if S < 500 else 0.122, 0.08), "cream", "skin", (5, 6, 7), role="detail", steps={50: 9, 100: 7, 200: 5, 500: 5}[S])
    cap = {50: [(1.72, 0.02, 0.108, 0.09, 2.5), (1.76, 0.018, 0.106, 0.089, 2.5), (1.8, 0.015, 0.07, 0.06, 2), (1.818, 0.015, 0.03, 0.025, 2)], 100: [(1.72, 0.02, 0.108, 0.09, 2.5), (1.76, 0.018, 0.106, 0.089, 2.5), (1.818, 0.015, 0.04, 0.034, 2)], 200: [(1.715, 0.02, 0.108, 0.09, 2.5), (1.765, 0.018, 0.105, 0.088, 2.5), (1.818, 0.015, 0.04, 0.034, 2)], 500: [(1.71, 0.02, 0.108, 0.09, 2.5), (1.765, 0.018, 0.105, 0.088, 2.5), (1.82, 0.015, 0.05, 0.042, 2)]}[S]
    f.stack("cap", "head", cap, "mustard-flat" if S > 50 else "mustard", "wool-cap", (5.3, 6.3, 7.3))
    if fine:
        f.stack("cap-cuff", "head", [(1.705, 0.02, 0.111, 0.093, 2.5), (1.745, 0.02, 0.111, 0.093, 2.5)], "burnt-orange-flat", "wool-cap", (5.32, 6.32, 7.2))
        f.orb("pompom", "head", (0.012, 1.832, 0.0), (0.028, 0.028, 0.028), "burnt-orange-flat", "wool-cap", (5.34, 6.34, 7.34), steps=5 if S == 50 else 3)
        nose = [(0.118, 1.7), (0.15, 1.66), (0.115, 1.65)] if S == 50 else [(0.116, 1.703), (0.152, 1.66), (0.113, 1.648)]
        f.slab("nose", "head", nose, -0.012 if S == 50 else -0.015, 0.012 if S == 50 else 0.015, "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
        f.flat(E, "eye", "head", arc(0.105, 1.69, 0.009 if S == 50 else 0.011, 0.012 if S == 50 else 0.013, n=10 if S == 50 else 8), "brown-black", 5.2)
    if S == 50:
        f.flat(F, "nose", "head", [(0.0, 1.69), (0.013, 1.648), (-0.009, 1.648)], "cream", 6.15)
        f.flat(E, "mouth", "head", [(0.095, 1.625), (0.12, 1.63)], "brown-black", 5.2, closed=False, pen=0.13)
        f.flat(F, "mouth", "head", bez((-0.024, 1.626), (-0.01, 1.614), (0.01, 1.614), (0.024, 1.626), 5, last=True), "brown-black", 6.2, closed=False, pen=0.13)
        f.rod("mouth", "head", (0.112, 1.625, -0.02), (0.112, 1.625, 0.02), 0.005, 0.005, "brown-black", "skin")
        f.flat(F, "zip", "torso", [(0.0, 1.53), (0.0, 0.95)], "cream", 4.3, closed=False, pen=0.13)
    texts = {
        50: (("Mid-century alpine figure: a jacket wedge, limbs turned like table legs, high boots, a bobble cap on a pebble head, a daypack like a pebble on the back, two needle poles.", "Alpenfigur der Jahrhundertmitte: Jackenkeil, Glieder wie gedrechselte Tischbeine, hohe Stiefel, Bommelmütze auf Kieselkopf, Tagesrucksack wie ein Kiesel auf dem Rücken, zwei Nadelstöcke."), ("Fingers, ears, hair, pockets, laces, pole straps and the hip belt.", "Finger, Ohren, Haare, Taschen, Schnürsenkel, Stockschlaufen und der Hüftgurt."), "the face is an eye, a nose wedge and a mouth stroke; pack straps and zip are cut-outs of the front view; poles are 18 mm with a basket", "das Gesicht besteht aus Auge, Nasenkeil und Mundstrich; Rucksackträger und Reissverschluss sind Ausschnitte der Vorderansicht; die Stöcke sind 18 mm dick mit Teller"),
        100: (("The alpine figure at half size: jacket wedge, turned limbs, boots with rolled socks, bobble cap, daypack with flap, two poles with grips.", "Die Alpenfigur in halber Grösse: Jackenkeil, gedrechselte Glieder, Stiefel mit umgeschlagenen Socken, Bommelmütze, Tagesrucksack mit Klappe, zwei Stöcke mit Griffen."), ("Mouth, zip, pack straps, pole baskets and the front nose.", "Mund, Reissverschluss, Rucksackträger, Stockteller und die Nase der Vorderansicht."), "against 1:50 mouth, zip, straps and baskets are dropped; limbs, hips and cap are printed solid; poles are drawn 20 to 22 mm thick", "gegenüber 1:50 entfallen Mund, Reissverschluss, Träger und Teller; Glieder, Hüfte und Mütze sind im Vollton gedruckt; die Stöcke sind 20 bis 22 mm dick gezeichnet"),
        200: (("Stencil figure 9 mm tall: teal wedge, orange legs, dark boots and gloves, mustard pack and cap, two dark poles with mustard grips.", "Schablonenfigur von 9 mm Höhe: petrolfarbener Keil, orange Beine, dunkle Stiefel und Handschuhe, senfgelber Rucksack und Mütze, zwei dunkle Stöcke mit senfgelben Griffen."), ("Eyes, nose, sock, cap cuff, pompom and pack flap.", "Augen, Nase, Socke, Mützenbund, Bommel und Rucksackklappe."), "against 1:100 the sock is merged into the boot shaft, cuff and pompom into the cap, the flap into the pack; the glove is a round fist; poles are 36 mm thick; every ink is solid", "gegenüber 1:100 ist die Socke in den Stiefelschaft, Bund und Bommel in die Mütze, die Klappe in den Rucksack eingerechnet; der Handschuh ist eine runde Faust; die Stöcke sind 36 mm dick; alle Farben im Vollton"),
        500: (("Pictogram 3.6 mm tall: teal wedge on orange legs, mustard pack and cap, two dark poles as bars.", "Piktogramm von 3,6 mm Höhe: petrolfarbener Keil auf orangen Beinen, senfgelber Rucksack und Mütze, zwei dunkle Stöcke als Stäbe."), ("Neck and pole grips.", "Hals und Stockgriffe."), "against 1:200 the neck is merged into head and jacket, the grips into the poles; poles and limbs are at least 80 mm thick", "gegenüber 1:200 ist der Hals in Kopf und Jacke, die Griffe in die Stöcke eingerechnet; Stöcke und Glieder sind mindestens 80 mm dick"),
    }[S]
    essence, omitted, simple_en, simple_de = texts
    f.write(
        decisions(essence, ("Stature 1.82 m with cap, joints and limb lengths as measured; shoulders 0.41 m, waist 0.30 m; pack 0.30 by 0.50 by 0.18 m; poles 1.10 m.", "Körperhöhe mit Mütze 1,82 m, Gelenke und Gliederlängen wie gemessen; Schultern 0,41 m, Taille 0,30 m; Rucksack 0,30 auf 0,50 auf 0,18 m; Stöcke 1,10 m."), (f"Every part is one body that reads the same in all three views and every pose: turned limbs, boot shafts and poles, boxy lofts for jacket, hips, pack and cap, lofted boots on foot and toe; {simple_en}.", f"Jeder Teil ist ein Körper, der in allen drei Ansichten und jeder Pose gleich gelesen wird: gedrechselte Glieder, Stiefelschäfte und Stöcke, kantige Lofts für Jacke, Hüfte, Rucksack und Mütze, Stiefel als Lofts auf Fuss und Zehe; {simple_de}."), omitted),
        decisions((f"The figure of the 1:{S} drawing in the round: jacket, hip, pack and cap lofts, one taper per limb bone, boot shafts, fist gloves, boot and toe lofts, head ellipsoid, turned poles.", f"Die Figur der Zeichnung 1:{S} als Körper: Jacken-, Hüft-, Rucksack- und Mützen-Loft, ein Kegel je Gliedknochen, Stiefelschäfte, Fausthandschuhe, Stiefel- und Zehen-Loft, Kopfellipsoid, gedrechselte Stöcke."), (f"The bodies of the 1:{S} drawing, number for number.", f"Die Körper der Zeichnung 1:{S}, Zahl für Zahl."), ("Eyes and mouth, where the scale draws them, are beads and a rod.", "Augen und Mund sind, wo der Massstab sie zeichnet, Perlen und ein Stab."), omitted),
        NOTES if S == 50 else None,
    )


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        build(int(scale))
