"""📯 Goofy used French horn: every number placed by hand (rest-pose metres: ahead, up, left; the lid in the frame of its bone: along the hinge, towards its top panel, from the free edge at -0.43 to the hinge at 0).

Usage: python3 used-french-horn.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-french-horn.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from c_kit import n
from objects_board import Board, text

SLUG = "🪑️objects/used-french-horn"
TOLEX, TORN, PLUSH, STEEL, PVC, BRASS, WORN, NICKEL, SILVER, BOTTLE, CLOTH = "case-ply-tolex", "tolex-torn", "foam-plush", "nickel-steel", "handle-pvc", "brass-lacquer", "brass-worn", "nickel-silver", "silver-plate", "pe-bottle", "microfibre"
COIL = (-0.095, 0.226, -0.012)
VALVES = (("thumb", -0.078), ("1", -0.036), ("2", 0.006), ("3", 0.048))


def arc(k, id, bone, sw, mat, radius, r, a0, a1, steps):
    """🥨 A tube bent round the coil centre in the horizontal plane, from angle a0 to a1 in degrees (0 = ahead, 90 = left)."""
    sections = []
    for i in range(steps + 1):
        a = math.radians(a0 + (a1 - a0) * i / steps)
        out = (math.cos(a), 0.0, math.sin(a))
        sections.append({"at": k.point(bone, (COIL[0] + radius * out[0], COIL[1], COIL[2] + radius * out[2])), "rx": n(r), "ry": n(r), "rotation": k.rotation(bone, out, (0.0, 1.0, 0.0))})
    k._both(id, bone, sw, mat, "body", sections, COIL, None)


def slab(k, id, sw, mat, a0, a1, b, c, rb, rc):
    """🧼 A soap bar of the lid along its hinge between two places, by centre and half sizes across."""
    k.own(id, "lid", sw, mat, [(a0, b, rb * 0.95, rc * 0.95), (a0 + min(0.03, (a1 - a0) * 0.3), b, rb, rc), (a1 - min(0.03, (a1 - a0) * 0.3), b, rb, rc), (a1, b, rb * 0.95, rc * 0.95)], w=c, exponent=7)


def character(k):
    k.pen = 0.08
    k.box("tub", "case", "shade", TOLEX, 0.0, 0.065, 0.0, 0.315, 0.065, 0.215)
    k.box("wall-near", "case", "shade", TOLEX, 0.0, 0.164, -0.200, 0.315, 0.046, 0.015)
    k.box("wall-far", "case", "shade", TOLEX, 0.0, 0.164, 0.200, 0.315, 0.046, 0.015)
    k.box("wall-mouthpiece-end", "case", "shade", TOLEX, -0.305, 0.164, 0.0, 0.010, 0.046, 0.185)
    k.box("wall-bell-end", "case", "shade", TOLEX, 0.305, 0.164, 0.0, 0.010, 0.046, 0.185)
    k.box("bed", "case", "cherry", PLUSH, -0.115, 0.171, 0.0, 0.175, 0.041, 0.183)
    k.box("compartment-floor", "case", "cherry", PLUSH, 0.178, 0.136, 0.0, 0.115, 0.008, 0.183)
    k.box("partition", "case", "cherry", PLUSH, 0.180, 0.165, -0.108, 0.110, 0.035, 0.012)
    k.bend("handle", "case", "ink", PVC, [(-0.075, 0.165, -0.232, 0.012), (-0.045, 0.135, -0.238, 0.013), (0.0, 0.125, -0.240, 0.013), (0.045, 0.135, -0.238, 0.013), (0.075, 0.165, -0.232, 0.012)])
    for tag, s in (("1", -1), ("2", 1)):
        k.bead("latch-" + tag, "case", "sky", STEEL, (s * 0.200, 0.190, -0.2165), (0.020, 0.022, 0.005))
        k.bar("hinge-" + tag, "case", "sky", STEEL, (s * 0.200 - 0.030, 0.212, 0.224), (s * 0.200 + 0.030, 0.212, 0.224), 0.012)
        k.bead("corner-near-" + tag, "case", "sky", STEEL, (s * 0.297, 0.020, -0.197), (0.020, 0.020, 0.020))
        k.bead("corner-far-" + tag, "case", "sky", STEEL, (s * 0.297, 0.020, 0.197), (0.020, 0.020, 0.020))
    k.egg("tolex-tear", "case", "cream", TORN, "x", [(0.205, 0.055, 0.006, 0.004), (0.222, 0.058, 0.022, 0.004), (0.243, 0.050, 0.028, 0.004), (0.262, 0.060, 0.018, 0.004), (0.282, 0.052, 0.024, 0.004), (0.295, 0.055, 0.008, 0.004)], cz=-0.2175)
    k.egg("scuffed-edge", "case", "cream", TORN, "x", [(-0.260, 0.014, 0.006, 0.004), (-0.200, 0.016, 0.012, 0.004), (-0.100, 0.013, 0.009, 0.004), (0.0, 0.016, 0.013, 0.004), (0.100, 0.014, 0.010, 0.004), (0.180, 0.015, 0.006, 0.004)], cz=-0.2155)
    slab(k, "lid-panel", "shade", TOLEX, 0.0, 0.63, 0.135, -0.215, 0.015, 0.215)
    slab(k, "lid-lining", "cherry", PLUSH, 0.03, 0.60, 0.114, -0.215, 0.007, 0.185)
    slab(k, "lid-rim-free", "shade", TOLEX, 0.0, 0.63, 0.075, -0.415, 0.075, 0.015)
    slab(k, "lid-rim-hinge", "shade", TOLEX, 0.0, 0.63, 0.075, -0.015, 0.075, 0.015)
    slab(k, "lid-rim-mouthpiece-end", "shade", TOLEX, 0.0, 0.03, 0.075, -0.215, 0.075, 0.200)
    slab(k, "lid-rim-bell-end", "shade", TOLEX, 0.60, 0.63, 0.075, -0.215, 0.075, 0.200)
    k.own_bead("lid-corner-1", "lid", "sky", STEEL, (0.016, 0.134, -0.414), (0.016, 0.016, 0.016))
    k.own_bead("lid-corner-2", "lid", "sky", STEEL, (0.614, 0.134, -0.414), (0.016, 0.016, 0.016))
    k.own_bead("inventory-sticker", "lid", "grass", TORN, (0.210, 0.152, -0.295), (0.045, 0.003, 0.030))
    k.own_bead("lid-scuff", "lid", "cream", TORN, (0.485, 0.152, -0.120), (0.080, 0.003, 0.055))
    k.bar("oil-bottle", "oil-bottle", "sky", BOTTLE, (0.150, 0.160, -0.168), (0.212, 0.160, -0.168), 0.018, 0.009)
    k.bead("cloth", "case", "grass", CLOTH, (0.262, 0.152, -0.160), (0.026, 0.009, 0.030))
    k.bar("mouthpiece", "mouthpiece", "cream", SILVER, (0.105, 0.152, -0.130), (0.0925, 0.152, -0.177), 0.008, 0.016)
    arc(k, "coil", "horn", "sunflower", BRASS, 0.135, 0.016, 170, 510, 24)
    k.bar("leadpipe", "horn", "sunflower", BRASS, (-0.290, 0.226, -0.180), (-0.236, 0.226, 0.022), 0.009, 0.014)
    k.bar("leadpipe-wear", "horn", "shade", WORN, (-0.277, 0.226, -0.130), (-0.257, 0.226, -0.055), 0.013, 0.015)
    k.bar("receiver", "horn", "cream", NICKEL, (-0.2925, 0.226, -0.190), (-0.2885, 0.226, -0.174), 0.0125)
    for (tag, z), paddle in zip(VALVES, (-0.108, -0.066, -0.024, 0.018)):
        k.bar("casing-" + tag, "valve-" + tag, "cream", NICKEL, (-0.130, 0.212, z), (-0.130, 0.243, z), 0.017)
        k.bead("hub-" + tag, "rotor-" + tag, "ink", NICKEL, (-0.130, 0.261, z), (0.009, 0.005, 0.009))
        k.bar("lever-" + tag, "lever-" + tag, "cream", NICKEL, (-0.264, 0.264, paddle), (-0.150, 0.258, z), 0.014, 0.007)
    k.bar("main-crook", "main-slide", "sunflower", BRASS, (-0.085, 0.226, -0.101), (-0.035, 0.226, -0.101), 0.011)
    for tag, z, upper, lower in (("1", -0.036, -0.045, -0.066), ("2", 0.006, -0.080, -0.090), ("3", 0.048, -0.012, -0.052)):
        k.bar("crook-f" + tag, "slide-f" + tag, "sunflower", BRASS, (-0.105, 0.240, z), (upper, 0.240, z), 0.011)
        k.bar("crook-b" + tag, "slide-b" + tag, "sunflower", BRASS, (-0.105, 0.216, z), (lower, 0.216, z), 0.010)
    k.egg("bell", "bell", "sunflower", BRASS, "x", [(0.030, 0.178, 0.020, 0.020), (0.110, 0.178, 0.024, 0.024), (0.170, 0.178, 0.032, 0.032), (0.215, 0.178, 0.046, 0.046), (0.250, 0.178, 0.070, 0.070), (0.270, 0.178, 0.100, 0.100), (0.283, 0.178, 0.130, 0.130), (0.292, 0.178, 0.156, 0.156)], cz=0.043)
    k.egg("bell-wear", "bell", "shade", WORN, "x", [(0.228, 0.178, 0.059, 0.059), (0.250, 0.178, 0.074, 0.074), (0.258, 0.178, 0.085, 0.085)], cz=0.043)
    k.bead("bell-mouth", "bell", "shade", WORN, (0.2925, 0.178, 0.043), (0.002, 0.135, 0.135))
    return (
        text("The character: a fat gold coil with four cream valve drums and a fan of levers lies on cherry plush in an open cocoa case, its big bell standing on edge above the rim and the lid leaning back behind it.", "Die Figur: eine dicke goldene Rohrschnecke mit vier cremeweißen Ventiltrommeln und einem Hebelfächer liegt auf kirschrotem Plüsch im offenen kakaobraunen Koffer, der große Schallbecher steht auf der Kante über dem Rand und der Deckel lehnt dahinter zurück."),
        text("Coil tube 32 mm instead of 12 mm, leadpipe swelling from 18 to 28 mm, valve drums 34 mm, lever paddles 28 mm and spread to 42 mm apart instead of 24 to 32 mm, slide crooks one hose of 22 mm each, mouthpiece cup 32 mm, case walls 30 mm instead of 6 mm, handle a hanging black smile of 26 mm; bell and outer box are the realistic ones. Pen 0.08 (0.2 mm contour) because the figure is 13 mm on paper and the four levers must stay countable.", "Schneckenrohr 32 mm statt 12 mm, Mundrohr von 18 auf 28 mm anschwellend, Ventiltrommeln 34 mm, Hebeldrücker 28 mm und auf 42 mm Abstand gespreizt statt 24 bis 32 mm, Zugbögen je ein Schlauch von 22 mm, Mundstückkessel 32 mm, Kofferwände 30 mm statt 6 mm, der Griff ein hängendes schwarzes Lächeln von 26 mm; Schallbecher und Außenkasten sind die realistischen. Stift 0,08 (0,2 mm Kontur), weil die Figur 13 mm auf dem Papier misst und die vier Hebel zählbar bleiben müssen."),
        text("The three tubes of the coil are one fat ring, each valve one drum with an ink rotor dot, each slide one hose, the case a tub with four walls around the plush bed and the low compartment. Traces of use: cocoa bare band on the leadpipe where the left hand holds and round the bell where it lies on the thigh, dark worn bell mouth, torn tolex as a ragged cream patch and a cream scuffed bottom edge on the handle side, green inventory sticker and cream scuff on the lid top.", "Die drei Rohre der Schnecke sind ein dicker Ring, jedes Ventil eine Trommel mit einem Tuschepunkt als Wechsel, jeder Zug ein Schlauch, der Koffer eine Wanne mit vier Wänden um das Plüschbett und das tiefe Fach. Gebrauchsspuren: kakaobraunes blankes Band am Mundrohr, wo die linke Hand greift, und um den Schallbecher, wo er auf dem Schenkel liegt, dunkel abgegriffene Bechermündung, gerissenes Tolex als ausgefranster cremeweißer Fleck und cremeweiß abgestoßene Bodenkante auf der Griffseite, grüner Inventaraufkleber und cremeweiße Schramme auf dem Deckel."),
        text("Bell tail, braces, lever rod, finger hook, stop arms, slide stockings, valve caps, valances and the hollow of the case.", "Becherstängel, Stützen, Hebelachse, Fingerhaken, Anschlagarme, Zugscheiden, Ventildeckel, Zierleisten und die Höhlung des Koffers."),
    )


def toy(k):
    k.pen = 0.06
    k.box("tub", "case", "shade", TOLEX, 0.0, 0.065, 0.0, 0.315, 0.065, 0.215)
    k.box("wall-near", "case", "shade", TOLEX, 0.0, 0.164, -0.195, 0.315, 0.046, 0.020)
    k.box("wall-far", "case", "shade", TOLEX, 0.0, 0.164, 0.195, 0.315, 0.046, 0.020)
    k.box("wall-mouthpiece-end", "case", "shade", TOLEX, -0.305, 0.164, 0.0, 0.010, 0.046, 0.175)
    k.box("wall-bell-end", "case", "shade", TOLEX, 0.305, 0.164, 0.0, 0.010, 0.046, 0.175)
    k.box("bed", "case", "cherry", PLUSH, -0.115, 0.171, 0.0, 0.175, 0.041, 0.175)
    k.box("compartment-floor", "case", "cherry", PLUSH, 0.178, 0.136, 0.0, 0.115, 0.008, 0.175)
    k.bend("handle", "case", "ink", PVC, [(-0.080, 0.168, -0.234, 0.015), (-0.048, 0.135, -0.237, 0.016), (0.0, 0.123, -0.238, 0.016), (0.048, 0.135, -0.237, 0.016), (0.080, 0.168, -0.234, 0.015)])
    for tag, s in (("1", -1), ("2", 1)):
        k.bead("latch-" + tag, "case", "sky", STEEL, (s * 0.200, 0.186, -0.2165), (0.026, 0.026, 0.006))
        k.bead("corner-near-" + tag, "case", "sky", STEEL, (s * 0.293, 0.024, -0.193), (0.024, 0.024, 0.024))
    k.egg("tolex-tear", "case", "cream", TORN, "x", [(0.190, 0.058, 0.008, 0.005), (0.212, 0.062, 0.030, 0.005), (0.240, 0.052, 0.036, 0.005), (0.266, 0.064, 0.024, 0.005), (0.288, 0.055, 0.030, 0.005), (0.300, 0.058, 0.010, 0.005)], cz=-0.2180)
    slab(k, "lid-panel", "shade", TOLEX, 0.0, 0.63, 0.135, -0.215, 0.015, 0.215)
    slab(k, "lid-lining", "cherry", PLUSH, 0.04, 0.59, 0.113, -0.215, 0.008, 0.175)
    slab(k, "lid-rim-free", "shade", TOLEX, 0.0, 0.63, 0.075, -0.410, 0.075, 0.020)
    slab(k, "lid-rim-hinge", "shade", TOLEX, 0.0, 0.63, 0.075, -0.020, 0.075, 0.020)
    slab(k, "lid-rim-mouthpiece-end", "shade", TOLEX, 0.0, 0.04, 0.075, -0.215, 0.075, 0.195)
    slab(k, "lid-rim-bell-end", "shade", TOLEX, 0.59, 0.63, 0.075, -0.215, 0.075, 0.195)
    k.own_bead("inventory-sticker", "lid", "grass", TORN, (0.210, 0.153, -0.295), (0.055, 0.004, 0.038))
    k.bar("oil-bottle", "oil-bottle", "sky", BOTTLE, (0.150, 0.162, -0.166), (0.208, 0.162, -0.166), 0.020, 0.012)
    k.bead("cloth", "case", "grass", CLOTH, (0.262, 0.154, -0.150), (0.028, 0.011, 0.032))
    k.bar("mouthpiece", "mouthpiece", "cream", SILVER, (0.105, 0.154, -0.130), (0.094, 0.154, -0.170), 0.011, 0.020)
    arc(k, "coil", "horn", "sunflower", BRASS, 0.132, 0.020, 170, 510, 16)
    k.bar("leadpipe", "horn", "sunflower", BRASS, (-0.286, 0.226, -0.166), (-0.236, 0.226, 0.022), 0.012, 0.018)
    k.bar("leadpipe-wear", "horn", "shade", WORN, (-0.274, 0.226, -0.122), (-0.256, 0.226, -0.052), 0.0165, 0.0185)
    for (tag, z), paddle in zip(VALVES, (-0.114, -0.068, -0.022, 0.024)):
        k.bar("casing-" + tag, "valve-" + tag, "cream", NICKEL, (-0.130, 0.214, z), (-0.130, 0.244, z), 0.019)
        k.bar("lever-" + tag, "lever-" + tag, "cream", NICKEL, (-0.258, 0.266, paddle), (-0.152, 0.262, z), 0.016, 0.009)
    k.bar("main-crook", "main-slide", "sunflower", BRASS, (-0.082, 0.226, -0.101), (-0.036, 0.226, -0.101), 0.013)
    for tag, z, upper in (("1", -0.036, -0.045), ("2", 0.006, -0.078), ("3", 0.048, -0.014)):
        k.bar("crook-f" + tag, "slide-f" + tag, "sunflower", BRASS, (-0.100, 0.242, z), (upper, 0.242, z), 0.013)
    k.egg("bell", "bell", "sunflower", BRASS, "x", [(0.040, 0.178, 0.022, 0.022), (0.150, 0.178, 0.030, 0.030), (0.215, 0.178, 0.046, 0.046), (0.252, 0.178, 0.072, 0.072), (0.276, 0.178, 0.112, 0.112), (0.292, 0.178, 0.156, 0.156)], cz=0.043)
    k.egg("bell-wear", "bell", "shade", WORN, "x", [(0.222, 0.178, 0.056, 0.056), (0.252, 0.178, 0.077, 0.077), (0.262, 0.178, 0.094, 0.094)], cz=0.043)
    k.bead("bell-mouth", "bell", "shade", WORN, (0.2925, 0.178, 0.043), (0.002, 0.132, 0.132))
    return (
        text("The toy: gold coil, four cream drums, lever fan and the big bell on cherry plush in the cocoa case with its lid open, every main part of the 1:50 figure with calmer outlines.", "Das Spielzeug: goldene Schnecke, vier cremeweiße Trommeln, Hebelfächer und der große Schallbecher auf kirschrotem Plüsch im kakaobraunen Koffer mit offenem Deckel, jedes Hauptteil der 1:50-Figur mit ruhigeren Umrissen."),
        text("Coil tube 40 mm, leadpipe 24 to 36 mm, drums 38 mm, lever paddles 32 mm spread to 46 mm apart, slide hoses 26 mm, mouthpiece cup 40 mm, long case walls 40 mm, handle 32 mm, latches 52 mm, tear 110 by 72 mm so that each survives the contour; pen 0.06 (0.15 mm contour) so that the levers read as a cream fan.", "Schneckenrohr 40 mm, Mundrohr 24 bis 36 mm, Trommeln 38 mm, Hebeldrücker 32 mm auf 46 mm Abstand gespreizt, Zugschläuche 26 mm, Mundstückkessel 40 mm, lange Kofferwände 40 mm, Griff 32 mm, Schlösser 52 mm, Riss 110 auf 72 mm, damit jedes die Kontur übersteht; Stift 0,06 (0,15 mm Kontur), damit die Hebel als cremeweißer Fächer lesbar sind."),
        text("Rotor dots merged into the drums, the lower deck of slides into the upper one, the receiver into the leadpipe, the partition into the bed; bell of six, coil of sixteen sections. Traces of use: bare band on the leadpipe and round the bell, worn bell mouth, torn tolex on the handle side, inventory sticker on the lid.", "Wechselpunkte mit den Trommeln verschmolzen, das untere Zugdeck mit dem oberen, die Mundstückaufnahme mit dem Mundrohr, die Trennwand mit dem Bett; Schallbecher aus sechs, Schnecke aus sechzehn Schnitten. Gebrauchsspuren: blankes Band am Mundrohr und um den Schallbecher, abgegriffene Bechermündung, gerissenes Tolex auf der Griffseite, Inventaraufkleber auf dem Deckel."),
        text("Hinges, far corners and lid corners, scuffed bottom edge, lid scuff and everything omitted at 1:50.", "Scharniere, hintere Ecken und Deckelecken, abgestoßene Bodenkante, Deckelschramme und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.box("tub", "case", "shade", TOLEX, 0.0, 0.065, 0.0, 0.315, 0.065, 0.215)
    k.box("wall-near", "case", "shade", TOLEX, 0.0, 0.164, -0.1925, 0.315, 0.046, 0.0225)
    k.box("wall-far", "case", "shade", TOLEX, 0.0, 0.164, 0.1925, 0.315, 0.046, 0.0225)
    k.box("wall-mouthpiece-end", "case", "shade", TOLEX, -0.305, 0.164, 0.0, 0.010, 0.046, 0.170)
    k.box("wall-bell-end", "case", "shade", TOLEX, 0.305, 0.164, 0.0, 0.010, 0.046, 0.170)
    k.box("bed", "case", "cherry", PLUSH, -0.115, 0.171, 0.0, 0.175, 0.041, 0.170)
    k.box("compartment-floor", "case", "cherry", PLUSH, 0.178, 0.136, 0.0, 0.115, 0.008, 0.170)
    k.bend("handle", "case", "ink", PVC, [(-0.090, 0.172, -0.232, 0.021), (-0.050, 0.132, -0.232, 0.022), (0.0, 0.118, -0.232, 0.022), (0.050, 0.132, -0.232, 0.022), (0.090, 0.172, -0.232, 0.021)])
    k.bead("latch-1", "case", "sky", STEEL, (-0.200, 0.180, -0.2165), (0.035, 0.033, 0.007))
    k.bead("latch-2", "case", "sky", STEEL, (0.200, 0.180, -0.2165), (0.035, 0.033, 0.007))
    k.egg("tolex-tear", "case", "cream", TORN, "x", [(0.165, 0.062, 0.012, 0.006), (0.195, 0.066, 0.040, 0.006), (0.235, 0.056, 0.046, 0.006), (0.270, 0.066, 0.034, 0.006), (0.300, 0.060, 0.014, 0.006)], cz=-0.2185)
    slab(k, "lid-panel", "shade", TOLEX, 0.0, 0.63, 0.075, -0.215, 0.075, 0.215)
    slab(k, "lid-lining", "cherry", PLUSH, 0.05, 0.58, -0.003, -0.215, 0.006, 0.165)
    k.bar("oil-bottle", "oil-bottle", "sky", BOTTLE, (0.160, 0.166, -0.150), (0.232, 0.166, -0.150), 0.026, 0.018)
    k.bar("mouthpiece", "mouthpiece", "cream", SILVER, (0.105, 0.160, -0.130), (0.096, 0.160, -0.160), 0.016, 0.026)
    arc(k, "coil", "horn", "sunflower", BRASS, 0.128, 0.026, 170, 510, 12)
    k.bar("leadpipe", "horn", "sunflower", BRASS, (-0.280, 0.226, -0.150), (-0.236, 0.226, 0.020), 0.017, 0.024)
    for tag, z in VALVES:
        k.bar("casing-" + tag, "valve-" + tag, "cream", NICKEL, (-0.130, 0.220, z), (-0.130, 0.246, z), 0.021)
    k.bead("lever-2", "lever-2", "cream", NICKEL, (-0.218, 0.272, -0.040), (0.050, 0.013, 0.062))
    k.bead("crook-f3", "slide-f3", "sunflower", BRASS, (-0.052, 0.248, 0.006), (0.052, 0.014, 0.060))
    k.egg("bell", "bell", "sunflower", BRASS, "x", [(0.050, 0.178, 0.026, 0.026), (0.200, 0.178, 0.044, 0.044), (0.250, 0.178, 0.074, 0.074), (0.276, 0.178, 0.114, 0.114), (0.292, 0.178, 0.156, 0.156)], cz=0.043)
    k.egg("bell-wear", "bell", "shade", WORN, "x", [(0.210, 0.178, 0.054, 0.054), (0.250, 0.178, 0.079, 0.079), (0.266, 0.178, 0.104, 0.104)], cz=0.043)
    k.bead("bell-mouth", "bell", "shade", WORN, (0.2925, 0.178, 0.043), (0.002, 0.126, 0.126))
    return (
        text("The pictogram: a gold doughnut with four cream dots and a gold funnel on cherry in a cocoa box, the lid a cocoa slab with a cherry face behind.", "Das Piktogramm: ein goldener Kringel mit vier cremeweißen Punkten und ein goldener Trichter auf Kirschrot in einer kakaobraunen Kiste, der Deckel eine kakaobraune Platte mit kirschroter Fläche dahinter."),
        text("Coil tube 52 mm (4.3 times), leadpipe 34 to 48 mm, drums 42 mm, mouthpiece cup 52 mm, oil bottle 52 mm, handle 44 mm, latches 70 mm, tear 135 by 92 mm, bare band on the bell 56 mm wide so that each survives the 0.15 mm contour.", "Schneckenrohr 52 mm (4,3-fach), Mundrohr 34 bis 48 mm, Trommeln 42 mm, Mundstückkessel 52 mm, Ölflasche 52 mm, Griff 44 mm, Schlösser 70 mm, Riss 135 auf 92 mm, blankes Band am Schallbecher 56 mm breit, damit jedes die 0,15-mm-Kontur übersteht."),
        text("The four levers are one cream tongue over the coil edge, the slides one gold pad beside the drums (their tipping and sliding is below a tenth of a millimetre of paper), the lid one slab with its lining on the open face; bell of five, coil of twelve sections. Traces of use: bare band round the bell, worn bell mouth, torn tolex on the handle side.", "Die vier Hebel sind eine cremeweiße Zunge über dem Schneckenrand, die Züge ein goldenes Polster neben den Trommeln (ihr Kippen und Gleiten liegt unter einem Zehntelmillimeter Papier), der Deckel eine Platte mit dem Futter auf der offenen Seite; Schallbecher aus fünf, Schnecke aus zwölf Schnitten. Gebrauchsspuren: blankes Band um den Schallbecher, abgegriffene Bechermündung, gerissenes Tolex auf der Griffseite."),
        text("Cloth, corners, lid rims, sticker, bare band on the leadpipe, main slide and everything omitted at 1:100.", "Tuch, Ecken, Deckelränder, Aufkleber, blankes Band am Mundrohr, Hauptstimmzug und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.box("tub", "case", "shade", TOLEX, 0.0, 0.105, 0.0, 0.315, 0.105, 0.215)
    k.box("bed", "case", "cherry", PLUSH, -0.010, 0.212, 0.0, 0.265, 0.012, 0.165)
    k.bend("handle", "case", "ink", PVC, [(-0.095, 0.135, -0.226, 0.014), (-0.050, 0.105, -0.226, 0.015), (0.0, 0.096, -0.226, 0.015), (0.050, 0.105, -0.226, 0.015), (0.095, 0.135, -0.226, 0.014)])
    k.bead("latch-1", "case", "sky", STEEL, (-0.205, 0.160, -0.2165), (0.056, 0.050, 0.008))
    k.bead("latch-2", "case", "sky", STEEL, (0.205, 0.160, -0.2165), (0.056, 0.050, 0.008))
    k.bead("tolex-tear", "case", "cream", TORN, (0.225, 0.052, -0.2175), (0.078, 0.050, 0.006))
    slab(k, "lid-panel", "shade", TOLEX, 0.0, 0.63, 0.075, -0.215, 0.075, 0.215)
    slab(k, "lid-lining", "cherry", PLUSH, 0.06, 0.57, -0.004, -0.215, 0.007, 0.155)
    k.bead("mouthpiece", "mouthpiece", "cream", SILVER, (0.100, 0.206, -0.125), (0.046, 0.026, 0.046))
    k.bead("oil-bottle", "oil-bottle", "sky", BOTTLE, (0.205, 0.205, -0.125), (0.046, 0.025, 0.042))
    arc(k, "coil", "horn", "sunflower", BRASS, 0.105, 0.045, 170, 510, 10)
    k.bead("casing-2", "valve-2", "cream", NICKEL, (-0.095, 0.240, -0.012), (0.062, 0.040, 0.062))
    k.bead("lever-2", "lever-2", "cream", NICKEL, (-0.222, 0.277, -0.040), (0.050, 0.018, 0.075))
    k.egg("bell", "bell", "sunflower", BRASS, "x", [(0.060, 0.178, 0.036, 0.036), (0.200, 0.178, 0.056, 0.056), (0.266, 0.178, 0.112, 0.112), (0.292, 0.178, 0.156, 0.156)], cz=0.043)
    k.bead("bell-mouth", "bell", "shade", WORN, (0.2925, 0.178, 0.043), (0.002, 0.118, 0.118))
    return (
        text("The confetti: a gold ring with a cream middle and a gold funnel on a cherry field in a cocoa box with its lid up.", "Das Konfetti: ein goldener Ring mit cremeweißer Mitte und ein goldener Trichter auf einem kirschroten Feld in einer kakaobraunen Kiste mit aufgestelltem Deckel."),
        text("Coil tube 90 mm (7.5 times) on a ring drawn in to 0.30 m, the four valves one ball of 124 mm, levers one tongue of 150 mm, mouthpiece and oil bottle domes of 92 mm lifted onto the plush, handle 30 mm, latches 112 mm, tear 156 by 100 mm so that every colour survives the 0.1 mm contour.", "Schneckenrohr 90 mm (7,5-fach) auf einem auf 0,30 m eingezogenen Ring, die vier Ventile eine Kugel von 124 mm, die Hebel eine Zunge von 150 mm, Mundstück und Ölflasche auf den Plüsch gehobene Kuppen von 92 mm, Griff 30 mm, Schlösser 112 mm, Riss 156 auf 100 mm, damit jede Farbe die 0,1-mm-Kontur übersteht."),
        text("The case is one block with the plush as a field on top, the lid one slab with its lining; valves, rotors and slides are one cream ball in the ring, the levers one tongue (their movement is far below the contour). The one trace of use that survives is the torn tolex on the handle side; the worn bell mouth stays as the dark inside of the funnel.", "Der Koffer ist ein Block mit dem Plüsch als Feld obenauf, der Deckel eine Platte mit Futter; Ventile, Wechsel und Züge sind eine cremeweiße Kugel im Ring, die Hebel eine Zunge (ihre Bewegung liegt weit unter der Kontur). Als einzige Gebrauchsspur bleibt das gerissene Tolex auf der Griffseite; die abgegriffene Bechermündung bleibt als dunkles Inneres des Trichters."),
        text("Leadpipe, slide pad, walls and compartment, bare band on the bell and every smaller part.", "Mundrohr, Zugpolster, Wände und Fach, blankes Band am Schallbecher und alle kleineren Teile."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    for id, views in (("leadpipe-wear", dict(e=0.02, f=0.02, p=0.02)), ("lid-lining", dict(e=0.05, p=0.05)), ("bell", dict(p=0.05)), ("bell-mouth", dict(p=0.05)), ("bell-wear", dict(e=0.01, f=0.01, p=0.06)), ("mouthpiece", dict(p=0.03)), ("oil-bottle", dict(p=0.03)), ("tub", dict(e=0.19, f=0.31)), ("wall-near", dict(f=0.31)), ("wall-far", dict(f=0.31)), ("wall-bell-end", dict(e=0.18)), ("wall-mouthpiece-end", dict(e=0.18)), ("lid-panel", dict(f=0.31))):
        if id in k.near:
            k.near[id].update(views)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-23")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
