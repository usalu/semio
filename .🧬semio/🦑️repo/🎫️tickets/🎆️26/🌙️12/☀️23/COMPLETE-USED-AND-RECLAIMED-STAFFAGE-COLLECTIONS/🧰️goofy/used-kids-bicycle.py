"""🚲 Goofy used kids bicycle: every number placed by hand (rest-pose metres: ahead, up, left; the chain case is on the right, −left).

Usage: python3 used-kids-bicycle.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-kids-bicycle.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🪑️objects/used-kids-bicycle"
PAINT, CHROME, WIRE, RUBBER, CASE, PVC, VINYL, TAPE, BARE = "painted-steel", "chromed-steel", "spoke-wire", "rubber", "polypropylene", "soft-pvc", "saddle-vinyl", "cloth-tape", "bare-steel"
REAR, FRONT, AXLE = -0.3, 0.43, 0.2025


def doughnut(k, id, bone, x, tube, fat, count):
    """🍩 One tyre: a closed ring of round sections about the axle, standing on the ground."""
    sections = []
    for i in range(count + 1):
        a = math.pi / 2 - 2 * math.pi * i / count
        radial = (math.cos(a), math.sin(a), 0.0)
        at = (x + (AXLE - tube) * radial[0], AXLE + (AXLE - tube) * radial[1], 0.0)
        sections.append({"at": k.point(bone, at), "rx": tube, "ry": fat, "rotation": k.rotation(bone, radial, (0.0, 0.0, 1.0))})
    k._both(id, bone, "ink", RUBBER, "body", sections, (x, AXLE, 0.0), None)


def spoke(k, id, bone, x, deg, reach, r):
    """🥢 One pale spoke pair: a hose across the hub."""
    c, s = math.cos(math.radians(deg)) * reach, math.sin(math.radians(deg)) * reach
    k.bar(id, bone, "cream", WIRE, (x - c, AXLE - s, 0.0), (x + c, AXLE + s, 0.0), r)
    k.near[id]["e"] = 0.001


def character(k):
    k.pen = 0.12
    for tag, x in (("r", REAR), ("f", FRONT)):
        doughnut(k, "tyre-" + tag, "wheel-" + tag, x, 0.028, 0.034, 24)
        spoke(k, "spokes-%s-1" % tag, "wheel-" + tag, x, 25, 0.128, 0.016)
        spoke(k, "spokes-%s-2" % tag, "wheel-" + tag, x, 115, 0.128, 0.016)
        k.bead("hub-" + tag, "wheel-" + tag, "sky", CHROME, (x, AXLE, 0.0), (0.036, 0.036, 0.048), near={"e": 0.002})
    k.bar("chainstay-l", "frame", "cherry", PAINT, (-0.012, 0.215, 0.028), (REAR, AXLE, 0.060), 0.019)
    k.bar("chainstay-r", "frame", "cherry", PAINT, (-0.012, 0.215, -0.028), (REAR, AXLE, -0.060), 0.019)
    k.bar("seatstay-l", "frame", "cherry", PAINT, (-0.062, 0.395, 0.018), (REAR, AXLE, 0.060), 0.019)
    k.bar("seatstay-r", "frame", "cherry", PAINT, (-0.062, 0.395, -0.018), (REAR, AXLE, -0.060), 0.019)
    k.bar("seat-tube", "frame", "cherry", PAINT, (0.0, 0.215, 0.0), (-0.078, 0.442, 0.0), 0.024)
    k.bar("down-tube", "frame", "cherry", PAINT, (0.292, 0.448, 0.0), (0.0, 0.215, 0.0), 0.027, 0.024)
    k.bar("top-tube", "frame", "cherry", PAINT, (0.270, 0.512, 0.0), (-0.055, 0.385, 0.0), 0.022)
    k.bar("head-tube", "frame", "cherry", PAINT, (0.307, 0.425, 0.0), (0.2665, 0.531, 0.0), 0.030)
    k.egg("chain-case", "frame", "sunflower", CASE, "x", [(-0.342, 0.238, 0.008, 0.008), (-0.330, 0.236, 0.018, 0.016), (-0.300, 0.233, 0.024, 0.018), (-0.238, 0.229, 0.030, 0.018), (-0.230, 0.207, 0.053, 0.018), (-0.180, 0.209, 0.060, 0.018), (-0.100, 0.213, 0.075, 0.018), (-0.030, 0.215, 0.094, 0.018), (0.030, 0.215, 0.092, 0.018), (0.075, 0.215, 0.062, 0.016), (0.092, 0.215, 0.020, 0.008)], exponent=4, cz=-0.048)
    k.bend("case-crack", "frame", "ink", CASE, [(-0.230, 0.196, -0.065, 0.009), (-0.200, 0.220, -0.065, 0.010), (-0.172, 0.208, -0.065, 0.009), (-0.148, 0.228, -0.065, 0.008)])
    k.bead("case-scuff-1", "frame", "shade", CASE, (-0.060, 0.262, -0.066), (0.050, 0.019, 0.004))
    k.bead("case-scuff-2", "frame", "shade", CASE, (0.028, 0.170, -0.066), (0.030, 0.019, 0.004))
    k.bead("paint-chip-1", "frame", "cream", BARE, (0.120, 0.311, -0.018), (0.022, 0.020, 0.009))
    k.bead("paint-chip-2", "frame", "cream", BARE, (0.195, 0.371, -0.019), (0.019, 0.019, 0.009))
    k.bead("paint-chip-3", "frame", "cream", BARE, (0.100, 0.446, -0.015), (0.021, 0.018, 0.009))
    k.wheel("stab-wheel-r", "frame", "ink", PVC, (REAR, 0.066, -0.212), 0.066, 0.066, 0.026)
    k.wheel("stab-wheel-l", "frame", "ink", PVC, (REAR, 0.066, 0.206), 0.066, 0.066, 0.026)
    k.bar("stab-strut-r", "stab-r", "sky", CHROME, (REAR, AXLE, -0.064), (REAR, 0.066, -0.200), 0.019)
    k.bar("stab-strut-l", "stab-l", "sky", CHROME, (REAR, AXLE, 0.064), (REAR, 0.066, 0.194), 0.019)
    k.bar("fork-blade-r", "steer", "cherry", PAINT, (0.311, 0.414, -0.058), (FRONT, AXLE, -0.058), 0.022, 0.019)
    k.bar("fork-blade-l", "steer", "cherry", PAINT, (0.311, 0.414, 0.058), (FRONT, AXLE, 0.058), 0.022, 0.019)
    k.bar("fork-crown", "steer", "cherry", PAINT, (0.311, 0.414, -0.058), (0.311, 0.414, 0.058), 0.024)
    k.bead("caliper", "steer", "sky", CHROME, (0.337, 0.408, 0.0), (0.024, 0.024, 0.045))
    k.bar("steerer", "steer", "sky", CHROME, (0.262, 0.542, 0.0), (0.232, 0.622, 0.0), 0.021)
    k.bar("bar-centre", "steer", "sky", CHROME, (0.266, 0.643, -0.060), (0.266, 0.643, 0.060), 0.019)
    k.bar("bar-riser-r", "steer", "sky", CHROME, (0.266, 0.643, -0.055), (0.223, 0.755, -0.115), 0.019)
    k.bar("bar-riser-l", "steer", "sky", CHROME, (0.266, 0.643, 0.055), (0.223, 0.755, 0.125), 0.019)
    k.bar("grip-r", "steer", "ink", PVC, (0.223, 0.755, -0.135), (0.223, 0.755, -0.225), 0.024)
    k.bar("grip-l", "steer", "cream", PVC, (0.223, 0.757, 0.175), (0.223, 0.757, 0.215), 0.034)
    k.bead("bell", "steer", "cream", CHROME, (0.247, 0.764, 0.082), (0.034, 0.031, 0.034))
    k.bead("bell-striker", "steer", "ink", CHROME, (0.284, 0.764, 0.082), (0.012, 0.012, 0.012))
    k.bar("brake-lever", "steer", "sky", CHROME, (0.246, 0.738, -0.135), (0.268, 0.716, -0.215), 0.019, 0.015)
    k.bend("brake-cable", "steer", "ink", PVC, [(0.264, 0.720, -0.150, 0.006), (0.322, 0.655, -0.100, 0.006), (0.352, 0.545, -0.040, 0.006), (0.345, 0.440, -0.010, 0.006)])
    k.bar("spindle", "crank", "sky", CHROME, (0.0, 0.215, -0.085), (0.0, 0.215, 0.066), 0.016)
    k.bar("crank-arm-r", "crank", "sky", CHROME, (0.0, 0.215, -0.085), (0.100, 0.215, -0.090), 0.017)
    k.bar("crank-arm-l", "crank", "sky", CHROME, (0.0, 0.215, 0.066), (-0.100, 0.215, 0.072), 0.017)
    k.box("pedal-r", "pedal-r", "sunflower", CASE, 0.100, 0.215, -0.135, 0.050, 0.020, 0.040)
    k.box("pedal-l", "pedal-l", "sunflower", CASE, -0.100, 0.215, 0.115, 0.050, 0.020, 0.040)
    k.bar("seat-post", "seatpost", "sky", CHROME, (-0.045, 0.345, 0.0), (-0.090, 0.478, 0.0), 0.019)
    k.egg("saddle", "saddle", "shade", VINYL, "x", [(-0.205, 0.522, 0.012, 0.040), (-0.190, 0.522, 0.026, 0.070), (-0.140, 0.520, 0.030, 0.078), (-0.070, 0.515, 0.027, 0.060), (-0.010, 0.512, 0.022, 0.035), (0.040, 0.512, 0.019, 0.026), (0.062, 0.513, 0.008, 0.012)], exponent=2.6)
    k.egg("saddle-tape", "saddle", "cream", TAPE, "x", [(-0.180, 0.5215, 0.030, 0.076), (-0.160, 0.521, 0.033, 0.081), (-0.140, 0.520, 0.034, 0.082), (-0.125, 0.519, 0.033, 0.080)], exponent=2.6)
    return (
        text("The character: two ink doughnut tyres with a pale spoke cross, a fat red frame with a low sloping top tube, a tall blue riser handlebar, a big yellow chain case and two little black stabiliser wheels splayed out from the rear axle.", "Die Figur: zwei tintenschwarze Reifenkringel mit hellem Speichenkreuz, ein dicker roter Rahmen mit tiefem, schrägem Oberrohr, ein hoher blauer Bügellenker, ein grosser gelber Kettenkasten und zwei kleine schwarze Stützräder, vom Hinterrad weggespreizt."),
        text("Frame tubes 48 to 60 mm thick instead of 28 to 34 mm, stays 38 mm instead of 14 to 16 mm, tyres 56 mm deep and 68 mm wide instead of 33 and 47 mm, handlebar and struts 38 mm instead of 18 to 22 mm; the replaced left grip is 68 mm thick against 48 mm on the right; bell 68 mm instead of 52 mm; stabiliser wheels 132 mm instead of 120 mm and 52 mm wide. The thin pen (0.3 mm contour) is stated on every shape: the bicycle is 1.1 m long.", "Rahmenrohre 48 bis 60 mm dick statt 28 bis 34 mm, Streben 38 mm statt 14 bis 16 mm, Reifen 56 mm hoch und 68 mm breit statt 33 und 47 mm, Lenker und Stützen 38 mm statt 18 bis 22 mm; der ersetzte linke Griff ist 68 mm dick gegen 48 mm rechts; Glocke 68 mm statt 52 mm; Stützräder 132 mm statt 120 mm und 52 mm breit. Der dünne Stift (0,3 mm Kontur) steht an jeder Form: das Rad ist 1,1 m lang."),
        text("Twenty spokes are one cross of two pale hoses per wheel, rim merged into the tyre, saddle clamp into the saddle, caliper one blue bead. Traces of use: the corner bitten out of the chain case at its rear lower edge with an ink crack running from it and two cocoa scuffs on its face, the fat cream replacement grip on the left against the slim black one on the right, the cream tape band round the rear of the saddle, three cream paint chips on down tube and top tube.", "Zwanzig Speichen sind je Rad ein Kreuz aus zwei hellen Schläuchen, die Felge ist mit dem Reifen verschmolzen, die Sattelklemme mit dem Sattel, die Bremszange eine blaue Perle. Gebrauchsspuren: die aus dem Kettenkasten gebissene Ecke hinten unten mit Tintenriss und zwei kakaobraunen Schrammen auf der Fläche, der dicke cremeweisse Ersatzgriff links gegen den schlanken schwarzen rechts, das cremeweisse Klebeband um das Sattelende, drei cremeweisse Lackabplatzer an Unter- und Oberrohr."),
        text("Axles, bottom bracket shell, single spokes, valve, caliper arms, bolts; rust specks on the chrome stay in the material.", "Achsen, Tretlagergehäuse, einzelne Speichen, Ventil, Zangenarme, Schrauben; Rostsprenkel auf dem Chrom bleiben im Material."),
    )


def toy(k):
    k.pen = 0.08
    for tag, x in (("r", REAR), ("f", FRONT)):
        doughnut(k, "tyre-" + tag, "wheel-" + tag, x, 0.030, 0.038, 18)
        spoke(k, "spokes-%s-1" % tag, "wheel-" + tag, x, 25, 0.125, 0.021)
        k.bead("hub-" + tag, "wheel-" + tag, "sky", CHROME, (x, AXLE, 0.0), (0.040, 0.040, 0.050), near={"e": 0.002})
    k.bar("seatstay-l", "frame", "cherry", PAINT, (-0.064, 0.392, 0.020), (REAR, AXLE, 0.064), 0.022)
    k.bar("seatstay-r", "frame", "cherry", PAINT, (-0.064, 0.392, -0.020), (REAR, AXLE, -0.064), 0.022)
    k.bar("seat-tube", "frame", "cherry", PAINT, (0.0, 0.215, 0.0), (-0.078, 0.442, 0.0), 0.028)
    k.bar("down-tube", "frame", "cherry", PAINT, (0.290, 0.447, 0.0), (0.0, 0.215, 0.0), 0.031, 0.028)
    k.bar("top-tube", "frame", "cherry", PAINT, (0.268, 0.511, 0.0), (-0.052, 0.386, 0.0), 0.027)
    k.bar("head-tube", "frame", "cherry", PAINT, (0.307, 0.425, 0.0), (0.268, 0.528, 0.0), 0.034)
    k.egg("chain-case", "frame", "sunflower", CASE, "x", [(-0.338, 0.238, 0.010, 0.010), (-0.305, 0.235, 0.025, 0.020), (-0.236, 0.230, 0.031, 0.022), (-0.228, 0.207, 0.055, 0.022), (-0.130, 0.211, 0.070, 0.022), (-0.040, 0.214, 0.094, 0.022), (0.025, 0.215, 0.094, 0.022), (0.074, 0.215, 0.066, 0.020), (0.094, 0.215, 0.020, 0.010)], exponent=4, cz=-0.052)
    k.bend("case-crack", "frame", "ink", CASE, [(-0.228, 0.198, -0.072, 0.011), (-0.190, 0.226, -0.072, 0.012), (-0.150, 0.212, -0.072, 0.010)])
    k.bead("paint-chip-1", "frame", "cream", BARE, (0.140, 0.327, -0.021), (0.026, 0.024, 0.010))
    k.wheel("stab-wheel-r", "frame", "ink", PVC, (REAR, 0.068, -0.210), 0.068, 0.068, 0.030)
    k.wheel("stab-wheel-l", "frame", "ink", PVC, (REAR, 0.068, 0.208), 0.068, 0.068, 0.030)
    k.bar("stab-strut-r", "stab-r", "sky", CHROME, (REAR, AXLE, -0.066), (REAR, 0.072, -0.198), 0.022)
    k.bar("stab-strut-l", "stab-l", "sky", CHROME, (REAR, AXLE, 0.066), (REAR, 0.072, 0.196), 0.022)
    k.bar("fork-blade-r", "steer", "cherry", PAINT, (0.311, 0.414, -0.064), (FRONT, AXLE, -0.064), 0.024, 0.022)
    k.bar("fork-blade-l", "steer", "cherry", PAINT, (0.311, 0.414, 0.064), (FRONT, AXLE, 0.064), 0.024, 0.022)
    k.bar("fork-crown", "steer", "cherry", PAINT, (0.311, 0.414, -0.064), (0.311, 0.414, 0.064), 0.026)
    k.bar("steerer", "steer", "sky", CHROME, (0.262, 0.542, 0.0), (0.236, 0.615, 0.0), 0.024)
    k.bar("bar-centre", "steer", "sky", CHROME, (0.268, 0.640, -0.060), (0.268, 0.640, 0.060), 0.022)
    k.bar("bar-riser-r", "steer", "sky", CHROME, (0.268, 0.640, -0.055), (0.225, 0.750, -0.118), 0.022)
    k.bar("bar-riser-l", "steer", "sky", CHROME, (0.268, 0.640, 0.055), (0.225, 0.750, 0.122), 0.022)
    k.bar("grip-r", "steer", "ink", PVC, (0.225, 0.750, -0.140), (0.225, 0.750, -0.222), 0.027)
    k.bar("grip-l", "steer", "cream", PVC, (0.225, 0.752, 0.172), (0.225, 0.752, 0.212), 0.037)
    k.bead("bell", "steer", "cream", CHROME, (0.250, 0.760, 0.080), (0.036, 0.034, 0.036))
    k.bar("crank-arm-r", "crank", "sky", CHROME, (0.0, 0.215, -0.097), (0.100, 0.215, -0.100), 0.021)
    k.bar("crank-arm-l", "crank", "sky", CHROME, (0.0, 0.215, 0.035), (-0.100, 0.215, 0.075), 0.021)
    k.box("pedal-r", "pedal-r", "sunflower", CASE, 0.100, 0.215, -0.140, 0.052, 0.024, 0.040)
    k.box("pedal-l", "pedal-l", "sunflower", CASE, -0.100, 0.215, 0.118, 0.052, 0.024, 0.040)
    k.bar("seat-post", "seatpost", "sky", CHROME, (-0.045, 0.345, 0.0), (-0.090, 0.478, 0.0), 0.022)
    k.egg("saddle", "saddle", "shade", VINYL, "x", [(-0.207, 0.523, 0.014, 0.045), (-0.185, 0.523, 0.030, 0.074), (-0.130, 0.520, 0.033, 0.080), (-0.050, 0.515, 0.028, 0.050), (0.035, 0.513, 0.022, 0.028), (0.065, 0.513, 0.009, 0.012)], exponent=2.6)
    k.egg("saddle-tape", "saddle", "cream", TAPE, "x", [(-0.186, 0.523, 0.034, 0.079), (-0.165, 0.522, 0.037, 0.084), (-0.130, 0.520, 0.037, 0.085), (-0.118, 0.5195, 0.035, 0.080)], exponent=2.6)
    return (
        text("The toy: two ink doughnuts with one pale spoke each, the red frame, the tall blue handlebar with one black and one fat cream grip, the yellow chain case and the two stabiliser wheels.", "Das Spielzeug: zwei tintenschwarze Kringel mit je einer hellen Speiche, der rote Rahmen, der hohe blaue Lenker mit einem schwarzen und einem dicken cremeweissen Griff, der gelbe Kettenkasten und die zwei Stützräder."),
        text("Tubes 54 to 68 mm thick (1.15 times the 1:50 tube), stays, handlebar and struts 44 mm, tyres 60 mm deep and 76 mm wide, the cream grip 74 mm, the bell 72 mm, stabiliser wheels 136 mm and 60 mm wide, so that every colour survives the 0.2 mm contour of the thin pen.", "Rohre 54 bis 68 mm dick (1,15-mal das Rohr von 1:50), Streben, Lenker und Stützen 44 mm, Reifen 60 mm hoch und 76 mm breit, der cremeweisse Griff 74 mm, die Glocke 72 mm, Stützräder 136 mm und 60 mm breit, damit jede Farbe die 0,2-mm-Kontur des dünnen Stifts übersteht."),
        text("One pale hose across the hub stands for the spokes, chain stays merged into the chain case, the spindle into the crank arms, which splay out from the bottom bracket. Traces of use: the bitten-out corner of the chain case with its ink crack, the fat cream replacement grip, the cream tape band on the saddle, one cream paint chip on the down tube.", "Ein heller Schlauch über der Nabe steht für die Speichen, die Kettenstreben sind mit dem Kettenkasten verschmolzen, die Welle mit den Kurbelarmen, die sich vom Tretlager wegspreizen. Gebrauchsspuren: die ausgebissene Ecke des Kettenkastens mit Tintenriss, der dicke cremeweisse Ersatzgriff, das cremeweisse Klebeband am Sattel, ein cremeweisser Lackabplatzer am Unterrohr."),
        text("Brake lever, cable and caliper, bell striker, scuffs on the chain case, two paint chips, second spoke pair.", "Bremshebel, Bremszug und Zange, Glockenhammer, Schrammen am Kettenkasten, zwei Lackabplatzer, zweites Speichenpaar."),
    )


def pictogram(k):
    for tag, x in (("r", REAR), ("f", FRONT)):
        doughnut(k, "tyre-" + tag, "wheel-" + tag, x, 0.025, 0.042, 14)
        spoke(k, "spokes-%s-1" % tag, "wheel-" + tag, x, 25, 0.110, 0.030)
    k.bar("seatstay-l", "frame", "cherry", PAINT, (-0.066, 0.390, 0.060), (REAR, AXLE, 0.078), 0.030)
    k.bar("seatstay-r", "frame", "cherry", PAINT, (-0.066, 0.390, -0.060), (REAR, AXLE, -0.078), 0.030)
    k.bar("seat-tube", "frame", "cherry", PAINT, (0.0, 0.215, 0.0), (-0.078, 0.442, 0.0), 0.032)
    k.bar("down-tube", "frame", "cherry", PAINT, (0.285, 0.450, 0.0), (0.0, 0.215, 0.0), 0.036, 0.032)
    k.bar("top-tube", "frame", "cherry", PAINT, (0.270, 0.510, 0.0), (-0.050, 0.390, 0.0), 0.030)
    k.bar("head-tube", "frame", "cherry", PAINT, (0.307, 0.425, 0.0), (0.268, 0.528, 0.0), 0.042)
    k.egg("chain-case", "frame", "sunflower", CASE, "x", [(-0.335, 0.240, 0.012, 0.012), (-0.232, 0.233, 0.032, 0.026), (-0.222, 0.208, 0.058, 0.026), (-0.120, 0.212, 0.075, 0.026), (0.030, 0.215, 0.096, 0.026), (0.095, 0.215, 0.025, 0.012)], exponent=4, cz=-0.056)
    k.wheel("stab-wheel-r", "frame", "ink", PVC, (REAR, 0.070, -0.208), 0.070, 0.070, 0.034)
    k.wheel("stab-wheel-l", "frame", "ink", PVC, (REAR, 0.070, 0.208), 0.070, 0.070, 0.034)
    k.bar("stab-strut-r", "stab-r", "sky", CHROME, (REAR, AXLE, -0.080), (REAR, 0.080, -0.195), 0.030)
    k.bar("stab-strut-l", "stab-l", "sky", CHROME, (REAR, AXLE, 0.080), (REAR, 0.080, 0.195), 0.030)
    k.bar("fork-blade-r", "steer", "cherry", PAINT, (0.311, 0.414, -0.072), (FRONT, AXLE, -0.072), 0.030)
    k.bar("fork-blade-l", "steer", "cherry", PAINT, (0.311, 0.414, 0.072), (FRONT, AXLE, 0.072), 0.030)
    k.bar("steerer", "steer", "sky", CHROME, (0.262, 0.545, 0.0), (0.240, 0.625, 0.0), 0.030)
    k.bar("bar-riser-r", "steer", "sky", CHROME, (0.250, 0.635, -0.020), (0.225, 0.750, -0.125), 0.030)
    k.bar("bar-riser-l", "steer", "sky", CHROME, (0.250, 0.635, 0.020), (0.225, 0.750, 0.130), 0.030)
    k.bar("grip-r", "steer", "ink", PVC, (0.225, 0.750, -0.150), (0.225, 0.750, -0.217), 0.032)
    k.bar("grip-l", "steer", "cream", PVC, (0.225, 0.752, 0.175), (0.225, 0.752, 0.209), 0.040)
    k.bead("bell", "steer", "cream", CHROME, (0.254, 0.757, 0.072), (0.038, 0.038, 0.038))
    k.bar("crank", "crank", "sky", CHROME, (0.100, 0.215, -0.115), (-0.100, 0.215, 0.085), 0.030)
    k.box("pedal-r", "pedal-r", "sunflower", CASE, 0.100, 0.215, -0.165, 0.055, 0.030, 0.040)
    k.box("pedal-l", "pedal-l", "sunflower", CASE, -0.100, 0.215, 0.135, 0.055, 0.030, 0.040)
    k.bar("seat-post", "seatpost", "sky", CHROME, (-0.045, 0.345, 0.0), (-0.090, 0.475, 0.0), 0.028)
    k.egg("saddle", "saddle", "shade", VINYL, "x", [(-0.207, 0.525, 0.015, 0.045), (-0.170, 0.524, 0.036, 0.082), (-0.070, 0.518, 0.032, 0.060), (0.030, 0.514, 0.024, 0.030), (0.066, 0.514, 0.010, 0.012)], exponent=2.6)
    return (
        text("The pictogram: two ink doughnuts with a pale bar, a red frame, a blue V of a handlebar with a black and a fat cream grip, the yellow chain case with its bitten corner and two stabiliser wheels.", "Das Piktogramm: zwei tintenschwarze Kringel mit hellem Balken, ein roter Rahmen, ein blaues Lenker-V mit schwarzem und dickem cremeweissem Griff, der gelbe Kettenkasten mit ausgebissener Ecke und zwei Stützräder."),
        text("Tubes 60 to 72 mm thick (1.3 times the 1:50 tube), head tube 84 mm, tyres 50 mm deep and 84 mm wide, handlebar, struts and crank 60 mm, the cream grip 80 mm, the bell 76 mm (1.1 times), stabiliser wheels 140 mm and 68 mm wide; the thin pen (0.15 mm contour) is stated on every shape.", "Rohre 60 bis 72 mm dick (1,3-mal das Rohr von 1:50), Steuerrohr 84 mm, Reifen 50 mm hoch und 84 mm breit, Lenker, Stützen und Kurbel 60 mm, der cremeweisse Griff 80 mm, die Glocke 76 mm (1,1-mal), Stützräder 140 mm und 68 mm breit; der dünne Stift (0,15 mm Kontur) steht an jeder Form."),
        text("One pale bar per wheel without hub, the crank is one hose from pedal to pedal, the handlebar two risers straight from the steerer, the fork crown is merged into the swollen head tube. Traces of use: the bitten-out corner of the chain case and the fat cream replacement grip.", "Ein heller Balken je Rad ohne Nabe, die Kurbel ist ein Schlauch von Pedal zu Pedal, der Lenker zwei Bügel direkt vom Schaft, die Gabelkrone ist mit dem geschwollenen Steuerrohr verschmolzen. Gebrauchsspuren: die ausgebissene Ecke des Kettenkastens und der dicke cremeweisse Ersatzgriff."),
        text("Hubs, handlebar centre, crack, paint chip, saddle tape and every smaller part.", "Naben, Lenkermitte, Riss, Lackabplatzer, Sattelband und alle kleineren Teile."),
    )


def confetti(k):
    for tag, x in (("r", REAR), ("f", FRONT)):
        doughnut(k, "tyre-" + tag, "wheel-" + tag, x, 0.022, 0.042, 12)
    k.bar("chainstay-l", "frame", "cherry", PAINT, (REAR, AXLE, 0.0), (-0.020, 0.250, 0.0), 0.050)
    k.egg("down-tube", "frame", "cherry", PAINT, "x", [(-0.130, 0.420, 0.030, 0.030), (-0.085, 0.385, 0.115, 0.070), (-0.020, 0.335, 0.125, 0.075), (0.100, 0.370, 0.100, 0.075), (0.240, 0.455, 0.075, 0.065), (0.305, 0.480, 0.035, 0.030)])
    k.bead("chain-case", "frame", "sunflower", CASE, (-0.110, 0.213, -0.090), (0.200, 0.085, 0.036))
    k.wheel("stab-wheel-r", "frame", "ink", PVC, (REAR, 0.075, -0.205), 0.075, 0.075, 0.040)
    k.wheel("stab-wheel-l", "frame", "ink", PVC, (REAR, 0.075, 0.205), 0.075, 0.075, 0.040)
    k.bar("stab-strut-r", "stab-r", "sky", CHROME, (REAR, AXLE, -0.090), (REAR, 0.095, -0.190), 0.050)
    k.bar("stab-strut-l", "stab-l", "sky", CHROME, (REAR, AXLE, 0.090), (REAR, 0.095, 0.190), 0.050)
    k.bar("fork", "steer", "cherry", PAINT, (0.280, 0.500, 0.0), (FRONT, AXLE, 0.0), 0.055)
    k.near["fork"]["e"] = 0.002
    k.bar("steerer", "steer", "sky", CHROME, (0.262, 0.545, 0.0), (0.236, 0.690, 0.0), 0.055)
    k.bar("bar-centre", "steer", "sky", CHROME, (0.228, 0.725, -0.120), (0.228, 0.725, 0.110), 0.055)
    k.bar("grip-r", "steer", "ink", PVC, (0.228, 0.725, -0.165), (0.228, 0.725, -0.195), 0.054)
    k.bar("grip-l", "steer", "cream", PVC, (0.228, 0.725, 0.160), (0.228, 0.725, 0.190), 0.059)
    k.bar("crank", "crank", "sky", CHROME, (0.100, 0.215, -0.175), (-0.100, 0.215, 0.125), 0.050)
    k.bead("saddle", "saddle", "shade", VINYL, (-0.095, 0.520, 0.0), (0.115, 0.055, 0.080))
    return (
        text("The confetti: two ink doughnuts, a red frame wedge, a blue handlebar with one black and one fat cream end, a yellow bean for the chain case, a cocoa saddle and two black stabiliser balls.", "Das Konfetti: zwei tintenschwarze Kringel, ein roter Rahmenkeil, ein blauer Lenker mit einem schwarzen und einem dicken cremeweissen Ende, eine gelbe Bohne als Kettenkasten, ein kakaobrauner Sattel und zwei schwarze Stützradkugeln."),
        text("The frame triangle is one red wedge 0.2 to 0.25 m high and 0.15 m thick, stay and fork 100 to 110 mm (twice the 1:50 tube), handlebar and steerer 110 mm, crank and struts 100 mm, the cream grip 118 mm, stabiliser wheels 150 mm and 80 mm wide, the saddle 110 mm high: every colour is at least twice the 0.1 mm contour of the thin pen. The tyres stay slim ink rings (44 mm deep, 84 mm wide) so that the hole of the doughnut survives.", "Das Rahmendreieck ist ein roter Keil von 0,2 bis 0,25 m Höhe und 0,15 m Dicke, Strebe und Gabel 100 bis 110 mm (doppeltes Rohr von 1:50), Lenker und Schaft 110 mm, Kurbel und Stützen 100 mm, der cremeweisse Griff 118 mm, Stützräder 150 mm und 80 mm breit, der Sattel 110 mm hoch: jede Farbe misst mindestens das Doppelte der 0,1-mm-Kontur des dünnen Stifts. Die Reifen bleiben schlanke Tintenringe (44 mm hoch, 84 mm breit), damit das Loch des Kringels bleibt."),
        text("Down tube, top tube, seat tube and head tube are one wedge, the stays one hose to the rear axle, the fork one hose through the wheel, the handlebar one straight hose on the steerer, crank and pedals one hose (the pedal bones carry nothing, as in the realistic 1:500), seat post merged into the seat tube. Trace of use: the fat cream replacement grip against the black one.", "Unterrohr, Oberrohr, Sitzrohr und Steuerrohr sind ein Keil, die Streben ein Schlauch zur Hinterachse, die Gabel ein Schlauch durch das Rad, der Lenker ein gerader Schlauch auf dem Schaft, Kurbel und Pedale ein Schlauch (die Pedalknochen tragen nichts, wie im realistischen 1:500), die Sattelstütze ist mit dem Sitzrohr verschmolzen. Gebrauchsspur: der dicke cremeweisse Ersatzgriff gegen den schwarzen."),
        text("Spokes, bell, bitten corner of the chain case and every smaller part.", "Speichen, Glocke, ausgebissene Ecke des Kettenkastens und alle kleineren Teile."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-23")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
