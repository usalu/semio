"""💃 Retro dancer: every number set by hand, one function per scale (world rest metres: x ahead, y up from the hip joints, z left; the soles rest at y -0.962).

Run: python3 dancer.py [50 100 200 500]
"""
import sys
import retro_c_kit as kit
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-final-study"

from retro_c_kit import Fig, arc, bez, decisions, taper

SLUG, FOLDER = "dancer", "👤️humans/dancer"
E, F, P = "elevation", "front", "plan"
NOTES = {"en": "Drawn as a mid-century ballet poster figure: a burnt-orange wedge top over teal shorts, bare ochre limbs turned like table legs, mustard socks in pointed dark jazz shoes, a pebble head with a brown-black cap of hair, a bun and a mustard headband.", "de": "Als Ballettplakatfigur der Jahrhundertmitte gezeichnet: gebranntoranges Keiloberteil über petrolfarbenen Shorts, nackte ockerfarbene Glieder wie gedrechselte Tischbeine, senfgelbe Socken in spitzen dunklen Jazzschuhen, Kieselkopf mit braunschwarzer Haarkappe, Dutt und senfgelbem Stirnband."}


def s50():
    f = Fig(SLUG, FOLDER, 50)
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.09
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.445, 0.078, 0.056), "mustard-flat", "skin", 1 + d, role="detail")
        f.turned(f"shorts-leg-{side}", f"thigh-{side}", taper(0.17, 0.087, 0.08), "teal", "nylon-clothing", 1.02 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.36, 0.056, 0.036), "mustard-flat", "skin", 1.1 + d, role="detail")
        f.turned(f"sock-{side}", f"shank-{side}", [(0.345, 0), (0.345, 0.03), (0.434, 0.03), (0.434, 0)], "mustard", "cotton-clothing", 1.05 + d)
        f.run(f"shoe-{side}", f"foot-{side}", [(-0.072, -0.925, 0.037, 0.026, 3), (-0.05, -0.917, 0.045, 0.036, 4), (0.0, -0.915, 0.047, 0.044, 4), (0.06, -0.925, 0.037, 0.045, 4), (0.138, -0.938, 0.024, 0.045, 4)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"shoe-tip-{side}", f"toe-{side}", [(0.132, -0.938, 0.024, 0.045, 4), (0.19, -0.948, 0.014, 0.03, 3), (0.224, -0.957, 0.005, 0.006, 2)], "brown-black", "leather-shoe", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"upper-arm-{side}", f"upper-arm-{side}", taper(0.322, 0.046, 0.038), "mustard-flat", "skin", (0.5 if s > 0 else 6, 5, 5), role="detail")
        f.turned(f"sleeve-{side}", f"upper-arm-{side}", taper(0.14, 0.052, 0.048), "burnt-orange", "nylon-clothing", (0.52 if s > 0 else 6.02, 5.02, 5.02), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.268, 0.038, 0.028), "mustard-flat", "skin", (0.51 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        f.turned(f"hand-{side}", f"hand-{side}", [(-0.02, 0), (-0.02, 0.018), (0.0, 0.022), (0.05, 0.03), (0.11, 0.024), (0.158, 0.0)], "mustard-flat", "skin", (0.49 if s > 0 else 6.2, 5.2, 5.2), role="detail", flat=0.5)
        f.flat(F, f"eye-{side}", "head", arc(-0.048 * 0 + s * 0.03, 0.765, 0.009, 0.012, n=10), "brown-black", 6.2)
        f.ball(f"eye-{side}", "head", (0.057, 0.765, s * 0.03), (0.006, 0.012, 0.009), "brown-black", "hair")
    f.stack("shorts", "pelvis", [(-0.115, -0.012, 0.112, 0.168, 4), (0.0, -0.014, 0.118, 0.17, 4), (0.09, -0.02, 0.105, 0.15, 4), (0.13, -0.024, 0.095, 0.135, 4)], "teal", "nylon-clothing", 3)
    f.stack("waist", "torso", [(0.09, -0.026, 0.09, 0.125, 3.5), (0.2, -0.03, 0.092, 0.122, 3.5), (0.32, -0.03, 0.105, 0.15, 3.5)], "burnt-orange", "nylon-clothing", 3.9)
    f.stack("top", "chest", [(0.28, -0.03, 0.1, 0.14, 3.5), (0.45, -0.028, 0.122, 0.186, 3.5), (0.53, -0.03, 0.118, 0.19, 3.5), (0.575, -0.032, 0.09, 0.17, 3.5), (0.605, -0.034, 0.045, 0.075, 3)], "burnt-orange", "nylon-clothing", 4)
    f.turned("neck", "neck", [(-0.01, 0), (-0.01, 0.04), (0.115, 0.038), (0.115, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    f.orb("head", "head", (-0.028, 0.745, 0.0), (0.095, 0.108, 0.076), "cream", "skin", (5, 6, 7), role="detail", steps=9)
    f.slab("nose", "head", [(0.062, 0.772), (0.092, 0.728), (0.058, 0.72)], -0.012, 0.012, "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
    f.flat(F, "nose", "head", [(0.0, 0.762), (0.012, 0.722), (-0.008, 0.722)], "cream", 6.15)
    f.orb("hair", "head", (-0.05, 0.782, 0.0), (0.085, 0.086, 0.08), "brown-black", "hair", (5.1, 5.9, 7.1), role="detail")
    f.orb("bun", "head", (-0.125, 0.8, 0.0), (0.036, 0.036, 0.036), "brown-black", "hair", (5.08, 5.8, 7.08), role="detail", steps=5)
    f.turned("headband", "head", [(0.085, 0.086), (0.085, 0.101), (0.118, 0.101), (0.118, 0.086)], "mustard-flat", "nylon-clothing", (5.15, 6.12, 7.09), flat=0.82)
    f.flat(F, "fringe", "head", bez((0.074, 0.78), (0.086, 0.848), (0.04, 0.868), (0.0, 0.866), 7) + bez((0.0, 0.866), (-0.04, 0.868), (-0.086, 0.848), (-0.074, 0.78), 7) + bez((-0.074, 0.78), (-0.05, 0.83), (0.05, 0.83), (0.074, 0.78), 7), "brown-black", 6.1)
    f.flat(E, "eye", "head", arc(0.046, 0.765, 0.009, 0.012, n=10), "brown-black", 5.2)
    f.flat(E, "mouth", "head", [(0.036, 0.688), (0.062, 0.694)], "brown-black", 5.2, closed=False, pen=0.13)
    f.flat(F, "mouth", "head", bez((-0.022, 0.692), (-0.01, 0.68), (0.01, 0.68), (0.022, 0.692), 5, last=True), "brown-black", 6.2, closed=False, pen=0.13)
    f.rod("mouth", "head", (0.054, 0.688, -0.018), (0.054, 0.688, 0.018), 0.005, 0.005, "brown-black", "skin")
    f.stack("belt", "pelvis", [(0.1, -0.021, 0.106, 0.15, 4), (0.135, -0.024, 0.098, 0.138, 4)], "brown-black", "nylon-clothing", 3.95)
    f.write(
        decisions(
            ("Mid-century ballet figure: a wedge top over shorts, bare limbs turned like table legs, a pebble head with a dark cap of hair, a bun and a mustard band.", "Ballettfigur der Jahrhundertmitte: Keiloberteil über Shorts, nackte Glieder wie gedrechselte Tischbeine, Kieselkopf mit dunkler Haarkappe, Dutt und senfgelbem Band."),
            ("Stature 1.78 m, joints, limb lengths and foot length as measured; shoulders 0.38 m, waist 0.25 m; limbs taper by a third from joint to joint.", "Körperhöhe 1,78 m, Gelenke, Gliederlängen und Fusslänge wie gemessen; Schultern 0,38 m, Taille 0,25 m; die Glieder verjüngen sich von Gelenk zu Gelenk um ein Drittel."),
            ("Every part is one body that reads the same in all three views while the figure turns: turned limbs, boxy trunk lofts on pelvis, torso and chest, lofted shoes; the hand with its fingers is one mitten; the face is an eye, a nose wedge and a mouth stroke.", "Jeder Teil ist ein Körper, der in allen drei Ansichten gleich gelesen wird, während die Figur dreht: gedrechselte Glieder, kantige Rumpf-Lofts auf Becken, Rumpf und Brust, Schuhe als Lofts; die Hand mit ihren Fingern ist ein Fäustling; das Gesicht besteht aus Auge, Nasenkeil und Mundstrich."),
            ("Fingers, thumbs, ears, seams, laces, the split sole and fabric folds.", "Finger, Daumen, Ohren, Nähte, Schnürsenkel, die geteilte Sohle und Stofffalten."),
        ),
        decisions(
            ("The ballet figure in the round: boxy orange top and waist, teal shorts with a dark belt, turned bare limbs, short sleeves, pointed shoes, pebble head under a cap of hair with a bun and a mustard band.", "Die Ballettfigur als Körper: kantiges oranges Oberteil und Taille, petrolfarbene Shorts mit dunklem Gürtel, gedrechselte nackte Glieder, kurze Ärmel, spitze Schuhe, Kieselkopf unter einer Haarkappe mit Dutt und senfgelbem Band."),
            ("The bodies of the drawing, number for number.", "Die Körper der Zeichnung, Zahl für Zahl."),
            ("Eyes and mouth are beads and a rod; the headband is a turned oval ring.", "Augen und Mund sind Perlen und ein Stab; das Stirnband ist ein gedrechselter ovaler Ring."),
            ("Fingers, ears and the fringe of the drawing.", "Finger, Ohren und die Stirnsträhne der Zeichnung."),
        ),
        NOTES,
    )


def s100():
    f = Fig(SLUG, FOLDER, 100)
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.09
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.445, 0.078, 0.056, n=3), "mustard-flat", "skin", 1 + d, role="detail")
        f.turned(f"shorts-leg-{side}", f"thigh-{side}", taper(0.17, 0.087, 0.08, n=3), "teal-flat", "nylon-clothing", 1.02 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.36, 0.056, 0.037, n=3), "mustard-flat", "skin", 1.1 + d, role="detail")
        f.turned(f"sock-{side}", f"shank-{side}", [(0.34, 0), (0.34, 0.032), (0.434, 0.032), (0.434, 0)], "mustard-flat", "cotton-clothing", 1.05 + d)
        f.run(f"shoe-{side}", f"foot-{side}", [(-0.072, -0.922, 0.04, 0.03, 3), (0.0, -0.915, 0.047, 0.044, 4), (0.138, -0.938, 0.024, 0.045, 4)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"shoe-tip-{side}", f"toe-{side}", [(0.132, -0.938, 0.024, 0.045, 4), (0.224, -0.953, 0.009, 0.012, 2)], "brown-black", "leather-shoe", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"upper-arm-{side}", f"upper-arm-{side}", taper(0.322, 0.046, 0.039, n=3), "mustard-flat", "skin", (0.5 if s > 0 else 6, 5, 5), role="detail")
        f.turned(f"sleeve-{side}", f"upper-arm-{side}", taper(0.14, 0.052, 0.049, n=3), "burnt-orange-flat", "nylon-clothing", (0.52 if s > 0 else 6.02, 5.02, 5.02), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.268, 0.039, 0.03, n=3), "mustard-flat", "skin", (0.51 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        f.turned(f"hand-{side}", f"hand-{side}", [(-0.02, 0), (-0.02, 0.02), (0.05, 0.032), (0.11, 0.026), (0.158, 0.0)], "mustard-flat", "skin", (0.49 if s > 0 else 6.2, 5.2, 5.2), role="detail", flat=0.55)
        f.flat(F, f"eye-{side}", "head", arc(s * 0.03, 0.765, 0.011, 0.013, n=8), "brown-black", 6.2)
        f.ball(f"eye-{side}", "head", (0.055, 0.765, s * 0.03), (0.007, 0.013, 0.011), "brown-black", "hair")
    f.stack("shorts", "pelvis", [(-0.115, -0.012, 0.112, 0.168, 4), (0.0, -0.014, 0.118, 0.17, 4), (0.13, -0.024, 0.096, 0.138, 4)], "teal-flat", "nylon-clothing", 3)
    f.stack("waist", "torso", [(0.09, -0.026, 0.09, 0.125, 3.5), (0.2, -0.03, 0.092, 0.122, 3.5), (0.32, -0.03, 0.105, 0.15, 3.5)], "burnt-orange", "nylon-clothing", 3.9)
    f.stack("top", "chest", [(0.28, -0.03, 0.1, 0.14, 3.5), (0.53, -0.03, 0.12, 0.19, 3.5), (0.605, -0.034, 0.05, 0.085, 3)], "burnt-orange", "nylon-clothing", 4)
    f.turned("neck", "neck", [(-0.01, 0), (-0.01, 0.04), (0.115, 0.038), (0.115, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    f.orb("head", "head", (-0.028, 0.745, 0.0), (0.095, 0.108, 0.076), "cream", "skin", (5, 6, 7), role="detail", steps=7)
    f.slab("nose", "head", [(0.06, 0.775), (0.094, 0.728), (0.056, 0.718)], -0.015, 0.015, "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
    f.orb("hair", "head", (-0.05, 0.782, 0.0), (0.085, 0.086, 0.08), "brown-black", "hair", (5.1, 5.9, 7.1), role="detail", steps=5)
    f.orb("bun", "head", (-0.125, 0.8, 0.0), (0.036, 0.036, 0.036), "brown-black", "hair", (5.08, 5.8, 7.08), role="detail", steps=3)
    f.turned("headband", "head", [(0.082, 0.086), (0.082, 0.101), (0.118, 0.101), (0.118, 0.086)], "mustard-flat", "nylon-clothing", (5.15, 6.12, 7.09), flat=0.82)
    f.flat(F, "fringe", "head", bez((0.074, 0.78), (0.086, 0.868), (-0.086, 0.868), (-0.074, 0.78), 7) + bez((-0.074, 0.78), (-0.05, 0.83), (0.05, 0.83), (0.074, 0.78), 5), "brown-black", 6.1)
    f.flat(E, "eye", "head", arc(0.046, 0.765, 0.011, 0.013, n=8), "brown-black", 5.2)
    f.write(
        decisions(
            ("The ballet figure at half size: wedge top, shorts, turned bare limbs, pebble head with hair cap, bun and mustard band.", "Die Ballettfigur in halber Grösse: Keiloberteil, Shorts, gedrechselte nackte Glieder, Kieselkopf mit Haarkappe, Dutt und senfgelbem Band."),
            ("Stature, joints and limb lengths as measured; the band is drawn 36 mm high and the eyes 24 mm so they print.", "Körperhöhe, Gelenke und Gliederlängen wie gemessen; das Band ist 36 mm hoch und die Augen 24 mm gross gezeichnet, damit sie drucken."),
            ("Against 1:50 the belt is merged into the shorts; shorts, sleeves, sock and band are printed solid without halftone.", "Gegenüber 1:50 ist der Gürtel in die Shorts eingerechnet; Shorts, Ärmel, Socke und Band sind im Vollton ohne Raster gedruckt."),
            ("Mouth and belt.", "Mund und Gürtel."),
        ),
        decisions(
            ("The half-size figure in the round: top and waist lofts, shorts, turned limbs, pointed shoes, head, hair, bun and band.", "Die Figur halber Grösse als Körper: Oberteil- und Taillen-Loft, Shorts, gedrechselte Glieder, spitze Schuhe, Kopf, Haar, Dutt und Band."),
            ("The bodies of the 1:100 drawing, number for number.", "Die Körper der Zeichnung 1:100, Zahl für Zahl."),
            ("Fewer sections per loft and three points per ball end; eyes are beads.", "Weniger Schnitte je Loft und drei Punkte je Kugelende; die Augen sind Perlen."),
            ("Mouth, belt and the fringe of the drawing.", "Mund, Gürtel und die Stirnsträhne der Zeichnung."),
        ),
    )


def s200():
    f = Fig(SLUG, FOLDER, 200)
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.09
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.445, 0.078, 0.058, n=2), "mustard-flat", "skin", 1 + d, role="detail")
        f.turned(f"shorts-leg-{side}", f"thigh-{side}", taper(0.17, 0.087, 0.08, n=2), "teal-flat", "nylon-clothing", 1.02 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.434, 0.058, 0.038, n=2), "mustard-flat", "skin", 1.1 + d, role="detail")
        f.run(f"shoe-{side}", f"foot-{side}", [(-0.072, -0.918, 0.044, 0.036, 3), (0.138, -0.934, 0.028, 0.045, 4)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"shoe-tip-{side}", f"toe-{side}", [(0.132, -0.934, 0.028, 0.045, 4), (0.224, -0.948, 0.014, 0.02, 2)], "brown-black", "leather-shoe", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"upper-arm-{side}", f"upper-arm-{side}", taper(0.322, 0.046, 0.04, n=2), "mustard-flat", "skin", (0.5 if s > 0 else 6, 5, 5), role="detail")
        f.turned(f"sleeve-{side}", f"upper-arm-{side}", taper(0.14, 0.052, 0.05, n=2), "burnt-orange-flat", "nylon-clothing", (0.52 if s > 0 else 6.02, 5.02, 5.02), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.38, 0.04, 0.032, n=2, tail=True), "mustard-flat", "skin", (0.51 if s > 0 else 6.1, 5.1, 5.1), role="detail")
    f.stack("shorts", "pelvis", [(-0.115, -0.012, 0.112, 0.168, 4), (0.13, -0.024, 0.098, 0.14, 4)], "teal-flat", "nylon-clothing", 3)
    f.stack("waist", "torso", [(0.09, -0.026, 0.09, 0.125, 3.5), (0.32, -0.03, 0.105, 0.15, 3.5)], "burnt-orange-flat", "nylon-clothing", 3.9)
    f.stack("top", "chest", [(0.28, -0.03, 0.1, 0.14, 3.5), (0.53, -0.03, 0.12, 0.19, 3.5), (0.605, -0.034, 0.05, 0.085, 3)], "burnt-orange-flat", "nylon-clothing", 4)
    f.turned("neck", "neck", [(-0.01, 0), (-0.01, 0.044), (0.115, 0.042), (0.115, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    f.orb("head", "head", (-0.028, 0.745, 0.0), (0.095, 0.108, 0.076), "cream", "skin", (5, 6, 7), role="detail", steps=5)
    f.orb("hair", "head", (-0.056, 0.782, 0.0), (0.092, 0.086, 0.08), "brown-black", "hair", (5.1, 5.9, 7.1), role="detail", steps=5)
    f.turned("headband", "head", [(0.07, 0.086), (0.07, 0.103), (0.122, 0.103), (0.122, 0.086)], "mustard-flat", "nylon-clothing", (5.15, 6.12, 7.09), flat=0.82)
    f.write(
        decisions(
            ("Stencil figure 9 mm tall: orange wedge, teal shorts, ochre limbs, dark shoes and hair, the mustard band as the accent.", "Schablonenfigur von 9 mm Höhe: oranger Keil, petrolfarbene Shorts, ockerfarbene Glieder, dunkle Schuhe und Haare, das senfgelbe Band als Akzent."),
            ("Stature, joints and limb lengths as measured; the band is drawn 52 mm high so it prints.", "Körperhöhe, Gelenke und Gliederlängen wie gemessen; das Band ist 52 mm hoch gezeichnet, damit es druckt."),
            ("Against 1:100 the hand is the rounded end of the forearm, the sock is merged into the shank, the bun into the hair cap; every ink is solid.", "Gegenüber 1:100 ist die Hand das runde Ende des Unterarms, die Socke in den Unterschenkel und der Dutt in die Haarkappe eingerechnet; alle Farben im Vollton."),
            ("Eyes, nose, sock, bun and fringe.", "Augen, Nase, Socke, Dutt und Stirnsträhne."),
        ),
        decisions(
            ("The stencil figure in the round: three trunk lofts, one taper per limb bone, short sleeves and shorts legs, shoe and toe wedges, head and hair ellipsoids, band ring.", "Die Schablonenfigur als Körper: drei Rumpf-Lofts, ein Kegel je Gliedknochen, kurze Ärmel und Shortsbeine, Schuh- und Zehenkeil, Kopf- und Haarellipsoid, Bandring."),
            ("The bodies of the 1:200 drawing, number for number; band 52 mm.", "Die Körper der Zeichnung 1:200, Zahl für Zahl; Band 52 mm."),
            ("Two or three sections per loft, two points per ball end; the forearm carries the hand as its ball end.", "Zwei bis drei Schnitte je Loft, zwei Punkte je Kugelende; der Unterarm trägt die Hand als Kugelende."),
            ("Face, sock and bun.", "Gesicht, Socke und Dutt."),
        ),
    )


def s500():
    f = Fig(SLUG, FOLDER, 500)
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.09
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.445, 0.08, 0.06, n=2), "mustard-flat", "skin", 1 + d, role="detail")
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.434, 0.06, 0.042, n=2), "mustard-flat", "skin", 1.1 + d, role="detail")
        f.run(f"shoe-{side}", f"foot-{side}", [(-0.072, -0.916, 0.046, 0.042, 3), (0.138, -0.926, 0.036, 0.045, 3)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"shoe-tip-{side}", f"toe-{side}", [(0.132, -0.926, 0.036, 0.045, 3), (0.224, -0.932, 0.03, 0.04, 3)], "brown-black", "leather-shoe", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"upper-arm-{side}", f"upper-arm-{side}", taper(0.322, 0.048, 0.042, n=2), "mustard-flat", "skin", (0.5 if s > 0 else 6, 5, 5), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.38, 0.042, 0.04, n=2, tail=True), "mustard-flat", "skin", (0.51 if s > 0 else 6.1, 5.1, 5.1), role="detail")
    f.stack("shorts", "pelvis", [(-0.115, -0.012, 0.112, 0.168, 4), (0.13, -0.024, 0.098, 0.14, 4)], "teal-flat", "nylon-clothing", 3)
    f.stack("waist", "torso", [(0.09, -0.026, 0.09, 0.125, 3.5), (0.32, -0.03, 0.105, 0.15, 3.5)], "burnt-orange-flat", "nylon-clothing", 3.9)
    f.stack("top", "chest", [(0.28, -0.03, 0.1, 0.14, 3.5), (0.53, -0.03, 0.12, 0.19, 3.5), (0.62, -0.034, 0.06, 0.09, 3)], "burnt-orange-flat", "nylon-clothing", 4)
    f.orb("head", "head", (-0.028, 0.738, 0.0), (0.095, 0.116, 0.078), "cream", "skin", (5, 6, 7), role="detail", steps=5)
    f.orb("hair", "head", (-0.056, 0.782, 0.0), (0.092, 0.086, 0.082), "brown-black", "hair", (5.1, 5.9, 7.1), role="detail", steps=5)
    f.write(
        decisions(
            ("Pictogram 3.6 mm tall: orange wedge, teal shorts, ochre limbs, dark shoes and hair; the arabesque reads by the leg stretched back and the arm reaching ahead.", "Piktogramm von 3,6 mm Höhe: oranger Keil, petrolfarbene Shorts, ockerfarbene Glieder, dunkle Schuhe und Haare; die Arabeske liest sich am zurückgestreckten Bein und am vorgestreckten Arm."),
            ("Stature and joints as measured; limbs and shoes at least 80 mm thick so they print.", "Körperhöhe und Gelenke wie gemessen; Glieder und Schuhe mindestens 80 mm dick, damit sie drucken."),
            ("Against 1:200 sleeves and shorts legs are merged into the bare limbs, the neck into head and top, the band into the hair; waist and top stay on their own bones so the back still arches.", "Gegenüber 1:200 sind Ärmel und Shortsbeine in die nackten Glieder, der Hals in Kopf und Oberteil, das Band in das Haar eingerechnet; Taille und Oberteil bleiben auf ihren Knochen, damit sich der Rücken weiter biegt."),
            ("Headband, sleeves, shorts legs and neck.", "Stirnband, Ärmel, Shortsbeine und Hals."),
        ),
        decisions(
            ("The pictogram in the round: three trunk lofts, one taper per limb bone, shoe and toe wedges, head and hair ellipsoids.", "Das Piktogramm als Körper: drei Rumpf-Lofts, ein Kegel je Gliedknochen, Schuh- und Zehenkeil, Kopf- und Haarellipsoid."),
            ("The bodies of the 1:500 drawing, number for number; limbs at least 80 mm.", "Die Körper der Zeichnung 1:500, Zahl für Zahl; Glieder mindestens 80 mm."),
            ("Two sections per trunk loft.", "Zwei Schnitte je Rumpf-Loft."),
            ("Headband, sleeves, shorts legs, neck and every detail of the finer scales.", "Stirnband, Ärmel, Shortsbeine, Hals und jedes Detail der feineren Massstäbe."),
        ),
    )


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        {"50": s50, "100": s100, "200": s200, "500": s500}[scale]()
