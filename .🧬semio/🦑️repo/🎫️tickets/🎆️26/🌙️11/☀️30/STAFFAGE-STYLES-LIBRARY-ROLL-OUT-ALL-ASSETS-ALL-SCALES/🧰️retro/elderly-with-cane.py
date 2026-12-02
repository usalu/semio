"""🦯 Retro elderly person with cane: every number set by hand per scale (world rest metres: x ahead, y up, z left).

Run: python3 elderly-with-cane.py [50 100 200 500]
"""
import sys

from retro_c_kit import Fig, arc, bez, decisions, taper, turn

SLUG, FOLDER = "elderly-with-cane", "👤️humans/elderly-with-cane"
E, F, P = "elevation", "front", "plan"
NOTES = {"en": "Drawn as a mid-century street vignette: a stooped mustard tweed jacket in two wedges, tapered teal legs on pointed shoes, a pebble head with white hair under a burnt-orange flat cap, a brown-black cane with a boomerang handle.", "de": "Als Strassenvignette der Jahrhundertmitte gezeichnet: gebeugte senfgelbe Tweedjacke in zwei Keilen, konische petrolfarbene Beine auf spitzen Schuhen, Kieselkopf mit weissem Haar unter gebranntoranger Schiebermütze, braunschwarzer Stock mit Bumeranggriff."}
N = {50: 4, 100: 3, 200: 2, 500: 2}
STEPS = {50: 9, 100: 7, 200: 5, 500: 5}
LEG = {50: (0.08, 0.056, 0.037), 100: (0.08, 0.056, 0.038), 200: (0.08, 0.058, 0.04), 500: (0.082, 0.062, 0.044)}
ARM = {50: (0.052, 0.04, 0.031), 100: (0.052, 0.041, 0.033), 200: (0.052, 0.042, 0.036), 500: (0.054, 0.045, 0.04)}
CANE = {50: (0.016, 0.011), 100: (0.016, 0.012), 200: (0.02, 0.018), 500: (0.04, 0.04)}


