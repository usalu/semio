"""🌱 Retro kneeling gardener: every number set by hand per scale (world rest metres: x ahead, y up, z left; the rig rests upright with the hips at y 0.5).
The asset draws 1:50 and 1:100 only, so the rendition has these two scales.

Run: python3 kneeling-gardener.py [50 100]
"""
import sys

from retro_c_kit import Fig, arc, bez, blob, decisions, taper

SLUG, FOLDER = "kneeling-gardener", "👤️humans/kneeling-gardener"
E, F, P = "elevation", "front", "plan"
NOTES = {"en": "Drawn as a mid-century seed-packet figure: a teal shirt wedge over tapered burnt-orange trousers, bare cream arms in dark gloves, round dark clogs, a pebble head under a mustard straw hat with a saucer brim, a teal kidney kneeling pad, a mustard boat trug with teal weeds and a trowel with a cream blade.", "de": "Als Samentütenfigur der Jahrhundertmitte gezeichnet: petrolfarbener Hemdkeil über konischer gebranntoranger Hose, nackte cremefarbene Arme in dunklen Handschuhen, runde dunkle Clogs, Kieselkopf unter senfgelbem Strohhut mit Untertassenkrempe, petrolfarbenes Nieren-Kniekissen, senfgelber Bootskorb mit petrolfarbenem Unkraut und eine Kelle mit cremefarbenem Blatt."}
PAD = [(-0.56, 0.0), (-0.5, 0.17), (-0.2, 0.2), (0.1, 0.18), (0.2, 0.0), (0.1, -0.18), (-0.2, -0.2), (-0.5, -0.17)]


