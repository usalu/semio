"""☔ Retro person in a rain poncho: every number set by hand per scale (world rest metres: x ahead, y up from the ground, z left; turned limbs in the frame of their bone).

Touching parts never share a spot colour: mustard bell, burnt-orange hood, yoke, hem and wellies, brown-black legs and sleeves, teal welly cuffs.
Run: python3 person-in-rain-poncho.py [50 100 200 500]
"""
import sys

from retro_f_fig import Fig, arc, bez, decisions, taper

SLUG, FOLDER = "person-in-rain-poncho", "👤️humans/person-in-rain-poncho"
E, F, P = "elevation", "front", "plan"
NOTES = {"en": "Drawn as a mid-century rainy-day poster figure: the poncho is a mustard lampshade bell with a burnt-orange hem, yoke and hood, three dark toggles down the front, a cream pebble face with a dark fringe looking out of the hood, brown-black tapered legs in burnt-orange wellies with teal cuffs, dark sleeves and cream mittens waiting under the bell for the stride that shows them.", "de": "Als Regentag-Plakatfigur der Jahrhundertmitte gezeichnet: der Poncho ist eine senfgelbe Lampenschirm-Glocke mit gebranntorangem Saum, Passe und Kapuze, drei dunklen Knebeln vorn, ein cremefarbenes Kieselgesicht mit dunklem Stirnhaar schaut aus der Kapuze, braunschwarze, verjüngte Beine in gebranntorangen Gummistiefeln mit petrolfarbenen Stulpen, dunkle Ärmel und cremefarbene Fäustlinge warten unter der Glocke auf den Schritt, der sie zeigt."}
PEN = {50: None, 100: None, 200: 0.1, 500: 0.07}
N = {50: 4, 100: 3, 200: 2, 500: 2}
LEG = {50: (0.088, 0.062, 0.044), 100: (0.088, 0.062, 0.044), 200: (0.088, 0.063, 0.045), 500: (0.089, 0.065, 0.047)}
ARM = {50: (0.052, 0.045, 0.038), 100: (0.052, 0.045, 0.038), 200: (0.053, 0.046, 0.04), 500: (0.054, 0.047, 0.042)}
SHAFT = {
    50: [(0.15, 0), (0.15, 0.079), (0.2, 0.07), (0.33, 0.064), (0.44, 0.06), (0.44, 0)],
    100: [(0.15, 0), (0.15, 0.079), (0.2, 0.07), (0.44, 0.06), (0.44, 0)],
    200: [(0.12, 0), (0.12, 0.082), (0.44, 0.061), (0.44, 0)],
    500: [(0.12, 0), (0.12, 0.084), (0.44, 0.064), (0.44, 0)],
}
BOOT = {
    50: [(-0.072, 0.046, 0.046, 0.034, 3), (-0.03, 0.052, 0.052, 0.046, 4), (0.03, 0.055, 0.055, 0.052, 4), (0.1, 0.045, 0.045, 0.054, 4), (0.165, 0.036, 0.036, 0.052, 4)],
    100: [(-0.072, 0.047, 0.047, 0.036, 3), (0.02, 0.055, 0.055, 0.052, 4), (0.165, 0.036, 0.036, 0.052, 4)],
    200: [(-0.072, 0.05, 0.05, 0.042, 3), (0.165, 0.037, 0.037, 0.053, 4)],
    500: [(-0.072, 0.05, 0.05, 0.046, 3), (0.165, 0.04, 0.04, 0.054, 3)],
}
TOE = {
    50: [(0.16, 0.036, 0.036, 0.052, 4), (0.205, 0.032, 0.032, 0.046, 3.5), (0.242, 0.02, 0.02, 0.028, 2)],
    100: [(0.16, 0.036, 0.036, 0.052, 4), (0.242, 0.021, 0.021, 0.03, 2)],
    200: [(0.16, 0.037, 0.037, 0.053, 4), (0.242, 0.024, 0.024, 0.034, 2)],
    500: [(0.16, 0.04, 0.04, 0.054, 3), (0.242, 0.03, 0.03, 0.042, 3)],
}
HAND = {
    50: [(-0.02, 0), (-0.02, 0.022), (0.0, 0.026), (0.07, 0.035), (0.135, 0.029), (0.185, 0.0)],
    100: [(-0.02, 0), (-0.02, 0.024), (0.07, 0.036), (0.135, 0.03), (0.185, 0.0)],
    200: [(-0.02, 0), (-0.02, 0.032), (0.11, 0.035), (0.185, 0.0)],
    500: [(-0.02, 0), (-0.02, 0.041), (0.11, 0.041), (0.185, 0.0)],
}
SEAT = {
    50: [(0.86, -0.006, 0.11, 0.17, 4), (0.98, -0.009, 0.115, 0.175, 4), (1.1, -0.012, 0.105, 0.16, 4)],
    100: [(0.86, -0.006, 0.11, 0.17, 4), (0.98, -0.009, 0.115, 0.175, 4), (1.1, -0.012, 0.105, 0.16, 4)],
    200: [(0.86, -0.006, 0.112, 0.172, 4), (1.1, -0.012, 0.107, 0.164, 4)],
    500: [(0.86, -0.006, 0.112, 0.172, 4), (1.1, -0.012, 0.107, 0.164, 4)],
}
BELL = {
    50: [(0.66, 0.012, 0.27, 0.368, 2.4), (0.72, 0.012, 0.262, 0.358, 2.4), (1.1, 0.01, 0.2, 0.3, 2.4), (1.42, 0.006, 0.158, 0.256, 2.8), (1.5, 0.004, 0.148, 0.246, 3)],
    100: [(0.66, 0.012, 0.27, 0.368, 2.4), (1.1, 0.01, 0.2, 0.3, 2.4), (1.42, 0.006, 0.158, 0.256, 2.8), (1.5, 0.004, 0.148, 0.246, 3)],
    200: [(0.66, 0.012, 0.27, 0.368, 2.4), (1.1, 0.01, 0.2, 0.3, 2.4), (1.5, 0.004, 0.15, 0.248, 3)],
    500: [(0.66, 0.012, 0.27, 0.368, 2.4), (1.46, 0.004, 0.156, 0.252, 3), (1.6, 0.0, 0.09, 0.125, 3)],
}
YOKE = {
    50: [(1.46, 0.004, 0.153, 0.251, 3), (1.52, 0.002, 0.143, 0.243, 3), (1.57, 0.0, 0.118, 0.2, 3), (1.605, 0.0, 0.085, 0.115, 3)],
    100: [(1.46, 0.004, 0.153, 0.251, 3), (1.55, 0.0, 0.132, 0.232, 3), (1.605, 0.0, 0.085, 0.115, 3)],
    200: [(1.45, 0.004, 0.154, 0.252, 3), (1.55, 0.0, 0.134, 0.234, 3), (1.605, 0.0, 0.088, 0.12, 3)],
}
HEM = {50: [(0.66, 0.012, 0.272, 0.37, 2.4), (0.714, 0.012, 0.265, 0.361, 2.4)], 100: [(0.66, 0.012, 0.272, 0.37, 2.4), (0.72, 0.012, 0.264, 0.36, 2.4)]}
TOGGLES = {50: [(0.181, 1.3, 0.012, 0.022), (0.211, 1.1, 0.012, 0.022), (0.243, 0.9, 0.012, 0.022)], 100: [(0.189, 1.25, 0.014, 0.026), (0.234, 0.95, 0.014, 0.026)]}
HEAD = {50: ((0.03, 1.72, 0.0), (0.092, 0.108, 0.078), 9), 100: ((0.03, 1.72, 0.0), (0.092, 0.108, 0.078), 7), 200: ((0.03, 1.72, 0.0), (0.093, 0.109, 0.08), 5), 500: ((0.03, 1.718, 0.0), (0.095, 0.112, 0.084), 5)}
HOOD = {50: ((-0.016, 1.742, 0.0), (0.097, 0.145, 0.134), 9), 100: ((-0.016, 1.742, 0.0), (0.097, 0.145, 0.134), 7), 200: ((-0.016, 1.742, 0.0), (0.097, 0.145, 0.134), 5), 500: ((-0.016, 1.74, 0.0), (0.098, 0.147, 0.134), 5)}
FRINGE = {50: ((0.076, 1.79, 0.0), (0.036, 0.03, 0.062), 5), 100: ((0.076, 1.79, 0.0), (0.037, 0.032, 0.064), 5), 200: ((0.076, 1.792, 0.0), (0.04, 0.036, 0.068), 3)}


