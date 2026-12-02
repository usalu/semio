"""🕴️ Retro standing adult at 1:100, 1:200 and 1:500: every number set by hand per scale (rest-pose world metres: x ahead, y up, z left; turned limbs in the frame of their bone).

Run: python3 standing-adult.py [100 200 500]
"""
import sys

from board import Atelier, Bench, arc, blob, mirror, taper, turn

ASSET, FOLDER = "standing-adult", "👤️humans/standing-adult"
E, F, P = "elevation", "front", "plan"
ALL = f"{E} {F} {P}"
SIDES = (("l", 1, 0), ("r", -1, 1))


def poster():
    a = Atelier(ASSET, FOLDER, 100)
    b = Bench(ASSET, FOLDER, 100)
    mitten = [(-0.03, 0), (-0.03, 0.02), (0.0, 0.025), (0.05, 0.034), (0.09, 0.024), (0.108, 0.0)]
    sock = [(0.345, 0), (0.345, 0.028), (0.404, 0.028), (0.404, 0)]
    for side, s, d in SIDES:
        z = s * 0.085
        limbs = [
            (f"thigh-{side}", f"thigh-{side}", taper(0.413, 0.084, 0.056), "teal-flat", "denim", 1 + d, "body", None),
            (f"shank-{side}", f"shank-{side}", taper(0.345, 0.056, 0.037), "teal-flat", "denim", 1.1 + d, "body", None),
            (f"sock-{side}", f"shank-{side}", sock, "mustard-flat", "cotton-sock", 1.05 + d, "body", None),
            (f"sleeve-{side}", f"arm-{side}", taper(0.314, 0.05, 0.039), "burnt-orange-flat", "fleece-sweatshirt", (6 if d else 0.5, 5, 5), "detail", None),
            (f"forearm-{side}", f"forearm-{side}", taper(0.225, 0.039, 0.03), "burnt-orange-flat", "fleece-sweatshirt", (6.1 if d else 0.51, 5.1, 5.1), "detail", None),
            (f"hand-{side}", f"hand-{side}", mitten, "cream", "skin", (5.9 if d else 0.49, 5.2, 4.9), "detail", 0.5),
        ]
        for id, bone, profile, swatch, material, order, role, flat in limbs:
            a.turned(ALL, id, bone, profile, swatch, order, role=role, **({"flat": flat} if flat else {}))
            b.turned(id, bone, profile, swatch, material, role=role, flat=flat)
        a.poly(E, f"shoe-{side}", f"foot-{side}", [(-0.064, 0.0), (0.15, 0.0), (0.15, 0.04), (0.04, 0.1), (-0.04, 0.105), (-0.066, 0.06)], "brown-black", 1.2 + d)
        a.poly(E, f"shoe-tip-{side}", f"toe-{side}", [(0.15, 0.0), (0.213, 0.0), (0.15, 0.04)], "brown-black", 1.21 + d)
        a.poly(F, f"shoe-{side}", f"foot-{side}", [(z - 0.046, 0.0), (z + 0.046, 0.0), (z + 0.03, 0.1), (z - 0.03, 0.1)], "brown-black", 2.5)
        a.poly(F, f"shoe-tip-{side}", f"toe-{side}", [(z - 0.044, 0.0), (z + 0.044, 0.0), (z + 0.03, 0.04), (z - 0.03, 0.04)], "brown-black", 2.6)
        a.poly(P, f"shoe-{side}", f"foot-{side}", [(-0.064, z - 0.03), (0.0, z - 0.046), (0.15, z - 0.044), (0.15, z + 0.044), (0.0, z + 0.046), (-0.064, z + 0.03)], "brown-black", 1)
        a.poly(P, f"shoe-tip-{side}", f"toe-{side}", [(0.15, z - 0.044), (0.213, z), (0.15, z + 0.044)], "brown-black", 1.01)
        b.along(f"shoe-{side}", f"foot-{side}", [(-0.066, 0.045, 0.045, 0.028, 3), (-0.04, 0.0525, 0.0525, 0.04, 4), (0.03, 0.05, 0.05, 0.046, 4), (0.09, 0.034, 0.034, 0.045, 4), (0.15, 0.02, 0.02, 0.044, 4)], "brown-black", "canvas-sneaker", z=z)
        b.along(f"shoe-tip-{side}", f"toe-{side}", [(0.145, 0.02, 0.02, 0.044, 4), (0.19, 0.011, 0.011, 0.022, 3), (0.213, 0.004, 0.004, 0.005, 2)], "brown-black", "canvas-sneaker", z=z)
        a.poly(F, f"eye-{side}", "head", arc(s * 0.03, 1.63, 0.01, 0.013, n=8), "brown-black", 6.2, role="detail")
        b.ball(f"eye-{side}", "head", (0.113, 1.632, s * 0.03), (0.007, 0.013, 0.01), "brown-black", "hair", role="detail")
    a.poly(E, "hips", "pelvis", [(-0.098, 0.8), (0.088, 0.8), (0.08, 0.985), (-0.09, 0.985)], "teal-flat", 3)
    a.poly(F, "hips", "pelvis", [(-0.168, 0.8), (0.168, 0.8), (0.16, 0.9), (0.122, 0.985), (-0.122, 0.985), (-0.16, 0.9)], "teal-flat", 3)
    a.poly(P, "hips", "pelvis", [(-0.098, -0.12), (-0.05, -0.165), (0.04, -0.165), (0.088, -0.12), (0.088, 0.12), (0.04, 0.165), (-0.05, 0.165), (-0.098, 0.12)], "teal-flat", 3)
    a.poly(E, "torso", "torso", [(-0.088, 0.97), (0.078, 0.97), (0.118, 1.36), (0.08, 1.46), (0.02, 1.49), (-0.07, 1.49), (-0.135, 1.43), (-0.15, 1.35)], "burnt-orange-flat", 4)
    a.poly(F, "torso", "torso", [(-0.118, 0.97), (0.118, 0.97), (0.203, 1.4), (0.185, 1.465), (0.07, 1.49), (-0.07, 1.49), (-0.185, 1.465), (-0.203, 1.4)], "burnt-orange-flat", 4)
    a.poly(P, "torso", "torso", blob([(-0.15, 0.0), (-0.13, -0.15), (-0.03, -0.2), (0.07, -0.16), (0.118, -0.06), (0.118, 0.06), (0.07, 0.16), (-0.03, 0.2), (-0.13, 0.15)], 4, 0.4), "burnt-orange-flat", 4)
    a.poly(E, "neck", "neck", [(-0.052, 1.45), (0.03, 1.45), (0.046, 1.59), (-0.034, 1.59)], "cream", 3.5, role="detail")
    a.poly(F, "neck", "neck", [(-0.045, 1.45), (0.045, 1.45), (0.04, 1.59), (-0.04, 1.59)], "cream", 3.5, role="detail")
    a.poly(P, "neck", "neck", arc(0.0, 0.0, 0.05, 0.05, n=10), "cream", 4.5, role="detail")
    a.poly(E, "collar", "torso", [(-0.075, 1.49), (0.03, 1.49), (0.062, 1.44), (0.01, 1.475)], "cream", 4.3, role="detail")
    a.poly(F, "collar", "torso", [(-0.07, 1.49), (0.0, 1.41), (0.07, 1.49), (0.04, 1.495), (0.0, 1.455), (-0.04, 1.495)], "cream", 4.3, role="detail")
    a.poly(F, "tie", "torso", [(0.0, 1.452), (0.03, 1.4), (0.012, 1.15), (0.0, 1.12), (-0.012, 1.15), (-0.03, 1.4)], "mustard-flat", 4.25)
    a.poly(P, "tie", "torso", [(0.085, -0.03), (0.122, 0.0), (0.085, 0.03)], "mustard-flat", 4.1)
    a.poly(E, "head", "head", [(-0.068, 1.63), (-0.062, 1.67), (-0.04, 1.7), (0.0, 1.715), (0.045, 1.715), (0.085, 1.7), (0.11, 1.67), (0.118, 1.645), (0.142, 1.6), (0.114, 1.59), (0.105, 1.555), (0.085, 1.528), (0.055, 1.515), (0.02, 1.52), (-0.02, 1.54), (-0.05, 1.575), (-0.064, 1.6)], "cream", 5, role="detail")
    half = [(0.0, 1.716), (0.058, 1.7), (0.079, 1.645), (0.07, 1.575), (0.035, 1.525), (0.0, 1.512)]
    a.poly(F, "head", "head", blob(half + mirror(half)[1:-1], 5, 0.45), "cream", 6, role="detail")
    a.poly(P, "head", "head", [(-0.068, 0.0), (-0.045, -0.062), (0.02, -0.079), (0.085, -0.062), (0.118, -0.02), (0.142, 0.0), (0.118, 0.02), (0.085, 0.062), (0.02, 0.079), (-0.045, 0.062)], "cream", 7, role="detail")
    a.poly(E, "hair", "head", [(0.1, 1.692), (0.085, 1.722), (0.04, 1.728), (-0.02, 1.722), (-0.06, 1.69), (-0.08, 1.64), (-0.075, 1.585), (-0.05, 1.56), (-0.035, 1.61), (0.0, 1.648), (0.05, 1.665), (0.085, 1.668)], "brown-black", 5.1, role="detail")
    a.poly(F, "hair", "head", [(-0.079, 1.62), (-0.086, 1.69), (-0.045, 1.725), (0.0, 1.728), (0.045, 1.725), (0.086, 1.69), (0.079, 1.62), (0.06, 1.668), (0.01, 1.678), (-0.04, 1.662)], "brown-black", 6.1, role="detail")
    a.poly(P, "hair", "head", [(-0.075, 0.0), (-0.05, -0.066), (0.02, -0.084), (0.075, -0.06), (0.097, 0.0), (0.075, 0.06), (0.02, 0.084), (-0.05, 0.066)], "brown-black", 7.1, role="detail")
    a.poly(E, "eye", "head", arc(0.088, 1.632, 0.01, 0.013, n=8), "brown-black", 5.2, role="detail")
    a.write(
        {
            "essence": {"en": "Mid-century advertising figure as a poster cut-out: inverted-triangle burnt-orange torso on tapered teal legs, pointed shoes, a pebble head with nose and quiff in one outline, a mustard tie and socks.", "de": "Werbefigur der Jahrhundertmitte als Plakatschnitt: gebranntoranger Oberkörper als umgekehrtes Dreieck auf konischen petrolfarbenen Beinen, spitze Schuhe, Kieselkopf mit Nase und Tolle in einem Umriss, senfgelbe Krawatte und Socken."},
            "proportions": {"en": "Stature 1.72 m, joints, limb lengths and foot length as measured; shoulders 0.41 m, waist 0.24 m; limbs taper by a third from joint to joint.", "de": "Körperhöhe 1,72 m, Gelenke, Gliederlängen und Fusslänge wie gemessen; Schultern 0,41 m, Taille 0,24 m; die Glieder verjüngen sich von Gelenk zu Gelenk um ein Drittel."},
            "simplified": {"en": "Against 1:50: the nose is part of the head outline, hair and quiff are one cap, head and hair are straight cuts; every ink is solid: no part of the figure is 3 mm deep on paper, so none carries a halftone.", "de": "Gegenüber 1:50: die Nase ist Teil des Kopfumrisses, Haar und Tolle sind eine Kappe, Kopf und Haar sind gerade Schnitte; jede Farbe ist Vollton: kein Teil der Figur ist auf dem Papier 3 mm tief, also trägt keines einen Raster."},
            "omitted": {"en": "Belt, mouth, the nose of the front view, the parting of the plan; fingers, ears, folds.", "de": "Gürtel, Mund, die Nase der Vorderansicht, der Scheitel des Grundrisses; Finger, Ohren, Falten."},
        }
    )
    b.upright("hips", "pelvis", [(0.8, -0.005, 0.093, 0.168, 5), (0.9, -0.005, 0.092, 0.16, 5), (0.985, -0.005, 0.085, 0.122, 5)], "teal-flat", "denim")
    b.upright("torso", "torso", [(0.97, -0.005, 0.083, 0.118, 3.5), (1.16, -0.012, 0.108, 0.156, 3.5), (1.36, -0.016, 0.134, 0.197, 3.5), (1.42, -0.02, 0.125, 0.203, 3.5), (1.47, -0.02, 0.09, 0.18, 3.5), (1.49, -0.02, 0.05, 0.08, 3)], "burnt-orange-flat", "fleece-sweatshirt")
    b.lathe("neck", "neck", (-0.011, 1.44, 0), (0.008, 1.6, 0), [(0, 0), (0, 0.042), (0.16, 0.04), (0.16, 0)], "cream", "skin", role="detail")
    b.lathe("collar", "torso", (-0.011, 1.44, 0), (0.008, 1.6, 0), [(0.03, 0.03), (0.03, 0.078), (0.06, 0.064), (0.075, 0.045), (0.075, 0.03), (0.03, 0.03)], "cream", "fleece-sweatshirt", role="detail")
    b.plate("tie", "torso", "yz", [(1.452, 0.0), (1.4, 0.03), (1.15, 0.012), (1.12, 0.0), (1.15, -0.012), (1.4, -0.03)], 0.1, 0.122, "mustard-flat", "fleece-sweatshirt", rotation=turn("z", -3.8), pivot=(0.1, 1.4, 0))
    b.ball("head", "head", (0.027, 1.616, 0), (0.095, 0.101, 0.079), "cream", "skin", role="detail")
    b.plate("nose", "head", "xy", [(0.114, 1.648), (0.142, 1.6), (0.11, 1.588)], -0.015, 0.015, "cream", "skin", role="detail")
    b.ball("hair", "head", (0.004, 1.652, 0), (0.09, 0.078, 0.085), "brown-black", "hair", role="detail", rotation=turn("z", 8))
    b.write(
        {
            "essence": {"en": "The poster figure in the round: an inverted-wedge torso on tapered legs, every limb turned like a table leg, pointed shoes, a pebble head with a nose wedge and one hair cap, a mustard tie.", "de": "Die Plakatfigur als Körper: Keiloberkörper auf konischen Beinen, jedes Glied wie ein Tischbein gedrechselt, spitze Schuhe, Kieselkopf mit Nasenkeil und einer Haarkappe, senfgelbe Krawatte."},
            "proportions": {"en": "Stature 1.72 m, joints of the rig; exactly the turned bodies of the drawing of 1:100.", "de": "Körperhöhe 1,72 m, Gelenke des Rigs; genau die gedrechselten Körper der Zeichnung 1:100."},
            "simplified": {"en": "Against 1:50: hair cap and quiff are one tilted ellipsoid, the shoe has five stations, the hips three.", "de": "Gegenüber 1:50: Haarkappe und Tolle sind ein geneigtes Ellipsoid, der Schuh hat fünf Spanten, die Hüfte drei."},
            "omitted": {"en": "Belt, mouth, quiff as its own body; fingers, ears, folds.", "de": "Gürtel, Mund, Tolle als eigener Körper; Finger, Ohren, Falten."},
        }
    )


