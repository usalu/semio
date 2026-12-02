"""🧱 Retro leaning person: every number set by hand per scale (world rest metres: x ahead, y up from the hip joints, z left; soles at y -0.919).

Run: python3 leaning-person.py [50 100 200 500]
"""
import sys

from retro_c_kit import Fig, arc, bez, decisions, taper

SLUG, FOLDER = "leaning-person", "👤️humans/leaning-person"
E, F, P = "elevation", "front", "plan"
NOTES = {"en": "Drawn as a mid-century street-corner figure: a boxy burnt-orange hoodie with a hood hump, tapered teal jeans on dark sneakers, cream mitten hands, a pebble head under a mustard beanie with a teal cuff, a dark phone, and a cream wall slab with two courses to lean on.", "de": "Als Strasseneckenfigur der Jahrhundertmitte gezeichnet: kantiger gebranntoranger Kapuzenpulli mit Kapuzenbuckel, konische petrolfarbene Jeans auf dunklen Turnschuhen, cremefarbene Fäustlinge, Kieselkopf unter senfgelber Mütze mit petrolfarbenem Bund, dunkles Telefon und eine cremefarbene Wandscheibe mit zwei Lagerfugen zum Anlehnen."}
N = {50: 4, 100: 3, 200: 2, 500: 2}
LEG = {50: (0.082, 0.06, 0.042), 100: (0.082, 0.06, 0.042), 200: (0.082, 0.06, 0.043), 500: (0.084, 0.064, 0.046)}
ARM = {50: (0.056, 0.046, 0.038), 100: (0.056, 0.046, 0.038), 200: (0.056, 0.046, 0.039), 500: (0.056, 0.047, 0.042)}


