"""🐴 Goofy used rocking horse: every number placed by hand (rest-pose metres: ahead, up, left; the mended rocker is on the right, −left; the horse rests on its folded blanket).

Usage: python3 used-rocking-horse.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-rocking-horse.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🪑️objects/used-rocking-horse"
RED, BARE, GREY, VINYL, YARN, SISAL, FELT, ZINC = "beech-painted", "beech-bare", "softwood-painted", "vinyl-foam", "wool-yarn", "sisal", "felt-blanket", "zinc-steel"


def rockers(k, z, bow):
    """🌙 The two bow rockers: one bent hose each through the hand-typed points (ahead, up, radius) of this scale."""
    for tag, side in (("r", -1), ("l", 1)):
        k.bend("rocker-" + tag, "rocker-" + tag, "cherry", RED, [(x, y, side * z, r) for x, y, r in bow])


def character(k):
    k.pen = 0.12
    k.egg("blanket", "blanket", "shade", FELT, "x", [(-0.556, 0.012, 0.012, 0.215), (-0.546, 0.020, 0.020, 0.244), (-0.500, 0.022, 0.022, 0.250), (-0.400, 0.016, 0.016, 0.250), (-0.250, 0.010, 0.010, 0.250), (0.300, 0.010, 0.010, 0.250), (0.450, 0.016, 0.016, 0.250), (0.550, 0.022, 0.022, 0.250), (0.594, 0.020, 0.020, 0.244), (0.604, 0.012, 0.012, 0.215)], exponent=7)
    rockers(k, 0.135, [(-0.490, 0.185, 0.030), (-0.400, 0.126, 0.033), (-0.250, 0.083, 0.033), (-0.100, 0.059, 0.033), (0.024, 0.053, 0.033), (0.150, 0.059, 0.033), (0.300, 0.083, 0.033), (0.450, 0.127, 0.033), (0.535, 0.185, 0.030)])
    for tag, side in (("r", -1), ("l", 1)):
        k.bead("tip-f" + tag, "rocker-" + tag, "cream", RED, (0.540, 0.190, side * 0.135), (0.042, 0.042, 0.042))
        k.bead("tip-r" + tag, "rocker-" + tag, "cream", RED, (-0.495, 0.190, side * 0.135), (0.042, 0.042, 0.042))
    k.bar("crossbar-f", "crossbar-f", "cherry", RED, (0.438, 0.122, -0.135), (0.438, 0.122, 0.135), 0.022)
    k.bar("crossbar-r", "crossbar-r", "cherry", RED, (-0.390, 0.122, -0.135), (-0.390, 0.122, 0.135), 0.022)
    k.bead("mending-plate", "rocker-r", "sky", ZINC, (-0.175, 0.071, -0.167), (0.070, 0.026, 0.006))
    k.bead("plate-bolt-1", "rocker-r", "ink", ZINC, (-0.222, 0.078, -0.172), (0.011, 0.011, 0.004))
    k.bead("plate-bolt-2", "rocker-r", "ink", ZINC, (-0.128, 0.064, -0.172), (0.011, 0.011, 0.004))
    k.bar("footrest", "footrest", "sunflower", BARE, (0.245, 0.235, -0.195), (0.245, 0.235, 0.195), 0.020)
    k.bead("footrest-knob-r", "footrest", "sunflower", BARE, (0.245, 0.235, -0.207), (0.034, 0.034, 0.034))
    k.bead("footrest-knob-l", "footrest", "sunflower", BARE, (0.245, 0.235, 0.207), (0.034, 0.034, 0.034))
    k.bar("leg-fr", "leg-fr", "shade", GREY, (0.300, 0.100, -0.088), (0.165, 0.415, -0.088), 0.036, 0.050)
    k.bar("leg-fl", "leg-fl", "shade", GREY, (0.300, 0.100, 0.088), (0.165, 0.415, 0.088), 0.036, 0.050)
    k.bar("leg-rr", "leg-rr", "shade", GREY, (-0.287, 0.100, -0.088), (-0.160, 0.415, -0.088), 0.036, 0.050)
    k.bar("leg-rl", "leg-rl", "shade", GREY, (-0.287, 0.100, 0.088), (-0.160, 0.415, 0.088), 0.036, 0.050)
    k.egg("barrel", "barrel", "cream", GREY, "x", [(-0.295, 0.425, 0.035, 0.030), (-0.270, 0.425, 0.080, 0.070), (-0.210, 0.422, 0.112, 0.098), (-0.120, 0.418, 0.125, 0.108), (0.000, 0.416, 0.128, 0.110), (0.100, 0.420, 0.122, 0.105), (0.190, 0.430, 0.105, 0.090), (0.245, 0.440, 0.075, 0.065), (0.270, 0.445, 0.035, 0.030)])
    k.own("tail", "tail", "sunflower", SISAL, [(0.000, 0.0, 0.020, 0.020), (0.045, 0.0, 0.042, 0.040), (0.130, 0.0, 0.056, 0.050), (0.210, 0.0, 0.050, 0.045), (0.255, 0.0, 0.024, 0.022)])
    k.egg("saddle", "saddle", "cherry", VINYL, "x", [(-0.215, 0.460, 0.060, 0.070), (-0.195, 0.462, 0.105, 0.112), (-0.150, 0.464, 0.118, 0.120), (-0.090, 0.460, 0.112, 0.118), (-0.030, 0.458, 0.112, 0.118), (0.000, 0.460, 0.100, 0.110), (0.015, 0.460, 0.060, 0.070)])
    k.bend("saddle-crack", "saddle", "ink", VINYL, [(-0.150, 0.535, -0.093, 0.008), (-0.115, 0.500, -0.113, 0.009), (-0.135, 0.465, -0.120, 0.009), (-0.100, 0.430, -0.115, 0.008)])
    k.bar("neck", "head", "cream", GREY, (0.165, 0.455, 0.0), (0.245, 0.650, 0.0), 0.085, 0.062)
    k.egg("head", "head", "cream", GREY, "x", [(0.185, 0.668, 0.030, 0.028), (0.205, 0.670, 0.062, 0.048), (0.250, 0.668, 0.076, 0.058), (0.310, 0.650, 0.072, 0.056), (0.370, 0.622, 0.064, 0.052), (0.425, 0.595, 0.060, 0.052), (0.462, 0.580, 0.045, 0.040), (0.478, 0.575, 0.020, 0.018)])
    k.bar("ear-r", "head", "cream", GREY, (0.240, 0.712, -0.034), (0.232, 0.738, -0.042), 0.020)
    k.bead("ear-chip", "head", "shade", GREY, (0.230, 0.748, -0.044), (0.021, 0.017, 0.021))
    k.bar("ear-l", "head", "cream", GREY, (0.240, 0.715, 0.034), (0.230, 0.757, 0.044), 0.020)
    k.bead("eye-r", "head", "ink", GREY, (0.262, 0.690, -0.058), (0.018, 0.022, 0.006))
    k.bead("eye-l", "head", "ink", GREY, (0.262, 0.690, 0.058), (0.018, 0.022, 0.006))
    k.bead("nostril-r", "head", "ink", GREY, (0.476, 0.582, -0.017), (0.006, 0.011, 0.011))
    k.bead("nostril-l", "head", "ink", GREY, (0.476, 0.582, 0.017), (0.006, 0.011, 0.011))
    k.bead("muzzle-scuff", "head", "shade", GREY, (0.425, 0.586, -0.053), (0.028, 0.022, 0.006))
    k.bead("mane-1", "mane", "grass", YARN, (0.092, 0.505, 0.0), (0.045, 0.045, 0.045))
    k.bead("mane-2", "mane", "grass", YARN, (0.122, 0.575, 0.0), (0.045, 0.045, 0.045))
    k.bead("mane-3", "mane", "grass", YARN, (0.155, 0.645, 0.0), (0.045, 0.045, 0.045))
    k.bead("mane-4", "mane", "grass", YARN, (0.195, 0.708, 0.0), (0.045, 0.045, 0.045))
    k.bead("forelock", "mane", "grass", YARN, (0.288, 0.740, 0.0), (0.040, 0.036, 0.040))
    k.bar("handle", "handle", "sunflower", BARE, (0.328, 0.635, -0.195), (0.328, 0.635, 0.195), 0.020)
    k.bead("handle-knob-r", "handle", "sunflower", BARE, (0.328, 0.635, -0.207), (0.036, 0.036, 0.036))
    k.bead("handle-knob-l", "handle", "sunflower", BARE, (0.328, 0.635, 0.207), (0.036, 0.036, 0.036))
    return (
        text("The character: a cream horse with a fat head held high, cocoa hose legs splayed stiffly onto two long red banana rockers, a red saddle hugging the round barrel, a green pompom mane and a yellow handle with knobs sticking out both sides, all resting on a cocoa blanket.", "Die Figur: ein cremeweisses Pferd mit dickem, hoch getragenem Kopf, kakaobraune Schlauchbeine steif auf zwei lange rote Bananenkufen gespreizt, ein roter Sattel um den runden Rumpf, eine grüne Pompon-Mähne und ein gelber Griff mit Knäufen nach beiden Seiten, alles auf einer kakaobraunen Decke."),
        text("Rockers 66 mm thick hoses instead of 58 by 26 mm boards, 1.05 m long instead of 0.99 m with tips turned up 25 mm more; head 115 mm thick and 150 mm deep instead of a 40 mm board; barrel 256 by 220 mm instead of 202 by 166 mm; legs 72 to 100 mm hoses instead of 26 mm boards; handle and footrest 40 mm with 70 mm knobs instead of 24 and 26 mm dowels; mane pompoms 90 mm; blanket hems swollen to 44 mm rolls beyond the rockers (20 mm under the horse). The thin pen (0.3 mm contour) is stated on every shape: the horse is 1 m long.", "Kufen 66 mm dicke Schläuche statt 58 mal 26 mm Bretter, 1,05 m lang statt 0,99 m, die Spitzen 25 mm stärker aufgebogen; Kopf 115 mm dick und 150 mm hoch statt eines 40-mm-Bretts; Rumpf 256 mal 220 mm statt 202 mal 166 mm; Beine 72 bis 100 mm dicke Schläuche statt 26-mm-Bretter; Griff und Fussstange 40 mm mit 70-mm-Knäufen statt 24- und 26-mm-Dübeln; Mähnenpompons 90 mm; Deckensäume jenseits der Kufen zu 44-mm-Wülsten geschwollen (20 mm unter dem Pferd). Der dünne Stift (0,3 mm Kontur) steht an jeder Form: das Pferd ist 1 m lang."),
        text("Head and neck are a round head on a tapered neck hose, the board legs four tapered hoses, the saddle one band, the dapple-grey paint is cream with cocoa legs. Traces of use: the paint worn off the four rocker tips as cream knobs, the blue mending plate with two ink bolts on the right rocker, the replaced mane as four green yarn pompoms and a forelock, the chipped right ear ending low in a cocoa stump, an ink crack down the saddle, a cocoa scuff on the muzzle. Two ink nostrils give the front view its face.", "Kopf und Hals sind ein runder Kopf auf einem verjüngten Halsschlauch, die Brettbeine vier verjüngte Schläuche, der Sattel ein Band, der Apfelschimmel-Anstrich ist cremeweiss mit kakaobraunen Beinen. Gebrauchsspuren: die abgewetzte Farbe der vier Kufenspitzen als cremeweisse Knäufe, die blaue Flickplatte mit zwei Tintenschrauben an der rechten Kufe, die ersetzte Mähne als vier grüne Garnpompons mit Stirnschopf, das abgesplitterte rechte Ohr als tiefer kakaobrauner Stumpf, ein Tintenriss über den Sattel, eine kakaobraune Schramme am Maul. Zwei Tintennüstern geben der Vorderansicht ihr Gesicht."),
        text("Bridle, dapples, saddle seams, staples of the mane, hoof lines, blanket folds and stitching.", "Zaumzeug, Apfelung, Sattelnähte, Klammern der Mähne, Huflinien, Deckenfalten und Steppnähte."),
    )


def toy(k):
    k.pen = 0.08
    k.egg("blanket", "blanket", "shade", FELT, "x", [(-0.556, 0.014, 0.014, 0.215), (-0.544, 0.025, 0.025, 0.246), (-0.490, 0.025, 0.025, 0.250), (-0.250, 0.010, 0.010, 0.250), (0.300, 0.010, 0.010, 0.250), (0.540, 0.025, 0.025, 0.250), (0.592, 0.025, 0.025, 0.246), (0.604, 0.014, 0.014, 0.215)], exponent=7)
    rockers(k, 0.135, [(-0.490, 0.190, 0.032), (-0.400, 0.130, 0.036), (-0.250, 0.086, 0.036), (-0.100, 0.062, 0.036), (0.024, 0.056, 0.036), (0.150, 0.062, 0.036), (0.300, 0.086, 0.036), (0.450, 0.130, 0.036), (0.532, 0.190, 0.032)])
    for tag, side in (("r", -1), ("l", 1)):
        k.bead("tip-f" + tag, "rocker-" + tag, "cream", RED, (0.536, 0.194, side * 0.135), (0.048, 0.048, 0.048))
        k.bead("tip-r" + tag, "rocker-" + tag, "cream", RED, (-0.494, 0.194, side * 0.135), (0.048, 0.048, 0.048))
    k.bar("crossbar-f", "crossbar-f", "cherry", RED, (0.438, 0.125, -0.135), (0.438, 0.125, 0.135), 0.026)
    k.bar("crossbar-r", "crossbar-r", "cherry", RED, (-0.390, 0.125, -0.135), (-0.390, 0.125, 0.135), 0.026)
    k.bead("mending-plate", "rocker-r", "sky", ZINC, (-0.175, 0.074, -0.170), (0.085, 0.031, 0.007))
    k.bar("footrest", "footrest", "sunflower", BARE, (0.245, 0.238, -0.208), (0.245, 0.238, 0.208), 0.028)
    k.bar("leg-fr", "leg-fr", "shade", GREY, (0.298, 0.108, -0.090), (0.168, 0.410, -0.090), 0.040, 0.054)
    k.bar("leg-fl", "leg-fl", "shade", GREY, (0.298, 0.108, 0.090), (0.168, 0.410, 0.090), 0.040, 0.054)
    k.bar("leg-rr", "leg-rr", "shade", GREY, (-0.285, 0.108, -0.090), (-0.162, 0.410, -0.090), 0.040, 0.054)
    k.bar("leg-rl", "leg-rl", "shade", GREY, (-0.285, 0.108, 0.090), (-0.162, 0.410, 0.090), 0.040, 0.054)
    k.egg("barrel", "barrel", "cream", GREY, "x", [(-0.295, 0.425, 0.040, 0.035), (-0.260, 0.424, 0.092, 0.080), (-0.150, 0.419, 0.124, 0.107), (0.000, 0.416, 0.130, 0.112), (0.140, 0.424, 0.116, 0.100), (0.235, 0.438, 0.082, 0.070), (0.270, 0.445, 0.040, 0.035)])
    k.own("tail", "tail", "sunflower", SISAL, [(0.000, 0.0, 0.024, 0.024), (0.060, 0.0, 0.050, 0.046), (0.180, 0.0, 0.058, 0.052), (0.250, 0.0, 0.028, 0.026)])
    k.egg("saddle", "saddle", "cherry", VINYL, "x", [(-0.218, 0.462, 0.065, 0.075), (-0.190, 0.466, 0.112, 0.118), (-0.110, 0.462, 0.118, 0.124), (-0.015, 0.460, 0.110, 0.118), (0.015, 0.460, 0.065, 0.075)])
    k.bar("neck", "head", "cream", GREY, (0.165, 0.455, 0.0), (0.245, 0.648, 0.0), 0.088, 0.066)
    k.egg("head", "head", "cream", GREY, "x", [(0.182, 0.668, 0.032, 0.030), (0.215, 0.669, 0.072, 0.056), (0.265, 0.664, 0.080, 0.062), (0.350, 0.630, 0.070, 0.057), (0.430, 0.594, 0.062, 0.054), (0.480, 0.577, 0.028, 0.025)])
    k.bar("ear-r", "head", "cream", GREY, (0.242, 0.712, -0.038), (0.230, 0.753, -0.048), 0.024)
    k.bar("ear-l", "head", "cream", GREY, (0.242, 0.712, 0.038), (0.230, 0.753, 0.048), 0.024)
    k.bead("eye-r", "head", "ink", GREY, (0.270, 0.692, -0.060), (0.022, 0.026, 0.007))
    k.bead("eye-l", "head", "ink", GREY, (0.270, 0.692, 0.060), (0.022, 0.026, 0.007))
    k.bead("mane-1", "mane", "grass", YARN, (0.098, 0.515, 0.0), (0.056, 0.056, 0.056))
    k.bead("mane-2", "mane", "grass", YARN, (0.142, 0.612, 0.0), (0.056, 0.056, 0.056))
    k.bead("mane-3", "mane", "grass", YARN, (0.192, 0.702, 0.0), (0.056, 0.056, 0.056))
    k.bar("handle", "handle", "sunflower", BARE, (0.328, 0.635, -0.210), (0.328, 0.635, 0.210), 0.028)
    return (
        text("The toy: the cream horse with its fat head on two red banana rockers with cream tips, cocoa legs, red saddle, three green mane pompoms and a yellow handle bar, on the cocoa blanket.", "Das Spielzeug: das cremeweisse Pferd mit dickem Kopf auf zwei roten Bananenkufen mit cremeweissen Spitzen, kakaobraune Beine, roter Sattel, drei grüne Mähnenpompons und eine gelbe Griffstange, auf der kakaobraunen Decke."),
        text("Rockers 72 mm thick (1.1 times the 1:50 hose), legs 80 to 108 mm, handle and footrest 56 mm without knobs, ears 48 mm, eyes 44 by 52 mm, mane pompoms 112 mm, tip knobs 96 mm, mending plate 170 by 62 mm, blanket hems 50 mm, so that every colour survives the 0.2 mm contour of the thin pen.", "Kufen 72 mm dick (1,1-mal der Schlauch von 1:50), Beine 80 bis 108 mm, Griff und Fussstange 56 mm ohne Knäufe, Ohren 48 mm, Augen 44 mal 52 mm, Mähnenpompons 112 mm, Spitzenknäufe 96 mm, Flickplatte 170 mal 62 mm, Deckensäume 50 mm, damit jede Farbe die 0,2-mm-Kontur des dünnen Stifts übersteht."),
        text("Knobs merged into handle and footrest, the forelock into the top pompom, four pompoms into three, barrel, saddle and head drawn with fewer sections. Traces of use: the cream worn tips of the rockers, the blue mending plate on the right rocker, the green replacement mane.", "Knäufe sind mit Griff und Fussstange verschmolzen, der Stirnschopf mit dem obersten Pompon, vier Pompons zu dreien, Rumpf, Sattel und Kopf haben weniger Schnitte. Gebrauchsspuren: die cremeweiss abgewetzten Kufenspitzen, die blaue Flickplatte an der rechten Kufe, die grüne Ersatzmähne."),
        text("Plate bolts, saddle crack, chipped ear tip, muzzle scuff, nostrils and everything omitted at 1:50.", "Plattenschrauben, Sattelriss, abgesplitterte Ohrspitze, Maulschramme, Nüstern und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.egg("blanket", "blanket", "shade", FELT, "x", [(-0.556, 0.016, 0.016, 0.215), (-0.540, 0.030, 0.030, 0.247), (-0.470, 0.030, 0.030, 0.250), (-0.200, 0.010, 0.010, 0.250), (0.250, 0.010, 0.010, 0.250), (0.520, 0.030, 0.030, 0.250), (0.588, 0.030, 0.030, 0.247), (0.604, 0.016, 0.016, 0.215)], exponent=7)
    rockers(k, 0.135, [(-0.495, 0.200, 0.034), (-0.400, 0.134, 0.040), (-0.220, 0.084, 0.040), (0.024, 0.060, 0.040), (0.270, 0.084, 0.040), (0.450, 0.134, 0.040), (0.528, 0.196, 0.036)])
    for tag, side in (("r", -1), ("l", 1)):
        k.bead("tip-f" + tag, "rocker-" + tag, "cream", RED, (0.532, 0.200, side * 0.135), (0.055, 0.055, 0.055))
        k.bead("tip-r" + tag, "rocker-" + tag, "cream", RED, (-0.496, 0.204, side * 0.135), (0.053, 0.053, 0.053))
    k.bead("mending-plate", "rocker-r", "sky", ZINC, (-0.175, 0.080, -0.174), (0.105, 0.038, 0.008))
    k.bar("footrest", "footrest", "sunflower", BARE, (0.245, 0.240, -0.204), (0.245, 0.240, 0.204), 0.034)
    k.bar("leg-fr", "leg-fr", "shade", GREY, (0.295, 0.118, -0.090), (0.172, 0.400, -0.090), 0.048, 0.058)
    k.bar("leg-fl", "leg-fl", "shade", GREY, (0.295, 0.118, 0.090), (0.172, 0.400, 0.090), 0.048, 0.058)
    k.bar("leg-rr", "leg-rr", "shade", GREY, (-0.282, 0.118, -0.090), (-0.165, 0.400, -0.090), 0.048, 0.058)
    k.bar("leg-rl", "leg-rl", "shade", GREY, (-0.282, 0.118, 0.090), (-0.165, 0.400, 0.090), 0.048, 0.058)
    k.egg("barrel", "barrel", "cream", GREY, "x", [(-0.300, 0.425, 0.045, 0.040), (-0.220, 0.422, 0.112, 0.098), (-0.010, 0.418, 0.132, 0.114), (0.190, 0.432, 0.104, 0.090), (0.272, 0.445, 0.045, 0.040)])
    k.own("tail", "tail", "sunflower", SISAL, [(0.000, 0.0, 0.030, 0.030), (0.080, 0.0, 0.058, 0.054), (0.190, 0.0, 0.060, 0.056), (0.248, 0.0, 0.030, 0.028)])
    k.bead("saddle", "saddle", "cherry", VINYL, (-0.100, 0.468, 0.0), (0.125, 0.128, 0.130))
    k.bar("neck", "head", "cream", GREY, (0.165, 0.455, 0.0), (0.245, 0.645, 0.0), 0.090, 0.070)
    k.egg("head", "head", "cream", GREY, "x", [(0.180, 0.680, 0.036, 0.034), (0.235, 0.690, 0.087, 0.066), (0.330, 0.650, 0.080, 0.064), (0.435, 0.598, 0.066, 0.058), (0.485, 0.580, 0.030, 0.028)])
    k.bead("eye-r", "head", "ink", GREY, (0.275, 0.705, -0.063), (0.022, 0.025, 0.007))
    k.bead("eye-l", "head", "ink", GREY, (0.275, 0.705, 0.063), (0.022, 0.025, 0.007))
    k.bead("mane-1", "mane", "grass", YARN, (0.105, 0.545, 0.0), (0.066, 0.070, 0.066))
    k.bead("mane-2", "mane", "grass", YARN, (0.168, 0.672, 0.0), (0.066, 0.070, 0.066))
    k.bar("handle", "handle", "sunflower", BARE, (0.335, 0.632, -0.204), (0.335, 0.632, 0.204), 0.034)
    return (
        text("The pictogram: a cream horse head and barrel on two fat red rockers, cocoa legs, a red saddle ball, two green mane pompoms and a yellow bar through the head, on the cocoa blanket.", "Das Piktogramm: cremeweisser Pferdekopf und Rumpf auf zwei dicken roten Kufen, kakaobraune Beine, eine rote Sattelkugel, zwei grüne Mähnenpompons und eine gelbe Stange durch den Kopf, auf der kakaobraunen Decke."),
        text("Rockers 80 mm thick (1.2 times the 1:50 hose), legs 96 to 116 mm, handle and footrest 68 mm, eyes 44 by 50 mm, mane pompoms 132 by 140 mm, the four tip knobs 106 to 110 mm, mending plate 210 by 76 mm (1.5 times), head 174 mm deep, blanket hems 60 mm; the thin pen (0.15 mm contour) is stated on every shape.", "Kufen 80 mm dick (1,2-mal der Schlauch von 1:50), Beine 96 bis 116 mm, Griff und Fussstange 68 mm, Augen 44 mal 50 mm, Mähnenpompons 132 mal 140 mm, die vier Spitzenknäufe 106 bis 110 mm, Flickplatte 210 mal 76 mm (1,5-fach), Kopf 174 mm hoch, Deckensäume 60 mm; der dünne Stift (0,15 mm Kontur) steht an jeder Form."),
        text("The saddle is one ball round the barrel, the ears are merged into the swollen poll, the mane is two pompoms, rockers bent through seven points, barrel and head five sections. Traces of use: the blue mending plate on the right rocker, the cream worn tips, the green replacement mane.", "Der Sattel ist eine Kugel um den Rumpf, die Ohren sind mit dem geschwollenen Genick verschmolzen, die Mähne ist zwei Pompons, die Kufen sind durch sieben Punkte gebogen, Rumpf und Kopf haben fünf Schnitte. Gebrauchsspuren: die blaue Flickplatte an der rechten Kufe, die cremeweiss abgewetzten Spitzen, die grüne Ersatzmähne."),
        text("Crossbars, ears and every smaller part.", "Querstäbe, Ohren und alle kleineren Teile."),
    )


def confetti(k):
    k.egg("blanket", "blanket", "shade", FELT, "x", [(-0.556, 0.020, 0.020, 0.215), (-0.535, 0.040, 0.040, 0.248), (-0.440, 0.036, 0.036, 0.250), (-0.160, 0.010, 0.010, 0.250), (0.210, 0.010, 0.010, 0.250), (0.490, 0.036, 0.036, 0.250), (0.583, 0.040, 0.040, 0.248), (0.604, 0.020, 0.020, 0.215)], exponent=7)
    rockers(k, 0.140, [(-0.505, 0.215, 0.034), (-0.300, 0.112, 0.050), (0.024, 0.070, 0.050), (0.350, 0.112, 0.050), (0.545, 0.215, 0.034)])
    k.bead("mending-plate", "rocker-r", "sky", ZINC, (-0.160, 0.094, -0.188), (0.110, 0.050, 0.009))
    k.bar("leg-fr", "leg-fr", "shade", GREY, (0.290, 0.150, 0.0), (0.175, 0.400, 0.0), 0.055, 0.060)
    k.bar("leg-rr", "leg-rr", "shade", GREY, (-0.278, 0.150, 0.0), (-0.170, 0.400, 0.0), 0.055, 0.060)
    k.bead("barrel", "barrel", "cream", GREY, (-0.015, 0.425, 0.0), (0.290, 0.130, 0.115))
    k.own("tail", "tail", "sunflower", SISAL, [(0.000, 0.0, 0.035, 0.035), (0.090, 0.0, 0.058, 0.056), (0.185, 0.0, 0.058, 0.056), (0.240, 0.0, 0.032, 0.030)])
    k.bead("saddle", "saddle", "cherry", VINYL, (-0.100, 0.472, 0.0), (0.110, 0.128, 0.132))
    k.bar("neck", "head", "cream", GREY, (0.165, 0.460, 0.0), (0.250, 0.630, 0.0), 0.090, 0.080)
    k.bead("head", "head", "cream", GREY, (0.335, 0.665, 0.0), (0.155, 0.112, 0.100))
    k.bead("mane-1", "mane", "grass", YARN, (0.125, 0.610, 0.0), (0.078, 0.110, 0.072))
    k.bar("handle", "handle", "sunflower", BARE, (0.350, 0.605, -0.192), (0.350, 0.605, 0.192), 0.050)
    return (
        text("The confetti: a cream head ball on a cream barrel ball over two fat red rockers, a red saddle ball, one green mane ball, a yellow bar through the head and a blue patch on the right rocker, on the cocoa blanket.", "Das Konfetti: eine cremeweisse Kopfkugel auf einer cremeweissen Rumpfkugel über zwei dicken roten Kufen, eine rote Sattelkugel, eine grüne Mähnenkugel, eine gelbe Stange durch den Kopf und ein blauer Flicken an der rechten Kufe, auf der kakaobraunen Decke."),
        text("Rockers 100 mm thick (1.5 times the 1:50 hose) with tapered tips, legs 110 to 120 mm, handle 100 mm (2.5 times), tail 116 mm, head 310 by 224 by 200 mm, mane 156 by 220 mm, mending plate 220 by 100 mm (1.6 and 1.9 times), blanket hems 80 mm: every colour is at least twice the 0.1 mm contour of the thin pen.", "Kufen 100 mm dick (1,5-mal der Schlauch von 1:50) mit verjüngten Spitzen, Beine 110 bis 120 mm, Griff 100 mm (2,5-fach), Schweif 116 mm, Kopf 310 mal 224 mal 200 mm, Mähne 156 mal 220 mm, Flickplatte 220 mal 100 mm (1,6- und 1,9-fach), Deckensäume 80 mm: jede Farbe misst mindestens das Doppelte der 0,1-mm-Kontur des dünnen Stifts."),
        text("Barrel, saddle and head are balls, each pair of legs is one hose between the rockers, the mane is one ball, the rockers are bent through five points. Trace of use: the blue mending plate on the right rocker; the green mane still says that it is not the original.", "Rumpf, Sattel und Kopf sind Kugeln, jedes Beinpaar ist ein Schlauch zwischen den Kufen, die Mähne ist eine Kugel, die Kufen sind durch fünf Punkte gebogen. Gebrauchsspur: die blaue Flickplatte an der rechten Kufe; die grüne Mähne sagt weiterhin, dass sie nicht die ursprüngliche ist."),
        text("Footrest, tip knobs, crossbars, eyes and every smaller part.", "Fussstange, Spitzenknäufe, Querstäbe, Augen und alle kleineren Teile."),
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