def stencil():
    a = Atelier(ASSET, FOLDER, 200, pen=0.1)
    b = Bench(ASSET, FOLDER, 200)
    for side, s, d in SIDES:
        z = s * 0.085
        limbs = [
            (f"thigh-{side}", f"thigh-{side}", [(-0.05, 0), (0.0, 0.084), (0.413, 0.056), (0.413, 0)], "teal-flat", "denim", 1 + d, "body", None),
            (f"shank-{side}", f"shank-{side}", [(-0.035, 0), (0.0, 0.056), (0.404, 0.04), (0.404, 0)], "teal-flat", "denim", 1.1 + d, "body", None),
            (f"sleeve-{side}", f"arm-{side}", [(-0.03, 0), (0.0, 0.05), (0.314, 0.04), (0.314, 0)], "burnt-orange-flat", "fleece-sweatshirt", (6 if d else 0.5, 5, 5), "detail", None),
            (f"forearm-{side}", f"forearm-{side}", [(-0.025, 0), (0.0, 0.04), (0.247, 0.03), (0.247, 0)], "burnt-orange-flat", "fleece-sweatshirt", (6.1 if d else 0.51, 5.1, 5.1), "detail", None),
            (f"hand-{side}", f"hand-{side}", [(-0.01, 0), (0.0, 0.028), (0.06, 0.032), (0.1, 0)], "cream", "skin", (5.9 if d else 0.49, 5.2, 4.9), "detail", 0.6),
        ]
        for id, bone, profile, swatch, material, order, role, flat in limbs:
            a.turned(ALL, id, bone, profile, swatch, order, role=role, **({"flat": flat} if flat else {}))
            b.turned(id, bone, profile, swatch, material, role=role, flat=flat)
        a.poly(E, f"shoe-{side}", f"foot-{side}", [(-0.064, 0.0), (0.213, 0.0), (0.14, 0.05), (0.03, 0.105), (-0.045, 0.105), (-0.066, 0.05)], "brown-black", 1.2 + d)
        a.poly(F, f"shoe-{side}", f"foot-{side}", [(z - 0.048, 0.0), (z + 0.048, 0.0), (z + 0.03, 0.1), (z - 0.03, 0.1)], "brown-black", 2.5)
        a.poly(P, f"shoe-{side}", f"foot-{side}", [(-0.064, z - 0.035), (0.02, z - 0.048), (0.15, z - 0.044), (0.213, z), (0.15, z + 0.044), (0.02, z + 0.048), (-0.064, z + 0.035)], "brown-black", 1)
        b.along(f"shoe-{side}", f"foot-{side}", [(-0.066, 0.05, 0.05, 0.035, 3), (0.0, 0.0525, 0.0525, 0.048, 4), (0.1, 0.035, 0.035, 0.046, 4), (0.213, 0.006, 0.006, 0.008, 2)], "brown-black", "canvas-sneaker", z=z)
    a.poly(E, "hips", "pelvis", [(-0.098, 0.8), (0.088, 0.8), (0.08, 0.985), (-0.09, 0.985)], "teal-flat", 3)
    a.poly(F, "hips", "pelvis", [(-0.168, 0.8), (0.168, 0.8), (0.125, 0.985), (-0.125, 0.985)], "teal-flat", 3)
    a.poly(P, "hips", "pelvis", [(-0.098, -0.13), (-0.03, -0.168), (0.088, -0.13), (0.088, 0.13), (-0.03, 0.168), (-0.098, 0.13)], "teal-flat", 3)
    a.poly(E, "torso", "torso", [(-0.088, 0.97), (0.078, 0.97), (0.118, 1.38), (0.05, 1.5), (-0.09, 1.5), (-0.15, 1.38)], "burnt-orange-flat", 4)
    a.poly(F, "torso", "torso", [(-0.118, 0.97), (0.118, 0.97), (0.205, 1.42), (0.15, 1.5), (-0.15, 1.5), (-0.205, 1.42)], "burnt-orange-flat", 4)
    a.poly(P, "torso", "torso", [(-0.15, 0.0), (-0.12, -0.16), (0.0, -0.205), (0.118, -0.1), (0.118, 0.1), (0.0, 0.205), (-0.12, 0.16)], "burnt-orange-flat", 4)
    a.poly(F, "tie", "torso", [(0.0, 1.47), (0.035, 1.4), (0.0, 1.12), (-0.035, 1.4)], "mustard-flat", 4.25)
    a.poly(P, "tie", "torso", [(0.085, -0.035), (0.127, 0.0), (0.085, 0.035)], "mustard-flat", 4.1)
    a.poly(E, "head", "head", [(-0.068, 1.63), (-0.045, 1.7), (0.02, 1.716), (0.09, 1.695), (0.118, 1.645), (0.14, 1.6), (0.105, 1.56), (0.06, 1.5), (0.0, 1.51), (-0.055, 1.565)], "cream", 5, role="detail")
    a.poly(F, "head", "head", [(0.0, 1.716), (0.06, 1.698), (0.08, 1.64), (0.066, 1.56), (0.03, 1.505), (-0.03, 1.505), (-0.066, 1.56), (-0.08, 1.64), (-0.06, 1.698)], "cream", 6, role="detail")
    a.poly(P, "head", "head", [(-0.068, 0.0), (-0.04, -0.066), (0.03, -0.08), (0.1, -0.05), (0.14, 0.0), (0.1, 0.05), (0.03, 0.08), (-0.04, 0.066)], "cream", 7, role="detail")
    a.poly(E, "hair", "head", [(0.1, 1.69), (0.05, 1.728), (-0.03, 1.722), (-0.075, 1.67), (-0.075, 1.585), (-0.05, 1.56), (-0.02, 1.63), (0.05, 1.665)], "brown-black", 5.1, role="detail")
    a.poly(F, "hair", "head", [(-0.08, 1.62), (-0.085, 1.695), (-0.03, 1.728), (0.03, 1.728), (0.085, 1.695), (0.08, 1.62), (0.04, 1.672), (-0.04, 1.672)], "brown-black", 6.1, role="detail")
    a.poly(P, "hair", "head", [(-0.075, 0.0), (-0.045, -0.07), (0.03, -0.084), (0.085, -0.05), (0.097, 0.0), (0.085, 0.05), (0.03, 0.084), (-0.045, 0.07)], "brown-black", 7.1, role="detail")
    a.write(
        {
            "essence": {"en": "Mid-century figure as a stencil of 9 mm: a burnt-orange wedge on tapered teal legs, pointed dark shoes, a cream pebble head under a dark cap, a mustard tie as a sliver.", "de": "Figur der Jahrhundertmitte als Schablone von 9 mm: ein gebranntoranger Keil auf konischen petrolfarbenen Beinen, spitze dunkle Schuhe, cremefarbener Kieselkopf unter dunkler Kappe, senfgelbe Krawatte als Splitter."},
            "proportions": {"en": "Stature 1.72 m, joints and limb lengths as measured; shoulders 0.41 m, waist 0.24 m; the thinnest limb is 60 mm, the tie 70 mm wide so it prints at 0.35 mm.", "de": "Körperhöhe 1,72 m, Gelenke und Gliederlängen wie gemessen; Schultern 0,41 m, Taille 0,24 m; das dünnste Glied misst 60 mm, die Krawatte ist 70 mm breit, damit sie mit 0,35 mm druckt."},
            "simplified": {"en": "Against 1:100: the sock is gone into the shank, shoe and toe are one wedge on the foot, neck and collar are gone under the head, torso, head and hair are six to ten straight cuts; every ink solid.", "de": "Gegenüber 1:100: die Socke ist im Unterschenkel aufgegangen, Schuh und Zehe sind ein Keil am Fuss, Hals und Kragen sind unter dem Kopf verschwunden, Oberkörper, Kopf und Haar bestehen aus sechs bis zehn geraden Schnitten; jede Farbe im Vollton."},
            "omitted": {"en": "Eyes, socks, neck, collar, belt; fingers, ears, folds.", "de": "Augen, Socken, Hals, Kragen, Gürtel; Finger, Ohren, Falten."},
        }
    )
    b.upright("hips", "pelvis", [(0.8, -0.005, 0.093, 0.168, 5), (0.985, -0.005, 0.085, 0.125, 5)], "teal-flat", "denim")
    b.upright("torso", "torso", [(0.97, -0.005, 0.083, 0.118, 3.5), (1.38, -0.016, 0.134, 0.205, 3.5), (1.46, -0.02, 0.1, 0.17, 3.5), (1.5, -0.02, 0.07, 0.15, 3.5)], "burnt-orange-flat", "fleece-sweatshirt")
    b.plate("tie", "torso", "yz", [(1.47, 0.0), (1.4, 0.035), (1.12, 0.0), (1.4, -0.035)], 0.1, 0.127, "mustard-flat", "fleece-sweatshirt", rotation=turn("z", -3.8), pivot=(0.1, 1.4, 0))
    b.ball("head", "head", (0.027, 1.61, 0), (0.095, 0.106, 0.08), "cream", "skin", role="detail")
    b.plate("nose", "head", "xy", [(0.11, 1.65), (0.14, 1.6), (0.105, 1.57)], -0.02, 0.02, "cream", "skin", role="detail")
    b.ball("hair", "head", (0.003, 1.652, 0), (0.09, 0.078, 0.085), "brown-black", "hair", role="detail")
    b.write(
        {
            "essence": {"en": "The stencil figure in the round: a wedge torso on turned legs, flat mitten hands, wedge shoes, a pebble head with a nose wedge under a hair cap, a tie plate.", "de": "Die Schablonenfigur als Körper: Keiloberkörper auf gedrechselten Beinen, flache Fäustlinge, Keilschuhe, Kieselkopf mit Nasenkeil unter einer Haarkappe, Krawattenplatte."},
            "proportions": {"en": "Stature 1.72 m, joints of the rig; the turned bodies of the drawing of 1:200, nose wedge 40 mm thick.", "de": "Körperhöhe 1,72 m, Gelenke des Rigs; die gedrechselten Körper der Zeichnung 1:200, Nasenkeil 40 mm dick."},
            "simplified": {"en": "Against 1:100: one shoe body per foot, no sock, neck, collar or eyes; hips of two stations, torso of four.", "de": "Gegenüber 1:100: ein Schuhkörper je Fuss, keine Socke, kein Hals, kein Kragen, keine Augen; Hüfte aus zwei Spanten, Oberkörper aus vier."},
            "omitted": {"en": "Eyes, socks, neck, collar, belt; fingers, ears, folds.", "de": "Augen, Socken, Hals, Kragen, Gürtel; Finger, Ohren, Falten."},
        }
    )


