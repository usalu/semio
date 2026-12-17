"""🐿️ Red squirrel at 1:200 (0.85 x 1.0 mm) and 1:500 (0.34 x 0.39 mm): the arched little body under a bushy tail as large as itself.

Usage: python3 🧰️red-squirrel.py [200] [500]
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from importlib import import_module

kit = import_module("🧰️b02_kit")
text = kit.text
ALONG = (0, -0.70711, 0, 0.70711)
EAR = (-0.683, -0.183, -0.183, 0.683)


def build(scale):
    d = kit.Drawing("🐕️animals/red-squirrel", scale)
    fine = scale == 200
    # trunk: rump, loin and chest overlap so the back can arch and stretch
    if fine:
        d.part("rump", "spine-r", 0.38, "fur-back", [(-0.010, -0.0004, 0, 0.007, 0.007), (0.002, 0, 0, 0.023, 0.026), (0.019, 0, 0, 0.0255, 0.030), (0.036, 0, 0, 0.0265, 0.0315), (0.0465, 0, 0, 0.0235, 0.028)], z=(2.05, 1.7, 1.8), q=ALONG)
        d.part("loin", "abdominal-wall", 0.38, "fur-back", [(-0.008, -0.0146, 0, 0.0235, 0.028), (0.0335, -0.0146, 0, 0.025, 0.0285), (0.0485, -0.0146, 0, 0.021, 0.0235), (0.0545, -0.0146, 0, 0.015, 0.0165), (0.059, -0.0146, 0, 0.0045, 0.005)], z=(2.06, 1.75, 1.82), q=ALONG)
        d.part("chest", "chest-wall", 0.4, "fur-back", [(-0.0255, 0, 0, 0.0045, 0.005), (-0.015, 0, 0, 0.021, 0.0235), (0.034, 0.0006, 0, 0.024, 0.026), (0.0725, 0.0053, 0, 0.016, 0.016), (0.0795, 0.006, 0, 0.0033, 0.0034)], z=(2.15, 1.8, 2.1), q=ALONG)
        # white underside in three patches, one per trunk mass
        d.part("belly-rump", "spine-r", 0.92, "fur-belly", [(0.003, -0.021, 0, 0.006, 0.006), (0.0105, -0.018, 0, 0.013, 0.0125), (0.0385, -0.0154, 0, 0.018, 0.0163), (0.0465, -0.0152, 0, 0.016, 0.0146)], z=(2.2, 2.3, 1.7), q=ALONG)
        d.part("belly-loin", "abdominal-wall", 0.92, "fur-belly", [(-0.008, -0.030, 0, 0.016, 0.0147), (0.0335, -0.0296, 0, 0.018, 0.0156), (0.0415, -0.0296, 0, 0.015, 0.013), (0.047, -0.0296, 0, 0.0031, 0.0027)], z=(2.21, 2.32, 1.72), q=ALONG)
        d.part("belly", "chest-wall", 0.92, "fur-belly", [(-0.0138, -0.015, 0, 0.0031, 0.0027), (-0.010, -0.015, 0, 0.0126, 0.0108), (-0.003, -0.015, 0, 0.0176, 0.0152), (0.034, -0.0132, 0, 0.0174, 0.0142), (0.084, -0.002, 0, 0.005, 0.005)], z=(2.25, 2.35, 1.75), q=ALONG)
        d.part("neck", "neck", 0.38, "head-fur", [(-0.0168, 0, 0, 0.0032, 0.0032), (-0.012, 0, 0, 0.013, 0.013), (0.012, 0.0005, 0, 0.018, 0.0185), (0.0355, 0.0026, 0, 0.012, 0.012), (0.040, 0.003, 0, 0.003, 0.003)], z=(2.35, 2.6, 2.95), q=ALONG)
        d.part("head", "head", 0.4, ["head-fur", "nose", "eyes"], [(-0.0148, 0.003, 0, 0.003, 0.003), (-0.008, 0.003, 0, 0.0156, 0.015), (0.029, 0.004, 0, 0.0188, 0.0173), (0.052, 0, 0, 0.009, 0.0085), (0.0566, 0, 0, 0.0017, 0.0016)], z=(2.5, 3.05, 2.65), q=ALONG)
        # tufted ears stand on the head
        ear = [(0.008, 0.015, -0.0124, 0.0066, 0.0028), (0.0065, 0.0238, -0.0138, 0.008, 0.0027), (0.0045, 0.0365, -0.0158, 0.0056, 0.0019), (0.003, 0.046, -0.0174, 0.001, 0.0008)]
        d.part("ear", "head", 0.3, "ears", ear, z=(2.65, 2.8, 3.05), q=EAR)
        d.part("far-ear", "head", 0.3, "ears", ear, z=(1.6, 2.9, 3.15), q=EAR, far=True)
    else:
        d.part("rump", "spine-r", 0.38, "fur-back", [(-0.010, -0.0004, 0, 0.008, 0.008), (-0.002, 0, 0, 0.018, 0.020), (0.0385, 0, 0, 0.025, 0.028), (0.0465, 0, 0, 0.0225, 0.0255)], z=(2.05, 1.7, 1.8), q=ALONG)
        d.part("loin", "abdominal-wall", 0.38, "fur-back", [(-0.008, -0.0146, 0, 0.022, 0.025), (0.039, -0.0146, 0, 0.0245, 0.0275), (0.052, -0.0146, 0, 0.0175, 0.0195), (0.059, -0.0146, 0, 0.0045, 0.005)], z=(2.06, 1.75, 1.82), q=ALONG)
        d.part("chest", "chest-wall", 0.4, "fur-back", [(-0.0255, 0, 0, 0.004, 0.005), (0, 0, 0, 0.025, 0.0285), (0.034, 0.0006, 0, 0.024, 0.026), (0.0695, 0.005, 0, 0.0175, 0.018), (0.0795, 0.006, 0, 0.0035, 0.0035)], z=(2.15, 1.8, 2.1), q=ALONG)
        # the white underside keeps its three patches, each with fewer sections
        d.part("belly-rump", "spine-r", 0.92, "fur-belly", [(0.003, -0.021, 0, 0.006, 0.006), (0.020, -0.016, 0, 0.0174, 0.016), (0.0465, -0.0152, 0, 0.016, 0.0145)], z=(2.2, 2.3, 1.7), q=ALONG)
        d.part("belly-loin", "abdominal-wall", 0.92, "fur-belly", [(-0.008, -0.030, 0, 0.016, 0.0146), (0.036, -0.0296, 0, 0.0176, 0.015), (0.0473, -0.0296, 0, 0.003, 0.0027)], z=(2.21, 2.32, 1.72), q=ALONG)
        d.part("belly", "chest-wall", 0.92, "fur-belly", [(-0.0138, -0.015, 0, 0.003, 0.0027), (0, -0.015, 0, 0.018, 0.0155), (0.034, -0.013, 0, 0.0175, 0.014), (0.084, -0.002, 0, 0.005, 0.005)], z=(2.25, 2.35, 1.75), q=ALONG)
        d.part("neck", "neck", 0.38, "head-fur", [(-0.0168, 0, 0, 0.0032, 0.0032), (0, 0, 0, 0.0184, 0.0188), (0.031, 0.002, 0, 0.016, 0.016), (0.040, 0.003, 0, 0.003, 0.003)], z=(2.35, 2.6, 2.95), q=ALONG)
        d.part("head", "head", 0.4, ["head-fur", "nose", "eyes"], [(-0.0148, 0.003, 0, 0.003, 0.003), (-0.008, 0.003, 0, 0.0155, 0.015), (0.016, 0.005, 0, 0.021, 0.019), (0.046, 0.0006, 0, 0.0125, 0.011), (0.0566, 0, 0, 0.0017, 0.0016)], z=(2.5, 3.05, 2.65), q=ALONG)
        ear = [(0.008, 0.015, -0.0124, 0.0066, 0.0028), (0.0058, 0.0286, -0.0146, 0.0078, 0.0025), (0.003, 0.046, -0.0174, 0.001, 0.0008)]
        d.part("ear", "head", 0.3, "ears", ear, z=(2.65, 2.8, 3.05), q=EAR)
        d.part("far-ear", "head", 0.3, "ears", ear, z=(1.6, 2.9, 3.15), q=EAR, far=True)
    # bushy tail: six links (along the bone, half width, half depth), each a rounded bolster that swells to the fourth link and ends in a point
    tail = {
        200: [[(-0.005, 0.002, 0.0017), (0, 0.005, 0.0042), (0.015, 0.0085, 0.0066), (0.028, 0.0146, 0.0098), (0.036, 0.011, 0.0075)],
              [(-0.010, 0.004, 0.003), (-0.003, 0.0135, 0.0092), (0.012, 0.019, 0.0135), (0.031, 0.0234, 0.0166), (0.0486, 0.0125, 0.009)],
              [(-0.0166, 0.006, 0.0045), (-0.006, 0.0215, 0.0152), (0.012, 0.025, 0.0175), (0.032, 0.0264, 0.0192), (0.0494, 0.014, 0.0105)],
              [(-0.0194, 0.007, 0.005), (-0.006, 0.0245, 0.018), (0.014, 0.0284, 0.0205), (0.038, 0.0245, 0.0195), (0.054, 0.013, 0.0105)],
              [(-0.020, 0.0065, 0.0055), (-0.008, 0.023, 0.0185), (0.006, 0.025, 0.0198), (0.030, 0.019, 0.0155), (0.0452, 0.0135, 0.011)],
              [(-0.0152, 0.005, 0.004), (-0.004, 0.018, 0.0146), (0.008, 0.0175, 0.0135), (0.022, 0.0105, 0.008), (0.037, 0.002, 0.0016)]],
        # at 1:500 the standing brush locks widen the third and fourth link
        500: [[(-0.005, 0.002, 0.0017), (0.002, 0.0055, 0.0045), (0.028, 0.0146, 0.0098), (0.036, 0.0105, 0.007)],
              [(-0.010, 0.0045, 0.0032), (0, 0.0146, 0.010), (0.031, 0.0234, 0.0166), (0.0486, 0.012, 0.0085)],
              [(-0.0166, 0.0065, 0.005), (0, 0.0236, 0.0166), (0.030, 0.030, 0.0192), (0.0494, 0.0135, 0.010)],
              [(-0.0194, 0.0075, 0.0055), (0, 0.0263, 0.0194), (0.028, 0.032, 0.0205), (0.054, 0.0125, 0.010)],
              [(-0.020, 0.007, 0.006), (0, 0.0248, 0.0198), (0.028, 0.020, 0.016), (0.0452, 0.013, 0.0105)],
              [(-0.0152, 0.0055, 0.0045), (0, 0.0189, 0.015), (0.018, 0.012, 0.009), (0.037, 0.002, 0.0016)]],
    }[scale]
    for i, rows in enumerate(tail):
        d.part("tail-%d" % (i + 1), "tail-%d" % (i + 1), 0.3, "tail-fur", [(u, 0, 0, rw, rv) for u, rw, rv in rows], z=(1.7, 1, 2.4), q=ALONG)
    for side, far in (("near", False), ("far", True)):
        n = "f" if far else "n"
        fur, skin = (0.5, 0.6) if far else (0.35, 0.45)
        ze = (1.3, 1.5, 1.65, 1, 1.4, 1.2) if far else (2.95, 2.75, 2.55, 3.2, 2.85, 3.0)
        zf = (2.2, 2.4, 3.0, 1.6, 1.4, 1.95) if far else (2.5, 2.7, 3.2, 1.5, 1.3, 1.9)
        zp = (2.3, 2.0, 2.55, 1.6, 1.4, 1.05) if far else (2.2, 1.9, 2.6, 1.5, 1.3, 1.0)
        if fine:
            d.part(side + "-arm", "arm-" + n, fur, "arms-fur", [(-0.0089, -0.0006, 0.0031, 0.0012, 0.002), (-0.0038, -0.0006, 0.0031, 0.0063, 0.0104), (0.022, -0.001, 0.0002, 0.0065, 0.0084), (0.0425, 0, 0, 0.0047, 0.0058), (0.046, 0, 0, 0.0009, 0.0011)], z=(ze[0], zf[0], zp[0]), q=ALONG, far=far)
            d.part(side + "-forearm", "forearm-" + n, fur, "arms-fur", [(-0.0059, 0, 0, 0.0009, 0.0011), (-0.0043, 0, 0, 0.0036, 0.0044), (0.020, 0, 0, 0.0049, 0.0057), (0.0426, 0, 0, 0.0027, 0.0027), (0.0435, 0, 0, 0.0007, 0.0007)], z=(ze[1], zf[1], zp[1]), q=ALONG, far=far)
            d.part(side + "-hand", "hand-" + n, skin, "hands-skin", [(-0.0039, 0, 0, 0.0006, 0.0006), (-0.0017, 0, 0, 0.0033, 0.0033), (0.011, -0.0004, 0, 0.0052, 0.0032), (0.0145, -0.0006, 0, 0.0046, 0.0026)], z=(ze[2], zf[2], zp[2]), q=ALONG, e=2.4, far=far)
            d.part(side + "-fingers", "hand-" + n, skin, "hands-skin", [(-0.002, -0.0014, 0, 0.0022, 0.0015), (0.010, -0.0014, 0, 0.0055, 0.002), (0.022, -0.002, 0, 0.0052, 0.0016), (0.0276, -0.0027, 0, 0.0016, 0.0007)], z=(ze[2] + 0.02, zf[2] + 0.02, zp[2] + 0.02), q=ALONG, far=far)
            d.part(side + "-thigh", "thigh-" + n, fur, "legs-fur", [(-0.0178, -0.0016, -0.0022, 0.0016, 0.0031), (-0.0087, -0.0016, -0.0022, 0.0087, 0.0163), (0.018, -0.0018, -0.0043, 0.0108, 0.019), (0.035, -0.0007, -0.0028, 0.0093, 0.0135), (0.0548, 0, 0, 0.0063, 0.0076), (0.0583, 0, 0, 0.0013, 0.0016)], z=(ze[3], zf[3], zp[3]), q=ALONG, far=far)
            d.part(side + "-shank", "shank-" + n, fur, "legs-fur", [(-0.0083, 0, 0, 0.0013, 0.0016), (-0.0048, 0, 0, 0.0063, 0.0076), (0.014, -0.0013, 0, 0.007, 0.0092), (0.0604, 0, 0, 0.0033, 0.0036), (0.0621, 0, 0, 0.0007, 0.0007)], z=(ze[4], zf[4], zp[4]), q=ALONG, far=far)
            d.part(side + "-foot", "foot-" + n, skin, "feet-skin", [(-0.0082, -0.006, 0, 0.0014, 0.0014), (-0.0048, -0.0034, 0, 0.0043, 0.004), (0, -0.0022, 0, 0.005, 0.0049), (0.016, -0.0023, 0, 0.0057, 0.0036), (0.034, -0.0015, 0, 0.0066, 0.0029)], z=(ze[5], zf[5], zp[5]), q=ALONG, e=2.4, far=far)
            d.part(side + "-sole", "foot-" + n, skin, "feet-skin", [(-0.006, -0.0046, 0, 0.002, 0.001), (0.025, -0.0046, 0, 0.0068, 0.0019), (0.048, -0.0046, 0, 0.0058, 0.0016), (0.0575, -0.0046, 0, 0.002, 0.0007)], z=(ze[5] - 0.02, zf[5] - 0.02, zp[5] - 0.02), q=ALONG, far=far)
        else:
            d.part(side + "-arm", "arm-" + n, fur, "arms-fur", [(-0.009, -0.0006, 0.003, 0.0012, 0.002), (0, -0.0006, 0.003, 0.007, 0.0115), (0.040, 0, 0, 0.005, 0.0065), (0.046, 0, 0, 0.001, 0.001)], z=(ze[0], zf[0], zp[0]), q=ALONG, far=far)
            d.part(side + "-forearm", "forearm-" + n, fur, "arms-fur", [(-0.006, 0, 0, 0.001, 0.001), (0, 0, 0, 0.005, 0.0065), (0.040, 0, 0, 0.004, 0.004), (0.0435, 0, 0, 0.0007, 0.0007)], z=(ze[1], zf[1], zp[1]), q=ALONG, far=far)
            # hand and fingers are one flat paddle
            d.part(side + "-hand", "hand-" + n, skin, "hands-skin", [(-0.0039, 0, 0, 0.0006, 0.0006), (0.004, -0.0008, 0, 0.0042, 0.002), (0.016, -0.0016, 0, 0.0054, 0.002), (0.0276, -0.0027, 0, 0.0016, 0.0007)], z=(ze[2], zf[2], zp[2]), q=ALONG, far=far)
            d.part(side + "-thigh", "thigh-" + n, fur, "legs-fur", [(-0.018, -0.0016, -0.0022, 0.0016, 0.003), (-0.006, -0.0016, -0.0024, 0.009, 0.017), (0.018, -0.0018, -0.0043, 0.0108, 0.019), (0.0535, 0, 0, 0.007, 0.0085), (0.058, 0, 0, 0.0013, 0.0016)], z=(ze[3], zf[3], zp[3]), q=ALONG, far=far)
            d.part(side + "-shank", "shank-" + n, fur, "legs-fur", [(-0.008, 0, 0, 0.0014, 0.0016), (-0.0035, 0, 0, 0.007, 0.0085), (0.060, 0, 0, 0.004, 0.004), (0.062, 0, 0, 0.0007, 0.0008)], z=(ze[4], zf[4], zp[4]), q=ALONG, far=far)
            d.part(side + "-foot", "foot-" + n, skin, "feet-skin", [(-0.008, -0.006, 0, 0.0014, 0.0014), (-0.003, -0.003, 0, 0.0045, 0.0045), (0.010, -0.0024, 0, 0.0054, 0.004), (0.034, -0.0015, 0, 0.0066, 0.003)], z=(ze[5], zf[5], zp[5]), q=ALONG, e=2.4, far=far)
            d.part(side + "-sole", "foot-" + n, skin, "feet-skin", [(-0.006, -0.0046, 0, 0.002, 0.001), (0.030, -0.0046, 0, 0.0068, 0.0019), (0.0575, -0.0046, 0, 0.002, 0.0007)], z=(ze[5] - 0.02, zf[5] - 0.02, zp[5] - 0.02), q=ALONG, far=far)
    size = "0.85 x 1.0 mm" if fine else "0.34 x 0.39 mm"
    pen = "0.2"
    d.write({"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.25 if fine else 0.18}, {
        "silhouette": text(
            ("Merged masses at %s: rump, loin and chest, the white underside in three patches, neck, head, both tufted ears, the tail in six links and per side arm, forearm, hand with fingers, thigh, shank and the long hind foot on its sole." if fine else "One small animal at %s: rump, loin and chest over the white underside, neck, head with the ear tufts, the tail in six links and per side arm, forearm, a paddle hand, thigh, shank and the long hind foot on its sole.") % size + " The three views are views of the same masses in space, so sitting, bounding and climbing read in side view, front view and plan.",
            ("Verschmolzene Massen bei %s: Kruppe, Lende und Brust, die weiße Unterseite in drei Flecken, Hals, Kopf, beide Pinselohren, der Schwanz in sechs Gliedern und je Seite Oberarm, Unterarm, Hand mit Fingern, Oberschenkel, Unterschenkel und der lange Hinterfuß auf seiner Sohle." if fine else "Ein kleines Tier bei %s: Kruppe, Lende und Brust über der weißen Unterseite, Hals, Kopf mit den Ohrpinseln, der Schwanz in sechs Gliedern und je Seite Oberarm, Unterarm, eine Paddelhand, Oberschenkel, Unterschenkel und der lange Hinterfuß auf seiner Sohle.") % size.replace(".", ",") + " Die drei Ansichten sind Ansichten derselben Massen im Raum, sodass Sitzen, Springen und Klettern in Seitenansicht, Vorderansicht und Draufsicht lesbar bleiben."),
        "retained": text("The bushy tail as large as the body, the arched back and the long hind feet that show whether the animal sits, bounds or climbs" + "; the ear tufts.", "Der buschige Schwanz, so groß wie der Körper, der runde Rücken und die langen Hinterfüße, die zeigen, ob das Tier sitzt, springt oder klettert" + "; die Ohrpinsel."),
        "merged": text("The fingers into one blade, the toes into the sole, nose and eyes into the head, the brush locks of every tail link into one mass." if fine else "Hand and fingers into one paddle, the toes into the sole, nose and eyes into the head, the brush locks into the tail links, which they widen.",
                       "Die Finger in ein Blatt, die Zehen in die Sohle, Nase und Augen in den Kopf, die Haarsträhnen jedes Schwanzglieds in eine Masse." if fine else "Hand und Finger in ein Paddel, die Zehen in die Sohle, Nase und Augen in den Kopf, die Haarsträhnen in die Schwanzglieder, die sie verbreitern."),
        "omitted": text("Eye, nose pad, single fingers and toes, whiskers, claws and hair.", "Auge, Nasenspiegel, einzelne Finger und Zehen, Schnurrhaare, Krallen und Haare."),
        "thinElements": text("Forearm, hand, fingers, shank end, foot and sole (0.004-0.013 m) are filled at true size and print through the %s mm outline; they are not thickened." % pen, "Unterarm, Hand, Finger, Unterschenkelende, Fuß und Sohle (0,004-0,013 m) sind in wahrer Größe gefüllt und drucken über die %s-mm-Kontur; sie sind nicht verdickt." % pen.replace(".", ",")),
        "hatching": text("None.", "Keine."),
        "styles": text("%s mm silhouette, no detail pen; tones: tail darkest, back mid, underside lightest, far limbs lighter." % pen, "%s-mm-Kontur, kein Detailstift; Töne: Schwanz am dunkelsten, Rücken mittel, Unterseite am hellsten, ferne Glieder heller." % pen.replace(".", ",")),
        "overlays": text("Every thermal region is drawn by its own masses; the head carries nose and eyes" + ".", "Jede thermische Region ist durch eigene Massen gezeichnet; der Kopf trägt Nase und Augen" + "."),
    })


# drawn, the plume patch on the back, the chest lump and the sacrum must reach the smallest feature of their scale (0.15 mm) or the drawn width of
# their bone: millimetres across, and the stretch of the sacrum along the spine
THICK = {
    200: {("thermal", "th-plume-back"): (30.4, 1), ("structure", "mass-spine-f"): (30.4, 1), ("structure", "sacrum"): (30.4, 1.5)},
    500: {("thermal", "th-plume-back"): (32.4, 1), ("structure", "mass-spine-f"): (75.2, 1), ("structure", "sacrum"): (32.4, 1.6)},
}
for value in sys.argv[1:] or ("200", "500"):
    build(int(value))
    kit.thicken("🐕️animals/red-squirrel", int(value), THICK[int(value)])
