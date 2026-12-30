"""🎚️ Goofy used mixing console in its flight case: every number placed by hand (tray, desk, supply: rest-pose metres ahead, up, left; lid: metres from the hinge, from the parting line to the top, left).

Usage: python3 used-mixing-console.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-mixing-console.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🔌️appliances/used-mixing-console"
CASE, ZINC, RUBBER, FOAM, STEEL, CHEEK, KNOB, ARMREST, SUPPLY, FACE, CABLE, TAPE = "case-laminate", "zinc-steel", "rubber", "pe-foam", "panel-steel", "cheek-abs", "knob-abs", "armrest-vinyl", "psu-steel", "psu-alu", "cable-rubber", "tape"
ENDS = (("r", -1), ("l", 1))
NEAR = (
    (("tray-foam",), dict(f=-0.4)),
    (("desk",), dict(f=-0.35)),
    (("cheek",), dict(f=-0.3)),
    (("knob",), dict(f=0.02, p=0.05)),
    (("slot",), dict(p=0.03)),
    (("cap", "bare"), dict(f=0.02, p=0.06)),
    (("scribble", "armrest"), dict(f=0.03, p=0.05)),
    (("armrest-worn",), dict(f=0.04, p=0.08)),
    (("wave",), dict(f=0.25)),
    (("pocket",), dict(f=0.30)),
    (("pocket-note",), dict(f=0.32)),
    (("lid-top",), dict(p=3.0)),
    (("sticker", "scratch"), dict(p=3.1)),
    (("lid-front",), dict(f=2.0, p=3.2)),
    (("catch-front", "lid-corner-front", "lid-raw"), dict(f=2.1, p=3.3)),
    (("lid-corner-rear",), dict(p=3.3)),
)


def tile(k, id, bone, sw, mat, u, v, w, hu, hv, hw, exponent=7):
    """🧼 A soap bar in the frame of its bone: centre and half sizes along, normal, left."""
    k.own(id, bone, sw, mat, [(u - hu, v, hv * 0.96, hw * 0.96), (u - hu * 0.7, v, hv, hw), (u + hu * 0.7, v, hv, hw), (u + hu, v, hv * 0.96, hw * 0.96)], w=w, exponent=exponent)


def knob(k, id, sw, x, z, y, r, h, bone="console"):
    """🔘 A mushroom of a knob standing on the panel at height y."""
    k.egg(id, bone, sw, KNOB, "y", [(y - 0.012, x, r * 0.86, r * 0.86), (y + h * 0.35, x, r, r), (y + h * 0.75, x, r * 0.94, r * 0.94), (y + h, x, r * 0.66, r * 0.66)], cz=z)


def coil(k, id, x, y, z, loop, r):
    """🍩 A cable coil lying flat: a hose bent to a closed circle, every section upright across it."""
    sections = []
    for a in range(0, 361, 18):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        sections.append({"at": k.point("case", (x + loop * c, y, z + loop * s)), "rx": r, "ry": r, "rotation": k.rotation("case", (0.0, 1.0, 0.0), (-c, 0.0, -s))})
    k._both(id, "case", "ink", CABLE, "body", sections, (x, y, z), None)


def sheet(k, id, sw, mat, y, rx, ry, rz):
    """🟫 A flat floor that reaches into the corners of the tray."""
    k.egg(id, "case", sw, mat, "y", [(y - ry, 0.0, rx * 0.985, rz * 0.985), (y - ry * 0.6, 0.0, rx, rz), (y + ry * 0.6, 0.0, rx, rz), (y + ry, 0.0, rx * 0.985, rz * 0.985)], exponent=24)


def character(k):
    k.pen = 0.06
    sheet(k, "tray-floor", "cherry", CASE, 0.022, 0.466, 0.010, 0.526)
    k.box("tray-front", "case", "cherry", CASE, 0.458, 0.077, 0.0, 0.0125, 0.065, 0.528)
    k.box("tray-rear", "case", "cherry", CASE, -0.458, 0.077, 0.0, 0.0125, 0.065, 0.528)
    sheet(k, "tray-foam", "shade", FOAM, 0.040, 0.446, 0.014, 0.506)
    for end, s in ENDS:
        k.box("tray-side-" + end, "case", "cherry", CASE, 0.0, 0.077, s * 0.518, 0.468, 0.065, 0.0125)
        k.box("handle-" + end, "case", "sky", ZINC, 0.010, 0.080, s * 0.533, 0.084, 0.044, 0.006)
        k.bar("grip-" + end, "case", "ink", RUBBER, (-0.040, 0.078, s * 0.540), (0.060, 0.078, s * 0.540), 0.010)
        k.box("latch-side-" + end, "case", "sky", ZINC, 0.300, 0.102, s * 0.533, 0.046, 0.036, 0.006)
        k.bead("turn-side-" + end, "case", "ink", ZINC, (0.300, 0.100, s * 0.541), (0.021, 0.015, 0.007))
        for x, name in ((-0.380, "rear"), (0.380, "front")):
            k.bead("foot-%s-%s" % (name, end), "case", "ink", RUBBER, (x, 0.013, s * 0.400), (0.034, 0.013, 0.034))
        for x, name in ((-0.468, "rear"), (0.468, "front")):
            k.bead("corner-%s-%s" % (name, end), "case", "sky", ZINC, (x, 0.031, s * 0.528), (0.031, 0.031, 0.031))
        k.box("hinge-" + end, "case", "sky", ZINC, -0.474, 0.134, s * 0.290, 0.010, 0.013, 0.058)
    k.box("latch-front-r", "case", "cream", ZINC, 0.473, 0.102, -0.300, 0.006, 0.036, 0.050)
    k.box("latch-front-l", "case", "shade", ZINC, 0.473, 0.102, 0.300, 0.006, 0.036, 0.050)
    k.bead("turn-front-r", "case", "ink", ZINC, (0.480, 0.100, -0.300), (0.007, 0.015, 0.023))
    k.bead("turn-front-l", "case", "ink", ZINC, (0.480, 0.098, 0.300), (0.007, 0.022, 0.014))
    k.egg("front-tape", "case", "sunflower", TAPE, "z", [(-0.135, 0.471, 0.003, 0.013), (-0.122, 0.471, 0.004, 0.021), (0.080, 0.471, 0.004, 0.020), (0.098, 0.471, 0.003, 0.010)], exponent=5, cz=0.080)
    k.bead("front-dent", "case", "shade", CASE, (0.4705, 0.034, 0.170), (0.004, 0.016, 0.052))
    k.bar("scuff-1", "case", "cream", CASE, (-0.330, 0.112, -0.5295), (-0.170, 0.086, -0.5295), 0.004, 0.011)
    k.bar("scuff-2", "case", "cream", CASE, (0.160, 0.044, -0.5295), (0.235, 0.052, -0.5295), 0.010, 0.004)

    k.egg("desk", "console", "sky", STEEL, "x", [(-0.170, 0.132, 0.072, 0.438), (-0.150, 0.1345, 0.0785, 0.450), (0.395, 0.0975, 0.0415, 0.450), (0.440, 0.094, 0.035, 0.440)], exponent=9)
    for end, s in ENDS:
        k.egg("cheek-" + end, "console", "sunflower", CHEEK, "x", [(-0.176, 0.141, 0.078, 0.017), (-0.150, 0.1445, 0.0885, 0.022), (0.395, 0.105, 0.049, 0.022), (0.441, 0.098, 0.036, 0.016)], exponent=4, cz=s * 0.471)
    k.box("armrest", "console", "ink", ARMREST, 0.418, 0.134, 0.0, 0.023, 0.017, 0.446)
    k.bead("armrest-worn", "console", "cream", ARMREST, (0.418, 0.1505, 0.100), (0.014, 0.0035, 0.062))
    k.egg("scribble", "console", "cream", TAPE, "z", [(-0.436, 0.379, 0.012, 0.004), (0.020, 0.379, 0.013, 0.004), (0.060, 0.375, 0.009, 0.004), (0.078, 0.383, 0.004, 0.003)], exponent=5, cz=0.1435)
    faders = (0.252, 0.205, 0.283, 0.0, 0.232, 0.318, 0.262, 0.212)
    for i, z in enumerate((-0.404, -0.326, -0.248, -0.170, -0.092, -0.014, 0.064, 0.142)):
        for j, (x, y, sw) in enumerate(((-0.122, 0.209, "cherry"), (-0.062, 0.201, "sunflower"), (-0.002, 0.193, "grass"), (0.058, 0.185, "cream"))):
            if (i, j) == (5, 2):
                k.bar("bare-shaft", "console", "ink", KNOB, (x, y - 0.004, z), (x, y + 0.012, z), 0.009)
            else:
                knob(k, "knob-%d-%d" % (i + 1, j + 1), sw, x, z, y, 0.024, 0.027)
        k.bar("slot-%d" % (i + 1), "console", "ink", STEEL, (0.165, 0.171, z), (0.340, 0.147, z), 0.007)
        x = faders[i]
        if x:
            k.box("cap-%d" % (i + 1), "console", "sunflower" if i == 4 else "cream", KNOB, x, 0.206 - 0.135 * x, z, 0.017, 0.015, 0.026)
        else:
            k.bead("bare-stem", "console", "ink", KNOB, (0.300, 0.166, z), (0.011, 0.014, 0.011))
    for i, z in enumerate((0.246, 0.324, 0.402)):
        knob(k, "knob-master-%d" % (i + 1), "cream", -0.122, z, 0.209, 0.024, 0.027)
        knob(k, "knob-return-%d" % (i + 1), "grass", -0.062, z, 0.201, 0.024, 0.027)
    knob(k, "knob-monitor", "cherry", 0.045, 0.268, 0.187, 0.041, 0.034)
    knob(k, "knob-phones", "sunflower", 0.045, 0.380, 0.187, 0.041, 0.034)
    for i, (z, x) in enumerate(((0.232, 0.250), (0.300, 0.268))):
        k.bar("slot-group-%d" % (i + 1), "console", "ink", STEEL, (0.165, 0.171, z), (0.340, 0.147, z), 0.007)
        k.box("cap-group-%d" % (i + 1), "console", "grass", KNOB, x, 0.206 - 0.135 * x, z, 0.017, 0.015, 0.026)
    for end, z in (("r", 0.376), ("l", 0.424)):
        k.bar("slot-master-" + end, "console", "ink", STEEL, (0.215, 0.164, z), (0.340, 0.147, z), 0.007)
        k.box("cap-master-" + end, "master-faders", "cherry", KNOB, 0.352, 0.160, z, 0.019, 0.017, 0.022)

    k.box("supply", "psu", "grass", SUPPLY, -0.325, 0.085, -0.340, 0.100, 0.033, 0.155)
    k.box("supply-face", "psu", "cream", FACE, -0.222, 0.085, -0.340, 0.006, 0.030, 0.140)
    for i, z in enumerate((-0.425, -0.370, -0.315)):
        k.bar("vent-%d" % (i + 1), "psu", "ink", SUPPLY, (-0.375, 0.117, z), (-0.270, 0.117, z), 0.006)
    coil(k, "coil-link", -0.325, 0.068, 0.030, 0.078, 0.014)
    coil(k, "coil-mains", -0.325, 0.068, 0.255, 0.064, 0.012)
    k.bend("link-cable", "case", "ink", CABLE, [(-0.214, 0.080, -0.270, 0.009), (-0.200, 0.075, -0.150, 0.009), (-0.205, 0.072, 0.050, 0.009), (-0.195, 0.078, 0.200, 0.009), (-0.170, 0.090, 0.270, 0.009)], sagittal=False)
    k.box("plug", "case", "cream", RUBBER, -0.380, 0.075, 0.420, 0.024, 0.018, 0.028)

    k.own("lid-top", "lid", "cherry", CASE, [(0.002, 0.135, 0.011, 0.518), (0.020, 0.137, 0.013, 0.530), (0.470, 0.139, 0.015, 0.530), (0.920, 0.137, 0.013, 0.530), (0.938, 0.135, 0.011, 0.518)], exponent=7)
    tile(k, "lid-front", "lid", "cherry", CASE, 0.928, 0.074, 0.0, 0.0125, 0.074, 0.528, 20)
    tile(k, "lid-rear", "lid", "cherry", CASE, 0.012, 0.074, 0.0, 0.0125, 0.074, 0.528)
    for end, s in ENDS:
        tile(k, "lid-side-" + end, "lid", "cherry", CASE, 0.470, 0.074, s * 0.518, 0.468, 0.074, 0.0125)
        tile(k, "catch-side-" + end, "lid", "sky", ZINC, 0.770, 0.028, s * 0.533, 0.046, 0.026, 0.006)
        k.own_bead("lid-corner-rear-" + end, "lid", "sky", ZINC, (0.004, 0.121, s * 0.528), (0.031, 0.031, 0.031))
    tile(k, "catch-front-r", "lid", "cream", ZINC, 0.943, 0.028, -0.300, 0.006, 0.026, 0.050)
    tile(k, "catch-front-l", "lid", "shade", ZINC, 0.943, 0.028, 0.300, 0.006, 0.026, 0.050)
    k.own_bead("lid-corner-front-l", "lid", "sky", ZINC, (0.936, 0.121, 0.528), (0.031, 0.031, 0.031))
    k.own_bead("lid-raw", "lid", "cream", CASE, (0.934, 0.132, -0.522), (0.011, 0.019, 0.014))
    tile(k, "lid-foam", "lid", "shade", FOAM, 0.470, 0.119, 0.0, 0.446, 0.008, 0.506, 9)
    for i, u in enumerate((0.085, 0.205, 0.325, 0.445, 0.565, 0.685, 0.805)):
        k.own_rope("wave-%d" % (i + 1), "lid", "shade", FOAM, (u, 0.113, -0.462), (u, 0.113, 0.462), 0.014)
    tile(k, "pocket", "lid", "cream", TAPE, 0.690, 0.094, -0.060, 0.100, 0.006, 0.150)
    k.own_bead("pocket-note", "lid", "sunflower", TAPE, (0.735, 0.087, -0.010), (0.030, 0.003, 0.062))
    tile(k, "end-label", "lid", "cream", TAPE, 0.520, 0.076, -0.5315, 0.062, 0.032, 0.004)
    k.own_bead("sticker-round", "lid", "sunflower", TAPE, (0.360, 0.154, 0.210), (0.092, 0.003, 0.092))
    k.own_bead("sticker-ghost", "lid", "cream", TAPE, (0.620, 0.153, -0.190), (0.070, 0.003, 0.125))
    k.own_rope("scratch", "lid", "cream", CASE, (0.300, 0.148, -0.350), (0.420, 0.148, -0.080), 0.014)
    return (
        text("The character: a cherry suitcase with sky ball corners throws its lid back like an open mouth, and between its lips lies a sky desk with fat sweets of knobs in four colour rows, cream fader teeth at uneven heights and sunflower cheeks.", "Die Figur: ein kirschroter Koffer mit himmelblauen Kugelecken reißt seinen Deckel auf wie ein Maul, und zwischen den Lippen liegt ein himmelblaues Pult mit dicken Knopfbonbons in vier Farbreihen, cremeweißen Faderzähnen auf ungleicher Höhe und sonnengelben Wangen."),
        text("Eight channels 78 mm wide stand for twenty-four of 30 mm; knobs 48 mm instead of 13 mm, fader caps 52 mm wide, the two monitor knobs 82 mm; walls 25 mm instead of 10 mm, ball corners 62 mm on which the case stands; the outer box is the realistic one plus the balls; pen 0.06 (0.15 mm contour).", "Acht Kanäle von 78 mm stehen für vierundzwanzig von 30 mm; Knöpfe 48 mm statt 13 mm, Faderkappen 52 mm breit, die zwei Abhörknöpfe 82 mm; Wände 25 mm statt 10 mm, Kugelecken 62 mm, auf denen der Koffer steht; der Außenkasten ist der realistische plus die Kugeln; Stift 0,06 (0,15 mm Kontur)."),
        text("The black laminate is cherry so that ink stays free for slots, cables and armrest. Traces of use: the bare plywood where the fourth lid ball is missing, the bright replaced latch beside the brown rusted one, the fader stem without cap, the sunflower replacement cap, the bare knob shaft, the torn scribble strip, tape and dent on the front, scuffs, stickers and the worn spot of the armrest.", "Das schwarze Laminat ist kirschrot, damit die Tusche für Schlitze, Kabel und Handauflage frei bleibt. Gebrauchsspuren: das blanke Sperrholz, wo die vierte Deckelkugel fehlt, der helle Ersatzverschluss neben dem braun verrosteten, der Faderstift ohne Kappe, die sonnengelbe Ersatzkappe, die blanke Knopfachse, der abgerissene Beschriftungsstreifen, Klebeband und Delle an der Front, Schrammen, Aufkleber und die blanke Stelle der Handauflage."),
        text("Sixteen channels, six knob rows, mute buttons, two group faders, aluminium edge profiles, wear tracks beside the faders.", "Sechzehn Kanäle, sechs Knopfreihen, Stummschalttasten, zwei Gruppenfader, Aluminiumkanten, Schleifspuren neben den Fadern."),
    )


def toy(k):
    k.pen = 0.05
    sheet(k, "tray-floor", "cherry", CASE, 0.024, 0.466, 0.012, 0.526)
    k.box("tray-front", "case", "cherry", CASE, 0.454, 0.078, 0.0, 0.0165, 0.065, 0.526)
    k.box("tray-rear", "case", "cherry", CASE, -0.454, 0.078, 0.0, 0.0165, 0.065, 0.526)
    sheet(k, "tray-foam", "shade", FOAM, 0.042, 0.440, 0.016, 0.500)
    for end, s in ENDS:
        k.box("tray-side-" + end, "case", "cherry", CASE, 0.0, 0.078, s * 0.514, 0.466, 0.065, 0.0165)
        k.box("handle-" + end, "case", "sky", ZINC, 0.0, 0.082, s * 0.533, 0.096, 0.046, 0.007)
        k.bar("grip-" + end, "case", "ink", RUBBER, (-0.045, 0.080, s * 0.540), (0.045, 0.080, s * 0.540), 0.014)
        k.box("latch-side-" + end, "case", "sky", ZINC, 0.290, 0.100, s * 0.533, 0.050, 0.038, 0.007)
        for x, name in ((-0.468, "rear"), (0.468, "front")):
            k.bead("corner-%s-%s" % (name, end), "case", "sky", ZINC, (x, 0.038, s * 0.528), (0.038, 0.038, 0.038))
    k.box("latch-front-r", "case", "cream", ZINC, 0.473, 0.100, -0.300, 0.007, 0.038, 0.056)
    k.box("latch-front-l", "case", "shade", ZINC, 0.473, 0.100, 0.300, 0.007, 0.038, 0.056)
    k.box("front-tape", "case", "sunflower", TAPE, 0.472, 0.084, -0.020, 0.005, 0.024, 0.110)
    k.bar("scuff-1", "case", "cream", CASE, (-0.335, 0.108, -0.5305), (-0.200, 0.080, -0.5305), 0.007, 0.018)

    k.egg("desk", "console", "sky", STEEL, "x", [(-0.170, 0.131, 0.071, 0.432), (-0.145, 0.1335, 0.0775, 0.445), (0.385, 0.098, 0.042, 0.445), (0.432, 0.094, 0.035, 0.434)], exponent=9)
    for end, s in ENDS:
        k.egg("cheek-" + end, "console", "sunflower", CHEEK, "x", [(-0.176, 0.140, 0.076, 0.020), (-0.145, 0.1435, 0.0875, 0.027), (0.385, 0.107, 0.051, 0.027), (0.433, 0.098, 0.036, 0.019)], exponent=4, cz=s * 0.463)
    k.box("armrest", "console", "ink", ARMREST, 0.408, 0.134, 0.0, 0.026, 0.018, 0.440)
    k.egg("scribble", "console", "cream", TAPE, "z", [(-0.425, 0.358, 0.016, 0.005), (-0.030, 0.358, 0.017, 0.005), (0.030, 0.350, 0.008, 0.004)], exponent=5, cz=0.146)
    faders = (0.230, 0.0, 0.270, 0.210, 0.295, 0.240)
    for i, z in enumerate((-0.382, -0.278, -0.174, -0.070, 0.034, 0.138)):
        for j, (x, y, sw) in enumerate(((-0.108, 0.206, "cherry"), (-0.026, 0.195, "sunflower"), (0.056, 0.184, "grass"))):
            if (i, j) == (4, 2):
                k.bar("bare-shaft", "console", "ink", KNOB, (x, y - 0.004, z), (x, y + 0.012, z), 0.014)
            else:
                knob(k, "knob-%d-%d" % (i + 1, j + 1), sw, x, z, y, 0.033, 0.032)
        k.bar("slot-%d" % (i + 1), "console", "ink", STEEL, (0.160, 0.169, z), (0.322, 0.147, z), 0.010)
        x = faders[i]
        if x:
            k.box("cap-%d" % (i + 1), "console", "sunflower" if i == 3 else "cream", KNOB, x, 0.206 - 0.135 * x, z, 0.022, 0.018, 0.036)
        else:
            k.bead("bare-stem", "console", "ink", KNOB, (0.290, 0.166, z), (0.017, 0.016, 0.017))
    for i, z in enumerate((0.262, 0.376)):
        knob(k, "knob-master-%d" % (i + 1), "cream", -0.108, z, 0.206, 0.033, 0.032)
    knob(k, "knob-monitor", "cherry", 0.020, 0.262, 0.189, 0.047, 0.038)
    knob(k, "knob-phones", "sunflower", 0.020, 0.376, 0.189, 0.047, 0.038)
    k.bar("slot-group", "console", "ink", STEEL, (0.160, 0.169, 0.254), (0.322, 0.147, 0.254), 0.010)
    k.box("cap-group", "console", "grass", KNOB, 0.240, 0.174, 0.254, 0.022, 0.018, 0.036)
    for end, z in (("r", 0.352), ("l", 0.413)):
        k.bar("slot-master-" + end, "console", "ink", STEEL, (0.205, 0.164, z), (0.330, 0.147, z), 0.010)
        k.box("cap-master-" + end, "master-faders", "cherry", KNOB, 0.346, 0.163, z, 0.024, 0.019, 0.028)

    k.box("supply", "psu", "grass", SUPPLY, -0.320, 0.088, -0.335, 0.105, 0.036, 0.155)
    for i, z in enumerate((-0.390, -0.290)):
        k.bar("vent-%d" % (i + 1), "psu", "ink", SUPPLY, (-0.375, 0.121, z), (-0.265, 0.121, z), 0.010)
    coil(k, "coil-link", -0.315, 0.072, 0.025, 0.080, 0.019)
    coil(k, "coil-mains", -0.315, 0.072, 0.275, 0.070, 0.017)

    k.own("lid-top", "lid", "cherry", CASE, [(0.002, 0.133, 0.013, 0.516), (0.022, 0.135, 0.015, 0.530), (0.470, 0.137, 0.017, 0.530), (0.918, 0.135, 0.015, 0.530), (0.938, 0.133, 0.013, 0.516)], exponent=7)
    tile(k, "lid-front", "lid", "cherry", CASE, 0.924, 0.074, 0.0, 0.0165, 0.074, 0.526, 20)
    tile(k, "lid-rear", "lid", "cherry", CASE, 0.016, 0.074, 0.0, 0.0165, 0.074, 0.526)
    for end, s in ENDS:
        tile(k, "lid-side-" + end, "lid", "cherry", CASE, 0.470, 0.074, s * 0.514, 0.466, 0.074, 0.0165)
        k.own_bead("lid-corner-rear-" + end, "lid", "sky", ZINC, (0.004, 0.114, s * 0.528), (0.038, 0.038, 0.038))
    tile(k, "catch-front-r", "lid", "cream", ZINC, 0.943, 0.030, -0.300, 0.007, 0.028, 0.056)
    tile(k, "catch-front-l", "lid", "shade", ZINC, 0.943, 0.030, 0.300, 0.007, 0.028, 0.056)
    k.own_bead("lid-corner-front-l", "lid", "sky", ZINC, (0.936, 0.114, 0.528), (0.038, 0.038, 0.038))
    k.own_bead("lid-raw", "lid", "cream", CASE, (0.930, 0.128, -0.518), (0.018, 0.024, 0.020))
    tile(k, "lid-foam", "lid", "shade", FOAM, 0.470, 0.116, 0.0, 0.440, 0.009, 0.500, 9)
    for i, u in enumerate((0.110, 0.275, 0.440, 0.605, 0.770)):
        k.own_rope("wave-%d" % (i + 1), "lid", "shade", FOAM, (u, 0.110, -0.445), (u, 0.110, 0.445), 0.016)
    tile(k, "pocket", "lid", "cream", TAPE, 0.690, 0.088, -0.060, 0.105, 0.007, 0.155)
    tile(k, "end-label", "lid", "cream", TAPE, 0.520, 0.076, -0.5325, 0.070, 0.038, 0.005)
    k.own_bead("sticker-round", "lid", "sunflower", TAPE, (0.400, 0.155, 0.180), (0.105, 0.004, 0.105))
    return (
        text("The toy: the open cherry case on ball corners with its brown wavy throat, the sky desk with three rows of sweets, a row of cream fader teeth and the pair of cherry master caps.", "Das Spielzeug: der offene kirschrote Koffer auf Kugelecken mit braun gewelltem Schlund, das himmelblaue Pult mit drei Reihen Bonbons, einer Reihe cremeweißer Faderzähne und dem Paar kirschroter Summenkappen."),
        text("Six channels 104 mm wide with three knobs of 66 mm; fader caps 72 mm wide, walls 33 mm, ball corners 76 mm, foam waves five instead of seven; pen 0.05 (0.125 mm contour).", "Sechs Kanäle von 104 mm mit drei Knöpfen von 66 mm; Faderkappen 72 mm breit, Wände 33 mm, Kugelecken 76 mm, fünf statt sieben Schaumwellen; Stift 0,05 (0,125 mm Kontur)."),
        text("The latches are plain plates, the two group faders one, the supply has two vents. Traces of use: the missing lid ball, the bright and the rusted front latch, the bare fader stem, the sunflower replacement cap, the bare shaft, the torn scribble strip, the tape, one scuff, one sticker.", "Die Verschlüsse sind glatte Platten, die zwei Gruppenfader einer, das Netzteil hat zwei Schlitze. Gebrauchsspuren: die fehlende Deckelkugel, der helle und der verrostete Frontverschluss, der blanke Faderstift, die sonnengelbe Ersatzkappe, die blanke Achse, der abgerissene Beschriftungsstreifen, das Klebeband, eine Schramme, ein Aufkleber."),
        text("Feet, hinges, latch turns, side catches, dent, link cable and plug, return knobs, supply front, armrest wear.", "Füße, Scharniere, Verschlussflügel, seitliche Fangplatten, Delle, Verbindungskabel und Stecker, Return-Knöpfe, Netzteilfront, Abrieb der Handauflage."),
    )


def pictogram(k):
    k.pen = 0.045
    sheet(k, "tray-floor", "cherry", CASE, 0.026, 0.466, 0.014, 0.526)
    k.box("tray-front", "case", "cherry", CASE, 0.446, 0.078, 0.0, 0.024, 0.066, 0.522)
    k.box("tray-rear", "case", "cherry", CASE, -0.446, 0.078, 0.0, 0.024, 0.066, 0.522)
    sheet(k, "tray-foam", "shade", FOAM, 0.046, 0.426, 0.018, 0.486)
    for end, s in ENDS:
        k.box("tray-side-" + end, "case", "cherry", CASE, 0.0, 0.078, s * 0.506, 0.462, 0.066, 0.024)
        k.box("handle-" + end, "case", "sky", ZINC, 0.0, 0.084, s * 0.532, 0.115, 0.044, 0.008)
        for x, name in ((-0.462, "rear"), (0.462, "front")):
            k.bead("corner-%s-%s" % (name, end), "case", "sky", ZINC, (x, 0.048, s * 0.522), (0.048, 0.048, 0.048))
    k.box("latch-front-r", "case", "cream", ZINC, 0.473, 0.092, -0.290, 0.008, 0.044, 0.068)
    k.box("latch-front-l", "case", "shade", ZINC, 0.473, 0.092, 0.290, 0.008, 0.044, 0.068)

    k.egg("desk", "console", "sky", STEEL, "x", [(-0.170, 0.130, 0.068, 0.418), (-0.135, 0.1335, 0.0775, 0.430), (0.370, 0.099, 0.043, 0.430), (0.418, 0.094, 0.035, 0.418)], exponent=9)
    for end, s in ENDS:
        k.egg("cheek-" + end, "console", "sunflower", CHEEK, "x", [(-0.176, 0.140, 0.074, 0.024), (-0.135, 0.1445, 0.0885, 0.033), (0.370, 0.110, 0.054, 0.033), (0.419, 0.098, 0.036, 0.022)], exponent=4, cz=s * 0.449)
    k.box("armrest", "console", "ink", ARMREST, 0.396, 0.136, 0.0, 0.026, 0.020, 0.420)
    faders = (0.225, 0.285, 0.190, 0.250)
    for i, z in enumerate((-0.335, -0.190, -0.045, 0.100)):
        for j, (x, y, sw) in enumerate(((-0.088, 0.203, "cherry"), (0.044, 0.186, "sunflower"))):
            if (i, j) == (3, 1):
                k.bar("bare-shaft", "console", "ink", KNOB, (x, y - 0.004, z), (x, y + 0.012, z), 0.022)
            else:
                knob(k, "knob-%d-%d" % (i + 1, j + 1), sw, x, z, y, 0.050, 0.038)
        k.bar("slot-%d" % (i + 1), "console", "ink", STEEL, (0.150, 0.167, z), (0.315, 0.145, z), 0.015)
        x = faders[i]
        k.box("cap-%d" % (i + 1), "console", "sunflower" if i == 2 else "cream", KNOB, x, 0.208 - 0.135 * x, z, 0.031, 0.022, 0.050)
    knob(k, "knob-monitor", "grass", -0.030, 0.305, 0.196, 0.072, 0.044)
    k.bar("slot-master", "console", "ink", STEEL, (0.180, 0.163, 0.325), (0.315, 0.145, 0.325), 0.015)
    k.box("cap-master", "master-faders", "cherry", KNOB, 0.332, 0.168, 0.325, 0.034, 0.024, 0.072)

    k.box("supply", "psu", "grass", SUPPLY, -0.305, 0.092, -0.310, 0.098, 0.038, 0.150)
    coil(k, "coil-link", -0.302, 0.080, 0.150, 0.084, 0.026)

    k.own("lid-top", "lid", "cherry", CASE, [(0.002, 0.129, 0.017, 0.514), (0.026, 0.131, 0.019, 0.530), (0.470, 0.133, 0.021, 0.530), (0.914, 0.131, 0.019, 0.530), (0.938, 0.129, 0.017, 0.514)], exponent=7)
    tile(k, "lid-front", "lid", "cherry", CASE, 0.916, 0.074, 0.0, 0.024, 0.074, 0.522, 20)
    tile(k, "lid-rear", "lid", "cherry", CASE, 0.024, 0.074, 0.0, 0.024, 0.074, 0.522)
    for end, s in ENDS:
        tile(k, "lid-side-" + end, "lid", "cherry", CASE, 0.470, 0.074, s * 0.506, 0.462, 0.074, 0.024)
        k.own_bead("lid-corner-rear-" + end, "lid", "sky", ZINC, (0.008, 0.104, s * 0.522), (0.048, 0.048, 0.048))
    k.own_bead("lid-corner-front-l", "lid", "sky", ZINC, (0.932, 0.104, 0.522), (0.048, 0.048, 0.048))
    tile(k, "lid-foam", "lid", "shade", FOAM, 0.470, 0.108, 0.0, 0.424, 0.010, 0.484, 9)
    for i, u in enumerate((0.150, 0.360, 0.570)):
        k.own_rope("wave-%d" % (i + 1), "lid", "shade", FOAM, (u, 0.102, -0.410), (u, 0.102, 0.410), 0.020)
    tile(k, "pocket", "lid", "cream", TAPE, 0.720, 0.086, -0.060, 0.090, 0.010, 0.165)
    tile(k, "end-label", "lid", "cream", TAPE, 0.520, 0.076, -0.533, 0.085, 0.042, 0.006)
    k.own_bead("sticker-round", "lid", "sunflower", TAPE, (0.420, 0.155, 0.150), (0.125, 0.005, 0.125))
    return (
        text("The pictogram: a red L of tray and lid on blue balls, in its mouth a blue wedge with two rows of fat buttons and four fader teeth.", "Das Piktogramm: ein rotes L aus Wanne und Deckel auf blauen Kugeln, im Maul ein blauer Keil mit zwei Reihen dicker Knöpfe und vier Faderzähnen."),
        text("Four channels with knobs of 100 mm and caps of 100 mm; walls 48 mm, balls 96 mm, cheeks 66 mm; the two master caps are one of 144 mm; pen 0.045 (0.1125 mm contour).", "Vier Kanäle mit Knöpfen von 100 mm und Kappen von 100 mm; Wände 48 mm, Kugeln 96 mm, Wangen 66 mm; die zwei Summenkappen sind eine von 144 mm; Stift 0,045 (0,1125 mm Kontur)."),
        text("One coil stands for the cables, one green soap bar for the supply, three waves for the lid foam. Traces of use: the missing lid ball, the bright and the rusted front latch, the sunflower replacement cap, the bare shaft, one sticker.", "Ein Kabelring steht für die Kabel, ein grünes Seifenstück für das Netzteil, drei Wellen für den Deckelschaum. Gebrauchsspuren: die fehlende Deckelkugel, der helle und der verrostete Frontverschluss, die sonnengelbe Ersatzkappe, die blanke Achse, ein Aufkleber."),
        text("Side latches and all catches, grips, scribble strip, front tape, scuff, bare fader stem, group fader, vents, second coil.", "Seitliche Verschlüsse und alle Fangplatten, Griffe, Beschriftungsstreifen, Klebeband der Front, Schramme, blanker Faderstift, Gruppenfader, Schlitze, zweiter Kabelring."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("tray", "case", "cherry", CASE, 0.0, 0.076, 0.0, 0.470, 0.066, 0.530)
    k.box("tray-foam", "case", "shade", FOAM, -0.270, 0.147, 0.0, 0.115, 0.006, 0.440)
    for end, s in ENDS:
        for x, name in ((-0.450, "rear"), (0.450, "front")):
            k.bead("corner-%s-%s" % (name, end), "case", "sky", ZINC, (x, 0.062, s * 0.510), (0.062, 0.062, 0.062))
    k.box("latch-front-r", "case", "cream", ZINC, 0.472, 0.074, -0.260, 0.010, 0.056, 0.095)
    k.box("latch-front-l", "case", "shade", ZINC, 0.472, 0.074, 0.260, 0.010, 0.056, 0.095)

    k.egg("desk", "console", "sky", STEEL, "x", [(-0.165, 0.182, 0.040, 0.420), (-0.110, 0.187, 0.045, 0.440), (0.330, 0.162, 0.020, 0.440), (0.385, 0.157, 0.014, 0.420)], exponent=9)
    for i, (z, sw) in enumerate(((-0.270, "cherry"), (-0.010, "sunflower"), (0.250, "grass"))):
        knob(k, "knob-%d" % (i + 1), sw, -0.035, z, 0.222, 0.085, 0.050)
    k.box("cap-1", "console", "cream", KNOB, 0.215, 0.198, -0.270, 0.058, 0.026, 0.085)
    k.box("cap-2", "console", "sunflower", KNOB, 0.255, 0.196, -0.010, 0.058, 0.026, 0.085)
    k.box("cap-master", "master-faders", "cherry", KNOB, 0.285, 0.196, 0.250, 0.058, 0.028, 0.090)

    k.box("supply", "psu", "grass", SUPPLY, -0.285, 0.176, -0.260, 0.085, 0.030, 0.150)
    k.bead("coil-link", "case", "ink", CABLE, (-0.285, 0.166, 0.190), (0.080, 0.022, 0.110))

    tile(k, "lid-top", "lid", "cherry", CASE, 0.470, 0.124, 0.0, 0.468, 0.028, 0.530)
    tile(k, "lid-front", "lid", "cherry", CASE, 0.900, 0.076, 0.0, 0.040, 0.074, 0.526, 20)
    tile(k, "lid-rear", "lid", "cherry", CASE, 0.040, 0.076, 0.0, 0.040, 0.074, 0.526)
    for end, s in ENDS:
        tile(k, "lid-side-" + end, "lid", "cherry", CASE, 0.470, 0.072, s * 0.490, 0.466, 0.070, 0.040)
        k.own_bead("lid-corner-rear-" + end, "lid", "sky", ZINC, (0.022, 0.092, s * 0.510), (0.062, 0.062, 0.062))
    k.own_bead("lid-corner-front-l", "lid", "sky", ZINC, (0.918, 0.092, 0.510), (0.062, 0.062, 0.062))
    tile(k, "lid-foam", "lid", "shade", FOAM, 0.470, 0.092, 0.0, 0.392, 0.012, 0.452, 9)
    tile(k, "pocket", "lid", "cream", TAPE, 0.660, 0.074, -0.060, 0.110, 0.012, 0.180)
    tile(k, "end-label", "lid", "cream", TAPE, 0.520, 0.076, -0.532, 0.130, 0.056, 0.008)
    return (
        text("The confetti: a red folded card on blue dots, a blue field in it with three sweets and three teeth.", "Das Konfetti: eine rote Klappkarte auf blauen Punkten, darin ein blaues Feld mit drei Bonbons und drei Zähnen."),
        text("Three knobs of 170 mm and three caps of 170 to 180 mm stand for all controls; balls 124 mm, lid walls 80 mm; pen 0.04, the thinnest that prints (0.1 mm contour).", "Drei Knöpfe von 170 mm und drei Kappen von 170 bis 180 mm stehen für alle Bedienelemente; Kugeln 124 mm, Deckelwände 80 mm; Stift 0,04, der dünnste druckbare (0,1 mm Kontur)."),
        text("The tray is one closed soap bar with the foam compartment as a field, the lid stays hollow, the cables are one ink button. Traces of use: the missing lid ball, the bright and the rusted front latch, the sunflower replacement cap.", "Die Wanne ist ein geschlossenes Seifenstück mit dem Schaumfach als Feld, der Deckel bleibt hohl, die Kabel sind ein Tuscheknopf. Gebrauchsspuren: die fehlende Deckelkugel, der helle und der verrostete Frontverschluss, die sonnengelbe Ersatzkappe."),
        text("Cheeks, armrest, fader slots, handles, foam waves, bare shaft, sticker.", "Wangen, Handauflage, Faderschlitze, Griffe, Schaumwellen, blanke Achse, Aufkleber."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    for prefixes, views in NEAR:
        for id in k.near:
            if id.startswith(prefixes):
                k.near[id].update(views)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