def build(S):
    f = Fig(SLUG, FOLDER, S)
    a = S == 50
    n = 4 if a else 3
    teal, orange = ("teal", "burnt-orange") if a else ("teal-flat", "burnt-orange-flat")
    f.board("pad", "pad", blob(PAD, 5 if a else 4, 0.4), 0.0, 0.04, "teal-flat", "eva-foam", (0.2, 0.2, 0.2))
    trug = [(0.77, 0.15, 0.06, 0.12, 3), (0.86, 0.11, 0.1, 0.22, 3.5), (1.02, 0.105, 0.105, 0.25, 3.5), (1.18, 0.11, 0.1, 0.22, 3.5), (1.27, 0.15, 0.06, 0.12, 3)]
    f.run("trug", "trug", trug, "mustard", "polyethylene", (0.5, 7.5, 0.5), fine=2 if a else 1)
    r = 0.012
    f.path("trug-handle", "trug", [(1.02, 0.2, 0.238, r), (1.02, 0.3, 0.15, r), (1.02, 0.33, 0.0, r), (1.02, 0.3, -0.15, r), (1.02, 0.2, -0.238, r)], "brown-black", "polyethylene", (0.6, 7.7, 0.7), slender=True)
    weeds = [((0.95, 0.24, 0.05), (0.09, 0.05, 0.06)), ((1.1, 0.23, -0.06), (0.08, 0.045, 0.07)), ((1.02, 0.27, 0.0), (0.05, 0.055, 0.05))]
    for i, (c, rr) in enumerate(weeds if a else weeds[:2]):
        f.orb(f"weed-{i + 1}", "trug", c, rr, "teal-flat", "polyethylene", (0.55, 7.6, 0.6), steps=5 if a else 3)
    f.turned("trowel-handle", "trowel", [(-0.06, 0), (-0.06, 0.016), (0.06, 0.014), (0.06, 0)], "brown-black", "steel", (6.6, 7.2, 6.6))
    f.board("trowel-blade", "trowel", [(0.06, -0.012), (0.1, -0.04), (0.2, -0.04), (0.26, 0.0), (0.2, 0.04), (0.1, 0.04), (0.06, 0.012)], -0.006 if a else -0.01, 0.006 if a else 0.01, "cream", "steel", (6.61, 7.21, 6.61), role="detail")
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.09
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.406, 0.082, 0.058, n=n), orange, "canvas", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.33, 0.058, 0.038 if a else 0.039, n=n), orange, "canvas", 1.1 + d)
        f.turned(f"sock-{side}", f"shank-{side}", [(0.3, 0), (0.3, 0.032), (0.4, 0.03), (0.4, 0)], "cream", "rubber-clog", 1.05 + d, role="detail")
        clog = [(-0.07, -0.335, 0.04, 0.035, 3), (0.0, -0.33, 0.046, 0.048, 4), (0.08, -0.338, 0.04, 0.05, 4), (0.125, -0.345, 0.033, 0.05, 4)]
        f.run(f"clog-{side}", f"foot-{side}", clog if a else [clog[0], clog[1], clog[3]], "brown-black", "rubber-clog", (1.2 + d, 2.5, 0.9), zc=zc)
        toe = [(0.12, -0.345, 0.033, 0.05, 4), (0.18, -0.35, 0.028, 0.046, 3), (0.209, -0.358, 0.018, 0.03, 2.5)]
        f.run(f"clog-toe-{side}", f"toe-{side}", toe if a else [toe[0], toe[2]], "brown-black", "rubber-clog", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"upper-arm-{side}", f"upper-arm-{side}", taper(0.292, 0.044, 0.037, n=n), "cream", "skin", (0.5 if s > 0 else 6, 5, 5), role="detail")
        f.turned(f"sleeve-{side}", f"upper-arm-{side}", taper(0.16, 0.052, 0.05, n=n), teal, "linen", (0.52 if s > 0 else 6.02, 5.02, 5.02), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.215, 0.037, 0.03 if a else 0.032, n=n), "cream", "skin", (0.51 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        f.turned(f"glove-cuff-{side}", f"forearm-{side}", [(0.2, 0), (0.2, 0.036), (0.262, 0.038), (0.262, 0)], "brown-black", "glove", (0.515 if s > 0 else 6.15, 5.15, 5.15))
        glove = [(-0.01, 0), (-0.01, 0.03), (0.05, 0.04), (0.13, 0.034), (0.19, 0.0)]
        f.turned(f"glove-{side}", f"hand-{side}", glove if a else [glove[0], glove[1], glove[2], glove[4]], "brown-black", "glove", (0.49 if s > 0 else 6.2, 5.2, 5.2), flat=0.5 if a else 0.55)
        e = 0.009 if a else 0.011
        f.flat(F, f"eye-{side}", "head", arc(s * 0.028, 1.115, e, e + 0.003, n=10 if a else 8), "brown-black", 6.2)
        f.ball(f"eye-{side}", "head", (0.088, 1.115, s * 0.028), (0.006, e + 0.003, e), "brown-black", "hair")
    hips = [(0.4, -0.02, 0.115, 0.168, 4), (0.5, -0.02, 0.118, 0.17, 4), (0.62, -0.015, 0.105, 0.15, 4)]
    f.stack("hips", "pelvis", hips, orange, "canvas", 3)
    waist = [(0.55, 0.0, 0.105, 0.15, 3.5), (0.68, 0.0, 0.106, 0.148, 3.5), (0.79, 0.0, 0.112, 0.158, 3.5)]
    f.stack("shirt-waist", "lumbar", waist if a else [waist[0], waist[2]], "teal", "linen", 3.9)
    shirt = [(0.75, 0.0, 0.11, 0.155, 3.5), (0.92, 0.0, 0.124, 0.176, 3.5), (1.0, 0.0, 0.12, 0.18, 3.5), (1.045, 0.0, 0.09, 0.16, 3.5), (1.075, 0.0, 0.045, 0.07, 3)]
    f.stack("shirt", "torso", shirt if a else [shirt[0], shirt[2], (1.075, 0.0, 0.05, 0.08, 3)], "teal", "linen", 4)
    f.turned("neck", "neck", [(-0.02, 0), (-0.02, 0.04), (0.1, 0.038), (0.1, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    f.orb("head", "head", (0.005, 1.11, 0.0), (0.093, 0.108, 0.072), "cream", "skin", (5, 6, 7), role="detail", steps=9 if a else 7)
    f.orb("hair", "head", (-0.03, 1.1, 0.0), (0.075, 0.07, 0.078), "brown-black", "hair", (5.1, 5.9, 6.9), role="detail", steps=5)
    nose = [(0.09, 1.125), (0.122, 1.085), (0.088, 1.075)] if a else [(0.088, 1.128), (0.124, 1.085), (0.086, 1.073)]
    f.slab("nose", "head", nose, -0.012 if a else -0.015, 0.012 if a else 0.015, "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
    crown = [(1.15, 0.0, 0.1, 0.082, 2.3), (1.2, 0.0, 0.095, 0.078, 2.3), (1.24, 0.0, 0.06, 0.05, 2), (1.252, 0.0, 0.02, 0.018, 2)]
    f.stack("hat-crown", "head", crown if a else [crown[0], crown[1], (1.252, 0.0, 0.03, 0.026, 2)], "mustard-flat", "straw", (5.3, 6.3, 7.3))
    f.turned("hat-brim", "head", [(-0.005, 0), (-0.005, 0.19), (0.02, 0.19), (0.028, 0.09), (0.028, 0)] if a else [(-0.006, 0), (-0.006, 0.19), (0.024, 0.19), (0.03, 0.09), (0.03, 0)], "mustard", "straw", (5.25, 6.25, 7.25))
    f.flat(E, "eye", "head", arc(0.078, 1.108, 0.009 if a else 0.011, 0.012 if a else 0.013, n=10 if a else 8), "brown-black", 5.2)
    if a:
        f.turned("hat-band", "head", [(0.03, 0.09), (0.03, 0.103), (0.055, 0.1), (0.055, 0.09)], "brown-black", "straw", (5.35, 6.35, 7.28), flat=0.82)
        f.flat(F, "nose", "head", [(0.0, 1.108), (0.012, 1.07), (-0.008, 1.07)], "cream", 6.15)
        f.flat(E, "mouth", "head", [(0.065, 1.045), (0.09, 1.05)], "brown-black", 5.2, closed=False, pen=0.13)
        f.flat(F, "mouth", "head", bez((-0.022, 1.047), (-0.01, 1.035), (0.01, 1.035), (0.022, 1.047), 5, last=True), "brown-black", 6.2, closed=False, pen=0.13)
        f.rod("mouth", "head", (0.082, 1.045, -0.018), (0.082, 1.045, 0.018), 0.005, 0.005, "brown-black", "skin")
    if a:
        texts = (("Mid-century garden figure: a shirt wedge, limbs turned like table legs, round clogs, a straw hat like a saucer on a pebble head, a kidney pad, a boat trug with a hoop handle, a trowel.", "Gartenfigur der Jahrhundertmitte: Hemdkeil, Glieder wie gedrechselte Tischbeine, runde Clogs, Strohhut wie eine Untertasse auf Kieselkopf, Nierenkissen, Bootskorb mit Bügelgriff, eine Kelle."), ("Fingers, thumbs, ears, shirt buttons, pockets, the weave of the hat, single weed leaves and stalks.", "Finger, Daumen, Ohren, Hemdknöpfe, Taschen, das Hutgeflecht, einzelne Unkrautblätter und Stängel."), "the face is an eye, a nose wedge and a mouth stroke; the weeds are three teal almonds; the hat carries a dark band", "das Gesicht besteht aus Auge, Nasenkeil und Mundstrich; das Unkraut sind drei petrolfarbene Mandeln; der Hut trägt ein dunkles Band")
    else:
        texts = (("The garden figure at half size: shirt wedge, turned limbs, clogs, saucer hat, kidney pad, boat trug with hoop and two weeds, trowel.", "Die Gartenfigur in halber Grösse: Hemdkeil, gedrechselte Glieder, Clogs, Untertassenhut, Nierenkissen, Bootskorb mit Bügel und zwei Unkräutern, Kelle."), ("Mouth, hat band, the third weed and the front nose.", "Mund, Hutband, das dritte Unkraut und die Nase der Vorderansicht."), "against 1:50 mouth and hat band are dropped and the weeds counted down to two; limbs, hips and sleeves are printed solid; the trowel blade is 20 mm, the trug hoop 24 mm thick", "gegenüber 1:50 entfallen Mund und Hutband, das Unkraut ist auf zwei reduziert; Glieder, Hüfte und Ärmel sind im Vollton gedruckt; das Kellenblatt ist 20 mm, der Korbbügel 24 mm dick")
    essence, omitted, simple_en, simple_de = texts
    f.write(
        decisions(essence, ("Kneeling height 1.01 m, joints and limb lengths as measured; shoulders 0.36 m, hat brim 0.38 m; pad 0.76 by 0.40 m, trug 0.50 by 0.50 by 0.21 m, trowel 0.32 m.", "Kniehöhe 1,01 m, Gelenke und Gliederlängen wie gemessen; Schultern 0,36 m, Hutkrempe 0,38 m; Kissen 0,76 auf 0,40 m, Korb 0,50 auf 0,50 auf 0,21 m, Kelle 0,32 m."), (f"Every part is one body that reads the same in all three views and every pose: turned limbs, cuffs and brim, boxy lofts on pelvis, lumbar and torso, a lofted trug and clogs, plan-shaped plates for pad and blade; {simple_en}.", f"Jeder Teil ist ein Körper, der in allen drei Ansichten und jeder Pose gleich gelesen wird: gedrechselte Glieder, Stulpen und Krempe, kantige Lofts auf Becken, Lende und Oberkörper, Korb und Clogs als Lofts, Platten im Grundriss für Kissen und Blatt; {simple_de}."), omitted),
        decisions((f"The figure of the 1:{S} drawing in the round: trunk lofts, one taper per limb bone, short sleeves, glove cuffs and mitts, clog and toe lofts, head and hair ellipsoids, hat dome on a turned brim, pad plate, trug loft with hoop bar and weed beads, turned trowel handle with blade plate.", f"Die Figur der Zeichnung 1:{S} als Körper: Rumpf-Lofts, ein Kegel je Gliedknochen, kurze Ärmel, Stulpen und Handschuhe, Clog- und Zehen-Loft, Kopf- und Haarellipsoid, Hutkuppel auf gedrechselter Krempe, Kissenplatte, Korb-Loft mit Bügelstab und Unkrautperlen, gedrechselter Kellengriff mit Blattplatte."), (f"The bodies of the 1:{S} drawing, number for number.", f"Die Körper der Zeichnung 1:{S}, Zahl für Zahl."), ("Eyes and mouth, where the scale draws them, are beads and a rod.", "Augen und Mund sind, wo der Massstab sie zeichnet, Perlen und ein Stab."), omitted),
        NOTES if a else None,
    )


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100"]:
        build(int(scale))
