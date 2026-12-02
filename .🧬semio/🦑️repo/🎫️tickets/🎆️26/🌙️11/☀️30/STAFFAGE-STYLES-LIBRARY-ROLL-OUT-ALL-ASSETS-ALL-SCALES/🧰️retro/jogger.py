"""🏃 Retro jogger: every number set by hand per scale (world rest metres: x ahead, y up from the hip joints, z left; soles at y -0.962).

Run: python3 jogger.py [50 100 200 500]
"""
import sys
import retro_c_kit as kit
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-final-study"

from retro_c_kit import Fig, arc, bez, decisions, taper, turn

SLUG, FOLDER = "jogger", "👤️humans/jogger"
E, F, P = "elevation", "front", "plan"
NOTES = {"en": "Drawn as a mid-century sports poster figure: a teal singlet wedge with a cream number bib, flared burnt-orange shorts, bare ochre limbs turned like table legs with fists and mustard wristbands, white socks in chunky dark runners, a pebble head with a dark crop and a flying ponytail.", "de": "Als Sportplakatfigur der Jahrhundertmitte gezeichnet: petrolfarbenes Trägerhemd als Keil mit cremefarbener Startnummer, ausgestellte gebranntorange Shorts, nackte ockerfarbene Glieder wie gedrechselte Tischbeine mit Fäusten und senfgelben Schweissbändern, weisse Socken in kräftigen dunklen Laufschuhen, Kieselkopf mit dunklem Kurzhaar und fliegendem Pferdeschwanz."}
N = {50: 4, 100: 3, 200: 2, 500: 2}
LEG = {50: (0.076, 0.054, 0.035), 100: (0.076, 0.054, 0.036), 200: (0.076, 0.056, 0.038), 500: (0.08, 0.06, 0.042)}
ARM = {50: (0.047, 0.038, 0.029), 100: (0.047, 0.039, 0.03), 200: (0.047, 0.04, 0.033), 500: (0.048, 0.042, 0.04)}


