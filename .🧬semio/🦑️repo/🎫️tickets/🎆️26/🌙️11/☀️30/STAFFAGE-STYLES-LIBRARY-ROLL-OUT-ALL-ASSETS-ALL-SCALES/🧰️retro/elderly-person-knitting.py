"""🧶 Retro elderly person knitting on a bench: every number set by hand, one function per scale (world rest metres: x ahead, y up, z left).

Run: python3 elderly-person-knitting.py [50 100 200 500]
"""
import sys

from retro_c_kit import Fig, arc, bez, blob, decisions, taper

SLUG, FOLDER = "elderly-person-knitting", "👤️humans/elderly-person-knitting"
E, F, P = "elevation", "front", "plan"
NOTES = {"en": "Drawn as a mid-century magazine vignette: a mustard bench with a kidney back on tapered brown-black frames, a burnt-orange cardigan wedge over teal trousers, a pebble head with white hair, a bun and round teal glasses, teal knitting on two dark needles and a teal ball of wool.", "de": "Als Zeitschriftenvignette der Jahrhundertmitte gezeichnet: eine senfgelbe Bank mit Nierenlehne auf konischen braunschwarzen Wangen, ein gebranntoranger Strickjackenkeil über petrolfarbener Hose, Kieselkopf mit weissem Haar, Dutt und runder petrolfarbener Brille, petrolfarbenes Strickzeug auf zwei dunklen Nadeln und ein petrolfarbenes Wollknäuel."}
BACK = [(0.0, -0.7), (0.015, -0.75), (0.15, -0.76), (0.27, -0.74), (0.29, -0.6), (0.262, -0.16), (0.29, 0.28), (0.27, 0.42), (0.15, 0.44), (0.015, 0.43), (0.0, 0.38), (0.012, -0.16)]


def bench(f, n, rails, flat=False):
    """🪑 The bench: two end frames of tapered legs, a seat plank with a rolled front and a kidney back plank."""
    for side, z0, z1, ze in (("l", 0.2875, 0.3325, 0.2), ("r", -0.6525, -0.6075, 9)):
        f.slab(f"post-{side}", f"frame-{side}", [(-0.2, 0), (-0.165, 0), (-0.225, 0.85), (-0.288, 0.85)], z0, z1, "brown-black", "wood-bench", (ze, 0.4, 0.2))
        f.slab(f"leg-{side}", f"frame-{side}", [(0.215, 0), (0.25, 0), (0.215, 0.4), (0.15, 0.4)], z0, z1, "brown-black", "wood-bench", (ze + 0.01, 0.45, 0.21))
        if rails:
            f.slab(f"rail-{side}", f"frame-{side}", [(-0.215, 0.33), (0.2, 0.362), (0.2, 0.4), (-0.22, 0.372)], z0, z1, "brown-black", "wood-bench", (ze + 0.02, 0.46, 0.22))
    f.slab("seat", "seat", [(-0.16, 0.365), (0.26, 0.4), (0.277, 0.42), (0.262, 0.44), (-0.165, 0.405)], -0.76, 0.44, "mustard-flat" if flat else "mustard", "wood-bench", (0.6, 0.5, 0.3))
    f.board("back", "backrest", blob(BACK, n, 0.4) if n else [(0.0, -0.76), (0.29, -0.76), (0.262, -0.16), (0.29, 0.44), (0.0, 0.44)], -0.03, 0.03, "mustard-flat" if flat else "mustard", "wood-bench", (0.4, 0.3, 0.6))


