"""🩹 Retro patient with an IV pole: every number set by hand per scale (world rest metres: x ahead, y up, z left; turned parts in the frame of their bone).

At rest the pole hangs beside the right hand (z = -0.421, from y = -0.211 to 1.81); the default pose stands it on the ground ahead.
Run: python3 patient-with-iv-pole.py [50 100 200 500]
"""
import sys

from retro_a_fig import Fig, arc, decisions, taper

SLUG, FOLDER = "patient-with-iv-pole", "👤️humans/patient-with-iv-pole"
E, F, P = "elevation", "front", "plan"
NOTES = {"en": "Drawn as a mid-century hospital poster figure: a teal gown cut as a wedge over a flared skirt, bare tapered legs in mustard slippers, a cropped brown-black head, a needle-thin drip stand on a tulip foot with a cream bag and a burnt-orange pump.", "de": "Als Krankenhausplakatfigur der Jahrhundertmitte gezeichnet: petrolfarbenes Hemd als Keil über ausgestelltem Schoss, nackte konische Beine in senfgelben Pantoffeln, kurz geschorener braunschwarzer Kopf, nadeldünner Infusionsständer auf Tulpenfuss mit cremefarbenem Beutel und gebranntoranger Pumpe."}
SIDES = (("l", 1, 0), ("r", -1, 1))