def pictogram():
    a = Atelier(ASSET, FOLDER, 500, pen=0.07)
    b = Bench(ASSET, FOLDER, 500)
    for side, s, d in SIDES:
        z = s * 0.085
        limbs = [
            (f"thigh-{side}", f"thigh-{side}", [(-0.04, 0), (0.0, 0.084), (0.413, 0.052), (0.413, 0)], "teal-flat", "denim", 1 + d, "body"),
            (f"shank-{side}", f"shank-{side}", [(-0.03, 0), (0.0, 0.052), (0.404, 0.04), (0.404, 0)], "teal-flat", "denim", 1.1 + d, "body"),
            (f"sleeve-{side}", f"arm-{side}", [(-0.03, 0), (0.0, 0.052), (0.314, 0.042), (0.314, 0)], "burnt-orange-flat", "fleece-sweatshirt", (6 if d else 0.5, 5, 5), "detail"),
            (f"forearm-{side}", f"forearm-{side}", [(-0.02, 0), (0.0, 0.042), (0.3, 0.04), (0.345, 0)], "burnt-orange-flat", "fleece-sweatshirt", (6.1 if d else 0.51, 5.1, 5.1), "detail"),
        ]
        for id, bone, profile, swatch, material, order, role in limbs:
            a.turned(ALL, id, bone, profile, swatch, order, role=role)
            b.turned(id, bone, profile, swatch, material, role=role)
        a.poly(E, f"shoe-{side}", f"foot-{side}", [(-0.066, 0.0), (0.213, 0.0), (0.1, 0.09), (-0.05, 0.105)], "brown-black", 1.2 + d)
        a.poly(F, f"shoe-{side}", f"foot-{side}", [(z - 0.05, 0.0), (z + 0.05, 0.0), (z + 0.04, 0.1), (z - 0.04, 0.1)], "brown-black", 2.5)
        a.poly(P, f"shoe-{side}", f"foot-{side}", [(-0.066, z - 0.05), (0.15, z - 0.05), (0.213, z), (0.15, z + 0.05), (-0.066, z + 0.05)], "brown-black", 1)
        b.along(f"shoe-{side}", f"foot-{side}", [(-0.066, 0.05, 0.05, 0.045, 4), (0.05, 0.05, 0.05, 0.05, 4), (0.213, 0.01, 0.01, 0.012, 2)], "brown-black", "canvas-sneaker", z=z)
    a.poly(E, "hips", "pelvis", [(-0.098, 0.8), (0.088, 0.8), (0.08, 0.985), (-0.09, 0.985)], "teal-flat", 3)
    a.poly(F, "hips", "pelvis", [(-0.168, 0.8), (0.168, 0.8), (0.125, 0.985), (-0.125, 0.985)], "teal-flat", 3)
    a.poly(P, "hips", "pelvis", [(-0.098, -0.168), (0.088, -0.168), (0.088, 0.168), (-0.098, 0.168)], "teal-flat", 3)
    a.poly(E, "torso", "torso", [(-0.088, 0.97), (0.078, 0.97), (0.118, 1.4), (0.03, 1.5), (-0.08, 1.5), (-0.15, 1.4)], "burnt-orange-flat", 4)
    a.poly(F, "torso", "torso", [(-0.118, 0.97), (0.118, 0.97), (0.205, 1.44), (0.12, 1.5), (-0.12, 1.5), (-0.205, 1.44)], "burnt-orange-flat", 4)
    a.poly(P, "torso", "torso", [(-0.15, -0.1), (-0.05, -0.205), (0.118, -0.1), (0.118, 0.1), (-0.05, 0.205), (-0.15, 0.1)], "burnt-orange-flat", 4)
    a.poly(E, "head", "head", [(-0.068, 1.62), (-0.03, 1.705), (0.06, 1.712), (0.118, 1.65), (0.132, 1.6), (0.07, 1.5), (-0.02, 1.51)], "cream", 5, role="detail")
    a.poly(F, "head", "head", [(0.0, 1.714), (0.07, 1.69), (0.08, 1.6), (0.04, 1.505), (-0.04, 1.505), (-0.08, 1.6), (-0.07, 1.69)], "cream", 6, role="detail")
    a.poly(P, "head", "head", [(-0.068, 0.0), (-0.02, -0.07), (0.08, -0.07), (0.132, 0.0), (0.08, 0.07), (-0.02, 0.07)], "cream", 7, role="detail")
    a.poly(E, "hair", "head", [(0.09, 1.7), (0.0, 1.728), (-0.06, 1.7), (-0.085, 1.62), (-0.05, 1.56), (-0.01, 1.64), (0.06, 1.668)], "brown-black", 5.1)
    a.poly(F, "hair", "head", [(-0.085, 1.62), (-0.075, 1.7), (0.0, 1.728), (0.075, 1.7), (0.085, 1.62), (0.0, 1.675)], "brown-black", 6.1)
    a.poly(P, "hair", "head", [(-0.085, 0.0), (-0.04, -0.08), (0.05, -0.075), (0.085, 0.0), (0.05, 0.075), (-0.04, 0.08)], "brown-black", 7.1)
    a.write(
        {
            "essence": {"en": "Mid-century figure as a pictogram of 3.4 mm: an orange wedge on two teal tapers, dark wedge shoes, a cream dot of a head under a dark cap.", "de": "Figur der Jahrhundertmitte als Piktogramm von 3,4 mm: ein oranger Keil auf zwei petrolfarbenen Kegeln, dunkle Keilschuhe, ein cremefarbener Punkt als Kopf unter dunkler Kappe."},
            "proportions": {"en": "Stature 1.72 m, joints and limb lengths as measured; no limb is thinner than 80 mm (0.16 mm on paper): shanks 104 to 80 mm, forearms 84 to 80 mm.", "de": "Körperhöhe 1,72 m, Gelenke und Gliederlängen wie gemessen; kein Glied ist dünner als 80 mm (0,16 mm auf dem Papier): Unterschenkel 104 bis 80 mm, Unterarme 84 bis 80 mm."},
            "simplified": {"en": "Against 1:200: the hand is the rounded end of the forearm, the tie and the nose wedge are gone, shoes are four cuts, head and hair six or seven; three inks and cream, all solid.", "de": "Gegenüber 1:200: die Hand ist das gerundete Ende des Unterarms, Krawatte und Nasenkeil sind entfallen, die Schuhe bestehen aus vier Schnitten, Kopf und Haar aus sechs oder sieben; drei Farben und Creme, alle im Vollton."},
            "omitted": {"en": "Hands as their own shape, tie, face; everything finer.", "de": "Hände als eigene Form, Krawatte, Gesicht; alles Feinere."},
        }
    )
    b.upright("hips", "pelvis", [(0.8, -0.005, 0.093, 0.168, 5), (0.985, -0.005, 0.085, 0.125, 5)], "teal-flat", "denim")
    b.upright("torso", "torso", [(0.97, -0.005, 0.083, 0.118, 3.5), (1.4, -0.016, 0.134, 0.205, 3.5), (1.5, -0.025, 0.055, 0.12, 3.5)], "burnt-orange-flat", "fleece-sweatshirt")
    b.ball("head", "head", (0.032, 1.608, 0), (0.1, 0.106, 0.08), "cream", "skin", role="detail")
    b.ball("hair", "head", (0.0, 1.655, 0), (0.086, 0.074, 0.085), "brown-black", "hair")
    b.write(
        {
            "essence": {"en": "The pictogram figure in the round: a wedge torso and hips, eight turned limb tapers, two shoe wedges, a head ball under a hair cap; fourteen solids.", "de": "Die Piktogrammfigur als Körper: Keiloberkörper und Hüfte, acht gedrechselte Gliederkegel, zwei Schuhkeile, eine Kopfkugel unter einer Haarkappe; vierzehn Körper."},
            "proportions": {"en": "Stature 1.72 m, joints of the rig; the turned bodies of the drawing of 1:500, none thinner than 80 mm.", "de": "Körperhöhe 1,72 m, Gelenke des Rigs; die gedrechselten Körper der Zeichnung 1:500, keiner dünner als 80 mm."},
            "simplified": {"en": "Against 1:200: no hands, tie or nose; torso of three stations, shoes of three.", "de": "Gegenüber 1:200: keine Hände, keine Krawatte, keine Nase; Oberkörper aus drei Spanten, Schuhe aus drei."},
            "omitted": {"en": "Hands, tie, face; everything finer.", "de": "Hände, Krawatte, Gesicht; alles Feinere."},
        }
    )


if __name__ == "__main__":
    makers = {"100": poster, "200": stencil, "500": pictogram}
    for name in sys.argv[1:] or list(makers):
        makers[name]()