def build(S):
    f = Fig(SLUG, FOLDER, S)
    n, fine, flat = N[S], S <= 100, S >= 200
    teal, mustard = ("teal-flat", "mustard-flat") if S >= 100 else ("teal", "mustard")
    body_mustard = "mustard-flat" if flat else "mustard"
    r0, r1, r2 = LEG[S]
    a0, a1, a2 = ARM[S]
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.09
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.405, r0, r1, n=n), teal, "wool-trouser", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.33 if fine else 0.395, r1, r2, n=n), teal, "wool-trouser", 1.1 + d)
        if fine:
            f.turned(f"sock-{side}", f"shank-{side}", [(0.32, 0), (0.32, 0.028 if S == 50 else 0.03), (0.395, 0.028 if S == 50 else 0.03), (0.395, 0)], "cream", "wool-sock", 1.05 + d, role="detail")
        shoe = {50: [(-0.07, 0.03, 0.04, 0.026, 3), (-0.05, 0.036, 0.046, 0.036, 4), (0.0, 0.037, 0.047, 0.044, 4), (0.05, 0.03, 0.04, 0.044, 4), (0.11, 0.018, 0.028, 0.043, 4), (0.16, 0.01, 0.02, 0.042, 4)], 100: [(-0.07, 0.032, 0.042, 0.03, 3), (0.0, 0.037, 0.047, 0.044, 4), (0.08, 0.025, 0.035, 0.044, 4), (0.16, 0.012, 0.022, 0.042, 4)], 200: [(-0.07, 0.034, 0.044, 0.036, 3), (0.16, 0.016, 0.026, 0.043, 4)], 500: [(-0.07, 0.034, 0.044, 0.04, 3), (0.16, 0.026, 0.036, 0.043, 3)]}[S]
        tip = {50: [(0.156, 0.01, 0.02, 0.042, 4), (0.2, 0.002, 0.012, 0.022, 3), (0.222, -0.005, 0.005, 0.006, 2)], 100: [(0.156, 0.012, 0.022, 0.042, 4), (0.222, -0.002, 0.008, 0.012, 2)], 200: [(0.156, 0.016, 0.026, 0.043, 4), (0.222, 0.004, 0.014, 0.02, 2)], 500: [(0.156, 0.026, 0.036, 0.043, 3), (0.222, 0.02, 0.03, 0.04, 3)]}[S]
        f.run(f"shoe-{side}", f"foot-{side}", shoe, "brown-black", "leather-shoe", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"shoe-tip-{side}", f"toe-{side}", tip, "brown-black", "leather-shoe", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"sleeve-{side}", f"arm-{side}", taper(0.307, a0, a1, n=n), mustard, "tweed", (0.5 if s > 0 else 6, 5, 5), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.242, a1, a2, n=n), mustard, "tweed", (0.51 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        hand = {50: [(-0.02, 0), (-0.02, 0.019), (0.0, 0.023), (0.05, 0.032), (0.11, 0.026), (0.15, 0.0)], 100: [(-0.02, 0), (-0.02, 0.022), (0.05, 0.034), (0.11, 0.028), (0.15, 0.0)], 200: [(-0.02, 0), (-0.02, 0.03), (0.09, 0.034), (0.15, 0.0)], 500: [(-0.02, 0), (-0.02, 0.04), (0.09, 0.04), (0.15, 0.0)]}[S]
        hand = hand if s > 0 else [(-0.02, hand[0][1])] + [(x * 0.7, r) for x, r in hand[1:]]
        f.turned(f"hand-{side}", f"hand-{side}", hand, "cream", "skin", (0.49 if s > 0 else 6.2, 5.2, 5.2), role="detail", flat={50: 0.5, 100: 0.55, 200: 0.7, 500: None}[S])
        if fine:
            e = 0.009 if S == 50 else 0.011
            f.flat(F, f"eye-{side}", "head", arc(s * 0.03, 1.5, e, e + 0.003, n=10 if S == 50 else 8), "brown-black", 6.2)
            f.ball(f"eye-{side}", "head", (0.222, 1.5, s * 0.03), (0.006, e + 0.003, e), "brown-black", "hair")
    f.stack("hips", "pelvis", [(0.77, 0.0, 0.105, 0.165, 4), (0.9, 0.0, 0.108, 0.168, 4), (0.99, -0.01, 0.1, 0.15, 4)][:: 1 if fine else 2], teal, "wool-trouser", 3)
    f.limb("jacket-skirt", "torso", [(-0.19, -0.035, 0.098, 0.165, 3.5), (0.0, -0.015, 0.104, 0.165, 3.5), (0.17, 0.0, 0.112, 0.17, 3.5)][:: 1 if fine else 2], body_mustard, "tweed", 3.9)
    chest = {50: [(-0.03, 0, 0.11, 0.168, 3.5), (0.14, -0.005, 0.125, 0.19, 3.5), (0.22, -0.008, 0.115, 0.192, 3.5), (0.265, -0.01, 0.085, 0.165, 3.5), (0.295, -0.01, 0.045, 0.075, 3)], 100: [(-0.03, 0, 0.11, 0.168, 3.5), (0.2, -0.007, 0.12, 0.192, 3.5), (0.295, -0.01, 0.05, 0.085, 3)], 200: [(-0.03, 0, 0.11, 0.168, 3.5), (0.2, -0.007, 0.12, 0.192, 3.5), (0.295, -0.01, 0.05, 0.085, 3)], 500: [(-0.03, 0, 0.11, 0.168, 3.5), (0.2, -0.007, 0.12, 0.192, 3.5), (0.32, -0.01, 0.06, 0.09, 3)]}[S]
    f.limb("jacket", "chest", chest, body_mustard, "tweed", 4)
    if S < 500:
        f.turned("neck", "neck", [(-0.02, 0), (-0.02, 0.04 if fine else 0.044), (0.11, 0.038 if fine else 0.042), (0.11, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    f.orb("head", "head", (0.14, 1.49 if S < 500 else 1.484, 0.0), (0.095, 0.11 if S < 500 else 0.116, 0.076), "cream", "skin", (5, 6, 7), role="detail", rotation=turn("z", -6), steps=STEPS[S])
    if fine:
        f.orb("hair", "head", (0.105, 1.49, 0.0), (0.07, 0.07, 0.079), "cream", "hair", (5.1, 5.9, 6.95), role="detail", steps=5)
        nose = [(0.228, 1.51), (0.262, 1.468), (0.225, 1.458)] if S == 50 else [(0.226, 1.513), (0.264, 1.468), (0.223, 1.455)]
        f.slab("nose", "head", nose, -0.012 if S == 50 else -0.015, 0.012 if S == 50 else 0.015, "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
        f.flat(E, "eye", "head", arc(0.212, 1.5, 0.009 if S == 50 else 0.011, 0.012 if S == 50 else 0.013, n=10 if S == 50 else 8), "brown-black", 5.2)
    cap = {50: [(0.075, -0.01, 0.105, 0.088, 2.5), (0.105, -0.012, 0.108, 0.09, 2.5), (0.135, -0.005, 0.085, 0.075, 2), (0.15, 0.0, 0.04, 0.035, 2)], 100: [(0.075, -0.01, 0.105, 0.088, 2.5), (0.105, -0.012, 0.108, 0.09, 2.5), (0.15, 0.0, 0.05, 0.045, 2)], 200: [(0.07, -0.01, 0.105, 0.088, 2.5), (0.11, -0.012, 0.106, 0.089, 2.5), (0.15, 0.0, 0.05, 0.045, 2)], 500: [(0.06, -0.01, 0.105, 0.088, 2.5), (0.11, -0.012, 0.106, 0.089, 2.5), (0.155, 0.0, 0.06, 0.05, 2)]}[S]
    f.limb("cap", "head", cap, "burnt-orange-flat" if S >= 100 else "burnt-orange", "cap-tweed", (5.3, 6.3, 7.3))
    if True:
        peak = {500: [(0.22, 1.57), (0.3, 1.55), (0.3, 1.49), (0.22, 1.5)], 50: [(0.225, 1.555), (0.305, 1.535), (0.3, 1.52), (0.225, 1.53)], 100: [(0.225, 1.558), (0.305, 1.54), (0.3, 1.51), (0.225, 1.528)], 200: [(0.22, 1.565), (0.305, 1.545), (0.3, 1.495), (0.22, 1.515)]}[S]
        f.slab("cap-peak", "head", peak, -0.06, 0.06, "burnt-orange-flat" if S >= 100 else "burnt-orange", "cap-tweed", (5.31, 6.31, 7.25))
    if S == 50:
        f.flat(F, "nose", "head", [(0.0, 1.5), (0.013, 1.458), (-0.009, 1.458)], "cream", 6.15)
        f.flat(E, "moustache", "head", [(0.2, 1.44), (0.235, 1.452), (0.238, 1.436), (0.205, 1.425)], "cream", 5.2)
        f.flat(F, "moustache", "head", bez((-0.03, 1.432), (-0.015, 1.455), (0.015, 1.455), (0.03, 1.432), 5, last=True) + [(0.0, 1.44)], "cream", 6.2)
        f.plate("moustache", "head", "yz", [(1.452, -0.03), (1.452, 0.03), (1.428, 0.03), (1.428, -0.03)], 0.2, 0.238, "cream", "hair", role="detail")
        for i, y in enumerate((1.25, 1.14, 1.03)):
            bone = "chest" if y > 1.13 else "torso"
            f.flat(F, f"button-{i + 1}", bone, arc(0.0, y, 0.012, 0.012, n=10), "brown-black", 4.35)
            f.ball(f"button-{i + 1}", bone, (0.165 - 0.035 * i, y, 0.0), (0.006, 0.012, 0.012), "brown-black", "tweed")
    c0, c1 = CANE[S]
    f.turned("cane", "cane", [(0, 0), (0, c0), (0.772, c1), (0.772, 0)], "brown-black", "ash-wood", (6.3, 6.5, 0.8))
    if S < 500:
        t = {50: 0.015, 100: 0.016, 200: 0.02}[S]
        f.path("cane-handle", "cane", [(0.085, 0.735, -0.213, t), (0.15, 0.752, -0.213, t), (0.205, 0.76, -0.213, t * 0.8)], "brown-black", "ash-wood", (6.31, 6.51, 6.4))
    texts = {
        50: (("Mid-century street figure: a stooped jacket in two wedges, limbs turned like table legs, a pebble head with white hair, a moustache and a flat cap, a cane with a boomerang handle.", "Strassenfigur der Jahrhundertmitte: gebeugte Jacke in zwei Keilen, Glieder wie gedrechselte Tischbeine, Kieselkopf mit weissem Haar, Schnurrbart und Schiebermütze, Stock mit Bumeranggriff."), ("Fingers, ears, glasses, lapels, pockets, the rubber ferrule and trouser creases.", "Finger, Ohren, Brille, Revers, Taschen, die Gummikappe und Bügelfalten."), "the face is an eye, a nose wedge and a cream moustache; three buttons close the jacket", "das Gesicht besteht aus Auge, Nasenkeil und cremefarbenem Schnurrbart; drei Knöpfe schliessen die Jacke"),
        100: (("The street figure at half size: stooped two-wedge jacket, turned limbs, pebble head with white hair under the flat cap, cane with handle.", "Die Strassenfigur in halber Grösse: gebeugte Jacke in zwei Keilen, gedrechselte Glieder, Kieselkopf mit weissem Haar unter der Schiebermütze, Stock mit Griff."), ("Moustache, buttons and the front nose.", "Schnurrbart, Knöpfe und die Nase der Vorderansicht."), "against 1:50 the moustache and the buttons are dropped; limbs, cap and sleeves are printed solid; the cane is at least 24 mm thick", "gegenüber 1:50 entfallen Schnurrbart und Knöpfe; Glieder, Mütze und Ärmel sind im Vollton gedruckt; der Stock ist mindestens 24 mm dick"),
        200: (("Stencil figure 8 mm tall: mustard stoop, teal legs, cream head under an orange cap with its peak, the dark cane.", "Schablonenfigur von 8 mm Höhe: senfgelbe gebeugte Jacke, petrolfarbene Beine, cremefarbener Kopf unter oranger Mütze mit Schirm, der dunkle Stock."), ("Eyes, nose, white hair and sock.", "Augen, Nase, weisses Haar und Socke."), "against 1:100 the sock is merged into the shank, the white hair into the head; the cane is 36 to 40 mm thick, the peak 50 mm; every ink is solid", "gegenüber 1:100 ist die Socke in den Unterschenkel, das weisse Haar in den Kopf eingerechnet; der Stock ist 36 bis 40 mm, der Schirm 50 mm dick; alle Farben im Vollton"),
        500: (("Pictogram 3.2 mm tall: a stooped mustard trunk on teal legs, a cream head with an orange cap, the cane as one dark bar.", "Piktogramm von 3,2 mm Höhe: gebeugter senfgelber Rumpf auf petrolfarbenen Beinen, cremefarbener Kopf mit oranger Mütze, der Stock als ein dunkler Stab."), ("Neck and cane handle.", "Hals und Stockgriff."), "against 1:200 the neck is merged into head and jacket, the handle into the cane; cane, peak and limbs are at least 80 mm thick; the right fist that grips the cane is drawn at 0.7 of the open hand at every scale", "gegenüber 1:200 ist der Hals in Kopf und Jacke, der Griff in den Stock eingerechnet; Stock, Schirm und Glieder sind mindestens 80 mm dick; die rechte Faust am Stock ist in jedem Massstab mit 0,7 der offenen Hand gezeichnet"),
    }[S]
    essence, omitted, simple_en, simple_de = texts
    f.write(
        decisions(essence, ("Stature 1.62 m stooped, joints and limb lengths as measured; shoulders 0.38 m, waist 0.33 m; cane 0.77 m in the right hand.", "Körperhöhe gebeugt 1,62 m, Gelenke und Gliederlängen wie gemessen; Schultern 0,38 m, Taille 0,33 m; Stock 0,77 m in der rechten Hand."), (f"Every part is one body that reads the same in all three views and every pose: turned limbs and cane, lofts along torso and chest so the stoop bends with the rig, a lofted cap; {simple_en}.", f"Jeder Teil ist ein Körper, der in allen drei Ansichten und jeder Pose gleich gelesen wird: gedrechselte Glieder und Stock, Lofts entlang Rumpf und Brust, damit sich die Beugung mit dem Rig bewegt, die Mütze als Loft; {simple_de}."), omitted),
        decisions((f"The figure of the 1:{S} drawing in the round: hips, jacket skirt and jacket lofts, one taper per limb bone, mitten hands, shoe and toe lofts, head ellipsoid, cap dome, turned cane.", f"Die Figur der Zeichnung 1:{S} als Körper: Hüft-, Jackenschoss- und Jacken-Loft, ein Kegel je Gliedknochen, Fäustlinge, Schuh- und Zehen-Loft, Kopfellipsoid, Mützenkuppel, gedrechselter Stock."), (f"The bodies of the 1:{S} drawing, number for number.", f"Die Körper der Zeichnung 1:{S}, Zahl für Zahl."), ("Eyes, buttons and moustache, where the scale draws them, are beads and a plate.", "Augen, Knöpfe und Schnurrbart sind, wo der Massstab sie zeichnet, Perlen und eine Platte."), omitted),
        NOTES if S == 50 else None,
    )


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        build(int(scale))