def build(S):
    f = Fig(SLUG, FOLDER, S, pen=PEN[S])
    n, fine = N[S], S <= 100
    mustard = "mustard" if S == 50 else "mustard-flat"
    r0, r1, r2 = LEG[S]
    a0, a1, a2 = ARM[S]
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.092
        under = (0.5 if s > 0 else 3.5, 3.5, 3.5)
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.448, r0, r1, n=n), "brown-black", "wool-trouser", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.438, r1, r2, n=n), "brown-black", "wool-trouser", 1.1 + d)
        f.turned(f"welly-shaft-{side}", f"shank-{side}", SHAFT[S], "burnt-orange-flat", "rubber-boot", 1.15 + d)
        if fine:
            f.turned(f"welly-cuff-{side}", f"shank-{side}", [(0.108, 0), (0.108, 0.086), (0.155, 0.08), (0.155, 0)], "teal-flat", "rubber-boot", 1.17 + d)
        f.run(f"welly-{side}", f"foot-{side}", BOOT[S], "burnt-orange-flat", "rubber-boot", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"welly-toe-{side}", f"toe-{side}", TOE[S], "burnt-orange-flat", "rubber-boot", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"sleeve-{side}", f"arm-{side}", taper(0.34, a0, a1, n=n), "brown-black", "fleece-jacket", under)
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.268, a1, a2, n=n), "brown-black", "fleece-jacket", tuple(z + 0.01 for z in under))
        f.turned(f"hand-{side}", f"hand-{side}", HAND[S], "cream", "skin", tuple(z + 0.02 for z in under), role="detail", flat={50: 0.5, 100: 0.55, 200: 0.7, 500: None}[S])
        if fine:
            e = 0.009 if S == 50 else 0.0095
            f.flat(F, f"eye-{side}", "head", arc(s * 0.03, 1.722, e, e + 0.003, n=10 if S == 50 else 8), "brown-black", 6.2)
            f.ball(f"eye-{side}", "head", (0.117, 1.722, s * 0.03), (0.006, e + 0.003, e), "brown-black", "hair")
    f.stack("trouser-seat", "pelvis", SEAT[S], "brown-black", "wool-trouser", 3)
    f.stack("poncho", "torso", BELL[S], mustard, "pvc-poncho", 4, fine=2 if fine else 1)
    if fine:
        f.stack("poncho-hem", "torso", HEM[S], "burnt-orange-flat", "pvc-poncho", 4.05)
        for i, (x, y, rx, r) in enumerate(TOGGLES[S]):
            f.orb(f"toggle-{i + 1}", "torso", (x, y, 0.0), (rx, r, r), "brown-black", "pvc-poncho", 4.2, role="detail", steps=3)
    if S < 500:
        f.stack("poncho-yoke", "torso", YOKE[S], "burnt-orange-flat", "pvc-poncho", 4.1)
    centre, radii, steps = HEAD[S]
    f.orb("head", "head", centre, radii, "cream", "skin", (5, 6, 7), role="detail", steps=steps)
    centre, radii, steps = HOOD[S]
    f.orb("hood", "head", centre, radii, "burnt-orange-flat", "pvc-poncho", (5.3, 5.5, 7.2), steps=steps)
    if S < 500:
        centre, radii, steps = FRINGE[S]
        f.orb("fringe", "head", centre, radii, "brown-black", "hair", (5.2, 6.1, 7.1), role="detail", steps=steps)
        nose = {50: ([(0.118, 1.738), (0.151, 1.694), (0.116, 1.686)], 0.013), 100: ([(0.116, 1.74), (0.152, 1.694), (0.114, 1.683)], 0.015), 200: ([(0.114, 1.744), (0.152, 1.694), (0.111, 1.678)], 0.02)}[S]
        f.slab("nose", "head", nose[0], -nose[1], nose[1], "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
    if fine:
        f.flat(F, "nose", "head", [(0.0, 1.722), (0.013, 1.682), (-0.009, 1.682)], "cream", 6.15)
        f.flat(E, "eye", "head", arc(0.1, 1.722, 0.009 if S == 50 else 0.011, 0.012 if S == 50 else 0.013, n=10 if S == 50 else 8), "brown-black", 5.1)
    if S == 50:
        f.flat(E, "mouth", "head", [(0.084, 1.658), (0.108, 1.663)], "brown-black", 5.1, closed=False, pen=0.13)
        f.flat(F, "mouth", "head", bez((-0.022, 1.66), (-0.01, 1.648), (0.01, 1.648), (0.022, 1.66), 5, last=True), "brown-black", 6.2, closed=False, pen=0.13)
        f.rod("mouth", "head", (0.105, 1.658, -0.018), (0.105, 1.658, 0.018), 0.005, 0.005, "brown-black", "skin")
    texts = {
        50: (("Rainy-day poster figure: a lampshade bell on tapered legs, hood, yoke and hem in a second ink, a pebble face in the hood, wellies with a flared shaft and a cuff.", "Regentag-Plakatfigur: eine Lampenschirm-Glocke auf verjüngten Beinen, Kapuze, Passe und Saum in zweiter Farbe, ein Kieselgesicht in der Kapuze, Gummistiefel mit ausgestelltem Schaft und Stulpe."), ("Fingers, ears, brows, poncho folds and snaps, the drawstring, boot soles and heels, the coat under the poncho.", "Finger, Ohren, Brauen, Ponchofalten und Druckknöpfe, die Kordel, Stiefelsohlen und Absätze, der Mantel unter dem Poncho."), "the poncho is one bell that rides on the torso and hides coat, sleeves and hands at rest; the face is an eye, a nose wedge and a mouth stroke; three toggles are beads on the bell; the mustard bell carries the halftone screen, everything else is solid", "der Poncho ist eine Glocke auf dem Oberkörper, die Mantel, Ärmel und Hände in Ruhe verdeckt; das Gesicht besteht aus Auge, Nasenkeil und Mundstrich; drei Knebel sind Perlen auf der Glocke; die senfgelbe Glocke trägt den Raster, alles andere ist Vollton"),
        100: (("The poster figure at half size: mustard bell with orange hem, yoke and hood, two toggles, face with eyes and nose, dark legs in orange wellies with teal cuffs.", "Die Plakatfigur in halber Grösse: senfgelbe Glocke mit orangem Saum, Passe und Kapuze, zwei Knebel, Gesicht mit Augen und Nase, dunkle Beine in orangen Gummistiefeln mit petrolfarbenen Stulpen."), ("Mouth and the third toggle.", "Mund und der dritte Knebel."), "against 1:50 the mouth is dropped and three toggles become two larger ones (52 mm); every ink is printed solid; the hem band is 60 mm high", "gegenüber 1:50 entfällt der Mund, aus drei Knebeln werden zwei grössere (52 mm); alle Farben im Vollton; das Saumband ist 60 mm hoch"),
        200: (("Stencil figure 9 mm tall: mustard bell under an orange yoke and hood, cream face with a dark fringe, dark legs in orange wellies.", "Schablonenfigur von 9 mm Höhe: senfgelbe Glocke unter oranger Passe und Kapuze, cremefarbenes Gesicht mit dunklem Stirnhaar, dunkle Beine in orangen Gummistiefeln."), ("Eyes, toggles, hem band and the teal welly cuffs.", "Augen, Knebel, Saumband und die petrolfarbenen Stiefelstulpen."), "against 1:100 the hem band is merged into the bell, the cuff into the welly shaft, the nose into the head outline; the orange hood and yoke stay as the accent", "gegenüber 1:100 ist das Saumband in die Glocke, die Stulpe in den Stiefelschaft, die Nase in den Kopfumriss eingerechnet; orange Kapuze und Passe bleiben der Akzent"),
        500: (("Pictogram 3.8 mm tall: a mustard bell on dark legs with orange boots, a cream face in an orange hood.", "Piktogramm von 3,8 mm Höhe: eine senfgelbe Glocke auf dunklen Beinen mit orangen Stiefeln, ein cremefarbenes Gesicht in oranger Kapuze."), ("Yoke, fringe and nose.", "Passe, Stirnhaar und Nase."), "against 1:200 the yoke is merged into the bell, which now closes at the neck, and the fringe into the hood; limbs are at least 80 mm thick", "gegenüber 1:200 ist die Passe in die Glocke eingerechnet, die nun am Hals schliesst, das Stirnhaar in die Kapuze; die Glieder sind mindestens 80 mm dick"),
    }[S]
    essence, omitted, simple_en, simple_de = texts
    f.write(
        decisions(essence, ("Stature 1.84 m, with hood 1.89 m; joints and limb lengths as measured; the bell is 0.74 m wide and 0.54 m deep at the hem 0.66 m above the ground; boot 0.31 m.", "Körperhöhe 1,84 m, mit Kapuze 1,89 m; Gelenke und Gliederlängen wie gemessen; die Glocke ist am Saum 0,66 m über dem Boden 0,74 m breit und 0,54 m tief; Stiefel 0,31 m."), (f"Every part is one body that reads the same in all three views and every pose: turned limbs and welly shafts, lofted bell, yoke and boots, ellipsoid head and hood; {simple_en}.", f"Jeder Teil ist ein Körper, der in allen drei Ansichten und jeder Pose gleich gelesen wird: gedrechselte Glieder und Stiefelschäfte, Glocke, Passe und Stiefel als Lofts, Kopf und Kapuze als Ellipsoide; {simple_de}."), omitted),
        decisions((f"The figure of the 1:{S} drawing in the round: the bell loft on the torso, one taper per limb bone under it, welly shafts and boot lofts, head and hood ellipsoids.", f"Die Figur der Zeichnung 1:{S} als Körper: der Glocken-Loft auf dem Oberkörper, darunter ein Kegel je Gliedknochen, Stiefelschäfte und Stiefel-Lofts, Kopf- und Kapuzenellipsoid."), (f"The bodies of the 1:{S} drawing, number for number.", f"Die Körper der Zeichnung 1:{S}, Zahl für Zahl."), ("Touching parts have different spot colours, so the unlit body separates hood, bell, legs and boots; the sleeves and mittens hang inside the bell and show when the arms swing; eyes and mouth, where drawn, are beads and a rod.", "Sich berührende Teile haben verschiedene Schmuckfarben, sodass der unbeleuchtete Körper Kapuze, Glocke, Beine und Stiefel trennt; Ärmel und Fäustlinge hängen in der Glocke und zeigen sich, wenn die Arme schwingen; Augen und Mund sind, wo gezeichnet, Perlen und ein Stab."), omitted),
        NOTES if S == 50 else None,
    )


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        build(int(scale))
