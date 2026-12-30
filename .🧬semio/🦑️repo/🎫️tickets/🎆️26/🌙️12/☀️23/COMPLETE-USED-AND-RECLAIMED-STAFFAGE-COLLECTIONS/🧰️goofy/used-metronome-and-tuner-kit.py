"""🎹 Goofy used pyramid metronome on its piano: every number placed by hand (piano, stand tubes: rest-pose metres ahead, up, left; metronome, cover, desk: metres ahead, up, left in the frame of the bone; pendulum, fork, legs, leaves: metres along the bone, normal, left).

Usage: python3 used-metronome-and-tuner-kit.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-metronome-and-tuner-kit.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🪑️objects/used-metronome-and-tuner-kit"
LACQUER, WORN, WALNUT, BRASS, STEEL, RUBBED = "piano-lacquer", "lacquer-worn", "walnut-case", "brass-works", "plated-steel", "steel-rubbed"
ENDS = (("left", -1), ("right", 1))
LEAVES = (("r", -1), ("l", 1))
NEAR = (
    (("lid",), dict(e=0.02, f=0.01)),
    (("top-wear",), dict(f=0.02)),
    (("keybed-wear",), dict(e=0.1)),
    (("plinth",), dict(e=0.01, f=0.01)),
    (("shell-top", "cap"), dict(e=0.02, f=0.09)),
    (("chip",), dict(f=0.1, p=0.02)),
    (("key-wing",), dict(f=0.02)),
    (("tine", "bridge"), dict(p=0.001)),
    (("upper-tube",), dict(e=-0.02, f=-0.01)),
    (("hub", "collar"), dict(e=0.03, f=0.03)),
    (("screw",), dict(e=0.04, f=0.04)),
    (("head",), dict(e=-0.01)),
    (("spine",), dict(e=0.03)),
    (("ledge",), dict(e=0.03, f=0.02, p=0.2)),
    (("rod-wear",), dict(e=0.0035, f=0.001, p=0.001)),
    (("lip-wear",), dict(e=0.05, f=0.03, p=0.25)),
)


def stack(k, id, bone, sw, mat, rows, exponent=5):
    """🥞 A stack of soap-bar sections in the frame of its bone: rows of (up, centre ahead, centre left, half ahead, half left)."""
    _, u, _, w = k.frame(bone)
    turn = k.rotation(bone, u, w)
    sections = [{"at": [round(x, 5), round(y, 5), round(z, 5)], "rx": rx, "ry": rz, "exponent": exponent, "rotation": turn} for y, x, z, rx, rz in rows]
    middle = k.world(bone, tuple(sum(row[i] for row in rows) / len(rows) for i in (1, 0, 2)))
    k._both(id, bone, sw, mat, "body", sections, middle, None)


def hose(k, id, bone, sw, mat, p, q, r0, r1=None):
    """🌭 A hose between two points of the frame of its bone, tapering from r0 to r1."""
    k.bar(id, bone, sw, mat, k.world(bone, p), k.world(bone, q), r0, r1)


def character(k):
    k.pen = 0.10
    k.egg("case", "piano", "shade", LACQUER, "y", [(0.0, 0.0, 0.660, 0.166), (0.05, 0.0, 0.690, 0.174), (0.33, 0.0, 0.716, 0.180), (0.66, 0.0, 0.725, 0.180), (0.95, 0.0, 0.712, 0.177), (1.12, 0.0, 0.692, 0.172), (1.18, 0.0, 0.676, 0.168)], exponent=7, cz=0.110)
    k.box("lid", "piano", "shade", LACQUER, 0.0, 1.1845, 0.1075, 0.735, 0.0255, 0.192)
    k.box("panel-upper", "piano", "shade", LACQUER, 0.0, 0.970, -0.068, 0.610, 0.145, 0.018)
    k.box("panel-lower", "piano", "shade", LACQUER, 0.0, 0.350, -0.068, 0.610, 0.180, 0.018)
    k.box("toe-rail", "piano", "ink", LACQUER, 0.0, 0.080, -0.072, 0.620, 0.045, 0.016)
    k.egg("fallboard", "piano", "shade", LACQUER, "x", [(-0.660, 0.705, 0.040, 0.075), (-0.630, 0.705, 0.058, 0.092), (0.0, 0.708, 0.064, 0.098), (0.630, 0.705, 0.058, 0.092), (0.660, 0.705, 0.040, 0.075)], exponent=3, cz=-0.150)
    k.box("keybed", "piano", "shade", LACQUER, 0.0, 0.620, -0.170, 0.665, 0.032, 0.108)
    k.bead("keybed-wear", "piano", "cream", WORN, (-0.010, 0.621, -0.2775), (0.410, 0.018, 0.0035))
    for end, s in ENDS:
        k.egg("cheek-" + end, "piano", "shade", LACQUER, "y", [(0.575, s * 0.692, 0.032, 0.092), (0.600, s * 0.692, 0.039, 0.106), (0.730, s * 0.692, 0.039, 0.106), (0.775, s * 0.692, 0.031, 0.080)], exponent=4, cz=-0.172)
        k.egg("leg-front-" + end, "piano", "shade", LACQUER, "y", [(0.0, s * 0.692, 0.024, 0.024), (0.022, s * 0.692, 0.033, 0.033), (0.050, s * 0.692, 0.030, 0.030), (0.085, s * 0.692, 0.020, 0.020), (0.300, s * 0.692, 0.024, 0.024), (0.480, s * 0.692, 0.033, 0.033), (0.585, s * 0.692, 0.035, 0.035)], cz=-0.244)
        k.bar("pedal-" + end, "piano", "sunflower", BRASS, (s * 0.080, 0.062, -0.085), (s * 0.080, 0.040, -0.165), 0.014, 0.023)
    k.egg("top-wear", "piano", "cream", WORN, "y", [(1.206, -0.290, 0.118, 0.106), (1.2105, -0.290, 0.124, 0.112), (1.2125, -0.290, 0.120, 0.108)], exponent=4, cz=0.124)
    stack(k, "plinth", "metronome", "sunflower", WALNUT, [(0.001, 0.0, 0.023, 0.084, 0.081), (0.006, 0.0, 0.023, 0.088, 0.085), (0.020, 0.0, 0.023, 0.088, 0.085), (0.026, 0.0, 0.023, 0.082, 0.079)], 6)
    k.bead("chip", "metronome", "cream", WALNUT, (-0.219, 1.2240, 0.049), (0.014, 0.011, 0.014))
    for end, s in ENDS:
        stack(k, "shell-" + end, "metronome", "cherry", WALNUT, [(0.022, s * 0.064, 0.024, 0.015, 0.074), (0.070, s * 0.060, 0.024, 0.016, 0.070), (0.130, s * 0.047, 0.023, 0.015, 0.056), (0.184, s * 0.030, 0.022, 0.014, 0.042)])
    stack(k, "shell-back", "metronome", "cherry", WALNUT, [(0.022, 0.0, 0.086, 0.066, 0.012), (0.070, 0.0, 0.082, 0.063, 0.013), (0.130, 0.0, 0.069, 0.050, 0.012), (0.184, 0.0, 0.054, 0.033, 0.010)])
    stack(k, "scale-plate", "metronome", "cream", BRASS, [(0.024, 0.0, 0.006, 0.051, 0.006), (0.100, 0.0, 0.006, 0.042, 0.006), (0.180, 0.0, 0.006, 0.024, 0.006)])
    k.bead("boss", "metronome", "ink", BRASS, (-0.300, 1.258, 0.100), (0.012, 0.012, 0.010))
    stack(k, "shell-top", "metronome", "cherry", WALNUT, [(0.172, 0.0, 0.022, 0.045, 0.044), (0.182, 0.0, 0.022, 0.046, 0.045), (0.196, 0.0, 0.022, 0.041, 0.040)])
    stack(k, "cap", "metronome", "sunflower", WALNUT, [(0.190, 0.0, 0.022, 0.044, 0.043), (0.200, 0.0, 0.022, 0.048, 0.047), (0.213, 0.0, 0.022, 0.034, 0.033), (0.225, 0.0, 0.022, 0.013, 0.013)], 3)
    k.bar("key-shaft", "metronome", "ink", BRASS, (-0.240, 1.275, 0.128), (-0.206, 1.275, 0.128), 0.007)
    k.bead("key-wing", "metronome", "sunflower", BRASS, (-0.196, 1.275, 0.128), (0.012, 0.026, 0.026))
    stack(k, "cover-board", "cover", "cherry", WALNUT, [(0.003, 0.0, -0.010, 0.056, 0.010), (0.016, 0.0, -0.010, 0.060, 0.012), (0.090, 0.0, -0.010, 0.050, 0.013), (0.150, 0.0, -0.010, 0.036, 0.012), (0.166, 0.0, -0.010, 0.029, 0.009)])
    k.own_bead("notch", "cover", "ink", WALNUT, (0.0, 0.140, -0.022), (0.008, 0.008, 0.003))
    hose(k, "rod", "pendulum", "ink", STEEL, (0.004, 0.0, 0.0), (0.111, 0.0, 0.0), 0.006, 0.005)
    k.own("rod-wear", "pendulum", "cream", RUBBED, [(0.013, 0.0, 0.013, 0.006), (0.017, 0.0, 0.016, 0.008), (0.056, 0.0, 0.015, 0.008), (0.098, 0.0, 0.011, 0.008), (0.104, 0.0, 0.008, 0.006)], w=0.002, exponent=4)
    k.own_bead("weight", "weight", "sunflower", BRASS, (0.0, 0.0, -0.003), (0.019, 0.022, 0.011))
    hose(k, "stem", "fork", "sky", STEEL, (0.012, 0.008, 0.0), (0.046, 0.008, 0.0), 0.0115, 0.010)
    hose(k, "bridge", "fork", "sky", STEEL, (0.054, 0.008, -0.015), (0.054, 0.008, 0.015), 0.011)
    for end, s in ENDS:
        hose(k, "tine-" + end, "fork", "sky", STEEL, (0.060, 0.008, s * 0.016), (0.128, 0.008, s * 0.018), 0.010, 0.011)
    k.bar("lower-tube", "stand", "cream", STEEL, (1.100, 0.105, 0.0), (1.100, 0.610, 0.0), 0.019, 0.017)
    k.bead("hub", "stand", "ink", STEEL, (1.100, 0.108, 0.0), (0.032, 0.026, 0.032))
    k.box("collar", "stand", "sky", STEEL, 1.100, 0.618, 0.0, 0.026, 0.024, 0.026)
    k.bead("screw", "stand", "sunflower", STEEL, (1.140, 0.618, 0.0), (0.017, 0.019, 0.017))
    k.bar("upper-tube", "upper", "ink", STEEL, (1.100, 0.252, 0.0), (1.100, 0.790, 0.0), 0.011)
    for j in "123":
        hose(k, "tripod-" + j, "leg-" + j, "sky", STEEL, (0.004, 0.002, 0.0), (0.225, 0.002, 0.0), 0.013, 0.012)
        hose(k, "foot-" + j, "leg-" + j, "ink", RUBBED, (0.232, 0.004, 0.0), (0.256, 0.006, 0.0), 0.014)
    k.own_bead("head", "desk", "ink", STEEL, (0.0, 0.002, -0.004), (0.026, 0.026, 0.022))
    stack(k, "spine", "desk", "cream", STEEL, [(0.012, 0.0, -0.020, 0.014, 0.013), (0.022, 0.0, -0.020, 0.018, 0.016), (0.245, 0.0, -0.020, 0.018, 0.016), (0.256, 0.0, -0.020, 0.014, 0.013)])
    for leaf, s in LEAVES:
        k.own("sheet-" + leaf, "leaf-" + leaf, "sky", STEEL, [(0.000, s * 0.121, 0.104, 0.008), (0.014, s * 0.121, 0.114, 0.011), (0.236, s * 0.121, 0.114, 0.011), (0.252, s * 0.121, 0.104, 0.008)], w=0.004, exponent=6)
        hose(k, "ledge-" + leaf, "leaf-" + leaf, "ink", STEEL, (0.006, s * 0.016, -0.020), (0.006, s * 0.222, -0.020), 0.013)
    k.own_bead("lip-wear-r", "leaf-r", "cream", RUBBED, (0.008, -0.105, -0.0315), (0.009, 0.055, 0.004))
    k.own_bead("lip-wear-l", "leaf-l", "cream", RUBBED, (0.008, 0.140, -0.0315), (0.009, 0.042, 0.004))
    return (
        text("The character: a small fat cherry pyramid with a sunflower cap and plinth, sitting like a party hat on the broad brown belly of an old piano, and beside it a thin cream and ink music stand that holds up two sky sheets; with the cover off, the hollow pyramid shows its cream scale, the ink pendulum, rubbed cream where the sunflower weight slides.", "Die Figur: eine kleine dicke kirschrote Pyramide mit sonnengelber Kappe und Sockel, die wie ein Partyhut auf dem breiten braunen Bauch eines alten Klaviers sitzt, daneben ein dünnes Notenpult in Creme und Tusche, das zwei himmelblaue Bleche hochhält; ohne Deckel zeigt die hohle Pyramide ihre cremeweiße Skala, das Tuschependel, cremeweiß blank gerieben, wo das sonnengelbe Gewicht gleitet."),
        text("The metronome is 176 mm wide instead of 115 mm and grows backwards, so that its front stays where the cover needs it; weight and key are three times as large, the rubbed zone of the rod is a sleeve 32 mm wide, the fork is 58 mm wide; the piano swells at the waist and is drawn in at foot and lid, its front legs are turned with thin ankles; stand tubes 34 to 38 mm, sheets 22 mm thick; pen 0.10 (0.25 mm contour); the outer box is the realistic one.", "Das Metronom ist 176 mm statt 115 mm breit und wächst nach hinten, damit seine Front dort bleibt, wo der Deckel sie braucht; Gewicht und Schlüssel sind dreimal so groß, die blanke Stelle des Stabs ist eine 32 mm breite Hülse, die Gabel ist 58 mm breit; das Klavier schwillt in der Mitte an und ist an Fuß und Deckel eingezogen, seine Vorderbeine sind gedrechselt mit dünnen Fesseln; Pultrohre 34 bis 38 mm, Bleche 22 mm dick; Stift 0,10 (0,25 mm Kontur); der Außenkasten ist der realistische."),
        text("The piano stays quiet in one cocoa: closed case, lid, two cushion panels, rolled fallboard, keybed, cheeks and legs, only the toe rail is ink so that the two pedals shine. Traces of use: the cream worn patch on the lid under and around the metronome, the worn key slip, the chipped corner of the plinth, the rod rubbed bright above and below the weight, the worn ledges of the stand.", "Das Klavier bleibt ruhig in einem Kakaobraun: geschlossenes Gehäuse, Deckel, zwei Kissenfüllungen, gerollte Klappe, Spieltisch, Backen und Beine, nur die Sockelleiste ist Tusche, damit die zwei Pedale leuchten. Gebrauchsspuren: die cremeweiße abgewetzte Stelle auf dem Deckel unter und um das Metronom, die abgegriffene Schlüsselleiste, die abgeplatzte Sockelecke, der über und unter dem Gewicht blank geriebene Pendelstab, die blanken Pultleisten."),
        text("Bottom board and back of the piano as parts of their own, scale markings.", "Boden und Rückwand des Klaviers als eigene Teile, Skalenstriche."),
    )


def toy(k):
    k.pen = 0.07
    k.egg("case", "piano", "shade", LACQUER, "y", [(0.0, 0.0, 0.650, 0.164), (0.07, 0.0, 0.688, 0.174), (0.40, 0.0, 0.720, 0.180), (0.70, 0.0, 0.725, 0.180), (1.10, 0.0, 0.690, 0.172), (1.18, 0.0, 0.668, 0.166)], exponent=7, cz=0.110)
    k.box("lid", "piano", "shade", LACQUER, 0.0, 1.180, 0.1075, 0.735, 0.030, 0.192)
    k.box("panel-upper", "piano", "shade", LACQUER, 0.0, 0.960, -0.066, 0.600, 0.135, 0.020)
    k.box("panel-lower", "piano", "shade", LACQUER, 0.0, 0.355, -0.066, 0.600, 0.170, 0.020)
    k.box("toe-rail", "piano", "ink", LACQUER, 0.0, 0.085, -0.070, 0.610, 0.050, 0.018)
    k.egg("fallboard", "piano", "shade", LACQUER, "x", [(-0.655, 0.708, 0.042, 0.075), (-0.615, 0.708, 0.064, 0.094), (0.615, 0.708, 0.064, 0.094), (0.655, 0.708, 0.042, 0.075)], exponent=3, cz=-0.146)
    k.box("keybed", "piano", "shade", LACQUER, 0.0, 0.615, -0.168, 0.660, 0.038, 0.109)
    k.bead("keybed-wear", "piano", "cream", WORN, (-0.010, 0.616, -0.277), (0.400, 0.023, 0.004))
    for end, s in ENDS:
        k.egg("cheek-" + end, "piano", "shade", LACQUER, "y", [(0.565, s * 0.688, 0.034, 0.090), (0.595, s * 0.688, 0.044, 0.107), (0.735, s * 0.688, 0.044, 0.107), (0.785, s * 0.688, 0.034, 0.080)], exponent=4, cz=-0.171)
        k.egg("leg-front-" + end, "piano", "shade", LACQUER, "y", [(0.0, s * 0.688, 0.030, 0.030), (0.030, s * 0.688, 0.039, 0.037), (0.090, s * 0.688, 0.026, 0.026), (0.450, s * 0.688, 0.036, 0.036), (0.575, s * 0.688, 0.041, 0.039)], cz=-0.240)
        k.bar("pedal-" + end, "piano", "sunflower", BRASS, (s * 0.090, 0.066, -0.085), (s * 0.090, 0.044, -0.160), 0.020, 0.030)
    k.egg("top-wear", "piano", "cream", WORN, "y", [(1.205, -0.282, 0.136, 0.114), (1.2110, -0.282, 0.142, 0.120), (1.2135, -0.282, 0.138, 0.116)], exponent=4, cz=0.128)
    stack(k, "plinth", "metronome", "sunflower", WALNUT, [(0.001, 0.0, 0.028, 0.088, 0.085), (0.008, 0.0, 0.028, 0.094, 0.090), (0.026, 0.0, 0.028, 0.094, 0.090), (0.034, 0.0, 0.028, 0.086, 0.083)], 6)
    for end, s in ENDS:
        stack(k, "shell-" + end, "metronome", "cherry", WALNUT, [(0.028, s * 0.065, 0.028, 0.019, 0.078), (0.085, s * 0.060, 0.028, 0.020, 0.072), (0.180, s * 0.034, 0.026, 0.018, 0.046)])
    stack(k, "shell-back", "metronome", "cherry", WALNUT, [(0.028, 0.0, 0.092, 0.068, 0.014), (0.085, 0.0, 0.086, 0.064, 0.015), (0.180, 0.0, 0.060, 0.036, 0.012)])
    stack(k, "scale-plate", "metronome", "cream", BRASS, [(0.030, 0.0, 0.010, 0.049, 0.008), (0.180, 0.0, 0.010, 0.024, 0.008)])
    stack(k, "cap", "metronome", "sunflower", WALNUT, [(0.174, 0.0, 0.025, 0.050, 0.049), (0.188, 0.0, 0.025, 0.056, 0.055), (0.210, 0.0, 0.025, 0.040, 0.039), (0.227, 0.0, 0.025, 0.017, 0.017)], 3)
    k.bead("key-wing", "metronome", "sunflower", BRASS, (-0.196, 1.280, 0.133), (0.018, 0.032, 0.032))
    stack(k, "cover-board", "cover", "cherry", WALNUT, [(0.004, 0.0, -0.011, 0.055, 0.013), (0.022, 0.0, -0.011, 0.061, 0.016), (0.100, 0.0, -0.011, 0.050, 0.016), (0.164, 0.0, -0.011, 0.032, 0.012)])
    hose(k, "rod", "pendulum", "ink", STEEL, (0.004, 0.0, 0.0), (0.104, 0.0, 0.0), 0.009, 0.008)
    k.own_bead("weight", "weight", "sunflower", BRASS, (0.0, 0.0, -0.004), (0.024, 0.027, 0.013))
    hose(k, "stem", "fork", "sky", STEEL, (0.014, 0.012, 0.0), (0.056, 0.012, 0.0), 0.0155)
    for end, s in ENDS:
        hose(k, "tine-" + end, "fork", "sky", STEEL, (0.062, 0.012, s * 0.017), (0.128, 0.012, s * 0.024), 0.0155)
    k.bar("lower-tube", "stand", "cream", STEEL, (1.100, 0.110, 0.0), (1.100, 0.610, 0.0), 0.025, 0.023)
    k.bead("hub", "stand", "ink", STEEL, (1.100, 0.110, 0.0), (0.040, 0.032, 0.040))
    k.box("collar", "stand", "sky", STEEL, 1.100, 0.616, 0.0, 0.034, 0.030, 0.034)
    k.bar("upper-tube", "upper", "ink", STEEL, (1.100, 0.255, 0.0), (1.100, 0.800, 0.0), 0.015)
    for j in "123":
        hose(k, "tripod-" + j, "leg-" + j, "sky", STEEL, (0.004, 0.012, 0.0), (0.248, 0.012, 0.0), 0.019, 0.018)
    stack(k, "spine", "desk", "cream", STEEL, [(0.004, 0.0, -0.020, 0.018, 0.017), (0.018, 0.0, -0.020, 0.024, 0.021), (0.244, 0.0, -0.020, 0.024, 0.021), (0.257, 0.0, -0.020, 0.018, 0.017)])
    for leaf, s in LEAVES:
        k.own("sheet-" + leaf, "leaf-" + leaf, "sky", STEEL, [(0.000, s * 0.121, 0.102, 0.011), (0.018, s * 0.121, 0.114, 0.015), (0.234, s * 0.121, 0.114, 0.015), (0.253, s * 0.121, 0.102, 0.011)], w=0.006, exponent=6)
        hose(k, "ledge-" + leaf, "leaf-" + leaf, "ink", STEEL, (0.006, s * 0.020, -0.020), (0.006, s * 0.218, -0.020), 0.017)
    return (
        text("The toy: the cherry pyramid hat with sunflower cap, plinth and key knob on the brown piano, the sky tuning fork as a fat wishbone beside it, and the cream stand with its two sky sheets on ink ledges.", "Das Spielzeug: der kirschrote Pyramidenhut mit sonnengelber Kappe, Sockel und Schlüsselknopf auf dem braunen Klavier, die himmelblaue Stimmgabel als dicke Wünschelrute daneben und das cremeweiße Pult mit seinen zwei himmelblauen Blechen auf Tuscheleisten."),
        text("The metronome is 188 mm wide, the fork 80 mm wide and its hoses 31 mm thick, the stand tube 46 to 50 mm, the sheets 30 mm thick, the pedals 60 mm at the tip; pen 0.07 (0.175 mm contour).", "Das Metronom ist 188 mm breit, die Gabel 80 mm breit und ihre Schläuche 31 mm dick, das Pultrohr 46 bis 50 mm, die Bleche 30 mm dick, die Pedale 60 mm an der Spitze; Stift 0,07 (0,175 mm Kontur)."),
        text("Cap and top block are one piece, the key is one knob on the shell, the pyramid stays hollow behind its cover with scale, rod and weight. Traces of use: the cream worn patch on the lid and the worn key slip.", "Kappe und Kopfstück sind ein Stück, der Schlüssel ist ein Knopf am Gehäuse, die Pyramide bleibt hinter ihrem Deckel hohl mit Skala, Stab und Gewicht. Gebrauchsspuren: die cremeweiße abgewetzte Stelle auf dem Deckel und die abgegriffene Schlüsselleiste."),
        text("Bright wear on the pendulum rod, chipped plinth corner, cover notch, pivot boss, clamp screw, desk head, foot caps, worn ledges.", "Blanke Stelle am Pendelstab, abgeplatzte Sockelecke, Griffkerbe, Achsnabe, Klemmschraube, Pultkopf, Fußkappen, blanke Pultleisten."),
    )


def pictogram(k):
    k.pen = 0.05
    k.egg("case", "piano", "shade", LACQUER, "y", [(0.0, 0.0, 0.640, 0.160), (0.09, 0.0, 0.686, 0.174), (0.55, 0.0, 0.724, 0.180), (1.08, 0.0, 0.686, 0.172), (1.17, 0.0, 0.655, 0.162)], exponent=6, cz=0.110)
    k.box("lid", "piano", "shade", LACQUER, 0.0, 1.170, 0.1050, 0.728, 0.040, 0.186)
    k.box("panel-upper", "piano", "shade", LACQUER, 0.0, 0.950, -0.062, 0.580, 0.115, 0.024)
    k.egg("keyblock", "piano", "shade", LACQUER, "x", [(-0.725, 0.675, 0.070, 0.090), (-0.680, 0.675, 0.096, 0.114), (0.680, 0.675, 0.096, 0.114), (0.725, 0.675, 0.070, 0.090)], exponent=4, cz=-0.164)
    k.bead("keybed-wear", "piano", "cream", WORN, (-0.010, 0.655, -0.276), (0.420, 0.034, 0.006))
    for end, s in ENDS:
        k.egg("leg-front-" + end, "piano", "shade", LACQUER, "y", [(0.0, s * 0.672, 0.040, 0.034), (0.040, s * 0.672, 0.052, 0.044), (0.120, s * 0.672, 0.036, 0.034), (0.480, s * 0.672, 0.048, 0.044), (0.600, s * 0.672, 0.052, 0.046)], cz=-0.234)
    k.bead("pedals", "piano", "sunflower", BRASS, (0.0, 0.060, -0.085), (0.115, 0.036, 0.040))
    k.egg("top-wear", "piano", "cream", WORN, "y", [(1.204, -0.270, 0.164, 0.128), (1.2115, -0.270, 0.170, 0.134), (1.2145, -0.270, 0.164, 0.128)], exponent=4, cz=0.135)
    stack(k, "plinth", "metronome", "sunflower", WALNUT, [(0.001, 0.0, 0.033, 0.094, 0.090), (0.010, 0.0, 0.033, 0.102, 0.097), (0.036, 0.0, 0.033, 0.102, 0.097), (0.046, 0.0, 0.033, 0.094, 0.089)], 5)
    for end, s in ENDS:
        stack(k, "shell-" + end, "metronome", "cherry", WALNUT, [(0.036, s * 0.068, 0.032, 0.025, 0.083), (0.100, s * 0.060, 0.032, 0.026, 0.074), (0.180, s * 0.036, 0.030, 0.024, 0.052)])
    stack(k, "shell-back", "metronome", "cherry", WALNUT, [(0.036, 0.0, 0.098, 0.070, 0.018), (0.100, 0.0, 0.090, 0.064, 0.018), (0.180, 0.0, 0.068, 0.040, 0.016)])
    stack(k, "scale-plate", "metronome", "cream", BRASS, [(0.040, 0.0, 0.016, 0.050, 0.012), (0.180, 0.0, 0.016, 0.028, 0.012)])
    stack(k, "cap", "metronome", "sunflower", WALNUT, [(0.164, 0.0, 0.030, 0.060, 0.057), (0.182, 0.0, 0.030, 0.068, 0.064), (0.208, 0.0, 0.030, 0.052, 0.050), (0.229, 0.0, 0.030, 0.024, 0.024)], 3)
    stack(k, "cover-board", "cover", "cherry", WALNUT, [(0.006, 0.0, -0.014, 0.072, 0.016), (0.030, 0.0, -0.014, 0.080, 0.021), (0.105, 0.0, -0.014, 0.066, 0.021), (0.158, 0.0, -0.014, 0.048, 0.016)])
    hose(k, "rod", "pendulum", "ink", STEEL, (0.006, 0.0, 0.0), (0.100, 0.0, 0.0), 0.012)
    k.own_bead("weight", "weight", "sunflower", BRASS, (0.0, 0.0, -0.006), (0.032, 0.034, 0.018))
    hose(k, "fork", "fork", "sky", STEEL, (0.024, 0.022, 0.0), (0.112, 0.022, 0.0), 0.025, 0.032)
    k.bar("lower-tube", "stand", "cream", STEEL, (1.100, 0.120, 0.0), (1.100, 0.620, 0.0), 0.036, 0.034)
    k.bead("hub", "stand", "ink", STEEL, (1.100, 0.120, 0.0), (0.052, 0.040, 0.052))
    k.bar("upper-tube", "upper", "ink", STEEL, (1.100, 0.260, 0.0), (1.100, 0.810, 0.0), 0.020)
    for j in "123":
        hose(k, "tripod-" + j, "leg-" + j, "sky", STEEL, (0.004, 0.022, 0.0), (0.236, 0.022, 0.0), 0.029, 0.028)
    for leaf, s in LEAVES:
        k.own("sheet-" + leaf, "leaf-" + leaf, "sky", STEEL, [(-0.004, s * 0.110, 0.108, 0.017), (0.020, s * 0.110, 0.124, 0.024), (0.230, s * 0.110, 0.124, 0.024), (0.254, s * 0.110, 0.108, 0.017)], w=0.008, exponent=5)
        hose(k, "ledge-" + leaf, "leaf-" + leaf, "ink", STEEL, (0.006, s * 0.010, -0.024), (0.006, s * 0.210, -0.024), 0.022)
    return (
        text("The pictogram: a brown piano barrel with a cherry pyramid under a sunflower cap, one sky drumstick of a tuning fork, and a sky desk on a fat cream mast with three sky legs.", "Das Piktogramm: eine braune Klaviertonne mit einer kirschroten Pyramide unter sonnengelber Kappe, eine himmelblaue Stimmgabel als Trommelschlägel und ein himmelblaues Pult auf dickem cremeweißem Mast mit drei himmelblauen Beinen."),
        text("The metronome is 204 mm wide and its cap 136 mm, weight and fork about 65 mm thick, the mast 70 mm, the desk sheets 48 mm thick, the ink ledges 44 mm; pen 0.05 (0.125 mm contour).", "Das Metronom ist 204 mm breit und seine Kappe 136 mm, Gewicht und Gabel etwa 65 mm dick, der Mast 70 mm, die Pultbleche 48 mm dick, die Tuscheleisten 44 mm; Stift 0,05 (0,125 mm Kontur)."),
        text("Fallboard, keybed and cheeks are one roll, the two pedals one sunflower bean, the fork one hose, the two sheets meet without a spine; the pyramid is still a shell with scale, rod and weight behind the cover. Traces of use: the cream worn patch on the lid and the worn key slip.", "Klappe, Spieltisch und Backen sind eine Rolle, die zwei Pedale eine sonnengelbe Bohne, die Gabel ein Schlauch, die zwei Bleche stoßen ohne Mittelsteg aneinander; die Pyramide ist noch eine Schale mit Skala, Stab und Gewicht hinter dem Deckel. Gebrauchsspuren: die cremeweiße abgewetzte Stelle auf dem Deckel und die abgegriffene Schlüsselleiste."),
        text("Lower panel, toe rail, winding key, collar, spine and everything omitted at 1:100.", "Untere Füllung, Sockelleiste, Aufzugsschlüssel, Klemmring, Mittelsteg und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.pen = 0.04
    k.egg("case", "piano", "shade", LACQUER, "y", [(0.0, 0.0, 0.620, 0.150), (0.12, 0.0, 0.690, 0.174), (0.60, 0.0, 0.725, 0.180), (1.10, 0.0, 0.715, 0.180), (1.21, 0.0, 0.670, 0.165)], exponent=5, cz=0.110)
    k.egg("keyblock", "piano", "shade", LACQUER, "x", [(-0.725, 0.680, 0.080, 0.090), (-0.670, 0.680, 0.110, 0.120), (0.670, 0.680, 0.110, 0.120), (0.725, 0.680, 0.080, 0.090)], exponent=4, cz=-0.160)
    for end, s in ENDS:
        k.egg("leg-front-" + end, "piano", "shade", LACQUER, "y", [(0.0, s * 0.640, 0.055, 0.045), (0.060, s * 0.640, 0.070, 0.060), (0.400, s * 0.640, 0.060, 0.055), (0.620, s * 0.640, 0.070, 0.060)], cz=-0.215)
    k.egg("top-wear", "piano", "cream", WORN, "y", [(1.200, -0.205, 0.195, 0.104), (1.213, -0.205, 0.205, 0.110), (1.218, -0.205, 0.195, 0.104)], exponent=4, cz=0.135)
    for end, s in ENDS:
        stack(k, "shell-" + end, "metronome", "cherry", WALNUT, [(0.001, s * 0.088, 0.036, 0.032, 0.098), (0.030, s * 0.090, 0.036, 0.034, 0.102), (0.160, s * 0.046, 0.034, 0.030, 0.064)])
    stack(k, "shell-back", "metronome", "cherry", WALNUT, [(0.001, 0.0, 0.110, 0.084, 0.026), (0.030, 0.0, 0.110, 0.086, 0.028), (0.160, 0.0, 0.074, 0.044, 0.024)])
    stack(k, "scale-plate", "metronome", "cream", BRASS, [(0.004, 0.0, 0.022, 0.070, 0.018), (0.156, 0.0, 0.022, 0.040, 0.016)])
    stack(k, "cap", "metronome", "sunflower", WALNUT, [(0.138, 0.0, 0.034, 0.076, 0.070), (0.158, 0.0, 0.034, 0.082, 0.076), (0.200, 0.0, 0.034, 0.060, 0.056), (0.236, 0.0, 0.034, 0.034, 0.032)], 4)
    stack(k, "cover-board", "cover", "cherry", WALNUT, [(-0.010, 0.0, -0.010, 0.102, 0.022), (0.020, 0.0, -0.010, 0.108, 0.026), (0.080, 0.0, -0.010, 0.090, 0.026), (0.140, 0.0, -0.010, 0.068, 0.020)])
    hose(k, "rod", "pendulum", "ink", STEEL, (0.012, 0.0, -0.004), (0.080, 0.0, -0.004), 0.020)
    k.own_bead("weight", "weight", "sunflower", BRASS, (0.0, 0.0, -0.012), (0.042, 0.046, 0.024))
    hose(k, "fork", "fork", "sky", STEEL, (0.046, 0.044, 0.0), (0.100, 0.044, 0.0), 0.047, 0.050)
    k.bar("lower-tube", "stand", "cream", STEEL, (1.100, 0.140, 0.0), (1.100, 0.610, 0.0), 0.056, 0.054)
    k.bar("upper-tube", "upper", "ink", STEEL, (1.100, 0.270, 0.0), (1.100, 0.820, 0.0), 0.030)
    for j in "123":
        hose(k, "tripod-" + j, "leg-" + j, "sky", STEEL, (0.006, 0.044, 0.0), (0.205, 0.044, 0.0), 0.050, 0.047)
    for leaf, s in LEAVES:
        k.own("sheet-" + leaf, "leaf-" + leaf, "sky", STEEL, [(-0.020, s * 0.110, 0.102, 0.036), (0.014, s * 0.110, 0.124, 0.050), (0.226, s * 0.110, 0.124, 0.050), (0.252, s * 0.110, 0.102, 0.036)], w=0.010, exponent=5)
    return (
        text("The confetti: a brown piano loaf with one cherry pyramid under a sunflower tip on top of its cream worn patch, a sky dot for the fork, and a sky desk on a cream mast with three sky feet.", "Das Konfetti: ein brauner Klavierlaib mit einer kirschroten Pyramide unter sonnengelber Spitze auf seiner cremeweißen abgewetzten Stelle, ein himmelblauer Punkt als Gabel und ein himmelblaues Pult auf cremeweißem Mast mit drei himmelblauen Füßen."),
        text("The metronome is 248 mm wide, twice the real one, and its cap 164 mm; the fork is a bean 100 mm thick, the mast 110 mm, the desk sheets 100 mm thick, the legs 100 mm; pen 0.04 (0.1 mm contour, the thinnest that prints).", "Das Metronom ist 248 mm breit, doppelt so breit wie das echte, und seine Kappe 164 mm; die Gabel ist eine 100 mm dicke Bohne, der Mast 110 mm, die Pultbleche 100 mm dick, die Beine 100 mm; Stift 0,04 (0,1 mm Kontur, die dünnste druckbare)."),
        text("Case and lid are one loaf, the pyramid has lost its plinth and is three fat walls around the cream scale, rod and weight, closed by a cover almost as wide as the pyramid. The one trace of use is the worn patch, swollen towards the fork.", "Gehäuse und Deckel sind ein Laib, die Pyramide hat ihren Sockel verloren und besteht aus drei dicken Wänden um cremeweiße Skala, Stab und Gewicht, verschlossen von einem Deckel, der fast so breit ist wie sie. Die eine Gebrauchsspur ist die abgewetzte Stelle, zur Gabel hin vergrößert."),
        text("Plinth, upper panel, pedals, worn key slip, hub, ledges and everything omitted at 1:200.", "Sockel, obere Füllung, Pedale, abgegriffene Schlüsselleiste, Nabe, Leisten und alles bei 1:200 Weggelassene."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    for solid in k.solids:
        for prefixes, offsets in NEAR:
            if solid["id"].startswith(prefixes):
                k.near[solid["id"]].update(offsets)
    if scale == 500:
        k.near["cap"].update(e=0.12)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