def s50():
    f = Fig(SLUG, FOLDER, 50)
    bench(f, 5, True)
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.081
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.393, 0.08, 0.062), "teal", "wool-trousers", (1 + d, 1 + d, 1 + d))
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.345, 0.06, 0.038), "teal", "wool-trousers", 1.1 + d)
        f.turned(f"sock-{side}", f"shank-{side}", [(0.335, 0), (0.335, 0.028), (0.41, 0.028), (0.41, 0)], "mustard-flat", "cotton-sock", 1.05 + d)
        f.run(f"shoe-{side}", f"foot-{side}", [(0.332, 0.042, 0.042, 0.026, 3), (0.35, 0.048, 0.048, 0.036, 4), (0.392, 0.048, 0.048, 0.044, 4), (0.44, 0.042, 0.042, 0.044, 4), (0.49, 0.03, 0.03, 0.043, 4), (0.524, 0.02, 0.02, 0.041, 4)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"shoe-tip-{side}", f"toe-{side}", [(0.52, 0.02, 0.02, 0.041, 4), (0.562, 0.011, 0.011, 0.021, 3), (0.587, 0.004, 0.004, 0.005, 2)], "brown-black", "leather-shoe", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"sleeve-{side}", f"arm-{side}", taper(0.2985, 0.05, 0.04), "burnt-orange", "wool-cardigan", (0.7 if s > 0 else 6, 5, 5), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.235, 0.04, 0.031), "burnt-orange", "wool-cardigan", (0.71 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        f.turned(f"hand-{side}", f"hand-{side}", [(-0.022, 0), (-0.022, 0.019), (0.0, 0.023), (0.06, 0.033), (0.125, 0.027), (0.165, 0.0)], "cream", "skin", (0.69 if s > 0 else 6.4, 7.3, 6.3), role="detail", flat=0.5)
        f.limb(f"needle-{side}", f"needle-{side}", [(-0.07, 0, 0.006, 0.006, 2), (0.1, 0, 0.005, 0.005, 2), (0.138, 0, 0.002, 0.002, 2)], "brown-black", "aluminium-needle", (5.6 if s > 0 else 6.5, 7.5, 6.5), slender=True)
        f.flat(F, f"lens-{side}", "head", arc(s * 0.03, 1.178, 0.021, 0.021, n=12), "teal-flat", 6.2, role="glazing")
        f.ball(f"lens-{side}", "head", (0.103, 1.178, s * 0.03), (0.006, 0.021, 0.021), "teal-flat", "glasses", role="glazing")
    f.stack("hips", "pelvis", [(0.425, -0.01, 0.115, 0.185, 4), (0.52, -0.012, 0.118, 0.188, 4), (0.6, -0.02, 0.105, 0.165, 4)], "teal", "wool-trousers", (3, 0.8, 3))
    f.stack("cardigan-waist", "lumbar", [(0.565, -0.03, 0.105, 0.15, 3.5), (0.68, -0.03, 0.108, 0.15, 3.5), (0.785, -0.026, 0.112, 0.158, 3.5)], "burnt-orange", "wool-cardigan", (3.9, 0.9, 3.9))
    f.stack("cardigan", "torso", [(0.74, -0.027, 0.108, 0.152, 3.5), (0.9, -0.022, 0.122, 0.178, 3.5), (0.985, -0.02, 0.118, 0.186, 3.5), (1.03, -0.018, 0.09, 0.165, 3.5), (1.055, -0.017, 0.045, 0.075, 3)], "burnt-orange", "wool-cardigan", 4)
    f.turned("neck", "neck", [(-0.01, 0), (-0.01, 0.04), (0.12, 0.038), (0.12, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    f.turned("collar", "neck", [(-0.012, 0.04), (-0.012, 0.082), (0.03, 0.064), (0.046, 0.045), (0.046, 0.04)], "cream", "wool-cardigan", (4.4, 4.05, 4.6), role="detail")
    for i, y in enumerate((0.95, 0.84, 0.73, 0.62)):
        bone = "torso" if y > 0.75 else "lumbar"
        f.flat(F, f"button-{i + 1}", bone, arc(0.0, y, 0.012, 0.012, n=10), "cream", 4.35)
        f.ball(f"button-{i + 1}", bone, (0.1 - 0.004 * i, y, 0.0), (0.006, 0.012, 0.012), "cream", "wool-cardigan")
    f.orb("head", "head", (0.02, 1.162, 0.0), (0.09, 0.103, 0.07), "cream", "skin", (5, 6, 7), role="detail", steps=9)
    f.slab("nose", "head", [(0.105, 1.185), (0.134, 1.142), (0.1, 1.134)], -0.012, 0.012, "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
    f.flat(F, "nose", "head", [(0.0, 1.17), (0.012, 1.134), (-0.008, 1.134)], "cream", 6.15)
    f.orb("hair", "head", (-0.005, 1.195, 0.0), (0.082, 0.08, 0.076), "cream", "hair", (5.1, 5.9, 7.1), role="detail")
    f.orb("bun", "head", (-0.05, 1.254, 0.0), (0.042, 0.038, 0.043), "cream", "hair", (5.12, 5.8, 7.12), role="detail", steps=5)
    f.flat(F, "fringe", "head", bez((0.071, 1.185), (0.085, 1.255), (0.04, 1.275), (0.0, 1.273), 7) + bez((0.0, 1.273), (-0.04, 1.275), (-0.085, 1.255), (-0.071, 1.185), 7) + bez((-0.071, 1.185), (-0.05, 1.235), (0.0, 1.228), (0.0, 1.245), 6) + bez((0.0, 1.245), (0.0, 1.228), (0.05, 1.235), (0.071, 1.185), 6), "cream", 6.1)
    f.flat(E, "lens", "head", arc(0.09, 1.178, 0.019, 0.021, n=12), "teal-flat", 5.2, role="glazing")
    f.flat(E, "temple", "head", [(0.072, 1.182), (0.01, 1.176)], "brown-black", 5.21, closed=False, pen=0.13)
    f.flat(F, "bridge", "head", [(-0.01, 1.18), (0.01, 1.18)], "brown-black", 6.21, closed=False, pen=0.13)
    f.flat(E, "mouth", "head", [(0.078, 1.108), (0.103, 1.113)], "brown-black", 5.2, closed=False, pen=0.13)
    f.flat(F, "mouth", "head", bez((-0.022, 1.112), (-0.01, 1.1), (0.01, 1.1), (0.022, 1.112), 5, last=True), "brown-black", 6.2, closed=False, pen=0.13)
    f.rod("mouth", "head", (0.096, 1.108, -0.018), (0.096, 1.108, 0.018), 0.005, 0.005, "brown-black", "skin")
    f.slab("work", "work", [(0.0, 0.372), (0.16, 0.386), (0.156, 0.29), (0.12, 0.266), (0.04, 0.262), (0.006, 0.282)], 0.159, 0.196, "teal", "wool-yarn", (5.5, 7.6, 6.6))
    f.orb("yarn-ball", "yarn-ball", (0.0, 0.466, -0.3), (0.05, 0.05, 0.05), "teal-flat", "wool-yarn", (8.5, 2.0, 1.5))
    f.flat(E, "yarn-wrap", "yarn-ball", bez((-0.04, 0.44), (-0.01, 0.47), (0.02, 0.48), (0.045, 0.478), 5, last=True), "cream", 8.6, closed=False, pen=0.13)
    f.write(
        decisions(
            ("Mid-century vignette: a wedge cardigan on a kidney-backed bench, limbs turned like table legs, a pebble head with white hair, a bun and round glasses, knitting held up on two needles.", "Vignette der Jahrhundertmitte: Strickjackenkeil auf einer Bank mit Nierenlehne, Glieder wie gedrechselte Tischbeine, Kieselkopf mit weissem Haar, Dutt und runder Brille, das Strickzeug auf zwei Nadeln."),
            ("Seated height 1.29 m, joints and limb lengths as measured; shoulders 0.37 m, waist 0.30 m; bench 1.20 m long, seat at 0.44 m, back to 0.85 m; limbs taper by a third from joint to joint.", "Sitzhöhe 1,29 m, Gelenke und Gliederlängen wie gemessen; Schultern 0,37 m, Taille 0,30 m; Bank 1,20 m lang, Sitz auf 0,44 m, Lehne bis 0,85 m; die Glieder verjüngen sich von Gelenk zu Gelenk um ein Drittel."),
            ("Every limb, the trunk, head, hair, bun, shoes, bench planks and frames, work and ball are one body each that reads the same in all three views and every pose; the hand is one mitten; the glasses are two teal discs with a temple stroke.", "Jedes Glied, Rumpf, Kopf, Haar, Dutt, Schuhe, Bankbretter und Wangen, Strickzeug und Knäuel sind je ein Körper, der in allen drei Ansichten und jeder Pose gleich gelesen wird; die Hand ist ein Fäustling; die Brille besteht aus zwei petrolfarbenen Scheiben mit Bügelstrich."),
            ("Fingers, ears, eyes behind the lenses, single slats, bolts, laces and the yarn strand.", "Finger, Ohren, Augen hinter den Gläsern, einzelne Latten, Schrauben, Schnürsenkel und der Wollfaden."),
        ),
        decisions(
            ("The vignette in the round: plank bench with a kidney back between tapered end frames, boxy cardigan lofts, turned limbs, pointed shoes, pebble head with hair cap and bun, a knitted plate on two needles, a ball of wool.", "Die Vignette als Körper: Bretterbank mit Nierenlehne zwischen konischen Wangen, kantige Strickjacken-Lofts, gedrechselte Glieder, spitze Schuhe, Kieselkopf mit Haarkappe und Dutt, eine Strickplatte auf zwei Nadeln, ein Wollknäuel."),
            ("The bodies of the drawing, number for number: bench 1.20 m, planks 45 to 60 mm, needles 12 mm.", "Die Körper der Zeichnung, Zahl für Zahl: Bank 1,20 m, Bretter 45 bis 60 mm, Nadeln 12 mm."),
            ("Trunk and hips are boxy lofts on pelvis, lumbar and torso; lenses, buttons and mouth are beads and a rod; the collar is a turned cone ring.", "Rumpf und Hüfte sind kantige Lofts auf Becken, Lende und Oberkörper; Gläser, Knöpfe und Mund sind Perlen und ein Stab; der Kragen ist ein gedrechselter Kegelring."),
            ("Fingers, ears, the fringe, the temple and bridge strokes and the wrap stroke on the ball.", "Finger, Ohren, die Stirnsträhne, Bügel- und Stegstrich und der Wickelstrich auf dem Knäuel."),
        ),
        NOTES,
    )


def s100():
    f = Fig(SLUG, FOLDER, 100)
    bench(f, 4, False)
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.081
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.393, 0.08, 0.062, n=3), "teal-flat", "wool-trousers", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.345, 0.06, 0.039, n=3), "teal-flat", "wool-trousers", 1.1 + d)
        f.turned(f"sock-{side}", f"shank-{side}", [(0.33, 0), (0.33, 0.03), (0.41, 0.03), (0.41, 0)], "mustard-flat", "cotton-sock", 1.05 + d)
        f.run(f"shoe-{side}", f"foot-{side}", [(0.332, 0.045, 0.045, 0.032, 3), (0.392, 0.048, 0.048, 0.044, 4), (0.46, 0.038, 0.038, 0.044, 4), (0.524, 0.022, 0.022, 0.041, 4)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"shoe-tip-{side}", f"toe-{side}", [(0.52, 0.022, 0.022, 0.041, 4), (0.587, 0.008, 0.008, 0.012, 2)], "brown-black", "leather-shoe", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"sleeve-{side}", f"arm-{side}", taper(0.2985, 0.05, 0.041, n=3), "burnt-orange-flat", "wool-cardigan", (0.7 if s > 0 else 6, 5, 5), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.235, 0.041, 0.033, n=3), "burnt-orange-flat", "wool-cardigan", (0.71 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        f.turned(f"hand-{side}", f"hand-{side}", [(-0.022, 0), (-0.022, 0.022), (0.06, 0.035), (0.125, 0.029), (0.165, 0.0)], "cream", "skin", (0.69 if s > 0 else 6.4, 7.3, 6.3), role="detail", flat=0.55)
        f.limb(f"needle-{side}", f"needle-{side}", [(-0.07, 0, 0.01, 0.01, 2), (0.138, 0, 0.01, 0.01, 2)], "brown-black", "aluminium-needle", (5.6 if s > 0 else 6.5, 7.5, 6.5), slender=True)
        f.flat(F, f"lens-{side}", "head", arc(s * 0.03, 1.178, 0.017, 0.017, n=8), "brown-black", 6.2)
        f.ball(f"lens-{side}", "head", (0.103, 1.178, s * 0.03), (0.007, 0.017, 0.017), "brown-black", "glasses")
    f.stack("hips", "pelvis", [(0.425, -0.01, 0.115, 0.185, 4), (0.52, -0.012, 0.118, 0.188, 4), (0.6, -0.02, 0.105, 0.165, 4)], "teal", "wool-trousers", (3, 0.8, 3))
    f.stack("cardigan-waist", "lumbar", [(0.565, -0.03, 0.105, 0.15, 3.5), (0.785, -0.026, 0.112, 0.158, 3.5)], "burnt-orange", "wool-cardigan", (3.9, 0.9, 3.9))
    f.stack("cardigan", "torso", [(0.74, -0.027, 0.108, 0.152, 3.5), (0.985, -0.02, 0.12, 0.186, 3.5), (1.055, -0.017, 0.05, 0.085, 3)], "burnt-orange", "wool-cardigan", 4)
    f.turned("neck", "neck", [(-0.01, 0), (-0.01, 0.04), (0.12, 0.038), (0.12, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    f.turned("collar", "neck", [(-0.012, 0.04), (-0.012, 0.084), (0.046, 0.046), (0.046, 0.04)], "cream", "wool-cardigan", (4.4, 4.05, 4.6), role="detail")
    f.orb("head", "head", (0.02, 1.162, 0.0), (0.09, 0.103, 0.07), "cream", "skin", (5, 6, 7), role="detail", steps=7)
    f.slab("nose", "head", [(0.103, 1.188), (0.136, 1.142), (0.098, 1.132)], -0.015, 0.015, "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
    f.orb("hair", "head", (-0.005, 1.195, 0.0), (0.082, 0.08, 0.076), "cream", "hair", (5.1, 5.9, 7.1), role="detail", steps=5)
    f.orb("bun", "head", (-0.05, 1.254, 0.0), (0.042, 0.038, 0.043), "cream", "hair", (5.12, 5.8, 7.12), role="detail", steps=5)
    f.flat(F, "fringe", "head", bez((0.071, 1.185), (0.085, 1.275), (-0.085, 1.275), (-0.071, 1.185), 7) + bez((-0.071, 1.185), (-0.04, 1.24), (0.04, 1.24), (0.071, 1.185), 5), "cream", 6.1)
    f.flat(E, "lens", "head", arc(0.09, 1.178, 0.016, 0.017, n=8), "brown-black", 5.2)
    f.slab("work", "work", [(0.0, 0.372), (0.16, 0.386), (0.156, 0.28), (0.08, 0.262), (0.006, 0.276)], 0.159, 0.196, "teal-flat", "wool-yarn", (5.5, 7.6, 6.6))
    f.orb("yarn-ball", "yarn-ball", (0.0, 0.466, -0.3), (0.05, 0.05, 0.05), "teal-flat", "wool-yarn", (8.5, 2.0, 1.5), steps=5)
    f.write(
        decisions(
            ("The vignette at half size: wedge cardigan on the kidney-backed bench, turned limbs, pebble head with white hair and bun, dark round glasses, knitting on two needles.", "Die Vignette in halber Grösse: Strickjackenkeil auf der Bank mit Nierenlehne, gedrechselte Glieder, Kieselkopf mit weissem Haar und Dutt, dunkle runde Brille, Strickzeug auf zwei Nadeln."),
            ("Seated height, joints, limb lengths and the bench as measured; needles drawn 20 mm thick and the lenses 34 mm so they print.", "Sitzhöhe, Gelenke, Gliederlängen und die Bank wie gemessen; die Nadeln sind 20 mm dick und die Gläser 34 mm gross gezeichnet, damit sie drucken."),
            ("Against 1:50 the lenses are solid dark dots, the frame rails are merged into seat and legs, the buttons into the cardigan; limbs, work and ball are printed solid without halftone.", "Gegenüber 1:50 sind die Gläser dunkle Vollpunkte, die Wangenriegel in Sitz und Beine, die Knöpfe in die Strickjacke eingerechnet; Glieder, Strickzeug und Knäuel sind im Vollton ohne Raster gedruckt."),
            ("Mouth, buttons, temple and bridge strokes, frame rails and the wrap stroke on the ball.", "Mund, Knöpfe, Bügel- und Stegstrich, Wangenriegel und der Wickelstrich auf dem Knäuel."),
        ),
        decisions(
            ("The half-size vignette in the round: plank bench with kidney back, cardigan lofts, turned limbs, pointed shoes, pebble head with cap and bun, knitted plate, needles, ball.", "Die Vignette halber Grösse als Körper: Bretterbank mit Nierenlehne, Strickjacken-Lofts, gedrechselte Glieder, spitze Schuhe, Kieselkopf mit Kappe und Dutt, Strickplatte, Nadeln, Knäuel."),
            ("The bodies of the 1:100 drawing, number for number; needles 20 mm.", "Die Körper der Zeichnung 1:100, Zahl für Zahl; Nadeln 20 mm."),
            ("Fewer sections per loft and three points per ball end; lenses are beads.", "Weniger Schnitte je Loft und drei Punkte je Kugelende; die Gläser sind Perlen."),
            ("Mouth, buttons, frame rails and the fringe of the drawing.", "Mund, Knöpfe, Wangenriegel und die Stirnsträhne der Zeichnung."),
        ),
    )


def s200():
    f = Fig(SLUG, FOLDER, 200)
    bench(f, 3, False, flat=True)
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.393, 0.08, 0.062, n=2), "teal-flat", "wool-trousers", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.41, 0.06, 0.04, n=2), "teal-flat", "wool-trousers", 1.1 + d)
        f.run(f"shoe-{side}", f"foot-{side}", [(0.332, 0.046, 0.046, 0.038, 3), (0.44, 0.044, 0.044, 0.046, 4), (0.587, 0.018, 0.018, 0.03, 3)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 0.9), zc=s * 0.081)
        f.turned(f"sleeve-{side}", f"arm-{side}", taper(0.2985, 0.05, 0.042, n=2), "burnt-orange-flat", "wool-cardigan", (0.7 if s > 0 else 6, 5, 5), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.235, 0.042, 0.035, n=2), "burnt-orange-flat", "wool-cardigan", (0.71 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        f.turned(f"hand-{side}", f"hand-{side}", [(-0.02, 0), (-0.02, 0.026), (0.1, 0.034), (0.165, 0.0)], "cream", "skin", (0.69 if s > 0 else 6.4, 7.3, 6.3), role="detail", flat=0.6)
        f.limb(f"needle-{side}", f"needle-{side}", [(-0.07, 0, 0.018, 0.018, 2), (0.138, 0, 0.018, 0.018, 2)], "brown-black", "aluminium-needle", (5.6 if s > 0 else 6.5, 7.5, 6.5), slender=True)
    f.stack("hips", "pelvis", [(0.425, -0.01, 0.115, 0.185, 4), (0.6, -0.02, 0.108, 0.17, 4)], "teal-flat", "wool-trousers", (3, 0.8, 3))
    f.stack("cardigan-waist", "lumbar", [(0.565, -0.03, 0.105, 0.15, 3.5), (0.785, -0.026, 0.112, 0.158, 3.5)], "burnt-orange-flat", "wool-cardigan", (3.9, 0.9, 3.9))
    f.stack("cardigan", "torso", [(0.74, -0.027, 0.108, 0.152, 3.5), (0.985, -0.02, 0.12, 0.186, 3.5), (1.055, -0.017, 0.05, 0.085, 3)], "burnt-orange-flat", "wool-cardigan", 4)
    f.turned("neck", "neck", [(-0.01, 0), (-0.01, 0.045), (0.12, 0.042), (0.12, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    f.orb("head", "head", (0.02, 1.162, 0.0), (0.09, 0.103, 0.07), "cream", "skin", (5, 6, 7), role="detail", steps=5)
    f.orb("hair", "head", (-0.005, 1.195, 0.0), (0.082, 0.08, 0.076), "cream", "hair", (5.1, 5.9, 7.1), role="detail", steps=5)
    f.orb("bun", "head", (-0.05, 1.252, 0.0), (0.044, 0.04, 0.045), "cream", "hair", (5.12, 5.8, 7.12), role="detail", steps=3)
    f.slab("work", "work", [(0.0, 0.372), (0.16, 0.386), (0.156, 0.275), (0.006, 0.265)], 0.159, 0.196, "teal-flat", "wool-yarn", (5.5, 7.6, 6.6))
    f.orb("yarn-ball", "yarn-ball", (0.0, 0.466, -0.3), (0.05, 0.05, 0.05), "teal-flat", "wool-yarn", (8.5, 2.0, 1.5), steps=5)
    f.write(
        decisions(
            ("Stencil vignette 6.5 mm tall: bench with kidney back, orange trunk wedge, teal legs, cream head with hair and bun, the teal work and ball.", "Schablonenvignette von 6,5 mm Höhe: Bank mit Nierenlehne, oranger Rumpfkeil, petrolfarbene Beine, cremefarbener Kopf mit Haar und Dutt, das petrolfarbene Strickzeug und Knäuel."),
            ("Seated height, joints and the bench as measured; needles drawn 36 mm thick so they print.", "Sitzhöhe, Gelenke und die Bank wie gemessen; die Nadeln sind 36 mm dick gezeichnet, damit sie drucken."),
            ("Against 1:100 sock and shoe tip are merged into shank and shoe, the collar into the cardigan, the fringe into the hair cap; every ink is solid; the back keeps its kidney with three points per span.", "Gegenüber 1:100 sind Socke und Schuhspitze in Unterschenkel und Schuh, der Kragen in die Strickjacke, die Stirnsträhne in die Haarkappe eingerechnet; alle Farben im Vollton; die Lehne behält ihre Niere mit drei Punkten je Abschnitt."),
            ("Glasses, nose, collar and sock.", "Brille, Nase, Kragen und Socke."),
        ),
        decisions(
            ("The stencil vignette in the round: bench planks and legs, trunk lofts, one taper per limb bone, wedge shoes, head, hair and bun ellipsoids, work plate, needles, ball.", "Die Schablonenvignette als Körper: Bankbretter und Beine, Rumpf-Lofts, ein Kegel je Gliedknochen, Keilschuhe, Kopf-, Haar- und Duttellipsoid, Strickplatte, Nadeln, Knäuel."),
            ("The bodies of the 1:200 drawing, number for number; needles 36 mm.", "Die Körper der Zeichnung 1:200, Zahl für Zahl; Nadeln 36 mm."),
            ("Two or three sections per loft, two points per ball end.", "Zwei bis drei Schnitte je Loft, zwei Punkte je Kugelende."),
            ("Glasses, nose, collar and sock.", "Brille, Nase, Kragen und Socke."),
        ),
    )


def s500():
    f = Fig(SLUG, FOLDER, 500)
    for side, z0, z1, ze in (("l", 0.2675, 0.3475, 0.2), ("r", -0.6725, -0.5925, 9)):
        f.slab(f"post-{side}", f"frame-{side}", [(-0.26, 0), (-0.18, 0), (-0.2, 0.85), (-0.3, 0.85)], z0, z1, "brown-black", "wood-bench", (ze, 0.4, 0.2))
        f.slab(f"leg-{side}", f"frame-{side}", [(0.17, 0), (0.25, 0), (0.25, 0.4), (0.15, 0.4)], z0, z1, "brown-black", "wood-bench", (ze + 0.01, 0.45, 0.21))
    f.slab("seat", "seat", [(-0.16, 0.36), (0.277, 0.4), (0.265, 0.44), (-0.165, 0.405)], -0.76, 0.44, "mustard-flat", "wood-bench", (0.6, 0.5, 0.3))
    f.board("back", "backrest", [(0.0, -0.76), (0.29, -0.76), (0.25, -0.16), (0.29, 0.44), (0.0, 0.44)], -0.04, 0.04, "mustard-flat", "wood-bench", (0.4, 0.3, 0.6))
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.393, 0.08, 0.064, n=2), "teal-flat", "wool-trousers", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.41, 0.062, 0.044, n=2), "teal-flat", "wool-trousers", 1.1 + d)
        f.run(f"shoe-{side}", f"foot-{side}", [(0.332, 0.046, 0.046, 0.042, 3), (0.587, 0.03, 0.03, 0.04, 3)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 0.9), zc=s * 0.081)
        f.turned(f"sleeve-{side}", f"arm-{side}", taper(0.2985, 0.05, 0.044, n=2), "burnt-orange-flat", "wool-cardigan", (0.7 if s > 0 else 6, 5, 5), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.235, 0.044, 0.04, n=2), "burnt-orange-flat", "wool-cardigan", (0.71 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        f.turned(f"hand-{side}", f"hand-{side}", [(-0.02, 0), (-0.02, 0.04), (0.1, 0.04), (0.165, 0.0)], "cream", "skin", (0.69 if s > 0 else 6.4, 7.3, 6.3), role="detail")
    f.stack("hips", "pelvis", [(0.425, -0.01, 0.115, 0.185, 4), (0.6, -0.02, 0.108, 0.17, 4)], "teal-flat", "wool-trousers", (3, 0.8, 3))
    f.stack("cardigan", "torso", [(0.565, -0.03, 0.105, 0.15, 3.5), (0.985, -0.02, 0.12, 0.186, 3.5), (1.07, -0.017, 0.06, 0.09, 3)], "burnt-orange-flat", "wool-cardigan", 4)
    f.orb("head", "head", (0.02, 1.155, 0.0), (0.09, 0.11, 0.072), "cream", "skin", (5, 6, 7), role="detail", steps=5)
    f.orb("hair", "head", (-0.02, 1.21, 0.0), (0.072, 0.082, 0.076), "cream", "hair", (5.1, 5.9, 7.1), role="detail", steps=5)
    f.slab("work", "work", [(0.0, 0.372), (0.16, 0.386), (0.156, 0.275), (0.006, 0.265)], 0.137, 0.217, "teal-flat", "wool-yarn", (5.5, 7.6, 6.6))
    f.orb("yarn-ball", "yarn-ball", (0.0, 0.466, -0.3), (0.05, 0.05, 0.05), "teal-flat", "wool-yarn", (8.5, 2.0, 1.5), steps=3)
    f.write(
        decisions(
            ("Pictogram 2.6 mm tall: a mustard bench on dark legs, an orange trunk wedge on teal legs, a cream head with a hair cap, the teal work and ball.", "Piktogramm von 2,6 mm Höhe: senfgelbe Bank auf dunklen Beinen, oranger Rumpfkeil auf petrolfarbenen Beinen, cremefarbener Kopf mit Haarkappe, das petrolfarbene Strickzeug und Knäuel."),
            ("Seated height, joints and the bench as measured; bench legs, planks, limbs and the work drawn at least 80 mm thick so they print.", "Sitzhöhe, Gelenke und die Bank wie gemessen; Bankbeine, Bretter, Glieder und das Strickzeug sind mindestens 80 mm dick gezeichnet, damit sie drucken."),
            ("Against 1:200 waist and chest are one cardigan on the torso, the bun is merged into the hair cap and the neck into head and cardigan; the back is a plank with one dip.", "Gegenüber 1:200 sind Taille und Brust eine Strickjacke am Oberkörper, der Dutt ist in die Haarkappe und der Hals in Kopf und Strickjacke eingerechnet; die Lehne ist ein Brett mit einer Einziehung."),
            ("Needles, neck and bun.", "Nadeln, Hals und Dutt."),
        ),
        decisions(
            ("The pictogram in the round: four bench legs, seat and back plank, one trunk loft, hips, one taper per limb bone, wedge shoes, head and hair ellipsoids, work plate and ball.", "Das Piktogramm als Körper: vier Bankbeine, Sitz- und Lehnenbrett, ein Rumpf-Loft, Hüfte, ein Kegel je Gliedknochen, Keilschuhe, Kopf- und Haarellipsoid, Strickplatte und Knäuel."),
            ("The bodies of the 1:500 drawing, number for number; everything at least 80 mm thick.", "Die Körper der Zeichnung 1:500, Zahl für Zahl; alles mindestens 80 mm dick."),
            ("The trunk is one loft of three sections.", "Der Rumpf ist ein Loft aus drei Schnitten."),
            ("Needles, neck, bun and every detail of the finer scales.", "Nadeln, Hals, Dutt und jedes Detail der feineren Massstäbe."),
        ),
    )


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        {"50": s50, "100": s100, "200": s200, "500": s500}[scale]()
