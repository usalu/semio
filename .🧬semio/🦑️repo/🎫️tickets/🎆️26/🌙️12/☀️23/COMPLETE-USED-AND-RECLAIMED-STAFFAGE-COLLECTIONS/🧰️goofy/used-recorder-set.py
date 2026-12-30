"""🪈 Goofy used recorder consort: every number placed by hand (rest-pose metres: ahead along the row from soprano to bass, up, left towards the players; windows, holes and keys face the viewer of the elevation at negative left).

Usage: python3 used-recorder-set.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-recorder-set.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from c_kit import n
from objects_board import Board, text

SLUG = "🪑️objects/used-recorder-set"
PEAR, PEAR_WORN, MAPLE, MAPLE_WORN, BRASS, BEECH, PAPER = "pear-lacquer", "pear-worn", "maple-stained", "maple-worn", "brass-tarnished", "beech-oiled", "paper-label"
S, A, T, B = -0.225, -0.075, 0.075, 0.225


def turned(k, id, bone, sw, mat, x, rows):
    """🏺 A turned joint standing at its place in the row: rows of (up, radius)."""
    k.egg(id, bone, sw, mat, "y", [(y, x, r, r) for y, r in rows])


def beak(k, bone, mat, x, rows):
    """🐦 The worn beak, cut away on the lip side: rows of (up, towards the window, radius)."""
    k.bend("beak-" + bone, bone, "shade", mat, [(x, y, -z, r) for y, z, r in rows])


def crook(k, rows):
    """🦢 The brass crook of the bass bending back to the player: rows of (up, back, radius) in the plane across the row."""
    sections = []
    for i, (y, z, r) in enumerate(rows):
        a, c = rows[max(i - 1, 0)], rows[min(i + 1, len(rows) - 1)]
        length = math.hypot(c[0] - a[0], c[1] - a[1])
        ty, tz = (c[0] - a[0]) / length, (c[1] - a[1]) / length
        sections.append({"at": k.point("bass-bocal", (B, y, z)), "rx": n(r), "ry": n(r), "rotation": k.rotation("bass-bocal", (1.0, 0.0, 0.0), (0.0, -tz, ty))})
    k._both("bocal", "bass-bocal", "sunflower", BRASS, "body", sections, (B, sum(row[0] for row in rows) / len(rows), sum(row[1] for row in rows) / len(rows)), None)


def face(k, id, bone, sw, mat, x, y, r, rx, ry):
    """👄 A flat mark on the window side of a turned joint of radius r: window, finger hole or sticker."""
    k.bead(id, bone, sw, mat, (x, y, -r - 0.001), (rx, ry, 0.003))


def character(k):
    k.pen = 0.07
    k.box("board", "rack", "shade", BEECH, 0.0, 0.015, 0.0, 0.310, 0.015, 0.100)
    k.bead("board-sticker", "rack", "cream", PAPER, (-0.150, 0.015, -0.0985), (0.032, 0.011, 0.003))
    k.bar("board-scuff", "rack", "cream", BEECH, (0.010, 0.026, -0.091), (0.200, 0.026, -0.091), 0.006, 0.009)
    for tag, x, r in (("soprano", S, 0.007), ("alto", A, 0.008), ("tenor", T, 0.010), ("bass", B, 0.013)):
        k.bar("peg-" + tag, "peg-" + tag, "shade", BEECH, (x, 0.028, 0.0), (x, 0.090, 0.0), r * 1.5, r)
    turned(k, "soprano-foot", "soprano", "sunflower", PEAR, S, [(0.032, 0.015), (0.038, 0.020), (0.048, 0.018), (0.075, 0.0145), (0.098, 0.0145)])
    turned(k, "soprano-middle", "soprano", "sunflower", PEAR, S, [(0.094, 0.015), (0.102, 0.0185), (0.112, 0.0155), (0.236, 0.0165), (0.246, 0.0195), (0.254, 0.016)])
    turned(k, "soprano-head", "soprano", "sunflower", PEAR, S, [(0.250, 0.017), (0.262, 0.0215), (0.300, 0.0205), (0.316, 0.017)])
    beak(k, "soprano", PEAR_WORN, S, [(0.310, 0.0, 0.017), (0.334, 0.003, 0.014), (0.350, 0.007, 0.009), (0.357, 0.009, 0.006)])
    face(k, "soprano-window", "soprano", "ink", PEAR, S, 0.294, 0.021, 0.008, 0.006)
    face(k, "soprano-sticker", "soprano", "cream", PAPER, S, 0.270, 0.0215, 0.011, 0.009)
    for i, y in enumerate((0.130, 0.170, 0.210)):
        face(k, "soprano-hole-%d" % (i + 1), "soprano", "ink", PEAR, S, y, 0.016, 0.0055, 0.0055)
    turned(k, "alto-foot", "alto", "sunflower", PEAR, A, [(0.032, 0.019), (0.040, 0.026), (0.054, 0.023), (0.090, 0.018), (0.125, 0.018)])
    turned(k, "alto-middle", "alto", "sunflower", PEAR, A, [(0.120, 0.019), (0.130, 0.0235), (0.143, 0.0195), (0.350, 0.021), (0.362, 0.025), (0.372, 0.020)])
    turned(k, "alto-head", "alto", "sunflower", PEAR, A, [(0.366, 0.022), (0.382, 0.0275), (0.440, 0.026), (0.462, 0.021)])
    beak(k, "alto", PEAR_WORN, A, [(0.455, 0.0, 0.021), (0.482, 0.004, 0.017), (0.500, 0.009, 0.011), (0.507, 0.011, 0.007)])
    face(k, "alto-window", "alto", "ink", PEAR, A, 0.430, 0.0265, 0.010, 0.007)
    face(k, "alto-sticker", "alto", "cream", PAPER, A, 0.398, 0.027, 0.014, 0.011)
    for i, y in enumerate((0.180, 0.235, 0.290)):
        face(k, "alto-hole-%d" % (i + 1), "alto", "ink", PEAR, A, y, 0.0205, 0.0065, 0.0065)
    turned(k, "tenor-foot", "tenor", "cherry", MAPLE, T, [(0.032, 0.024), (0.042, 0.032), (0.060, 0.028), (0.105, 0.022), (0.160, 0.022)])
    turned(k, "tenor-middle", "tenor", "cherry", MAPLE, T, [(0.154, 0.023), (0.166, 0.029), (0.182, 0.024), (0.470, 0.026), (0.485, 0.031), (0.497, 0.025)])
    turned(k, "tenor-head", "tenor", "cherry", MAPLE, T, [(0.490, 0.027), (0.510, 0.034), (0.590, 0.032), (0.620, 0.026)])
    beak(k, "tenor", MAPLE_WORN, T, [(0.610, 0.0, 0.026), (0.645, 0.005, 0.021), (0.668, 0.011, 0.013), (0.677, 0.014, 0.008)])
    face(k, "tenor-window", "tenor", "ink", MAPLE, T, 0.578, 0.0325, 0.012, 0.008)
    face(k, "tenor-sticker", "tenor", "cream", PAPER, T, 0.538, 0.033, 0.016, 0.013)
    for i, y in enumerate((0.250, 0.325, 0.400)):
        face(k, "tenor-hole-%d" % (i + 1), "tenor", "ink", MAPLE, T, y, 0.025, 0.0075, 0.0075)
    k.bead("tenor-key-cup", "tenor-key", "sunflower", BRASS, (T, 0.112, -0.026), (0.012, 0.012, 0.006))
    k.bar("tenor-key-lever", "tenor-key", "sunflower", BRASS, (T, 0.128, -0.027), (T, 0.176, -0.029), 0.007)
    turned(k, "bass-foot", "bass", "cherry", MAPLE, B, [(0.032, 0.032), (0.045, 0.042), (0.070, 0.037), (0.130, 0.030), (0.215, 0.030)])
    turned(k, "bass-middle", "bass", "cherry", MAPLE, B, [(0.208, 0.031), (0.224, 0.038), (0.245, 0.032), (0.690, 0.034), (0.708, 0.040), (0.724, 0.033)])
    turned(k, "bass-head", "bass", "cherry", MAPLE, B, [(0.716, 0.035), (0.740, 0.043), (0.880, 0.041), (0.915, 0.034)])
    turned(k, "bass-cap", "bass", "shade", MAPLE_WORN, B, [(0.908, 0.035), (0.922, 0.041), (0.945, 0.036), (0.958, 0.024), (0.962, 0.012)])
    crook(k, [(0.945, 0.0, 0.009), (0.984, 0.002, 0.009), (1.000, 0.014, 0.009), (1.006, 0.032, 0.009), (0.998, 0.052, 0.008), (0.976, 0.064, 0.007), (0.946, 0.069, 0.006)])
    face(k, "bass-window", "bass", "ink", MAPLE, B, 0.862, 0.041, 0.015, 0.010)
    face(k, "bass-sticker", "bass", "cream", PAPER, B, 0.800, 0.042, 0.020, 0.015)
    for i, y in enumerate((0.330, 0.440, 0.550)):
        face(k, "bass-hole-%d" % (i + 1), "bass", "ink", MAPLE, B, y, 0.033, 0.009, 0.009)
    k.bead("bass-key-cup", "bass-key", "sunflower", BRASS, (B, 0.172, -0.034), (0.015, 0.015, 0.007))
    k.bar("bass-key-lever", "bass-key", "sunflower", BRASS, (B, 0.194, -0.035), (B, 0.266, -0.037), 0.008)
    return (
        text("The character: four fat turned pipes of rising height on a cocoa board, two yellow and two chestnut red, each with a flared bell, swollen rings, a bulging head with a black mouth and a dark worn beak; the bass wears a cap with a brass crook bending back, tenor and bass a brass key low on the foot.", "Die Figur: vier dicke gedrechselte Pfeifen ansteigender Höhe auf einem kakaobraunen Brett, zwei gelbe und zwei kastanienrote, jede mit ausladendem Becher, geschwollenen Ringen, bauchigem Kopf mit schwarzem Mund und dunkel abgenutztem Schnabel; der Bass trägt eine Kappe mit zurückgebogenem Messing-S-Bogen, Tenor und Bass eine Messingklappe tief am Fuss."),
        text("Bodies 29 / 36 / 44 / 60 mm thick instead of about 22 / 30 / 38 / 52 mm, bells 40 / 52 / 64 / 84 mm instead of 33 / 46 / 57 / 78 mm, head bulges 43 / 55 / 68 / 86 mm, windows 16 to 30 mm wide, finger holes 11 to 18 mm instead of 5 to 9 mm, key cups 24 and 30 mm, crook 18 mm thick instead of 6 mm, stickers 22 to 40 mm, board 30 mm instead of 27 mm. Pen 0.07 (0.175 mm contour) set by hand because the soprano is 0.8 mm thick on paper.", "Körper 29 / 36 / 44 / 60 mm dick statt etwa 22 / 30 / 38 / 52 mm, Becher 40 / 52 / 64 / 84 mm statt 33 / 46 / 57 / 78 mm, Kopfwülste 43 / 55 / 68 / 86 mm, Fenster 16 bis 30 mm breit, Grifflöcher 11 bis 18 mm statt 5 bis 9 mm, Klappendeckel 24 und 30 mm, S-Bogen 18 mm dick statt 6 mm, Aufkleber 22 bis 40 mm, Brett 30 mm statt 27 mm. Stift 0,07 (0,175 mm Kontur) von Hand gesetzt, weil die Sopranflöte auf dem Papier 0,8 mm dick ist."),
        text("Three finger holes per recorder stand for seven, the window with its labium is one black mouth, each key a cup and a lever; the pegs stand inside the feet and show when a recorder is taken up. Traces of use: the cocoa beaks worn to bare wood and the worn cap of the bass, a cream inventory sticker on every head and one on the board, the cream scuffed front edge of the board.", "Drei Grifflöcher pro Flöte stehen für sieben, das Fenster mit Labium ist ein schwarzer Mund, jede Klappe ein Deckel und ein Hebel; die Zapfen stecken in den Füssen und zeigen sich, wenn eine Flöte abgehoben wird. Gebrauchsspuren: die kakaobraun blank gespielten Schnäbel und die abgegriffene Kappe des Basses, ein cremeweisser Inventaraufkleber auf jedem Kopf und einer am Brett, die cremeweiss abgestossene Vorderkante des Bretts."),
        text("Thumb holes, double holes, strap eye, key saddles and touches, peg collars, bores.", "Daumenlöcher, Doppellöcher, Gurtöse, Klappenböckchen und Drücker, Zapfenkragen, Bohrungen."),
    )


def toy(k):
    k.pen = 0.055
    k.box("board", "rack", "shade", BEECH, 0.0, 0.016, 0.0, 0.310, 0.016, 0.100)
    k.bead("board-sticker", "rack", "cream", PAPER, (-0.150, 0.016, -0.0985), (0.045, 0.013, 0.003))
    k.bar("board-scuff", "rack", "cream", BEECH, (0.020, 0.024, -0.087), (0.190, 0.024, -0.087), 0.010, 0.013)
    for tag, x, r in (("soprano", S, 0.009), ("alto", A, 0.010), ("tenor", T, 0.012), ("bass", B, 0.015)):
        k.bar("peg-" + tag, "peg-" + tag, "shade", BEECH, (x, 0.030, 0.0), (x, 0.085, 0.0), r)
    turned(k, "soprano-middle", "soprano", "sunflower", PEAR, S, [(0.032, 0.019), (0.042, 0.025), (0.060, 0.020), (0.235, 0.020), (0.252, 0.022)])
    turned(k, "soprano-head", "soprano", "sunflower", PEAR, S, [(0.246, 0.021), (0.262, 0.026), (0.300, 0.025), (0.316, 0.020)])
    beak(k, "soprano", PEAR_WORN, S, [(0.308, 0.0, 0.020), (0.336, 0.004, 0.016), (0.357, 0.009, 0.008)])
    face(k, "soprano-window", "soprano", "ink", PEAR, S, 0.290, 0.0255, 0.011, 0.008)
    for i, y in ((1, 0.130), (3, 0.200)):
        face(k, "soprano-hole-%d" % i, "soprano", "ink", PEAR, S, y, 0.020, 0.0075, 0.0075)
    turned(k, "alto-middle", "alto", "sunflower", PEAR, A, [(0.032, 0.023), (0.044, 0.030), (0.066, 0.024), (0.350, 0.025), (0.372, 0.027)])
    turned(k, "alto-head", "alto", "sunflower", PEAR, A, [(0.364, 0.026), (0.384, 0.032), (0.440, 0.031), (0.462, 0.025)])
    beak(k, "alto", PEAR_WORN, A, [(0.452, 0.0, 0.025), (0.484, 0.005, 0.020), (0.507, 0.011, 0.010)])
    face(k, "alto-window", "alto", "ink", PEAR, A, 0.436, 0.031, 0.013, 0.009)
    face(k, "alto-sticker", "alto", "cream", PAPER, A, 0.398, 0.0315, 0.020, 0.016)
    for i, y in ((1, 0.180), (3, 0.280)):
        face(k, "alto-hole-%d" % i, "alto", "ink", PEAR, A, y, 0.025, 0.008, 0.008)
    turned(k, "tenor-middle", "tenor", "cherry", MAPLE, T, [(0.032, 0.028), (0.046, 0.036), (0.072, 0.029), (0.470, 0.030), (0.497, 0.033)])
    turned(k, "tenor-head", "tenor", "cherry", MAPLE, T, [(0.488, 0.031), (0.512, 0.038), (0.590, 0.037), (0.620, 0.030)])
    beak(k, "tenor", MAPLE_WORN, T, [(0.608, 0.0, 0.030), (0.648, 0.006, 0.024), (0.677, 0.014, 0.012)])
    face(k, "tenor-window", "tenor", "ink", MAPLE, T, 0.576, 0.037, 0.015, 0.010)
    for i, y in ((1, 0.270), (3, 0.390)):
        face(k, "tenor-hole-%d" % i, "tenor", "ink", MAPLE, T, y, 0.030, 0.009, 0.009)
    k.bead("tenor-key-cup", "tenor-key", "sunflower", BRASS, (T, 0.130, -0.030), (0.016, 0.022, 0.007))
    turned(k, "bass-middle", "bass", "cherry", MAPLE, B, [(0.032, 0.036), (0.048, 0.046), (0.080, 0.036), (0.690, 0.037), (0.724, 0.040)])
    turned(k, "bass-head", "bass", "cherry", MAPLE, B, [(0.714, 0.038), (0.742, 0.046), (0.880, 0.045), (0.916, 0.038)])
    turned(k, "bass-cap", "bass", "shade", MAPLE_WORN, B, [(0.906, 0.038), (0.924, 0.045), (0.948, 0.036), (0.962, 0.016)])
    crook(k, [(0.945, 0.0, 0.012), (0.982, 0.002, 0.012), (0.998, 0.016, 0.012), (1.003, 0.034, 0.012), (0.992, 0.054, 0.011), (0.960, 0.064, 0.010)])
    face(k, "bass-window", "bass", "ink", MAPLE, B, 0.862, 0.045, 0.018, 0.012)
    face(k, "bass-sticker", "bass", "cream", PAPER, B, 0.794, 0.0455, 0.026, 0.019)
    for i, y in ((1, 0.360), (3, 0.540)):
        face(k, "bass-hole-%d" % i, "bass", "ink", MAPLE, B, y, 0.037, 0.011, 0.011)
    k.bead("bass-key-cup", "bass-key", "sunflower", BRASS, (B, 0.200, -0.038), (0.019, 0.028, 0.008))
    return (
        text("The toy: the four pipes of rising height on the cocoa board, two yellow, two chestnut red, each with bell, head bulge, black mouth and dark beak, the bass with its dark cap and brass crook, tenor and bass with a brass key.", "Das Spielzeug: die vier Pfeifen ansteigender Höhe auf dem kakaobraunen Brett, zwei gelbe, zwei kastanienrote, jede mit Becher, Kopfwulst, schwarzem Mund und dunklem Schnabel, der Bass mit dunkler Kappe und Messing-S-Bogen, Tenor und Bass mit Messingklappe."),
        text("Bodies 40 / 50 / 60 / 74 mm thick, bells 50 / 60 / 72 / 92 mm, head bulges 52 / 64 / 76 / 92 mm, windows 22 to 36 mm, finger holes 15 to 22 mm, keys one drop of 32 and 38 mm, crook 24 mm thick, stickers 40 and 52 mm, board 32 mm, so that every colour survives the 0.1375 mm contour of the pen set by hand.", "Körper 40 / 50 / 60 / 74 mm dick, Becher 50 / 60 / 72 / 92 mm, Kopfwülste 52 / 64 / 76 / 92 mm, Fenster 22 bis 36 mm, Grifflöcher 15 bis 22 mm, Klappen je ein Tropfen von 32 und 38 mm, S-Bogen 24 mm dick, Aufkleber 40 und 52 mm, Brett 32 mm, damit jede Farbe die 0,1375-mm-Kontur des von Hand gesetzten Stifts übersteht."),
        text("Foot and middle joint are one turned body with the bell, two finger holes stand for three, each key is one drop. Traces of use: the cocoa worn beaks and the worn cap, inventory stickers on alto and bass and one on the board, the scuffed front edge of the board.", "Fuss und Mittelstück sind ein gedrechselter Körper mit Becher, zwei Grifflöcher stehen für drei, jede Klappe ist ein Tropfen. Gebrauchsspuren: die kakaobraun abgenutzten Schnäbel und die abgegriffene Kappe, Inventaraufkleber auf Alt und Bass und einer am Brett, die abgestossene Vorderkante des Bretts."),
        text("Socket rings, key levers, stickers of soprano and tenor, one finger hole each and everything omitted at 1:50.", "Zapfenringe, Klappenhebel, Aufkleber von Sopran und Tenor, je ein Griffloch und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.045
    k.box("board", "rack", "shade", BEECH, 0.0, 0.018, 0.0, 0.310, 0.018, 0.100)
    k.bar("board-scuff", "rack", "cream", BEECH, (0.000, 0.022, -0.078), (0.190, 0.022, -0.078), 0.016, 0.021)
    turned(k, "soprano-middle", "soprano", "sunflower", PEAR, S, [(0.032, 0.030), (0.050, 0.036), (0.090, 0.031), (0.250, 0.033), (0.290, 0.037), (0.318, 0.032)])
    beak(k, "soprano", PEAR_WORN, S, [(0.306, 0.0, 0.032), (0.336, 0.005, 0.026), (0.357, 0.012, 0.014)])
    face(k, "soprano-window", "soprano", "ink", PEAR, S, 0.272, 0.036, 0.016, 0.012)
    turned(k, "alto-middle", "alto", "sunflower", PEAR, A, [(0.032, 0.034), (0.052, 0.041), (0.100, 0.035), (0.370, 0.037), (0.420, 0.042), (0.464, 0.036)])
    beak(k, "alto", PEAR_WORN, A, [(0.450, 0.0, 0.036), (0.484, 0.006, 0.029), (0.507, 0.014, 0.016)])
    face(k, "alto-window", "alto", "ink", PEAR, A, 0.410, 0.041, 0.018, 0.013)
    turned(k, "tenor-middle", "tenor", "cherry", MAPLE, T, [(0.032, 0.038), (0.054, 0.046), (0.110, 0.039), (0.500, 0.041), (0.560, 0.047), (0.622, 0.040)])
    beak(k, "tenor", MAPLE_WORN, T, [(0.606, 0.0, 0.040), (0.648, 0.007, 0.032), (0.677, 0.016, 0.018)])
    face(k, "tenor-window", "tenor", "ink", MAPLE, T, 0.548, 0.046, 0.020, 0.014)
    face(k, "tenor-hole-2", "tenor", "ink", MAPLE, T, 0.340, 0.040, 0.013, 0.013)
    k.bead("tenor-key-cup", "tenor-key", "sunflower", BRASS, (T, 0.150, -0.040), (0.025, 0.036, 0.009))
    turned(k, "bass-middle", "bass", "cherry", MAPLE, B, [(0.032, 0.044), (0.056, 0.052), (0.130, 0.044), (0.720, 0.046), (0.810, 0.052), (0.900, 0.046)])
    turned(k, "bass-cap", "bass", "shade", MAPLE_WORN, B, [(0.886, 0.046), (0.918, 0.052), (0.948, 0.040), (0.962, 0.020)])
    crook(k, [(0.945, 0.0, 0.016), (0.980, 0.004, 0.016), (0.996, 0.022, 0.016), (0.994, 0.044, 0.015), (0.968, 0.058, 0.014)])
    face(k, "bass-window", "bass", "ink", MAPLE, B, 0.800, 0.051, 0.024, 0.016)
    face(k, "bass-sticker", "bass", "cream", PAPER, B, 0.690, 0.0465, 0.034, 0.028)
    face(k, "bass-hole-2", "bass", "ink", MAPLE, B, 0.440, 0.045, 0.014, 0.014)
    k.bead("bass-key-cup", "bass-key", "sunflower", BRASS, (B, 0.230, -0.046), (0.028, 0.042, 0.010))
    return (
        text("The pictogram: four fat pipes of rising height on a cocoa board, two yellow, two red, each with a black mouth, three with a dark beak, the tallest with a dark cap and a brass hook, the two red ones with a brass drop.", "Das Piktogramm: vier dicke Pfeifen ansteigender Höhe auf einem kakaobraunen Brett, zwei gelbe, zwei rote, jede mit schwarzem Mund, drei mit dunklem Schnabel, die grösste mit dunkler Kappe und Messinghaken, die zwei roten mit einem Messingtropfen."),
        text("Bodies 62 / 70 / 78 / 88 mm thick with bells and head bulges of 72 / 82 / 92 / 104 mm (2.2 to 1.5 times), mouths 32 to 48 mm, the two finger holes 26 and 28 mm, keys drops of 50 and 56 mm, crook 32 mm, sticker 68 mm, board 36 mm, so that every colour survives the 0.1125 mm contour of the pen set by hand.", "Körper 62 / 70 / 78 / 88 mm dick mit Bechern und Kopfwülsten von 72 / 82 / 92 / 104 mm (2,2- bis 1,5-fach), Münder 32 bis 48 mm, die zwei Grifflöcher 26 und 28 mm, Klappen als Tropfen von 50 und 56 mm, S-Bogen 32 mm, Aufkleber 68 mm, Brett 36 mm, damit jede Farbe die 0,1125-mm-Kontur des von Hand gesetzten Stifts übersteht."),
        text("Each recorder is one turned body with bell and head bulge; one finger hole on tenor and bass stands for all holes of the consort; the pegs are gone as in the realistic 1:200. Traces of use: the cocoa worn beaks and cap, the inventory sticker on the bass, the scuffed front edge of the board.", "Jede Flöte ist ein gedrechselter Körper mit Becher und Kopfwulst; ein Griffloch an Tenor und Bass steht für alle Löcher des Satzes; die Zapfen entfallen wie im realistischen 1:200. Gebrauchsspuren: die kakaobraun abgenutzten Schnäbel und die Kappe, der Inventaraufkleber am Bass, die abgestossene Vorderkante des Bretts."),
        text("Pegs, heads as separate joints, holes of soprano and alto, stickers of alto and board and everything omitted at 1:100.", "Zapfen, Köpfe als eigene Stücke, Löcher von Sopran und Alt, Aufkleber von Alt und Brett und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.box("board", "rack", "shade", BEECH, 0.0, 0.025, 0.0, 0.310, 0.025, 0.100)
    turned(k, "soprano-middle", "soprano", "sunflower", PEAR, S, [(0.032, 0.060), (0.080, 0.066), (0.250, 0.064), (0.300, 0.060)])
    beak(k, "soprano", PEAR_WORN, S, [(0.270, 0.0, 0.065), (0.325, 0.004, 0.058), (0.357, 0.010, 0.040)])
    turned(k, "alto-middle", "alto", "sunflower", PEAR, A, [(0.032, 0.062), (0.090, 0.068), (0.380, 0.066), (0.440, 0.062)])
    beak(k, "alto", PEAR_WORN, A, [(0.410, 0.0, 0.067), (0.470, 0.004, 0.060), (0.507, 0.010, 0.042)])
    face(k, "alto-window", "alto", "ink", PEAR, A, 0.330, 0.0665, 0.026, 0.026)
    turned(k, "tenor-middle", "tenor", "cherry", MAPLE, T, [(0.032, 0.064), (0.100, 0.070), (0.540, 0.068), (0.610, 0.064)])
    beak(k, "tenor", MAPLE_WORN, T, [(0.575, 0.0, 0.069), (0.640, 0.005, 0.062), (0.677, 0.012, 0.044)])
    k.bead("tenor-key-cup", "tenor-key", "sunflower", BRASS, (T, 0.190, -0.071), (0.050, 0.062, 0.010))
    turned(k, "bass-middle", "bass", "cherry", MAPLE, B, [(0.032, 0.066), (0.110, 0.072), (0.840, 0.070), (0.930, 0.064), (0.962, 0.040)])
    crook(k, [(0.930, 0.030, 0.022), (0.958, 0.030, 0.022), (0.978, 0.038, 0.022), (0.986, 0.058, 0.022), (0.978, 0.078, 0.021)])
    face(k, "bass-window", "bass", "ink", MAPLE, B, 0.760, 0.0705, 0.028, 0.028)
    k.bead("bass-key-cup", "bass-key", "sunflower", BRASS, (B, 0.280, -0.073), (0.052, 0.068, 0.010))
    return (
        text("The confetti: four fat sticks like organ pipes on a cocoa bar, two yellow, two red, three with a dark tip, the tallest with a brass hook, each red one with a brass dot, two with a black mouth.", "Das Konfetti: vier dicke Stäbe wie Orgelpfeifen auf einem kakaobraunen Balken, zwei gelbe, zwei rote, drei mit dunkler Spitze, der grösste mit Messinghaken, jeder rote mit einem Messingpunkt, zwei mit schwarzem Mund."),
        text("Bodies 132 / 136 / 140 / 144 mm thick instead of 22 to 52 mm (the realistic 1:500 widens them to 150 mm), worn beaks 90 mm high and as thick as the bodies, mouths 52 and 56 mm, keys dots of 100 × 124 and 104 × 136 mm, crook 44 mm thick and set on the rear half of the top, board 50 mm: every colour is at least twice the 0.1 mm contour of the thin pen.", "Körper 132 / 136 / 140 / 144 mm dick statt 22 bis 52 mm (das realistische 1:500 verbreitert sie auf 150 mm), abgenutzte Schnäbel 90 mm hoch und so dick wie die Körper, Münder 52 und 56 mm, Klappen als Punkte von 100 × 124 und 104 × 136 mm, S-Bogen 44 mm dick und auf die hintere Hälfte des Endes gesetzt, Brett 50 mm: jede Farbe misst mindestens das Doppelte der 0,1-mm-Kontur des dünnen Stifts."),
        text("Each recorder is one stick; the cap of the bass is merged into its rounded top; the mouths of alto and bass stand for the four windows; both keys stay because they move on their own. Trace of use: the cocoa worn beaks of soprano, alto and tenor.", "Jede Flöte ist ein Stab; die Kappe des Basses ist mit seinem runden Ende verschmolzen; die Münder von Alt und Bass stehen für die vier Fenster; beide Klappen bleiben, weil sie sich allein bewegen. Gebrauchsspur: die kakaobraun abgenutzten Schnäbel von Sopran, Alt und Tenor."),
        text("Bells, head bulges, cap, finger holes, stickers, scuff of the board and every smaller part.", "Becher, Kopfwülste, Kappe, Grifflöcher, Aufkleber, Schramme am Brett und alle kleineren Teile."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