def build(S):
    f = Fig(SLUG, FOLDER, S)
    n, fine = N[S], S <= 100
    teal = "teal" if fine else "teal-flat"
    orange = "burnt-orange" if S == 50 else "burnt-orange-flat"
    r0, r1, r2 = LEG[S]
    a0, a1, a2 = ARM[S]
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.09
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.445, r0, r1, n=n), "mustard-flat", "skin", 1 + d, role="detail")
        if S < 500:
            f.turned(f"shorts-leg-{side}", f"thigh-{side}", [(-0.02, 0), (-0.02, 0.084), (0.13, 0.094 if S < 200 else 0.092), (0.13, 0)], orange, "nylon-clothing", 1.02 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.375 if fine else 0.434, r1, r2, n=n), "mustard-flat", "skin", 1.1 + d, role="detail")
        if fine:
            f.turned(f"sock-{side}", f"shank-{side}", [(0.36, 0), (0.36, 0.03 if S == 50 else 0.032), (0.434, 0.03 if S == 50 else 0.032), (0.434, 0)], "cream", "cotton-clothing", 1.15 + d, role="detail")
        shoe = {50: [(-0.075, -0.92, 0.042, 0.028, 3), (-0.05, -0.914, 0.048, 0.038, 4), (0.0, -0.912, 0.05, 0.046, 4), (0.07, -0.922, 0.04, 0.047, 4), (0.138, -0.936, 0.026, 0.046, 4)], 100: [(-0.075, -0.918, 0.044, 0.032, 3), (0.0, -0.912, 0.05, 0.046, 4), (0.138, -0.936, 0.026, 0.046, 4)], 200: [(-0.075, -0.916, 0.046, 0.038, 3), (0.138, -0.932, 0.03, 0.046, 4)], 500: [(-0.075, -0.916, 0.046, 0.042, 3), (0.138, -0.926, 0.036, 0.046, 3)]}[S]
        tip = {50: [(0.132, -0.936, 0.026, 0.046, 4), (0.19, -0.944, 0.018, 0.034, 3), (0.224, -0.952, 0.01, 0.012, 2)], 100: [(0.132, -0.936, 0.026, 0.046, 4), (0.224, -0.95, 0.012, 0.016, 2)], 200: [(0.132, -0.932, 0.03, 0.046, 4), (0.224, -0.946, 0.016, 0.022, 2)], 500: [(0.132, -0.926, 0.036, 0.046, 3), (0.224, -0.932, 0.03, 0.04, 3)]}[S]
        f.run(f"shoe-{side}", f"foot-{side}", shoe, "brown-black", "leather-shoe", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"shoe-tip-{side}", f"toe-{side}", tip, "brown-black", "leather-shoe", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"upper-arm-{side}", f"upper-arm-{side}", taper(0.322, a0, a1, n=n), "mustard-flat", "skin", (0.5 if s > 0 else 6, 5, 5), role="detail")
        if fine:
            f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.268, a1, a2, n=n), "mustard-flat", "skin", (0.51 if s > 0 else 6.1, 5.1, 5.1), role="detail")
            fist = [(-0.02, 0), (-0.02, 0.02), (0.0, 0.026), (0.06, 0.034), (0.105, 0.026), (0.125, 0.0)] if S == 50 else [(-0.02, 0), (-0.02, 0.024), (0.06, 0.035), (0.125, 0.0)]
            f.turned(f"hand-{side}", f"hand-{side}", fist, "mustard-flat", "skin", (0.49 if s > 0 else 6.2, 5.2, 5.2), role="detail", flat=0.7)
        else:
            f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.36, a1, a2, n=n, tail=True), "mustard-flat", "skin", (0.51 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        if S < 500:
            w0, w1, wr = {50: (0.2, 0.25, 0.034), 100: (0.2, 0.25, 0.036), 200: (0.19, 0.25, 0.04)}[S]
            f.turned(f"wristband-{side}", f"forearm-{side}", [(w0, 0), (w0, wr), (w1, wr - 0.002), (w1, 0)], "mustard-flat", "cotton-clothing", (0.515 if s > 0 else 6.15, 5.15, 5.15))
        if fine:
            e = 0.009 if S == 50 else 0.011
            f.flat(F, f"eye-{side}", "head", arc(s * 0.03, 0.765, e, e + 0.003, n=10 if S == 50 else 8), "brown-black", 6.2)
            f.ball(f"eye-{side}", "head", (0.057, 0.765, s * 0.03), (0.006, e + 0.003, e), "brown-black", "hair")
    shorts = [(-0.14, -0.012, 0.118, 0.178, 4), (0.0, -0.014, 0.118, 0.172, 4), (0.1, -0.02, 0.102, 0.146, 4), (0.13, -0.024, 0.094, 0.134, 4)]
    f.stack("shorts", "pelvis", shorts if S == 50 else [shorts[0], shorts[1], shorts[3]] if S == 100 else [shorts[0], shorts[3]], orange, "nylon-clothing", 3)
    waist = [(0.085, -0.026, 0.088, 0.122, 3.5), (0.2, -0.03, 0.09, 0.12, 3.5), (0.32, -0.03, 0.102, 0.146, 3.5)]
    f.stack("waist", "torso", waist if fine else [waist[0], waist[2]], teal, "nylon-clothing", 3.9)
    top = {50: [(0.28, -0.03, 0.098, 0.136, 3.5), (0.44, -0.026, 0.12, 0.18, 3.5), (0.52, -0.028, 0.116, 0.186, 3.5), (0.57, -0.03, 0.085, 0.15, 3.5), (0.6, -0.032, 0.04, 0.07, 3)], 100: [(0.28, -0.03, 0.098, 0.136, 3.5), (0.5, -0.027, 0.118, 0.186, 3.5), (0.6, -0.032, 0.05, 0.08, 3)], 200: [(0.28, -0.03, 0.098, 0.136, 3.5), (0.5, -0.027, 0.118, 0.186, 3.5), (0.6, -0.032, 0.05, 0.08, 3)], 500: [(0.28, -0.03, 0.098, 0.136, 3.5), (0.5, -0.027, 0.118, 0.186, 3.5), (0.62, -0.032, 0.06, 0.09, 3)]}[S]
    f.stack("singlet", "chest", top, teal, "nylon-clothing", 4)
    if fine:
        bib = [(0.5, -0.07), (0.5, 0.07), (0.38, 0.06), (0.38, -0.06)]
        f.flat(F, "bib", "chest", [(z, y) for y, z in bib], "cream", 4.2)
        f.plate("bib", "chest", "yz", bib, 0.06, 0.096, "cream", "nylon-clothing", role="detail")
    if S == 50:
        f.flat(F, "bib-number", "chest", [(-0.03, 0.47), (-0.03, 0.41), (-0.005, 0.41), (-0.005, 0.47), (0.03, 0.47), (0.03, 0.41)], "brown-black", 4.25, closed=False, pen=0.13)
    if S < 500:
        f.turned("neck", "neck", [(-0.01, 0), (-0.01, 0.04 if fine else 0.044), (0.115, 0.038 if fine else 0.042), (0.115, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    f.orb("head", "head", (-0.028, 0.745 if S < 500 else 0.738, 0.0), (0.095, 0.108 if S < 500 else 0.116, 0.076), "cream", "skin", (5, 6, 7), role="detail", steps={50: 9, 100: 7, 200: 5, 500: 5}[S])
    f.orb("hair", "head", (-0.046, 0.79, 0.0), (0.088, 0.078, 0.079), "brown-black", "hair", (5.1, 5.9, 7.1), role="detail", steps=7 if S == 50 else 5)
    if S < 500:
        f.orb("ponytail", "head", (-0.128, 0.77, 0.0), (0.044 if S < 200 else 0.046, 0.028 if S < 200 else 0.032, 0.028 if S < 200 else 0.032), "brown-black", "hair", (5.08, 5.8, 7.08), role="detail", rotation=turn("z", 25), steps=5 if S == 50 else 3)
    if fine:
        nose = [(0.062, 0.772), (0.092, 0.73), (0.058, 0.722)] if S == 50 else [(0.06, 0.775), (0.094, 0.73), (0.056, 0.72)]
        f.slab("nose", "head", nose, -0.012 if S == 50 else -0.015, 0.012 if S == 50 else 0.015, "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
        f.flat(E, "eye", "head", arc(0.046, 0.765, 0.009 if S == 50 else 0.011, 0.012 if S == 50 else 0.013, n=10 if S == 50 else 8), "brown-black", 5.2)
        f.flat(F, "fringe", "head", bez((0.074, 0.79), (0.086, 0.868), (-0.086, 0.868), (-0.074, 0.79), 8 if S == 50 else 6) + bez((-0.074, 0.79), (-0.03, 0.82), (0.03, 0.84), (0.074, 0.79), 6 if S == 50 else 4), "brown-black", 6.1)
    if S == 50:
        f.flat(F, "nose", "head", [(0.0, 0.762), (0.012, 0.722), (-0.008, 0.722)], "cream", 6.15)
        f.flat(E, "mouth", "head", [(0.036, 0.69), (0.062, 0.698)], "brown-black", 5.2, closed=False, pen=0.13)
        f.flat(F, "mouth", "head", bez((-0.022, 0.694), (-0.01, 0.68), (0.01, 0.68), (0.022, 0.694), 5, last=True), "brown-black", 6.2, closed=False, pen=0.13)
        f.rod("mouth", "head", (0.054, 0.69, -0.018), (0.054, 0.69, 0.018), 0.005, 0.005, "brown-black", "skin")
    texts = {
        50: (("Mid-century sports figure: a singlet wedge with a number bib, flared shorts, bare limbs turned like table legs, fists, wristbands, chunky runners, a pebble head with a crop and a flying ponytail.", "Sportfigur der Jahrhundertmitte: Trägerhemd als Keil mit Startnummer, ausgestellte Shorts, nackte Glieder wie gedrechselte Tischbeine, Fäuste, Schweissbänder, kräftige Laufschuhe, Kieselkopf mit Kurzhaar und fliegendem Pferdeschwanz."), ("Fingers, ears, laces, shoe stripes, seams and muscle lines.", "Finger, Ohren, Schnürsenkel, Schuhstreifen, Nähte und Muskellinien."), "the face is an eye, a nose wedge and a mouth stroke; the bib is a cream cut-out of the front with a number stroke", "das Gesicht besteht aus Auge, Nasenkeil und Mundstrich; die Startnummer ist ein cremefarbener Ausschnitt der Vorderansicht mit Ziffernstrich"),
        100: (("The sports figure at half size: singlet wedge with bib, flared shorts, turned bare limbs, fists with wristbands, runners, head with crop and ponytail.", "Die Sportfigur in halber Grösse: Trägerhemdkeil mit Startnummer, ausgestellte Shorts, gedrechselte nackte Glieder, Fäuste mit Schweissbändern, Laufschuhe, Kopf mit Kurzhaar und Pferdeschwanz."), ("Mouth, number stroke and the front nose.", "Mund, Ziffernstrich und die Nase der Vorderansicht."), "against 1:50 the mouth and the number are dropped; shorts are printed solid; wristbands are 50 mm, eyes 24 mm", "gegenüber 1:50 entfallen Mund und Ziffer; die Shorts sind im Vollton gedruckt; Schweissbänder 50 mm, Augen 24 mm"),
        200: (("Stencil figure 9 mm tall: teal wedge, orange shorts, ochre limbs, dark shoes and hair with the ponytail, mustard wristbands as the accent.", "Schablonenfigur von 9 mm Höhe: petrolfarbener Keil, orange Shorts, ockerfarbene Glieder, dunkle Schuhe und Haare mit Pferdeschwanz, senfgelbe Schweissbänder als Akzent."), ("Eyes, nose, fringe, bib and sock.", "Augen, Nase, Stirnsträhne, Startnummer und Socke."), "against 1:100 the fist is the rounded end of the forearm, the sock is merged into the shank, the bib into the singlet; wristbands are 60 mm; every ink is solid", "gegenüber 1:100 ist die Faust das runde Ende des Unterarms, die Socke in den Unterschenkel, die Startnummer in das Hemd eingerechnet; Schweissbänder 60 mm; alle Farben im Vollton"),
        500: (("Pictogram 3.5 mm tall: teal wedge, orange shorts, ochre limbs, dark shoes and hair; the stride reads by the bent arms and the trailing leg.", "Piktogramm von 3,5 mm Höhe: petrolfarbener Keil, orange Shorts, ockerfarbene Glieder, dunkle Schuhe und Haare; der Laufschritt liest sich an den gebeugten Armen und dem nachgezogenen Bein."), ("Wristbands, shorts legs, ponytail and neck.", "Schweissbänder, Shortsbeine, Pferdeschwanz und Hals."), "against 1:200 wristbands and shorts legs are merged into the limbs, the ponytail into the hair, the neck into head and singlet; limbs are at least 80 mm thick", "gegenüber 1:200 sind Schweissbänder und Shortsbeine in die Glieder, der Pferdeschwanz in das Haar, der Hals in Kopf und Hemd eingerechnet; die Glieder sind mindestens 80 mm dick"),
    }[S]
    essence, omitted, simple_en, simple_de = texts
    f.write(
        decisions(essence, ("Stature 1.76 m, joints, limb lengths and foot length as measured; shoulders 0.37 m, waist 0.24 m; limbs taper by a third from joint to joint.", "Körperhöhe 1,76 m, Gelenke, Gliederlängen und Fusslänge wie gemessen; Schultern 0,37 m, Taille 0,24 m; die Glieder verjüngen sich von Gelenk zu Gelenk um ein Drittel."), (f"Every part is one body that reads the same in all three views through the whole stride: turned limbs, flared shorts legs and wristbands, boxy trunk lofts on pelvis, torso and chest, lofted shoes on foot and toe; {simple_en}.", f"Jeder Teil ist ein Körper, der in allen drei Ansichten durch den ganzen Laufschritt gleich gelesen wird: gedrechselte Glieder, ausgestellte Shortsbeine und Schweissbänder, kantige Rumpf-Lofts auf Becken, Rumpf und Brust, Schuhe als Lofts auf Fuss und Zehe; {simple_de}."), omitted),
        decisions((f"The figure of the 1:{S} drawing in the round: three trunk lofts, one taper per limb bone, shoe and toe lofts, head and hair ellipsoids.", f"Die Figur der Zeichnung 1:{S} als Körper: drei Rumpf-Lofts, ein Kegel je Gliedknochen, Schuh- und Zehen-Loft, Kopf- und Haarellipsoid."), (f"The bodies of the 1:{S} drawing, number for number.", f"Die Körper der Zeichnung 1:{S}, Zahl für Zahl."), ("Eyes, mouth and bib, where the scale draws them, are beads, a rod and a plate on the chest.", "Augen, Mund und Startnummer sind, wo der Massstab sie zeichnet, Perlen, ein Stab und eine Platte auf der Brust."), omitted),
        NOTES if S == 50 else None,
    )


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        build(int(scale))
