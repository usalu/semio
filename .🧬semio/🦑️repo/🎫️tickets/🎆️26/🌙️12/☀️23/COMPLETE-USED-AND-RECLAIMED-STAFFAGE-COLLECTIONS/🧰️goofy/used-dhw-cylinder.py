"""🛢️ Goofy used hot water storage cylinder: every number placed by hand (rest-pose metres: ahead, up, left; the pallet deck lies at 0.144).

Usage: python3 used-dhw-cylinder.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-dhw-cylinder.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from c_kit import X, Y, Z, n
from objects_board import Board, text

SLUG = "🧱️components/used-dhw-cylinder"
SHEET, PLASTIC, IRON, ZINC, WEB, ANODE, PINE, DARK, STEEL, RUBBER = "casing-sheet", "cover-plastic", "flange-steel", "zinc-steel", "webbing", "magnesium", "pallet-pine", "tank-inside", "truck-steel", "tyre-rubber"
SIDES = (("r", -1), ("l", 1))


def turned(k, id, sw, mat, rows, **near):
    """🏺 A round part of the cylinder: rows of (height above the deck, radius)."""
    k.egg(id, "tank", sw, mat, "y", [(0.144 + h, 0.0, r, r) for h, r in rows], near=near)


def wrap(k, id, bone, sw, mat, r, h, face, rows, thick):
    """🩹 A flat mark bent round the casing: rows of (degrees from the middle of the face, half height, rise), on the front or on the near side."""
    q = k.rotation(bone, X, Y) if face == "front" else k.rotation(bone, Z, Y)
    sections, places = [], []
    for a, half, rise in rows:
        s, c = r * math.sin(math.radians(a)), r * math.cos(math.radians(a))
        p = (c, 0.144 + h + rise, s) if face == "front" else (s, 0.144 + h + rise, -c)
        places.append(p)
        sections.append({"at": k.point(bone, p), "rx": n(thick), "ry": n(half), "rotation": q})
    k._both(id, bone, sw, mat, "body", sections, tuple(sum(p[i] for p in places) / len(places) for i in range(3)), None)


def hoop(k, r, tube, step):
    """🥨 The strap round the waist: a front and a rear half ring of hose that lies on the deck when it has dropped 0.90 m."""
    for half, start in (("front", -90), ("rear", 90)):
        k.bend("hoop-" + half, "strap-hoop", "grass", WEB, [(r * math.cos(math.radians(start + a)), 1.044 + tube, r * math.sin(math.radians(start + a)), tube) for a in range(0, 181, step)], sagittal=False)
        k.near["hoop-" + half].update(e=0.05 if half == "rear" else 0.06, p=-0.62)


def legs(k, foot, thin, wide, ratchet=None):
    """🎗️ The two strap legs, each on the side of its bone that is up when it lies folded on the deck."""
    for side, up in (("l", -1), ("r", 1)):
        k.own("strap-leg-" + side, "strap-leg-" + side, "grass", WEB, [(foot, up * thin, thin * 0.8, wide * 0.85), (foot + 0.04, up * thin, thin, wide), (0.55, up * thin, thin * 0.9, wide * 0.92), (1.02, up * thin, thin, wide), (1.07, up * thin, thin * 0.8, wide * 0.85)], exponent=4)
    if ratchet:
        a, b, high, half = ratchet
        k.own("ratchet", "strap-leg-r", "sky", ZINC, [(a, thin + high, high * 0.9, half * 0.92), (a + 0.03, thin + high, high, half), (b - 0.03, thin + high, high, half), (b, thin + high, high * 0.9, half * 0.92)], exponent=5, near=dict(e=0.03, p=0.02))


def lips(k, ahead, r, tube, step):
    """👄 The open flange rim as a ring of hose, drawn by its round outline so that no joint shows."""
    for half, start in (("upper", 0), ("lower", 180)):
        k.solid("lips-" + half, "loft", "flange", "cherry", IRON, "body", {"sections": [{"at": k.point("flange", (ahead, 0.444 + r * math.sin(math.radians(start + a)), r * math.cos(math.radians(start + a)))), "rx": n(tube), "ry": n(tube)} for a in range(0, 181, step)], "capStart": True, "capEnd": True})
    q = k.rotation("flange", Y, Z)
    k._both("lips", "flange", "cherry", IRON, "body", [{"at": k.point("flange", (ahead + tube * t, 0.444, 0.0)), "rx": n(r + tube * s), "ry": n(r + tube * s), "rotation": q} for t, s in ((-0.95, 0.3), (-0.5, 0.86), (0.0, 1.0), (0.5, 0.86), (0.95, 0.3))], (ahead, 0.444, 0.0), dict(e=-0.02), solid=False)


def disc(k, id, bone, sw, mat, ahead, up, left, half, r, **near):
    """🪙 A fat coin that looks ahead."""
    k.egg(id, bone, sw, mat, "x", [(ahead - half, up, r * 0.86, r * 0.86), (ahead - half * 0.5, up, r * 0.98, r * 0.98), (ahead + half * 0.5, up, r * 0.98, r * 0.98), (ahead + half, up, r * 0.86, r * 0.86)], cz=left, near=near)


def character(k):
    k.pen = 0.10
    for j, (z, half, sw) in enumerate(((-0.328, 0.072, "sunflower"), (-0.164, 0.052, "sunflower"), (0.0, 0.072, "shade"), (0.164, 0.052, "sunflower"), (0.328, 0.072, "sunflower"))):
        k.box("deck-%d" % (j + 1), "pallet", sw, PINE, 0.0, 0.129, z, 0.600, 0.015, half)
    for i, x in enumerate((-0.527, 0.0, 0.527)):
        k.box("cross-%d" % (i + 1), "pallet", "cream", PINE, x, 0.106, 0.0, 0.070, 0.012, 0.396)
        for j, z in enumerate((-0.345, 0.0, 0.345)):
            k.box("block-%d%d" % (i + 1, j + 1), "pallet", "shade", PINE, x, 0.062, z, 0.070, 0.036, 0.055 if z else 0.070)
    for j, z in enumerate((-0.345, 0.0, 0.345)):
        k.box("bottom-%d" % (j + 1), "pallet", "sunflower", PINE, 0.0, 0.015, z, 0.598, 0.015, 0.052 if z else 0.070)
    turned(k, "ring", "sky", PLASTIC, [(0.000, 0.205), (0.008, 0.218), (0.045, 0.220), (0.075, 0.205)], e=-0.01, f=-0.01)
    turned(k, "casing", "cream", SHEET, [(0.050, 0.236), (0.066, 0.268), (0.110, 0.297), (0.200, 0.314), (0.320, 0.318), (0.480, 0.312), (0.680, 0.294), (0.840, 0.276), (0.930, 0.270), (1.020, 0.275), (1.160, 0.291), (1.320, 0.303), (1.480, 0.303), (1.600, 0.296), (1.660, 0.288)])
    turned(k, "beret", "sky", PLASTIC, [(1.612, 0.298), (1.622, 0.316), (1.642, 0.326), (1.664, 0.322), (1.688, 0.298), (1.708, 0.250), (1.720, 0.180), (1.725, 0.090)], e=0.01, f=0.01)
    turned(k, "outlet", "cream", ZINC, [(1.712, 0.022), (1.722, 0.024), (1.728, 0.040), (1.740, 0.042), (1.750, 0.030)], e=0.02, f=0.02)
    for name, h in (("cold-inlet", 0.12), ("coil-return", 0.30), ("coil-flow", 0.80), ("circulation", 1.10)):
        k.egg("stub-" + name, "tank", "shade", ZINC, "z", [(-0.345, 0.0, 0.022, 0.022), (-0.260, 0.0, 0.024, 0.024)], cz=0.144 + h)
        k.egg("cap-" + name, "tank", "sky", ZINC, "z", [(-0.372, 0.0, 0.027, 0.027), (-0.364, 0.0, 0.035, 0.035), (-0.342, 0.0, 0.037, 0.037), (-0.334, 0.0, 0.032, 0.032)], cz=0.144 + h)
    disc(k, "dial-rim", "dial", "sky", ZINC, 0.309, 1.344, 0.0, 0.016, 0.062, e=-0.02)
    disc(k, "dial-face", "dial", "sunflower", ZINC, 0.323, 1.344, 0.0, 0.007, 0.043, e=-0.02)
    k.bar("dial-needle", "dial", "ink", ZINC, (0.331, 1.340, 0.004), (0.331, 1.364, -0.018), 0.009, 0.005)
    k.near["dial-needle"].update(e=-0.02)
    k.egg("neck", "flange", "shade", IRON, "x", [(0.270, 0.444, 0.074, 0.074), (0.336, 0.444, 0.076, 0.076)], near=dict(e=-0.03))
    lips(k, 0.350, 0.077, 0.027, 15)
    disc(k, "throat", "flange", "ink", DARK, 0.336, 0.444, 0.0, 0.006, 0.058, e=-0.03, f=0.03)
    k.bead("lime-crust", "flange", "cream", IRON, (0.343, 0.417, -0.002), (0.007, 0.016, 0.034), near=dict(e=-0.03, f=0.035))
    for j in range(7):
        a = math.radians(45 * (j + 1))
        k.bead("lip-hole-%d" % (j + 1), "flange", "ink", IRON, (0.375, 0.444 + 0.079 * math.sin(a), 0.079 * math.cos(a)), (0.004, 0.010, 0.010), near=dict(e=-0.02, f=0.02))
        k.bead("lid-hole-%d" % (j + 1), "cover", "ink", IRON, (0.402, 0.444 + 0.072 * math.sin(a), 0.150 - 0.072 * math.cos(a)), (0.004, 0.010, 0.010), near=dict(f=0.02))
    disc(k, "lid", "cover", "cherry", IRON, 0.390, 0.444, 0.150, 0.012, 0.102)
    k.bead("pivot", "cover", "sky", ZINC, (0.405, 0.444, 0.075), (0.010, 0.020, 0.020), near=dict(f=0.03))
    hoop(k, 0.286, 0.030, 15)
    legs(k, 0.020, 0.019, 0.031, (0.27, 0.43, 0.024, 0.040))
    k.egg("anode-head", "anode", "sky", ANODE, "z", [(-0.214, 0.470, 0.024, 0.024), (-0.206, 0.470, 0.030, 0.030), (-0.180, 0.470, 0.030, 0.030), (-0.172, 0.470, 0.024, 0.024)], cz=0.174)
    k.egg("anode-rod", "anode", "shade", ANODE, "z", [(-0.178, 0.470, 0.021, 0.021), (-0.120, 0.471, 0.025, 0.025), (-0.060, 0.469, 0.018, 0.018), (-0.010, 0.471, 0.023, 0.023), (0.050, 0.469, 0.014, 0.014), (0.100, 0.471, 0.019, 0.019), (0.160, 0.470, 0.011, 0.011), (0.220, 0.470, 0.010, 0.010), (0.300, 0.470, 0.008, 0.008)], cz=0.172)
    for side, s in SIDES:
        k.bend("truck-rail-" + side, "truck", "cherry", STEEL, [(-1.008, 0.022, s * 0.168, 0.020), (-1.006, 0.300, s * 0.168, 0.021), (-1.010, 0.700, s * 0.168, 0.020), (-1.008, 1.060, s * 0.168, 0.021), (-1.014, 1.120, s * 0.168, 0.021), (-1.034, 1.154, s * 0.168, 0.021), (-1.066, 1.166, s * 0.168, 0.021)])
        k.bar("truck-grip-" + side, "truck", "ink", RUBBER, (-1.070, 1.166, s * 0.168), (-1.126, 1.166, s * 0.168), 0.025, 0.028)
        k.wheel("wheel-" + side, "truck", "ink", RUBBER, (-1.020, 0.108, s * 0.236), 0.108, 0.108, 0.034)
        k.bead("hub-" + side, "truck", "sunflower", ZINC, (-1.020, 0.108, s * 0.268), (0.046, 0.046, 0.012))
    for j, (y, r) in enumerate(((0.280, 0.018), (0.650, 0.018), (1.030, 0.020))):
        k.bar("truck-bar-%d" % (j + 1), "truck", "sunflower", STEEL, (-0.996, y, -0.158), (-0.996, y, 0.158), r)
    k.box("truck-toe", "truck", "sky", STEEL, -0.836, 0.011, 0.0, 0.158, 0.011, 0.186)
    k.bar("truck-axle", "truck", "sky", ZINC, (-1.020, 0.108, -0.200), (-1.020, 0.108, 0.200), 0.018)
    wrap(k, "lime-run-mouth", "tank", "shade", SHEET, 0.309, 0.150, "front", [(-8, 0.012, 0.020), (-5, 0.045, 0.004), (-1, 0.062, -0.012), (3, 0.034, 0.012), (7, 0.046, 0.000), (10, 0.012, 0.022)], 0.006)
    wrap(k, "lime-run-circulation", "tank", "shade", SHEET, 0.292, 1.055, "near", [(-4, 0.008, 0.000), (-1, 0.040, -0.006), (3, 0.022, 0.008), (5, 0.008, 0.012)], 0.006)
    wrap(k, "lime-run-coil", "tank", "shade", SHEET, 0.294, 0.700, "near", [(-4, 0.010, 0.022), (-1, 0.034, 0.014), (2, 0.066, -0.010), (5, 0.012, 0.024)], 0.006)
    wrap(k, "label", "tank", "sunflower", SHEET, 0.303, 1.370, "near", [(10, 0.030, 0.010), (13, 0.056, 0.000), (24, 0.060, 0.002), (30, 0.050, -0.006), (35, 0.058, 0.004), (38, 0.024, 0.022)], 0.006)
    wrap(k, "scratch-side", "tank", "shade", SHEET, 0.302, 1.480, "near", [(-38, 0.006, -0.050), (-30, 0.012, -0.022), (-20, 0.013, 0.012), (-12, 0.006, 0.040)], 0.005)
    wrap(k, "scratch-front", "tank", "shade", SHEET, 0.297, 0.660, "front", [(-46, 0.006, -0.050), (-38, 0.013, -0.018), (-28, 0.012, 0.018), (-20, 0.006, 0.044)], 0.005)
    wrap(k, "strap-rub", "tank", "shade", SHEET, 0.281, 0.830, "front", [(-30, 0.006, 0.004), (-16, 0.012, 0.000), (4, 0.010, 0.003), (24, 0.013, -0.002), (36, 0.006, 0.004)], 0.005)
    k.bead("truck-chip", "truck", "cream", STEEL, (-1.008, 0.500, -0.187), (0.016, 0.062, 0.005))
    return (
        text("The character: a pot-bellied cream gentleman with a sky beret, one astonished dial eye and a grass-green belt that pinches the waist. The navel is a gaping cherry mouth with an ink throat, its lid dangles beside it on one bolt. Behind waits a little cherry hand truck on ink wheels.", "Die Figur: ein dickbäuchiger cremefarbener Herr mit himmelblauer Baskenmütze, einem staunenden Thermometerauge und einem grasgrünen Gürtel, der die Taille einschnürt. Der Nabel ist ein kirschroter offener Mund mit tintenschwarzem Schlund, sein Deckel baumelt an einer Schraube daneben. Dahinter wartet eine kleine kirschrote Sackkarre auf Tintenrädern."),
        text("Belly 636 mm, waist 540 mm instead of an even 600 mm, beret 652 mm. Dial 124 mm instead of 80 mm, flange 208 mm instead of 180 mm, caps 74 mm instead of 48 mm, strap 38 mm thick instead of 3 mm. The outer box is that of the real lot.", "Bauch 636 mm, Taille 540 mm statt gleichmäßig 600 mm, Mütze 652 mm. Thermometer 124 mm statt 80 mm, Flansch 208 mm statt 180 mm, Kappen 74 mm statt 48 mm, Gurt 38 mm dick statt 3 mm. Der Außenkasten ist der des echten Loses."),
        text("The flange is a ring of hose round a real recess. Traces of use: lime crust in the bore, cocoa lime runs below the flange and two caps, seven empty bolt holes in rim and lid, scratches, the rub mark of the strap, the anode eaten to its wire, a chipped truck rail, one grey board.", "Der Flansch ist ein Schlauchring um eine echte Vertiefung. Gebrauchsspuren: Kalkkruste in der Öffnung, kakaobraune Kalkläufer unter Flansch und zwei Kappen, sieben leere Schraubenlöcher in Rand und Deckel, Kratzer, die Scheuerspur des Gurts, die bis auf den Draht zerfressene Anode, ein abgeplatzter Karrenholm, ein vergrautes Brett."),
        text("Casing seam, text on label and dial, thread of the caps, nails of the pallet, webbing pattern.", "Mantelnaht, Schrift auf Schild und Thermometer, Gewinde der Kappen, Nägel der Palette, Gewebe des Gurts."),
    )


def toy(k):
    k.pen = 0.07
    for j, (z, half, sw) in enumerate(((-0.322, 0.078, "sunflower"), (0.0, 0.190, "shade"), (0.322, 0.078, "sunflower"))):
        k.box("deck-%d" % (j + 1), "pallet", sw, PINE, 0.0, 0.119, z, 0.600, 0.025, half)
    for i, x in enumerate((-0.520, 0.0, 0.520)):
        for j, z in enumerate((-0.338, 0.0, 0.338)):
            k.box("block-%d%d" % (i + 1, j + 1), "pallet", "shade", PINE, x, 0.049, z, 0.078, 0.049, 0.062 if z else 0.078)
    turned(k, "ring", "sky", PLASTIC, [(0.000, 0.206), (0.010, 0.222), (0.050, 0.222), (0.080, 0.206)], e=-0.01, f=-0.01)
    turned(k, "casing", "cream", SHEET, [(0.050, 0.232), (0.074, 0.274), (0.150, 0.308), (0.300, 0.322), (0.500, 0.312), (0.720, 0.288), (0.930, 0.264), (1.120, 0.284), (1.340, 0.304), (1.540, 0.302), (1.660, 0.286)])
    turned(k, "beret", "sky", PLASTIC, [(1.590, 0.300), (1.606, 0.322), (1.636, 0.332), (1.670, 0.316), (1.700, 0.262), (1.718, 0.160)], e=0.01, f=0.01)
    turned(k, "outlet", "cream", ZINC, [(1.704, 0.036), (1.718, 0.050), (1.738, 0.050), (1.750, 0.036)], e=0.02, f=0.02)
    for name, h in (("cold-inlet", 0.10), ("coil-return", 0.30), ("coil-flow", 0.77), ("circulation", 1.13)):
        k.egg("cap-" + name, "tank", "sky", ZINC, "z", [(-0.378, 0.0, 0.036, 0.036), (-0.366, 0.0, 0.045, 0.045), (-0.330, 0.0, 0.045, 0.045), (-0.262, 0.0, 0.036, 0.036)], cz=0.144 + h)
    disc(k, "dial-rim", "dial", "sky", ZINC, 0.312, 1.350, 0.0, 0.020, 0.076, e=-0.02)
    disc(k, "dial-face", "dial", "sunflower", ZINC, 0.329, 1.350, 0.0, 0.008, 0.050, e=-0.02)
    k.bead("dial-needle", "dial", "ink", ZINC, (0.337, 1.356, -0.006), (0.005, 0.017, 0.017), near=dict(e=-0.02))
    k.egg("neck", "flange", "shade", IRON, "x", [(0.270, 0.444, 0.078, 0.078), (0.340, 0.444, 0.080, 0.080)], near=dict(e=-0.03))
    lips(k, 0.354, 0.086, 0.030, 15)
    disc(k, "throat", "flange", "ink", DARK, 0.340, 0.444, 0.0, 0.006, 0.064, e=-0.03, f=0.03)
    disc(k, "lid", "cover", "cherry", IRON, 0.398, 0.444, 0.150, 0.015, 0.108)
    k.bead("pivot", "cover", "sky", ZINC, (0.415, 0.444, 0.075), (0.011, 0.027, 0.027), near=dict(f=0.03))
    hoop(k, 0.284, 0.036, 15)
    legs(k, 0.030, 0.026, 0.037, (0.25, 0.45, 0.028, 0.048))
    k.egg("anode", "anode", "shade", ANODE, "z", [(-0.216, 0.476, 0.030, 0.030), (-0.200, 0.476, 0.038, 0.038), (-0.166, 0.476, 0.036, 0.036), (-0.140, 0.476, 0.026, 0.026), (-0.040, 0.478, 0.030, 0.030), (0.060, 0.474, 0.021, 0.021), (0.160, 0.477, 0.024, 0.024), (0.300, 0.476, 0.014, 0.014)], cz=0.182)
    for side, s in SIDES:
        k.bend("truck-rail-" + side, "truck", "cherry", STEEL, [(-1.006, 0.027, s * 0.164, 0.026), (-1.004, 0.560, s * 0.164, 0.026), (-1.006, 1.050, s * 0.164, 0.027), (-1.020, 1.126, s * 0.164, 0.027), (-1.058, 1.158, s * 0.164, 0.027)])
        k.bar("truck-grip-" + side, "truck", "ink", RUBBER, (-1.062, 1.158, s * 0.164), (-1.120, 1.158, s * 0.164), 0.031)
        k.wheel("wheel-" + side, "truck", "ink", RUBBER, (-1.020, 0.110, s * 0.234), 0.110, 0.110, 0.038)
        k.bead("hub-" + side, "truck", "sunflower", ZINC, (-1.020, 0.110, s * 0.270), (0.052, 0.052, 0.013))
    for j, y in enumerate((0.300, 0.980)):
        k.bar("truck-bar-%d" % (j + 1), "truck", "sunflower", STEEL, (-0.998, y, -0.150), (-0.998, y, 0.150), 0.026)
    k.box("truck-toe", "truck", "sky", STEEL, -0.836, 0.015, 0.0, 0.160, 0.015, 0.190)
    wrap(k, "lime-run-mouth", "tank", "shade", SHEET, 0.308, 0.142, "front", [(-9, 0.014, 0.018), (-4, 0.060, -0.004), (1, 0.052, 0.002), (6, 0.058, -0.012), (10, 0.014, 0.018)], 0.008)
    wrap(k, "lime-run-coil", "tank", "shade", SHEET, 0.299, 0.640, "near", [(-6, 0.014, 0.022), (-2, 0.058, 0.004), (3, 0.074, -0.012), (7, 0.014, 0.022)], 0.008)
    wrap(k, "label", "tank", "sunflower", SHEET, 0.304, 1.390, "near", [(9, 0.034, 0.010), (13, 0.062, 0.000), (28, 0.064, -0.004), (36, 0.062, 0.004), (40, 0.028, 0.022)], 0.008)
    wrap(k, "scratch-front", "tank", "shade", SHEET, 0.298, 0.650, "front", [(-46, 0.010, -0.052), (-37, 0.020, -0.016), (-27, 0.020, 0.020), (-18, 0.010, 0.048)], 0.007)
    return (
        text("The toy: cream pear with a sky beret, dial eye, green belt with a buckle, open cherry navel with dangling lid, four sky buttons down the side and the red hand truck.", "Das Spielzeug: cremefarbene Birne mit himmelblauer Mütze, Thermometerauge, grünem Gürtel mit Schnalle, offenem kirschrotem Nabel mit baumelndem Deckel, vier himmelblauen Knöpfen an der Seite und roter Sackkarre."),
        text("Belly 644 mm, waist 528 mm, dial 152 mm, flange 232 mm, caps 90 mm, strap 52 mm thick, truck tubes 52 mm. The upper cap moves up and the third down to clear the belt.", "Bauch 644 mm, Taille 528 mm, Thermometer 152 mm, Flansch 232 mm, Kappen 90 mm, Gurt 52 mm dick, Karrenrohre 52 mm. Die obere Kappe rückt hinauf und die dritte hinab, damit der Gürtel frei bleibt."),
        text("Pallet of three fat boards on nine blocks, stub and cap one button, anode one knobbly stick, truck with two cross bars. The flange keeps its real recess; traces of use: two lime runs, label, scratch, eaten anode, grey middle board.", "Palette aus drei dicken Brettern auf neun Klötzen, Stutzen und Kappe ein Knopf, Anode ein knubbeliger Stab, Karre mit zwei Querstreben. Der Flansch behält seine echte Vertiefung; Gebrauchsspuren: zwei Kalkläufer, Schild, Kratzer, zerfressene Anode, vergrautes Mittelbrett."),
        text("Bolt holes, lime crust, strap rub, cross and bottom boards, axle, chip on the rail.", "Schraubenlöcher, Kalkkruste, Scheuerspur des Gurts, Quer- und Bodenbretter, Achse, Abplatzer am Holm."),
    )


def pictogram(k):
    k.pen = 0.05
    k.box("deck", "pallet", "sunflower", PINE, 0.0, 0.112, 0.0, 0.600, 0.032, 0.400)
    for i, x in enumerate((-0.505, 0.0, 0.505)):
        for side, s in SIDES:
            k.box("block-%d-%s" % (i + 1, side), "pallet", "shade", PINE, x, 0.044, s * 0.310, 0.092, 0.044, 0.088)
    turned(k, "ring", "sky", PLASTIC, [(0.000, 0.215), (0.050, 0.230), (0.100, 0.215)], e=-0.01, f=-0.01)
    turned(k, "casing", "cream", SHEET, [(0.056, 0.240), (0.120, 0.306), (0.290, 0.330), (0.600, 0.304), (0.930, 0.252), (1.240, 0.300), (1.500, 0.308), (1.660, 0.280)])
    turned(k, "beret", "sky", PLASTIC, [(1.560, 0.302), (1.584, 0.332), (1.630, 0.340), (1.684, 0.304), (1.716, 0.190)], e=0.01, f=0.01)
    turned(k, "outlet", "cream", ZINC, [(1.692, 0.050), (1.710, 0.064), (1.736, 0.064), (1.750, 0.048)], e=0.02, f=0.02)
    for name, h in (("cold-inlet", 0.18), ("coil-flow", 0.68), ("circulation", 1.20)):
        k.egg("cap-" + name, "tank", "sky", ZINC, "z", [(-0.386, 0.0, 0.048, 0.048), (-0.370, 0.0, 0.060, 0.060), (-0.320, 0.0, 0.060, 0.060), (-0.255, 0.0, 0.048, 0.048)], cz=0.144 + h)
    disc(k, "dial", "dial", "sunflower", ZINC, 0.316, 1.384, 0.0, 0.024, 0.084, e=-0.02)
    k.bead("dial-needle", "dial", "ink", ZINC, (0.342, 1.390, -0.008), (0.007, 0.027, 0.027), near=dict(e=-0.02))
    k.egg("neck", "flange", "shade", IRON, "x", [(0.270, 0.444, 0.084, 0.084), (0.346, 0.444, 0.086, 0.086)], near=dict(e=-0.03))
    lips(k, 0.364, 0.100, 0.038, 18)
    disc(k, "throat", "flange", "ink", DARK, 0.346, 0.444, 0.0, 0.007, 0.072, e=-0.03, f=0.03)
    disc(k, "lid", "cover", "cherry", IRON, 0.424, 0.444, 0.156, 0.022, 0.116)
    hoop(k, 0.280, 0.046, 18)
    legs(k, 0.040, 0.036, 0.046, (0.22, 0.48, 0.034, 0.058))
    k.egg("anode", "anode", "shade", ANODE, "z", [(-0.226, 0.490, 0.042, 0.042), (-0.190, 0.490, 0.050, 0.050), (-0.140, 0.490, 0.042, 0.042), (0.040, 0.490, 0.036, 0.036), (0.290, 0.490, 0.022, 0.022)], cz=0.194)
    for side, s in SIDES:
        k.bend("truck-rail-" + side, "truck", "cherry", STEEL, [(-1.002, 0.037, s * 0.150, 0.036), (-1.002, 0.600, s * 0.150, 0.036), (-1.004, 1.080, s * 0.150, 0.036), (-1.044, 1.150, s * 0.150, 0.036)])
        k.bar("truck-grip-" + side, "truck", "ink", RUBBER, (-1.050, 1.150, s * 0.150), (-1.112, 1.150, s * 0.150), 0.038)
        k.wheel("wheel-" + side, "truck", "ink", RUBBER, (-1.020, 0.114, s * 0.230), 0.114, 0.114, 0.044)
        k.bead("hub-" + side, "truck", "sunflower", ZINC, (-1.020, 0.114, s * 0.272), (0.060, 0.060, 0.014))
    k.bar("truck-bar", "truck", "sunflower", STEEL, (-1.000, 0.940, -0.130), (-1.000, 0.940, 0.130), 0.040)
    k.box("truck-toe", "truck", "sky", STEEL, -0.836, 0.020, 0.0, 0.162, 0.020, 0.196)
    wrap(k, "lime-run-mouth", "tank", "shade", SHEET, 0.306, 0.118, "front", [(-10, 0.022, 0.014), (-4, 0.062, -0.002), (4, 0.066, -0.006), (10, 0.022, 0.014)], 0.012)
    return (
        text("The pictogram: beret, belt, one eye, one open mouth with its lid beside it, three buttons, a red truck.", "Das Piktogramm: Mütze, Gürtel, ein Auge, ein offener Mund mit dem Deckel daneben, drei Knöpfe, eine rote Karre."),
        text("Belly 660 mm, waist 504 mm, dial 168 mm, flange 276 mm, lid 232 mm, buttons 120 mm, strap 72 mm thick, truck tubes 72 mm.", "Bauch 660 mm, Taille 504 mm, Thermometer 168 mm, Flansch 276 mm, Deckel 232 mm, Knöpfe 120 mm, Gurt 72 mm dick, Karrenrohre 72 mm."),
        text("Pallet of one slab on six blocks, three of the four caps, truck with one cross bar. The flange stays a ring round a recess; traces of use: one lime run, the eaten anode.", "Palette aus einer Platte auf sechs Klötzen, drei der vier Kappen, Karre mit einer Querstrebe. Der Flansch bleibt ein Ring um eine Vertiefung; Gebrauchsspuren: ein Kalkläufer, die zerfressene Anode."),
        text("Gaps of the pallet, fourth cap, rim of the dial, pivot bolt, label, scratches.", "Fugen der Palette, vierte Kappe, Rand des Thermometers, Drehschraube, Schild, Kratzer."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("deck", "pallet", "sunflower", PINE, 0.0, 0.072, 0.0, 0.600, 0.072, 0.400)
    turned(k, "casing", "cream", SHEET, [(0.000, 0.250), (0.080, 0.318), (0.320, 0.345), (0.930, 0.250), (1.360, 0.322), (1.600, 0.290)])
    turned(k, "beret", "sky", PLASTIC, [(1.480, 0.300), (1.520, 0.348), (1.610, 0.354), (1.700, 0.290), (1.750, 0.130)], e=0.01, f=0.01)
    k.bead("cap-upper", "tank", "sky", ZINC, (0.0, 1.384, -0.325), (0.092, 0.092, 0.060))
    k.bead("cap-lower", "tank", "sky", ZINC, (0.0, 0.420, -0.345), (0.092, 0.092, 0.055))
    disc(k, "lips", "flange", "cherry", IRON, 0.360, 0.450, -0.030, 0.045, 0.148, e=-0.02)
    disc(k, "throat", "flange", "ink", DARK, 0.408, 0.450, -0.030, 0.010, 0.056, e=-0.03, f=0.03)
    disc(k, "lid", "cover", "cherry", IRON, 0.450, 0.450, 0.166, 0.030, 0.116)
    hoop(k, 0.284, 0.070, 30)
    legs(k, 0.060, 0.056, 0.064)
    for side, s in SIDES:
        k.wheel("wheel-" + side, "truck", "ink", RUBBER, (-1.010, 0.130, s * 0.215), 0.130, 0.130, 0.065)
    k.egg("truck-frame", "truck", "cherry", STEEL, "y", [(0.010, -0.985, 0.060, 0.140), (0.060, -0.985, 0.070, 0.155), (1.080, -0.990, 0.070, 0.155), (1.150, -1.030, 0.076, 0.155), (1.196, -1.050, 0.060, 0.140)], exponent=5)
    return (
        text("The confetti: a cream pear with a sky beret and a green belt on a sunflower slab, a cherry mouth, a cherry truck on ink wheels.", "Das Konfetti: eine cremefarbene Birne mit himmelblauer Mütze und grünem Gürtel auf sonnengelber Platte, ein kirschroter Mund, eine kirschrote Karre auf Tintenrädern."),
        text("Belly 690 mm, waist 500 mm, beret 708 mm and 270 mm high, flange 296 mm, strap 112 to 140 mm thick, truck plate 140 mm.", "Bauch 690 mm, Taille 500 mm, Mütze 708 mm und 270 mm hoch, Flansch 296 mm, Gurt 112 bis 140 mm dick, Karrenplatte 140 mm."),
        text("Pallet one slab, two of the four caps, truck one plate on two wheels. The open flange with its ink throat is the one trace that stays.", "Palette eine Platte, zwei der vier Kappen, Karre eine Platte auf zwei Rädern. Der offene Flansch mit seinem Tintenschlund ist die eine Spur, die bleibt."),
        text("Standing ring, outlet, dial, anode, ratchet, lime, toe plate and grips.", "Standring, Abgang, Thermometer, Anode, Ratsche, Kalk, Schaufel und Griffe."),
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