def build(S):
    f = Fig(SLUG, FOLDER, S)
    n, fine = N[S], S <= 100
    teal = "teal" if S == 50 else "teal-flat"
    orange = "burnt-orange" if fine else "burnt-orange-flat"
    limb_orange = "burnt-orange" if S == 50 else "burnt-orange-flat"
    r0, r1, r2 = LEG[S]
    a0, a1, a2 = ARM[S]
    f.slab("wall", "wall", [(-0.38, 0.0), (0.0, 0.0), (0.0, 1.9), (-0.38, 1.9)], -0.6, 0.6, "cream", "masonry", 0.1, role="ground", world=False)
    if fine:
        for i, y in enumerate((0.6, 1.2)):
            f.flat(E, f"wall-course-{i + 1}", "wall", [(-0.38, y), (0.0, y)], "brown-black", 0.2, role="ground", closed=False, world=False, pen=0.13)
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.09
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.42, r0, r1, n=n), teal, "cotton-clothing", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.41, r1, r2, n=n), teal, "cotton-clothing", 1.1 + d)
        shoe = {50: [(-0.07, -0.875, 0.044, 0.03, 3), (-0.045, -0.87, 0.049, 0.04, 4), (0.0, -0.868, 0.05, 0.047, 4), (0.07, -0.88, 0.039, 0.048, 4), (0.132, -0.893, 0.026, 0.047, 4)], 100: [(-0.07, -0.873, 0.046, 0.034, 3), (0.0, -0.868, 0.05, 0.047, 4), (0.132, -0.893, 0.026, 0.047, 4)], 200: [(-0.07, -0.872, 0.047, 0.04, 3), (0.132, -0.889, 0.03, 0.047, 4)], 500: [(-0.07, -0.872, 0.047, 0.044, 3), (0.132, -0.883, 0.036, 0.047, 3)]}[S]
        tip = {50: [(0.127, -0.893, 0.026, 0.047, 4), (0.185, -0.9, 0.019, 0.036, 3), (0.218, -0.908, 0.011, 0.014, 2)], 100: [(0.127, -0.893, 0.026, 0.047, 4), (0.218, -0.906, 0.013, 0.018, 2)], 200: [(0.127, -0.889, 0.03, 0.047, 4), (0.218, -0.903, 0.016, 0.024, 2)], 500: [(0.127, -0.883, 0.036, 0.047, 3), (0.218, -0.889, 0.03, 0.04, 3)]}[S]
        f.run(f"shoe-{side}", f"foot-{side}", shoe, "brown-black", "leather-shoe", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"shoe-tip-{side}", f"toe-{side}", tip, "brown-black", "leather-shoe", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"sleeve-{side}", f"upper-arm-{side}", taper(0.318, a0, a1, n=n), limb_orange, "cotton-clothing", (0.5 if s > 0 else 6, 5, 5), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.252, a1, a2, n=n), limb_orange, "cotton-clothing", (0.51 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        hand = {50: [(-0.02, 0), (-0.02, 0.02), (0.0, 0.024), (0.05, 0.032), (0.11, 0.026), (0.15, 0.0)], 100: [(-0.02, 0), (-0.02, 0.023), (0.05, 0.034), (0.11, 0.028), (0.15, 0.0)], 200: [(-0.02, 0), (-0.02, 0.032), (0.09, 0.034), (0.15, 0.0)], 500: [(-0.02, 0), (-0.02, 0.04), (0.09, 0.04), (0.15, 0.0)]}[S]
        f.turned(f"hand-{side}", f"hand-{side}", hand, "cream", "skin", (0.49 if s > 0 else 6.2, 5.2, 5.2), role="detail", flat={50: 0.5, 100: 0.55, 200: 0.7, 500: None}[S])
        if fine:
            e = 0.009 if S == 50 else 0.011
            f.flat(F, f"eye-{side}", "head", arc(s * 0.03, 0.69, e, e + 0.003, n=10 if S == 50 else 8), "brown-black", 6.2)
            f.ball(f"eye-{side}", "head", (0.092, 0.69, s * 0.03), (0.006, e + 0.003, e), "brown-black", "hair")
        if S == 50:
            f.flat(F, f"drawstring-{side}", "torso", [(s * 0.025, 0.56), (s * 0.03, 0.42)], "cream", 4.3, closed=False, pen=0.13)
    hips = [(-0.11, 0.0, 0.105, 0.165, 4), (0.0, 0.0, 0.108, 0.165, 4), (0.09, 0.0, 0.1, 0.15, 4)]
    f.stack("jeans-seat", "pelvis", hips if fine else [hips[0], hips[2]], teal, "cotton-clothing", 3)
    waist = [(-0.085, 0.005, 0.115, 0.17, 3.5), (0.1, 0.005, 0.115, 0.168, 3.5), (0.28, 0.0, 0.118, 0.172, 3.5)]
    f.stack("hoodie-waist", "lumbar", waist if fine else [waist[0], waist[2]], orange, "cotton-clothing", 3.9)
    top = {50: [(0.25, 0.0, 0.116, 0.17, 3.5), (0.42, 0.0, 0.128, 0.192, 3.5), (0.5, 0.0, 0.124, 0.196, 3.5), (0.555, 0.0, 0.095, 0.17, 3.5), (0.59, 0.0, 0.05, 0.08, 3)], 100: [(0.25, 0.0, 0.116, 0.17, 3.5), (0.48, 0.0, 0.126, 0.196, 3.5), (0.59, 0.0, 0.055, 0.09, 3)], 200: [(0.25, 0.0, 0.116, 0.17, 3.5), (0.48, 0.0, 0.126, 0.196, 3.5), (0.59, 0.0, 0.055, 0.09, 3)], 500: [(0.25, 0.0, 0.116, 0.17, 3.5), (0.48, 0.0, 0.126, 0.196, 3.5), (0.61, 0.0, 0.06, 0.09, 3)]}[S]
    f.stack("hoodie", "torso", top, orange, "cotton-clothing", 4)
    if S < 500:
        f.orb("hood", "torso", (-0.062, 0.588, 0.0), (0.06, 0.06, 0.095), "burnt-orange-flat", "cotton-clothing", (4.05, 3.4, 4.6), steps=5 if fine else 3)
        f.turned("neck", "neck", [(-0.02, 0), (-0.02, 0.042 if fine else 0.046), (0.12, 0.04 if fine else 0.044), (0.12, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
        ph = {50: 0.008, 100: 0.01, 200: 0.018}[S]
        f.slab("phone", "hand-r", [(-0.035, -0.185), (0.1, -0.185), (0.1, -0.105), (-0.035, -0.105)], -0.158 - ph, -0.158 + ph, "brown-black", "phone-glass", (6.3, 5.3, 5.3))
    f.orb("head", "head", (0.0, 0.71 if S < 500 else 0.702, 0.0), (0.098, 0.108 if S < 500 else 0.116, 0.078), "cream", "skin", (5, 6, 7), role="detail", steps={50: 9, 100: 7, 200: 5, 500: 5}[S])
    beanie = {50: [(0.715, 0.0, 0.105, 0.088, 2.5), (0.76, 0.0, 0.104, 0.087, 2.5), (0.81, -0.005, 0.07, 0.06, 2), (0.834, -0.005, 0.025, 0.022, 2)], 100: [(0.715, 0.0, 0.105, 0.088, 2.5), (0.76, 0.0, 0.104, 0.087, 2.5), (0.834, -0.005, 0.035, 0.03, 2)], 200: [(0.71, 0.0, 0.105, 0.088, 2.5), (0.765, 0.0, 0.103, 0.086, 2.5), (0.83, -0.005, 0.04, 0.034, 2)], 500: [(0.705, 0.0, 0.105, 0.088, 2.5), (0.765, 0.0, 0.103, 0.086, 2.5), (0.828, -0.005, 0.05, 0.042, 2)]}[S]
    f.stack("beanie", "head", beanie, "mustard" if S == 50 else "mustard-flat", "wool-hat", (5.3, 6.3, 7.3))
    if fine:
        f.orb("hair", "head", (-0.03, 0.705, 0.0), (0.075, 0.05, 0.08), "brown-black", "hair", (5.1, 5.9, 6.9), role="detail", steps=5)
        f.stack("beanie-cuff", "head", [(0.708, 0.0, 0.108, 0.091, 2.5), (0.74, 0.0, 0.108, 0.091, 2.5)], "teal-flat", "wool-hat", (5.32, 6.32, 7.2))
        nose = [(0.094, 0.7), (0.126, 0.66), (0.092, 0.65)] if S == 50 else [(0.092, 0.703), (0.128, 0.66), (0.09, 0.648)]
        f.slab("nose", "head", nose, -0.012 if S == 50 else -0.015, 0.012 if S == 50 else 0.015, "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
        f.flat(E, "eye", "head", arc(0.082, 0.69, 0.009 if S == 50 else 0.011, 0.012 if S == 50 else 0.013, n=10 if S == 50 else 8), "brown-black", 5.2)
    if S == 50:
        f.flat(F, "nose", "head", [(0.0, 0.69), (0.012, 0.65), (-0.008, 0.65)], "cream", 6.15)
        f.flat(E, "mouth", "head", [(0.07, 0.625), (0.096, 0.63)], "brown-black", 5.2, closed=False, pen=0.13)
        f.flat(F, "mouth", "head", bez((-0.022, 0.627), (-0.01, 0.615), (0.01, 0.615), (0.022, 0.627), 5, last=True), "brown-black", 6.2, closed=False, pen=0.13)
        f.rod("mouth", "head", (0.088, 0.625, -0.018), (0.088, 0.625, 0.018), 0.005, 0.005, "brown-black", "skin")
        f.flat(F, "pocket", "lumbar", bez((-0.1, 0.1), (-0.08, 0.2), (0.08, 0.2), (0.1, 0.1), 6, last=True), "brown-black", 3.95, closed=False, pen=0.13)
    texts = {
        50: (("Mid-century street-corner figure: a boxy hoodie with a hood hump, limbs turned like table legs, sneakers, a beanie on a pebble head, a phone, a plain wall slab.", "Strasseneckenfigur der Jahrhundertmitte: kantiger Kapuzenpulli mit Kapuzenbuckel, Glieder wie gedrechselte Tischbeine, Turnschuhe, Mütze auf Kieselkopf, ein Telefon, eine schlichte Wandscheibe."), ("Fingers, ears, cuffs, seams, laces, the phone screen and all but two wall courses.", "Finger, Ohren, Bündchen, Nähte, Schnürsenkel, der Telefonbildschirm und alle bis auf zwei Lagerfugen."), "the face is an eye, a nose wedge and a mouth stroke; pocket and drawstrings are strokes of the front view; the wall is one ground slab with two course strokes in the side view", "das Gesicht besteht aus Auge, Nasenkeil und Mundstrich; Tasche und Kordeln sind Striche der Vorderansicht; die Wand ist eine Bodenscheibe mit zwei Fugenstrichen in der Seitenansicht"),
        100: (("The street-corner figure at half size: boxy hoodie with hood, turned limbs, sneakers, beanie with cuff, phone, wall slab.", "Die Strasseneckenfigur in halber Grösse: kantiger Kapuzenpulli mit Kapuze, gedrechselte Glieder, Turnschuhe, Mütze mit Bund, Telefon, Wandscheibe."), ("Mouth, pocket, drawstrings and the front nose.", "Mund, Tasche, Kordeln und die Nase der Vorderansicht."), "against 1:50 mouth, pocket and drawstrings are dropped; limbs, jeans and beanie are printed solid; the phone is 20 mm thick", "gegenüber 1:50 entfallen Mund, Tasche und Kordeln; Glieder, Jeans und Mütze sind im Vollton gedruckt; das Telefon ist 20 mm dick"),
        200: (("Stencil figure 9 mm tall: orange box with hood, teal legs, dark shoes, cream head under the mustard beanie, the phone, the wall.", "Schablonenfigur von 9 mm Höhe: oranger Kasten mit Kapuze, petrolfarbene Beine, dunkle Schuhe, cremefarbener Kopf unter senfgelber Mütze, das Telefon, die Wand."), ("Eyes, nose, hair, beanie cuff and wall courses.", "Augen, Nase, Haare, Mützenbund und Lagerfugen."), "against 1:100 the hair is merged into the head, the cuff into the beanie, the courses into the wall; the phone is 36 mm thick; every ink is solid", "gegenüber 1:100 sind die Haare in den Kopf, der Bund in die Mütze, die Fugen in die Wand eingerechnet; das Telefon ist 36 mm dick; alle Farben im Vollton"),
        500: (("Pictogram 3.5 mm tall: orange box on teal legs, cream head with a mustard cap, against the wall slab.", "Piktogramm von 3,5 mm Höhe: oranger Kasten auf petrolfarbenen Beinen, cremefarbener Kopf mit senfgelber Kappe, an der Wandscheibe."), ("Hood, neck and phone.", "Kapuze, Hals und Telefon."), "against 1:200 the hood is merged into the hoodie, the neck into head and hoodie, the phone into the hand; limbs are at least 80 mm thick", "gegenüber 1:200 ist die Kapuze in den Pulli, der Hals in Kopf und Pulli, das Telefon in die Hand eingerechnet; die Glieder sind mindestens 80 mm dick"),
    }[S]
    essence, omitted, simple_en, simple_de = texts
    f.write(
        decisions(essence, ("Stature 1.74 m with beanie, joints and limb lengths as measured; shoulders 0.39 m, waist 0.34 m; wall 0.38 m thick, 1.2 m wide, 1.9 m high.", "Körperhöhe mit Mütze 1,74 m, Gelenke und Gliederlängen wie gemessen; Schultern 0,39 m, Taille 0,34 m; Wand 0,38 m dick, 1,2 m breit, 1,9 m hoch."), (f"Every part is one body that reads the same in all three views and every pose: turned limbs, boxy lofts on pelvis, lumbar and torso, a lofted beanie, lofted shoes on foot and toe; {simple_en}.", f"Jeder Teil ist ein Körper, der in allen drei Ansichten und jeder Pose gleich gelesen wird: gedrechselte Glieder, kantige Lofts auf Becken, Lende und Oberkörper, die Mütze als Loft, Schuhe als Lofts auf Fuss und Zehe; {simple_de}."), omitted),
        decisions((f"The figure of the 1:{S} drawing in the round: seat, waist and hoodie lofts, one taper per limb bone, mitten hands, shoe and toe lofts, head ellipsoid, beanie dome, the wall as a ground plate.", f"Die Figur der Zeichnung 1:{S} als Körper: Gesäss-, Taillen- und Pulli-Loft, ein Kegel je Gliedknochen, Fäustlinge, Schuh- und Zehen-Loft, Kopfellipsoid, Mützenkuppel, die Wand als Bodenplatte."), (f"The bodies of the 1:{S} drawing, number for number.", f"Die Körper der Zeichnung 1:{S}, Zahl für Zahl."), ("Eyes and mouth, where the scale draws them, are beads and a rod; the hood is an ellipsoid; the phone a plate.", "Augen und Mund sind, wo der Massstab sie zeichnet, Perlen und ein Stab; die Kapuze ist ein Ellipsoid; das Telefon eine Platte."), omitted),
        NOTES if S == 50 else None,
    )


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        build(int(scale))