def build(k):
    f = Fig(SLUG, FOLDER, k, pen={50: None, 100: None, 200: 0.1, 500: 0.07}[k])
    teal = "teal" if k == 50 else "teal-flat"
    n = {50: 4, 100: 3, 200: 2, 500: 2}[k]
    thigh = {50: taper(0.435, 0.072, 0.052, head=False), 100: taper(0.435, 0.072, 0.052, head=False), 200: [(0, 0), (0, 0.072), (0.435, 0.052), (0.435, 0)], 500: [(0, 0), (0, 0.074), (0.435, 0.054), (0.435, 0)]}[k]
    shank = {50: taper(0.39, 0.052, 0.03, n=n), 100: taper(0.39, 0.052, 0.031, n=n), 200: [(-0.035, 0), (0, 0.052), (0.425, 0.034), (0.425, 0)], 500: [(-0.035, 0), (0, 0.054), (0.425, 0.04), (0.425, 0)]}[k]
    sleeve = {50: taper(0.33, 0.058, 0.046, n=n), 100: taper(0.33, 0.058, 0.046, n=n), 200: [(-0.035, 0), (0, 0.058), (0.33, 0.046), (0.33, 0)], 500: [(-0.035, 0), (0, 0.058), (0.33, 0.046), (0.33, 0)]}[k]
    forearm = {50: taper(0.26, 0.04, 0.03, n=n), 100: taper(0.26, 0.04, 0.03, n=n), 200: [(-0.03, 0), (0, 0.04), (0.26, 0.032), (0.26, 0)], 500: [(-0.03, 0), (0, 0.044), (0.3, 0.04), (0.34, 0)]}[k]
    hand = {50: [(-0.02, 0), (-0.02, 0.02), (0.0, 0.024), (0.05, 0.032), (0.095, 0.026), (0.12, 0.0)], 100: [(-0.02, 0), (-0.02, 0.023), (0.05, 0.034), (0.095, 0.028), (0.12, 0.0)], 200: [(-0.01, 0), (0.0, 0.03), (0.07, 0.033), (0.115, 0.0)]}.get(k)
    slipper = {
        50: [(-0.058, 0.03, 0.03, 0.03, 3), (-0.02, 0.04, 0.04, 0.044, 4), (0.06, 0.04, 0.04, 0.05, 4), (0.13, 0.03, 0.03, 0.05, 4), (0.172, 0.022, 0.022, 0.047, 4)],
        100: [(-0.058, 0.032, 0.032, 0.034, 3), (0.0, 0.04, 0.04, 0.048, 4), (0.1, 0.034, 0.034, 0.05, 4), (0.172, 0.022, 0.022, 0.047, 4)],
        200: [(-0.058, 0.035, 0.035, 0.036, 3), (0.02, 0.04, 0.04, 0.05, 4), (0.15, 0.03, 0.03, 0.048, 4), (0.2345, 0.014, 0.014, 0.03, 3)],
        500: [(-0.058, 0.045, 0.045, 0.045, 4), (0.08, 0.045, 0.045, 0.05, 4), (0.2345, 0.02, 0.02, 0.03, 3)],
    }[k]
    tip = {50: [(0.168, 0.022, 0.022, 0.047, 4), (0.215, 0.018, 0.018, 0.04, 3.5), (0.2345, 0.01, 0.01, 0.022, 3)], 100: [(0.168, 0.022, 0.022, 0.047, 4), (0.2345, 0.012, 0.012, 0.026, 3)]}.get(k)
    for side, s, d in SIDES:
        zc = s * 0.089
        f.turned(f"thigh-{side}", f"thigh-{side}", thigh, "cream", "leg-skin", 1 + d, role="detail")
        f.turned(f"shank-{side}", f"shank-{side}", shank, "cream", "leg-skin", 1.1 + d, role="detail")
        f.run(f"slipper-{side}", f"foot-{side}", slipper, "mustard-flat", "felt-slipper", (1.2 + d, 2.5, 1), zc=zc)
        if tip:
            f.run(f"slipper-tip-{side}", f"toe-{side}", tip, "mustard-flat", "felt-slipper", (1.21 + d, 2.6, 1.01), zc=zc)
        f.turned(f"sleeve-{side}", f"arm-{side}", sleeve, teal, "gown-cotton", (6 if d else 0.5, 5, 5), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", forearm, "cream" if k < 500 else "teal-flat", "skin" if k < 500 else "gown-cotton", (6.1 if d else 0.51, 5.1, 5.1), role="detail")
        if hand:
            f.turned(f"hand-{side}", f"hand-{side}", hand, "cream", "skin", (6.4 if d else 0.49, 7.3, 6.3), role="detail", flat=0.5 if k < 200 else 0.6)
        if k <= 100:
            f.flat(F, f"eye-{side}", "head", arc(s * 0.03, 1.69, 0.009 if k == 50 else 0.011, 0.011 if k == 50 else 0.013, n=10 if k == 50 else 8), "brown-black", 6.2)
            f.ball(f"eye-{side}", "head", (0.104, 1.69, s * 0.03), (0.006, 0.011, 0.009) if k == 50 else (0.008, 0.014, 0.012), "brown-black", "hair")
    skirt = {
        50: [(0.6, -0.005, 0.135, 0.19, 4), (0.8, -0.005, 0.124, 0.18, 4), (1.0, -0.005, 0.106, 0.166, 4), (1.09, -0.005, 0.09, 0.134, 4)],
        100: [(0.6, -0.005, 0.135, 0.19, 4), (0.85, -0.005, 0.12, 0.178, 4), (1.09, -0.005, 0.09, 0.136, 4)],
        200: [(0.6, -0.005, 0.135, 0.19, 4), (1.09, -0.005, 0.09, 0.138, 4)],
        500: [(0.6, -0.005, 0.135, 0.19, 4), (1.09, -0.005, 0.09, 0.138, 4)],
    }[k]
    gown = {
        50: [(1.06, -0.005, 0.086, 0.12, 3.5), (1.25, -0.012, 0.106, 0.154, 3.5), (1.42, -0.018, 0.126, 0.192, 3.5), (1.48, -0.02, 0.12, 0.198, 3.5), (1.52, -0.02, 0.095, 0.18, 3.5), (1.545, -0.02, 0.05, 0.08, 3)],
        100: [(1.06, -0.005, 0.086, 0.12, 3.5), (1.42, -0.018, 0.126, 0.192, 3.5), (1.5, -0.02, 0.105, 0.195, 3.5), (1.545, -0.02, 0.05, 0.08, 3)],
        200: [(1.06, -0.005, 0.086, 0.12, 3.5), (1.44, -0.018, 0.126, 0.198, 3.5), (1.55, -0.02, 0.07, 0.14, 3.5)],
        500: [(1.06, -0.005, 0.086, 0.12, 3.5), (1.45, -0.018, 0.126, 0.2, 3.5), (1.56, -0.02, 0.06, 0.12, 3.5)],
    }[k]
    f.stack("gown-skirt", "pelvis", skirt, teal, "gown-cotton", 3)
    f.stack("gown", "torso", gown, teal, "gown-cotton", 4)
    if k <= 200:
        f.turned("neck", "neck", [(-0.01, 0), (-0.01, 0.046), (0.13, 0.04), (0.13, 0)] if k < 200 else [(-0.01, 0), (-0.01, 0.05), (0.12, 0.046), (0.12, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    if k == 50:
        f.flat(F, "neck-opening", "torso", [(-0.06, 1.542), (0.0, 1.43), (0.06, 1.542)], "cream", 4.1)
        f.plate("neck-opening", "torso", "yz", [(1.542, -0.06), (1.43, 0.0), (1.542, 0.06)], 0.07, 0.112, "cream", "skin", role="detail")
        f.flat(F, "gown-tie", "torso", [(0.1, 1.2), (0.16, 1.215), (0.165, 1.185)], "brown-black", 4.3, closed=False, pen=0.13)
    head = {50: ((0.02, 1.678, 0.0), (0.094, 0.11, 0.077), 9), 100: ((0.02, 1.678, 0.0), (0.094, 0.11, 0.077), 7), 200: ((0.02, 1.675, 0.0), (0.095, 0.114, 0.078), 5), 500: ((0.02, 1.675, 0.0), (0.097, 0.115, 0.08), 5)}[k]
    f.orb("head", "head", head[0], head[1], "cream", "skin", (5, 6, 7), role="detail", steps=head[2])
    if k <= 200:
        nose = {50: ([(0.109, 1.694), (0.138, 1.65), (0.105, 1.643)], 0.013), 100: ([(0.109, 1.696), (0.138, 1.65), (0.103, 1.64)], 0.015), 200: ([(0.107, 1.7), (0.138, 1.65), (0.1, 1.635)], 0.02)}[k]
        f.slab("nose", "head", nose[0], -nose[1], nose[1], "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
        f.flat(F, "nose", "head", [(0.0, 1.69), (0.013, 1.648), (-0.009, 1.648)], "cream", 6.15)
    crop = {50: ((-0.008, 1.722, 0.0), (0.09, 0.078, 0.082), 7), 100: ((-0.008, 1.722, 0.0), (0.09, 0.078, 0.082), 7), 200: ((-0.008, 1.722, 0.0), (0.091, 0.08, 0.083), 5), 500: ((-0.008, 1.72, 0.0), (0.092, 0.082, 0.084), 5)}[k]
    f.orb("hair", "head", crop[0], crop[1], "brown-black", "hair", (5.1, 5.9, 7.1), role="detail" if k < 500 else "body", steps=crop[2])
    if k <= 100:
        f.flat(E, "eye", "head", arc(0.092, 1.69, 0.009 if k == 50 else 0.011, 0.011 if k == 50 else 0.013, n=10 if k == 50 else 8), "brown-black", 5.2)
    if k == 50:
        f.flat(E, "mouth", "head", [(0.088, 1.618), (0.11, 1.616)], "brown-black", 5.2, closed=False, pen=0.13)
        f.flat(F, "mouth", "head", [(-0.02, 1.618), (0.02, 1.618)], "brown-black", 6.2, closed=False, pen=0.13)
        f.rod("mouth", "head", (0.104, 1.617, -0.018), (0.104, 1.617, 0.018), 0.005, 0.005, "brown-black", "skin")
    r = {50: 0.0125, 100: 0.0125, 200: 0.018, 500: 0.04}[k]
    f.turned("iv-pole", "iv-pole", [(-0.94, 0), (-0.94, r), (1.0225, r), (1.0225, 0)], "brown-black", "chromed-steel", (6.7, 5.7, 5.6))
    foot = {50: [(-1.0, 0), (-1.0, 0.245), (-0.975, 0.245), (-0.955, 0.12), (-0.92, 0.035), (-0.9, 0)], 100: [(-1.0, 0), (-1.0, 0.245), (-0.975, 0.245), (-0.93, 0.04), (-0.9, 0)], 200: [(-1.0, 0), (-1.0, 0.245), (-0.97, 0.245), (-0.9, 0)], 500: [(-1.0, 0), (-1.0, 0.245), (-0.92, 0.245), (-0.86, 0)]}[k]
    f.turned("iv-foot", "iv-pole", foot, "brown-black", "castor-polymer", (6.6, 5.6, 0.4))
    g = {50: 0.011, 100: 0.012, 200: 0.018, 500: 0.04}[k]
    f.path("iv-handle", "iv-grip", [(0.0, 0.789, -0.43, g), (0.0, 0.789, -0.19, g)], "brown-black", "chromed-steel", (6.8, 5.8, 5.7))
    pump = {50: (0.012, 0.112, 0.94, 1.12), 100: (0.012, 0.112, 0.94, 1.12), 200: (0.012, 0.115, 0.935, 1.125), 500: (0.01, 0.13, 0.92, 1.14)}[k]
    f.slab("iv-pump", "iv-pole", [(pump[0], pump[2]), (pump[1], pump[2]), (pump[1], pump[3]), (pump[0], pump[3])], -0.491, -0.351, "burnt-orange-flat", "pump-housing", (6.9, 5.9, 5.8))
    if k <= 200:
        c = {50: 0.007, 100: 0.01, 200: 0.018}[k]
        f.path("iv-crossbar", "iv-pole", [(0.0, 1.789, -0.557, c), (0.0, 1.789, -0.285, c)], "brown-black", "chromed-steel", (6.75, 5.75, 5.65))
        b = {50: 0.0175, 100: 0.0175, 200: 0.02}[k]
        f.slab("iv-bag", "iv-pole", [(-b, 1.584), (b, 1.584), (b, 1.784), (-b, 1.784)], -0.371, -0.251, "cream", "saline", (6.95, 5.95, 5.85), role="detail")
    scale = f"1:{k}"
    drawn = {
        50: decisions(
            ("Mid-century hospital figure: a teal gown as a wedge over a flared skirt, bare legs turned like table legs, mustard slippers, a cropped head, a needle drip stand on a tulip foot led by the right hand.", "Krankenhausfigur der Jahrhundertmitte: petrolfarbenes Hemd als Keil über ausgestelltem Schoss, nackte Beine wie gedrechselte Tischbeine, senfgelbe Pantoffeln, kurz geschorener Kopf, ein Nadel-Infusionsständer auf Tulpenfuss, von der rechten Hand geführt."),
            ("Stature 1.80 m, joints and limb lengths as measured; stand 2.02 m with a foot of 0.49 m, bag 0.12 by 0.20 m, pump 0.14 by 0.18 by 0.10 m as measured.", "Körperhöhe 1,80 m, Gelenke und Gliederlängen wie gemessen; Ständer 2,02 m mit Fuss von 0,49 m, Beutel 0,12 auf 0,20 m, Pumpe 0,14 auf 0,18 auf 0,10 m wie gemessen."),
            ("Gown, limbs, head, hair, slippers, pole, foot, handle, crossbar, bag and pump are one body each in all three views and every pose; the five castor legs are one turned tulip foot; the face is an eye, a nose wedge and a mouth stroke.", "Hemd, Glieder, Kopf, Haar, Pantoffeln, Stange, Fuss, Griff, Querstange, Beutel und Pumpe sind je ein Körper in allen drei Ansichten und jeder Pose; die fünf Rollenbeine sind ein gedrechselter Tulpenfuss; das Gesicht besteht aus Auge, Nasenkeil und Mundstrich."),
            ("Castors, drip line, clamp, lapels and ties of the gown; fingers, ears.", "Rollen, Infusionsschlauch, Klemme, Revers und Bänder des Hemds; Finger, Ohren."),
        ),
        100: decisions(
            ("The patient as a poster cut-out: teal gown wedge and skirt, bare cream legs, mustard slippers, the drip stand as a dark needle with a cream bag and an orange pump.", "Der Patient als Plakatschnitt: petrolfarbener Hemdkeil und Schoss, nackte cremefarbene Beine, senfgelbe Pantoffeln, der Infusionsständer als dunkle Nadel mit cremefarbenem Beutel und oranger Pumpe."),
            ("Stature 1.80 m and stand 2.02 m as measured; pole 25 mm, crossbar 20 mm so they print.", "Körperhöhe 1,80 m und Ständer 2,02 m wie gemessen; Stange 25 mm, Querstange 20 mm, damit sie drucken."),
            ("Against 1:50: gown and skirt of four and three stations, foot of five points, larger eye dots; every ink solid.", "Gegenüber 1:50: Hemd und Schoss aus vier und drei Spanten, Fuss aus fünf Punkten, grössere Augenpunkte; jede Farbe im Vollton."),
            ("Mouth, neck opening, gown tie; castors, drip line.", "Mund, Halsausschnitt, Hemdband; Rollen, Infusionsschlauch."),
        ),
        200: decisions(
            ("The patient as a stencil of 10 mm: a teal wedge on a skirt, cream legs on mustard slippers, a dark needle stand with bag and pump.", "Der Patient als Schablone von 10 mm: petrolfarbener Keil auf Schoss, cremefarbene Beine auf senfgelben Pantoffeln, dunkler Nadelständer mit Beutel und Pumpe."),
            ("Stature 1.80 m and stand as measured; pole, handle and crossbar 36 mm, bag 40 mm thick so they print.", "Körperhöhe 1,80 m und Ständer wie gemessen; Stange, Griff und Querstange 36 mm, Beutel 40 mm dick, damit sie drucken."),
            ("Against 1:100: slipper and toe are one wedge on the foot, limbs are four-point tapers, the foot of the stand a plain cone.", "Gegenüber 1:100: Pantoffel und Zehe sind ein Keil am Fuss, die Glieder sind Kegel aus vier Punkten, der Ständerfuss ein einfacher Kegel."),
            ("Eyes; everything finer.", "Augen; alles Feinere."),
        ),
        500: decisions(
            ("The patient as a pictogram of 4 mm: a teal wedge and skirt on two cream tapers, a dark needle on a disc with an orange block.", "Der Patient als Piktogramm von 4 mm: petrolfarbener Keil und Schoss auf zwei cremefarbenen Kegeln, eine dunkle Nadel auf einer Scheibe mit orangem Block."),
            ("Stature 1.80 m and stand as measured; pole and handle 80 mm, no limb thinner than 80 mm.", "Körperhöhe 1,80 m und Ständer wie gemessen; Stange und Griff 80 mm, kein Glied dünner als 80 mm."),
            ("Against 1:200: the hand is the rounded end of the sleeve, bag, crossbar, neck and nose are gone; three inks and cream, all solid.", "Gegenüber 1:200: die Hand ist das gerundete Ende des Ärmels, Beutel, Querstange, Hals und Nase sind entfallen; drei Farben und Creme, alle im Vollton."),
            ("Bag, crossbar, face, hands.", "Beutel, Querstange, Gesicht, Hände."),
        ),
    }[k]
    modelled = decisions(
        (f"The patient of {scale} in the round: gown and skirt as boxy lofts, limbs as turned tapers, head and hair as ellipsoids, the stand a turned needle on a turned tulip foot with plates for bag and pump.", f"Der Patient von {scale} als Körper: Hemd und Schoss als kantige Lofts, Glieder als gedrechselte Kegel, Kopf und Haar als Ellipsoide, der Ständer eine gedrechselte Nadel auf gedrechseltem Tulpenfuss mit Platten für Beutel und Pumpe."),
        ("Stature 1.80 m, stand 2.02 m, joints of the rig; the bodies are those of the drawing, number for number.", "Körperhöhe 1,80 m, Ständer 2,02 m, Gelenke des Rigs; die Körper sind Zahl für Zahl die der Zeichnung."),
        ("One turned foot instead of five legs with castors; handle and crossbar are round bars." if k == 50 else "Fewer stations and points than the next finer scale, the same parts as the drawing of this scale.", "Ein gedrechselter Fuss statt fünf Beinen mit Rollen; Griff und Querstange sind Rundstäbe." if k == 50 else "Weniger Spanten und Punkte als im nächstfeineren Massstab, dieselben Teile wie die Zeichnung dieses Massstabs."),
        ("Castors, drip line, clamp; fingers, ears, folds.", "Rollen, Infusionsschlauch, Klemme; Finger, Ohren, Falten."),
    )
    f.write(drawn, modelled, NOTES)


if __name__ == "__main__":
    for name in sys.argv[1:] or ["50", "100", "200", "500"]:
        build(int(name))
