"""🛍️ Retro shopper with two paper bags: every number set by hand per scale (world rest metres: x ahead, y up, z left; turned limbs in the frame of their bone).

Run: python3 person-carrying-shopping-bags.py [50 100 200 500]
"""
import sys

from retro_a_fig import Fig, arc, decisions, taper

SLUG, FOLDER = "person-carrying-shopping-bags", "👤️humans/person-carrying-shopping-bags"
E, F, P = "elevation", "front", "plan"
NOTES = {"en": "Drawn as a mid-century shopper from a department-store advertisement: a mustard A-line coat over tapered teal legs, a burnt-orange scarf, a teal pillbox hat on a brown-black bob, two cream paper bags with a baguette and a leek.", "de": "Als Einkäuferin der Jahrhundertmitte aus einer Kaufhauswerbung gezeichnet: senfgelber A-Linien-Mantel über konischen petrolfarbenen Beinen, gebranntoranger Schal, petrolfarbener Pillbox-Hut auf braunschwarzem Bob, zwei cremefarbene Papiertüten mit Baguette und Lauch."}
SIDES = (("l", 1, 0), ("r", -1, 1))


def build(k):
    f = Fig(SLUG, FOLDER, k, pen={50: None, 100: None, 200: 0.1, 500: 0.07}[k])
    teal, mustard, orange = ("teal", "mustard", "burnt-orange") if k == 50 else ("teal-flat", "mustard-flat", "burnt-orange-flat")
    n = {50: 4, 100: 3, 200: 2, 500: 2}[k]
    thigh = {50: taper(0.435, 0.076, 0.056, head=False), 100: taper(0.435, 0.076, 0.056, head=False), 200: [(0, 0), (0, 0.076), (0.435, 0.056), (0.435, 0)], 500: [(0, 0), (0, 0.078), (0.435, 0.056), (0.435, 0)]}[k]
    shank = {50: taper(0.36, 0.056, 0.034, n=n), 100: taper(0.36, 0.056, 0.035, n=n), 200: [(-0.04, 0), (0, 0.056), (0.425, 0.036), (0.425, 0)], 500: [(-0.04, 0), (0, 0.056), (0.425, 0.04), (0.425, 0)]}[k]
    sleeve = {50: taper(0.33, 0.056, 0.043, n=n), 100: taper(0.33, 0.056, 0.043, n=n), 200: [(-0.035, 0), (0, 0.056), (0.33, 0.043), (0.33, 0)], 500: [(-0.035, 0), (0, 0.056), (0.33, 0.045), (0.33, 0)]}[k]
    forearm = {50: taper(0.26, 0.043, 0.034, n=n), 100: taper(0.26, 0.043, 0.034, n=n), 200: [(-0.03, 0), (0, 0.043), (0.26, 0.034), (0.26, 0)], 500: [(-0.03, 0), (0, 0.045), (0.3, 0.04), (0.345, 0)]}[k]
    hand = {50: [(-0.02, 0), (-0.02, 0.02), (0.0, 0.025), (0.05, 0.034), (0.1, 0.028), (0.13, 0.0)], 100: [(-0.02, 0), (-0.02, 0.024), (0.05, 0.036), (0.1, 0.03), (0.13, 0.0)], 200: [(-0.01, 0), (0.0, 0.03), (0.07, 0.034), (0.12, 0.0)]}.get(k)
    shoe = {
        50: [(-0.06, 0.04, 0.04, 0.024, 3), (-0.03, 0.05, 0.05, 0.036, 4), (0.03, 0.046, 0.046, 0.042, 4), (0.1, 0.03, 0.03, 0.042, 4), (0.172, 0.018, 0.018, 0.04, 4)],
        100: [(-0.06, 0.042, 0.042, 0.03, 3), (0.0, 0.05, 0.05, 0.042, 4), (0.09, 0.034, 0.034, 0.042, 4), (0.172, 0.02, 0.02, 0.04, 4)],
        200: [(-0.06, 0.045, 0.045, 0.034, 3), (0.0, 0.05, 0.05, 0.044, 4), (0.11, 0.032, 0.032, 0.042, 4), (0.2345, 0.008, 0.008, 0.01, 2)],
        500: [(-0.06, 0.05, 0.05, 0.045, 4), (0.05, 0.05, 0.05, 0.05, 4), (0.2345, 0.012, 0.012, 0.014, 2)],
    }[k]
    tip = {50: [(0.168, 0.018, 0.018, 0.04, 4), (0.21, 0.01, 0.01, 0.02, 3), (0.2345, 0.004, 0.004, 0.005, 2)], 100: [(0.168, 0.02, 0.02, 0.04, 4), (0.2345, 0.007, 0.007, 0.01, 2)]}.get(k)
    bag = {50: [(-0.15, 0.64), (0.15, 0.64), (0.13, 0.33), (-0.13, 0.33)], 100: [(-0.15, 0.64), (0.15, 0.64), (0.13, 0.33), (-0.13, 0.33)], 200: [(-0.15, 0.645), (0.15, 0.645), (0.125, 0.33), (-0.125, 0.33)], 500: [(-0.15, 0.64), (-0.04, 0.77), (0.04, 0.77), (0.15, 0.64), (0.13, 0.33), (-0.13, 0.33)]}[k]
    strap = {50: 0.006, 100: 0.01, 200: 0.018}.get(k)
    for side, s, d in SIDES:
        zc = s * 0.089
        f.turned(f"thigh-{side}", f"thigh-{side}", thigh, teal, "wool-trouser", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", shank, teal, "wool-trouser", 1.1 + d)
        f.run(f"shoe-{side}", f"foot-{side}", shoe, "brown-black", "leather-shoe", (1.2 + d, 2.5, 1), zc=zc)
        if tip:
            f.run(f"shoe-tip-{side}", f"toe-{side}", tip, "brown-black", "leather-shoe", (1.21 + d, 2.6, 1.01), zc=zc)
        f.turned(f"sleeve-{side}", f"arm-{side}", sleeve, mustard, "wool-coat", (6 if d else 0.5, 5, 5), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", forearm, mustard, "wool-coat", (6.1 if d else 0.51, 5.1, 5.1), role="detail")
        if hand:
            f.turned(f"hand-{side}", f"hand-{side}", hand, "cream", "skin", (6.4 if d else 0.49, 7.3, 6.3), role="detail", flat=0.5 if k < 200 else 0.6)
        z0, z1 = sorted((s * 0.11, s * 0.285))
        f.slab(f"bag-{side}", f"bag-{side}", bag, z0, z1, "cream", "kraft-paper", (6.5 if d else 0.45, 5.5, 4.5), role="detail")
        if strap:
            zh = s * 0.2
            f.path(f"bag-handle-{side}", f"bag-{side}", [(-0.05, 0.64, zh, strap), (-0.03, 0.775, zh, strap), (0.03, 0.775, zh, strap), (0.05, 0.64, zh, strap)], "brown-black", "paper-twist", (6.45 if d else 0.44, 5.45, 4.6), slender=k == 50)
        if k <= 100:
            f.flat(F, f"eye-{side}", "head", arc(s * 0.031, 1.695, 0.009 if k == 50 else 0.011, 0.012 if k == 50 else 0.013, n=10 if k == 50 else 8), "brown-black", 6.2)
            f.ball(f"eye-{side}", "head", (0.104, 1.695, s * 0.031), (0.006, 0.012, 0.009) if k == 50 else (0.008, 0.015, 0.013), "brown-black", "hair")
    skirt = {
        50: [(0.556, -0.005, 0.142, 0.2, 4), (0.8, -0.005, 0.128, 0.186, 4), (1.0, -0.005, 0.108, 0.17, 4), (1.09, -0.005, 0.092, 0.136, 4)],
        100: [(0.556, -0.005, 0.142, 0.2, 4), (0.8, -0.005, 0.128, 0.186, 4), (1.09, -0.005, 0.092, 0.138, 4)],
        200: [(0.556, -0.005, 0.142, 0.2, 4), (1.09, -0.005, 0.092, 0.14, 4)],
        500: [(0.556, -0.005, 0.142, 0.2, 4), (1.09, -0.005, 0.092, 0.14, 4)],
    }[k]
    coat = {
        50: [(1.06, -0.005, 0.088, 0.124, 3.5), (1.25, -0.01, 0.11, 0.16, 3.5), (1.42, -0.014, 0.132, 0.2, 3.5), (1.47, -0.016, 0.126, 0.205, 3.5), (1.515, -0.018, 0.1, 0.19, 3.5), (1.545, -0.018, 0.05, 0.08, 3)],
        100: [(1.06, -0.005, 0.088, 0.124, 3.5), (1.42, -0.014, 0.132, 0.2, 3.5), (1.5, -0.018, 0.11, 0.2, 3.5), (1.545, -0.018, 0.05, 0.08, 3)],
        200: [(1.06, -0.005, 0.088, 0.124, 3.5), (1.44, -0.014, 0.132, 0.205, 3.5), (1.55, -0.018, 0.07, 0.14, 3.5)],
        500: [(1.06, -0.005, 0.088, 0.124, 3.5), (1.45, -0.014, 0.132, 0.205, 3.5), (1.56, -0.02, 0.06, 0.12, 3.5)],
    }[k]
    f.stack("coat-skirt", "pelvis", skirt, mustard, "wool-coat", 3)
    f.stack("coat", "torso", coat, mustard, "wool-coat", 4)
    if k <= 100:
        f.turned("neck", "neck", [(-0.01, 0), (-0.01, 0.044), (0.13, 0.04), (0.13, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    if k <= 200:
        ring = {50: [(0.0, 0.044), (0.0, 0.088), (0.035, 0.096), (0.075, 0.084), (0.09, 0.06), (0.09, 0.044)], 100: [(0.0, 0.044), (0.0, 0.09), (0.05, 0.096), (0.09, 0.07), (0.09, 0.044)], 200: [(-0.01, 0), (-0.01, 0.092), (0.06, 0.096), (0.1, 0.06), (0.1, 0)]}[k]
        f.turned("scarf", "neck", ring, "burnt-orange-flat", "wool-scarf", (4.4, 4.05, 4.6))
    if k == 50:
        f.flat(F, "scarf-end", "torso", [(0.02, 1.535), (0.075, 1.53), (0.09, 1.33), (0.035, 1.325)], "burnt-orange-flat", 4.2, role="body")
        f.plate("scarf-end", "torso", "yz", [(1.535, 0.02), (1.53, 0.075), (1.33, 0.09), (1.325, 0.035)], 0.105, 0.14, "burnt-orange-flat", "wool-scarf")
        for i, y in enumerate((1.26, 1.08, 0.9)):
            bone = "torso" if y > 1.1 else "pelvis"
            f.flat(F, f"button-{i + 1}", bone, arc(-0.03, y, 0.014, 0.014, n=10), "brown-black", 4.35)
            f.ball(f"button-{i + 1}", bone, (0.102 + 0.014 * i, y, -0.03), (0.006, 0.014, 0.014), "brown-black", "wool-coat")
    head = {50: ((0.02, 1.68, 0.0), (0.095, 0.11, 0.077), 9), 100: ((0.02, 1.68, 0.0), (0.095, 0.11, 0.077), 7), 200: ((0.02, 1.675, 0.0), (0.095, 0.114, 0.078), 5), 500: ((0.02, 1.675, 0.0), (0.097, 0.115, 0.08), 5)}[k]
    f.orb("head", "head", head[0], head[1], "cream", "skin", (5, 6, 7), role="detail", steps=head[2])
    if k <= 200:
        nose = {50: ([(0.11, 1.7), (0.14, 1.655), (0.106, 1.648)], 0.013), 100: ([(0.11, 1.702), (0.14, 1.655), (0.104, 1.645)], 0.015), 200: ([(0.108, 1.705), (0.14, 1.655), (0.1, 1.64)], 0.02)}[k]
        f.slab("nose", "head", nose[0], -nose[1], nose[1], "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
        f.flat(F, "nose", "head", [(0.0, 1.694), (0.013, 1.652), (-0.009, 1.652)], "cream", 6.15)
    bob = {50: ((-0.015, 1.7, 0.0), (0.095, 0.094, 0.086), 7), 100: ((-0.015, 1.7, 0.0), (0.095, 0.094, 0.086), 7), 200: ((-0.015, 1.705, 0.0), (0.095, 0.094, 0.087), 5), 500: ((-0.012, 1.715, 0.0), (0.094, 0.088, 0.087), 5)}[k]
    f.orb("hair", "head", bob[0], bob[1], "brown-black", "hair", (5.1, 5.9, 7.1), role="detail" if k < 500 else "body", steps=bob[2])
    if k <= 200:
        hat = {50: ((0.0, 1.776, 0.0), (0.074, 0.03, 0.07), 5), 100: ((0.0, 1.776, 0.0), (0.076, 0.03, 0.072), 5), 200: ((0.0, 1.774, 0.0), (0.08, 0.032, 0.076), 3)}[k]
        f.orb("hat", "head", hat[0], hat[1], "teal-flat", "wool-scarf", (5.3, 6.3, 7.3), steps=hat[2])
    if k <= 100:
        f.flat(E, "eye", "head", arc(0.093, 1.695, 0.009 if k == 50 else 0.011, 0.012 if k == 50 else 0.013, n=10 if k == 50 else 8), "brown-black", 5.2)
    if k == 50:
        f.flat(E, "mouth", "head", [(0.088, 1.62), (0.112, 1.626)], "brown-black", 5.2, closed=False, pen=0.13)
        f.flat(F, "mouth", "head", [(-0.022, 1.624), (0.0, 1.614), (0.022, 1.624)], "brown-black", 6.2, closed=False, pen=0.13)
        f.rod("mouth", "head", (0.105, 1.62, -0.02), (0.105, 1.62, 0.02), 0.005, 0.005, "brown-black", "skin")
    if k <= 200:
        loaf = {50: [(0.05, 0.42, 0.2, 0.028), (0.065, 0.6, 0.2, 0.031), (0.078, 0.71, 0.2, 0.028), (0.085, 0.75, 0.2, 0.014)], 100: [(0.05, 0.42, 0.2, 0.03), (0.07, 0.66, 0.2, 0.032), (0.085, 0.75, 0.2, 0.016)], 200: [(0.05, 0.42, 0.2, 0.034), (0.085, 0.75, 0.2, 0.03)]}[k]
        f.path("baguette", "bag-l", loaf, "mustard-flat", "bread-crust", (0.46, 5.6, 4.7))
    if k <= 100:
        leek = {50: [(-0.04, 0.42, -0.2, 0.016), (-0.055, 0.62, -0.2, 0.018), (-0.075, 0.7, -0.2, 0.03), (-0.095, 0.765, -0.2, 0.036)], 100: [(-0.04, 0.42, -0.2, 0.018), (-0.06, 0.64, -0.2, 0.02), (-0.095, 0.765, -0.2, 0.036)]}[k]
        f.path("leek", "bag-r", leek, "teal-flat", "leek", (6.6, 5.6, 4.7))
    scale = f"1:{k}"
    drawn = {
        50: decisions(
            ("Mid-century shopper: a mustard A-line coat as an inverted wedge over a flared skirt, tapered teal legs on pointed pumps, a pebble head under a bob and a pillbox hat, a cream paper bag in each hand.", "Einkäuferin der Jahrhundertmitte: senfgelber A-Linien-Mantel als umgekehrter Keil über ausgestelltem Schoss, konische petrolfarbene Beine auf spitzen Pumps, Kieselkopf unter Bob und Pillbox-Hut, in jeder Hand eine cremefarbene Papiertüte."),
            ("Stature 1.80 m, joints, limb lengths and the bags (0.30 by 0.18 by 0.31 m) as measured; shoulders 0.41 m, waist 0.25 m, hem 0.40 m at the knee; limbs taper by a third from joint to joint.", "Körperhöhe 1,80 m, Gelenke, Gliederlängen und die Tüten (0,30 auf 0,18 auf 0,31 m) wie gemessen; Schultern 0,41 m, Taille 0,25 m, Saum 0,40 m am Knie; die Glieder verjüngen sich von Gelenk zu Gelenk um ein Drittel."),
            ("Coat, limbs, head, hair, hat, shoes, bags, handles, baguette and leek are one body each that reads the same in all three views and every pose; the hand is one mitten; the face is an eye, a nose wedge and a mouth stroke; scarf end and buttons are cut-outs of the front view.", "Mantel, Glieder, Kopf, Haar, Hut, Schuhe, Tüten, Henkel, Baguette und Lauch sind je ein Körper, der in allen drei Ansichten und jeder Pose gleich gelesen wird; die Hand ist ein Fäustling; das Gesicht besteht aus Auge, Nasenkeil und Mundstrich; Schalende und Knöpfe sind Ausschnitte der Vorderansicht."),
            ("Fingers, ears, pockets, lapels, cuffs, bag rims and folds, leek leaves.", "Finger, Ohren, Taschen, Revers, Manschetten, Tütenränder und Falten, Lauchblätter."),
        ),
        100: decisions(
            ("The shopper as a poster cut-out: mustard coat wedge and skirt, teal legs, pillbox on a bob, two cream bags with baguette and leek.", "Die Einkäuferin als Plakatschnitt: senfgelber Mantelkeil und Schoss, petrolfarbene Beine, Pillbox auf Bob, zwei cremefarbene Tüten mit Baguette und Lauch."),
            ("Stature 1.80 m, joints, limb lengths and bags as measured; bag handles drawn 20 mm thick so they print at 0.2 mm.", "Körperhöhe 1,80 m, Gelenke, Gliederlängen und Tüten wie gemessen; Tütenhenkel 20 mm dick gezeichnet, damit sie mit 0,2 mm drucken."),
            ("Against 1:50: coat and skirt of four and three stations, limbs with three-point ball ends, larger eye dots; every ink solid, no part is 3 mm deep on paper.", "Gegenüber 1:50: Mantel und Schoss aus vier und drei Spanten, Glieder mit Kugelenden aus drei Punkten, grössere Augenpunkte; jede Farbe im Vollton, kein Teil ist auf dem Papier 3 mm tief."),
            ("Mouth, buttons, scarf end; fingers, ears, pockets, lapels.", "Mund, Knöpfe, Schalende; Finger, Ohren, Taschen, Revers."),
        ),
        200: decisions(
            ("The shopper as a stencil of 9 mm: a mustard wedge on a skirt, teal legs, a dark bob under a teal hat, two cream bags, the baguette as the one accent.", "Die Einkäuferin als Schablone von 9 mm: senfgelber Keil auf Schoss, petrolfarbene Beine, dunkler Bob unter petrolfarbenem Hut, zwei cremefarbene Tüten, das Baguette als einziger Akzent."),
            ("Stature 1.80 m, joints, limb lengths and bags as measured; handles 36 mm, baguette 60 to 68 mm, nose wedge 40 mm thick so they print.", "Körperhöhe 1,80 m, Gelenke, Gliederlängen und Tüten wie gemessen; Henkel 36 mm, Baguette 60 bis 68 mm, Nasenkeil 40 mm dick, damit sie drucken."),
            ("Against 1:100: shoe and toe are one wedge on the foot, the neck is gone under the scarf, limbs are four-point tapers, coat and skirt of three and two stations.", "Gegenüber 1:100: Schuh und Zehe sind ein Keil am Fuss, der Hals ist unter dem Schal verschwunden, die Glieder sind Kegel aus vier Punkten, Mantel und Schoss aus drei und zwei Spanten."),
            ("Eyes, leek, neck; everything finer.", "Augen, Lauch, Hals; alles Feinere."),
        ),
        500: decisions(
            ("The shopper as a pictogram of 3.6 mm: a mustard wedge and skirt on two teal tapers, a cream dot under a dark cap, a cream bag at each side.", "Die Einkäuferin als Piktogramm von 3,6 mm: senfgelber Keil und Schoss auf zwei petrolfarbenen Kegeln, ein cremefarbener Punkt unter dunkler Kappe, an jeder Seite eine cremefarbene Tüte."),
            ("Stature 1.80 m, joints and limb lengths as measured; no limb thinner than 80 mm; each bag is drawn with a gathered top that reaches the hand.", "Körperhöhe 1,80 m, Gelenke und Gliederlängen wie gemessen; kein Glied dünner als 80 mm; jede Tüte ist mit gerafftem Oberteil gezeichnet, das bis zur Hand reicht."),
            ("Against 1:200: the hand is the rounded end of the forearm, handles are the gathered top of the bag, hat, scarf, nose and baguette are gone; three inks and cream, all solid.", "Gegenüber 1:200: die Hand ist das gerundete Ende des Unterarms, die Henkel sind das geraffte Oberteil der Tüte, Hut, Schal, Nase und Baguette sind entfallen; drei Farben und Creme, alle im Vollton."),
            ("Hat, scarf, face, baguette, handles.", "Hut, Schal, Gesicht, Baguette, Henkel."),
        ),
    }[k]
    modelled = decisions(
        (f"The shopper of {scale} in the round: every part of the drawing is the same body, coat and skirt as boxy lofts, limbs as turned tapers, head, hair and hat as ellipsoids, bags as plates swept across the hand.", f"Die Einkäuferin von {scale} als Körper: jedes Teil der Zeichnung ist derselbe Körper, Mantel und Schoss als kantige Lofts, Glieder als gedrechselte Kegel, Kopf, Haar und Hut als Ellipsoide, Tüten als quer zur Hand gezogene Platten."),
        ("Stature 1.80 m, joints and limb lengths of the rig; the bodies are those of the drawing, number for number.", "Körperhöhe 1,80 m, Gelenke und Gliederlängen des Rigs; die Körper sind Zahl für Zahl die der Zeichnung."),
        ("The bags are tapered boxes on their own bones, handles and bread are round bars, face marks are beads and a rod." if k == 50 else "Fewer stations and points than the next finer scale, the same parts as the drawing of this scale.", "Die Tüten sind verjüngte Kästen an ihren eigenen Knochen, Henkel und Brot sind Rundstäbe, Gesichtszeichen sind Perlen und ein Stab." if k == 50 else "Weniger Spanten und Punkte als im nächstfeineren Massstab, dieselben Teile wie die Zeichnung dieses Massstabs."),
        ("Print effects and the flat cut-outs of the front view that have no depth; fingers, ears, folds.", "Druckeffekte und die flachen Ausschnitte der Vorderansicht ohne Tiefe; Finger, Ohren, Falten."),
    )
    f.write(drawn, modelled, NOTES)


if __name__ == "__main__":
    for name in sys.argv[1:] or ["50", "100", "200", "500"]:
        build(int(name))
