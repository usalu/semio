"""🌀 Goofy used split outdoor unit: every number placed by hand (rest-pose metres: ahead, up, left; brackets in their own frame: along the arm, up, left).

Usage: python3 used-split-outdoor-unit.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-split-outdoor-unit.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from c_kit import X, n
from objects_board import Board, text

SLUG = "🧱️components/used-split-outdoor-unit"
COAT, ZINC, FINS, WIRE, FAN, COVER, BRASS, ARM, ANCHOR, WOOD = "bleached-paint", "galvanised-steel", "fins-aluminium", "guard-wire", "fan-plastic", "cover-plastic", "brass", "bracket-steel", "anchor-steel", "spruce-weathered"
UP, SIDE = 0.400, -0.030


def polar(radius, turn):
    """🧭 A point of the fan opening: (up, left) at a distance from the shaft and a turn in degrees."""
    return UP + radius * math.sin(math.radians(turn)), SIDE + radius * math.cos(math.radians(turn))


def mask(k, id, x, half, hole, up, left, tall, wide, step):
    """🎭 The front panel with its round opening: one band led around the shaft, from the hole to the soap-bar edge of the casing."""
    sections = []
    for turn in sorted({*range(0, 361, step), 21, 24, 26, 28, 31, 131, 136, 139, 142, 147, 213, 218, 221, 224, 229, 329, 332, 334, 336, 339}):
        s, c = math.sin(math.radians(turn)), math.cos(math.radians(turn))
        near, far = hole, 2.0
        for _ in range(40):
            reach = (near + far) / 2
            inside = abs((UP + reach * s - up) / tall) ** 9 + abs((SIDE + reach * c - left) / wide) ** 9 < 1
            near, far = (reach, far) if inside else (near, reach)
        y, z = polar((hole + near) / 2, turn)
        sections.append({"at": k.point("unit", (x, y, z)), "rx": n((near - hole) / 2), "ry": n(half), "exponent": 7, "rotation": k.rotation("unit", (0, s, c), X)})
    k._both(id, "unit", "cream", COAT, "body", sections, (x, up, left), {})


def hoop(k, id, x, radius, r, step):
    """⭕ A guard wire closed about the shaft."""
    sections = []
    for turn in range(0, 361, step):
        y, z = polar(radius, turn)
        sections.append({"at": k.point("unit", (x, y, z)), "rx": r, "ry": r, "rotation": k.rotation("unit", (0, math.sin(math.radians(turn)), math.cos(math.radians(turn))), X)})
    k._both(id, "unit", "ink", WIRE, "body", sections, (x, UP, SIDE), {})


def spokes(k, turns, inner, outer, r):
    """🕸️ Straight guard wires; `inner` and `outer` are (ahead, distance from the shaft)."""
    for j, turn in enumerate(turns):
        k.bar("guard-spoke-%d" % (j + 1), "unit", "ink", WIRE, (inner[0], *polar(inner[1], turn)), (outer[0], *polar(outer[1], turn)), r)


def sickles(k, x, turns, rows):
    """🍌 Fat curled fan blades: rows of (distance from the shaft, lag in degrees, half width, half thickness)."""
    for j, turn in enumerate(turns):
        path = [polar(radius, turn + lag) for radius, lag, _, _ in rows]
        sections = []
        for i, (_, _, wide, thick) in enumerate(rows):
            a, b = path[max(i - 1, 0)], path[min(i + 1, len(path) - 1)]
            length = math.hypot(b[0] - a[0], b[1] - a[1])
            across = (0, (b[1] - a[1]) / length, -(b[0] - a[0]) / length)
            sections.append({"at": k.point("fan", (x, *path[i])), "rx": wide, "ry": thick, "rotation": k.rotation("fan", across, X)})
        k._both("fan-blade-%d" % (j + 1), "fan", "cherry", FAN, "body", sections, (x, *path[len(path) // 2]), {})


def character(k):
    k.pen = 0.10
    for tag, z in (("near", -0.448), ("mid", 0.0), ("far", 0.448)):
        k.box("bearer-" + tag, "pallet", "shade", WOOD, 0.300, 0.036, z, 0.298, 0.036, 0.044)
    for j, x in enumerate((0.049, 0.1745, 0.300, 0.4255, 0.551)):
        k.box("deck-board-%d" % (j + 1), "pallet", "sunflower", WOOD, x, 0.085, 0.0, 0.049, 0.015, 0.500)
    k.bend("bearer-split", "pallet", "ink", WOOD, [(0.580, 0.030, -0.490, 0.004), (0.525, 0.036, -0.489, 0.007), (0.460, 0.026, -0.489, 0.006), (0.390, 0.034, -0.490, 0.003)], near=dict(f=-0.5))
    for tag, z in (("near", -0.190), ("far", 0.350)):
        k.box("foot-" + tag, "unit", "sky", ZINC, 0.170, 0.116, z, 0.140, 0.016, 0.034)
    k.box("base-pan", "unit", "sky", ZINC, 0.163, 0.151, 0.080, 0.133, 0.021, 0.380)
    k.box("pan-shadow", "unit", "shade", ZINC, 0.160, 0.173, -0.030, 0.100, 0.004, 0.236)
    k.box("coil-back", "unit", "shade", FINS, 0.048, 0.390, -0.040, 0.018, 0.222, 0.260)
    k.box("coil-side", "unit", "shade", FINS, 0.134, 0.390, -0.284, 0.104, 0.222, 0.016)
    k.bead("dent-side", "unit", "sky", FINS, (0.118, 0.452, -0.300), (0.042, 0.064, 0.004))
    for tag, points in (
        ("1", [(0.060, 0.186), (0.060, 0.330), (0.052, 0.400), (0.050, 0.460), (0.056, 0.520), (0.060, 0.596)]),
        ("2", [(0.096, 0.186), (0.096, 0.310), (0.076, 0.372), (0.064, 0.450), (0.078, 0.530), (0.096, 0.596)]),
        ("3", [(0.134, 0.186), (0.134, 0.310), (0.158, 0.372), (0.171, 0.450), (0.158, 0.530), (0.134, 0.596)]),
        ("4", [(0.172, 0.186), (0.172, 0.320), (0.184, 0.390), (0.194, 0.460), (0.184, 0.530), (0.172, 0.596)]),
        ("5", [(0.208, 0.186), (0.208, 0.596)]),
    ):
        k.bend("fin-side-" + tag, "unit", "ink", FINS, [(x, y, -0.300, 0.0045) for x, y in points])
    k.bead("dent-back", "unit", "sky", FINS, (0.029, 0.345, -0.130), (0.004, 0.070, 0.096))
    for tag, z in (("1", -0.265), ("2", -0.005), ("3", 0.050), ("4", 0.105), ("5", 0.160)):
        k.bar("fin-back-" + tag, "unit", "ink", FINS, (0.030, 0.186, z), (0.030, 0.596, z), 0.0045)
    k.box("back-panel", "unit", "cream", COAT, 0.046, 0.390, 0.335, 0.016, 0.228, 0.120)
    k.box("side-panel", "unit", "cream", COAT, 0.160, 0.390, 0.444, 0.118, 0.228, 0.016)
    k.box("partition", "unit", "shade", ZINC, 0.160, 0.390, 0.236, 0.096, 0.222, 0.012)
    k.box("side-strip", "unit", "cream", COAT, 0.250, 0.390, -0.284, 0.018, 0.228, 0.017)
    k.box("motor-post", "unit", "shade", ZINC, 0.098, 0.385, -0.030, 0.016, 0.215, 0.030)
    k.egg("fan-motor", "unit", "ink", ZINC, "x", [(0.106, 0.400, 0.040, 0.040), (0.116, 0.400, 0.052, 0.052), (0.180, 0.400, 0.052, 0.052), (0.194, 0.400, 0.040, 0.040)], cz=-0.030)
    sickles(k, 0.228, (72, 192, 312), [(0.040, -6, 0.020, 0.010), (0.054, -5, 0.031, 0.013), (0.072, -2, 0.041, 0.015), (0.094, 3, 0.049, 0.015), (0.118, 9, 0.054, 0.015), (0.140, 16, 0.053, 0.015), (0.157, 23, 0.045, 0.014), (0.169, 30, 0.031, 0.012), (0.176, 36, 0.013, 0.007)])
    k.bead("fan-hub", "fan", "sunflower", FAN, (0.238, 0.400, -0.030), (0.026, 0.062, 0.062))
    k.box("top-panel", "unit", "cream", COAT, 0.162, 0.628, 0.080, 0.134, 0.016, 0.380)
    for tag, z in (("1", -0.180), ("2", 0.080), ("3", 0.340)):
        k.bar("lid-rib-" + tag, "unit", "cream", COAT, (0.080, 0.638, z), (0.232, 0.638, z), 0.012)
    mask(k, "front-panel", 0.281, 0.015, 0.198, 0.398, 0.080, 0.238, 0.380, 10)
    hoop(k, "guard-rim", 0.300, 0.207, 0.008, 10)
    hoop(k, "guard-ring", 0.307, 0.126, 0.004, 10)
    spokes(k, (0, 60, 120, 180, 240, 300), (0.312, 0.016), (0.301, 0.205), 0.004)
    k.bead("guard-cap", "unit", "ink", WIRE, (0.311, 0.400, -0.030), (0.008, 0.021, 0.021))
    k.box("label-ghost", "unit", "shade", COAT, 0.297, 0.520, 0.325, 0.003, 0.050, 0.066)
    k.box("label-corner", "unit", "sunflower", COAT, 0.300, 0.482, 0.373, 0.003, 0.016, 0.022)
    k.bar("rust-run-corner", "unit", "cherry", COAT, (0.2935, 0.306, 0.396), (0.284, 0.200, 0.402), 0.007, 0.018)
    k.bar("rust-run-guard", "unit", "cherry", COAT, (0.2935, 0.262, 0.146), (0.286, 0.202, 0.142), 0.006, 0.015)
    k.box("side-cover", "unit", "shade", COVER, 0.165, 0.436, 0.470, 0.078, 0.120, 0.014)
    for tag, y, r in (("liquid", 0.200, 0.020), ("gas", 0.264, 0.024)):
        k.bar(tag + "-valve", "unit", "sunflower", BRASS, (0.190, y, 0.452), (0.190, y, 0.4685), r)
        k.bead(tag + "-flare-cap", "unit", "cherry", BRASS, (0.190, y, 0.490), (r * 0.7, r * 0.7, 0.010))
    for tag in ("near", "far"):
        bone = "bracket-" + tag
        k.own("arm-" + tag, bone, "cream", ARM, [(0.002, -0.021, 0.019, 0.022), (0.030, -0.021, 0.021, 0.024), (0.392, -0.021, 0.021, 0.024), (0.420, -0.021, 0.019, 0.022)], exponent=7)
        k.own_rope("strut-" + tag, bone, "cream", ARM, (0.036, -0.258, 0.0), (0.312, -0.044, 0.0), 0.013)
        k.own_rope("leg-" + tag, bone, "cream", ARM, (0.022, -0.052, 0.0), (0.022, -0.279, 0.0), 0.021)
        k.own_rope("leg-rust-" + tag, bone, "cherry", ARM, (0.022, -0.262, 0.0), (0.022, -0.278, 0.0), 0.0225)
        for part, v in (("upper", -0.090), ("lower", -0.196)):
            k.own_rope("anchor-%s-%s" % (tag, part), bone, "ink", ANCHOR, (0.034, v, 0.0), (0.074, v, 0.0), 0.007)
            k.own_bead("anchor-nut-%s-%s" % (tag, part), bone, "sky", ANCHOR, (0.052, v, 0.0), (0.010, 0.019, 0.019))
    return (
        text("The character: a long cream soap bar with one huge round eye far off-centre: three cherry banana blades on a sunflower hub behind a spider of black wires. A cocoa coil with black ribs wraps its right end, and there the ribs bow around a shiny sky-blue dent. Two cream wall brackets stand upside down beside it like folded deck chairs, legs up, all on a sunflower pallet.", "Der Charakter: ein langes cremefarbenes Seifenstück mit einem riesigen runden Auge weit außerhalb der Mitte: drei kirschrote Bananenflügel auf sonnengelber Nabe hinter einer Spinne aus schwarzen Drähten. Ein kakaobraunes Register mit schwarzen Rippen umfasst das rechte Ende, dort biegen sich die Rippen um eine blanke himmelblaue Delle. Zwei cremefarbene Wandkonsolen stehen kopfüber daneben wie zusammengeklappte Liegestühle, die Beine nach oben, alles auf einer sonnengelben Palette."),
        text("Overall size of unit and pallet is the real one. Sheet panels are 30 to 32 mm thick instead of 0.8 mm; guard wires 8 to 16 mm instead of 4 mm; blades up to 108 mm wide; bracket channels 42 to 48 mm with a round strut of 26 mm; valves 40 and 48 mm instead of 20 and 24 mm; feet and pan 32 and 42 mm high. Pen 0.10 (0.25 mm contour).", "Die Gesamtmaße von Gerät und Palette sind die echten. Bleche 30 bis 32 mm dick statt 0,8 mm; Gitterdrähte 8 bis 16 mm statt 4 mm; Flügel bis 108 mm breit; Konsolenprofile 42 bis 48 mm mit runder Strebe von 26 mm; Ventile 40 und 48 mm statt 20 und 24 mm; Füße und Wanne 32 und 42 mm hoch. Stift 0,10 (Kontur 0,25 mm)."),
        text("The casing is hollow: separate walls, lid, partition and coil around an empty fan chamber, the front panel is one band led around the round opening. One guard ring stands for three, six spokes for eight, five ribs for the fins. Traces of use: flattened fins at the side and the back, ghost of a peeled label with a sunflower scrap of it, two rust runs, rusted bracket tips, cut anchors with their nuts, capped valves, split bearer.", "Das Gehäuse ist hohl: einzelne Wände, Deckel, Trennwand und Register um eine leere Lüfterkammer, das Frontblech ist ein Band, das um die runde Öffnung geführt ist. Ein Gitterring steht für drei, sechs Speichen für acht, fünf Rippen für die Lamellen. Gebrauchsspuren: plattgedrückte Lamellen an der Seite und hinten, Schatten eines abgezogenen Etiketts mit einem sonnengelben Rest davon, zwei Rostläufer, verrostete Konsolenspitzen, abgetrennte Anker mit Muttern, verschlossene Ventile, gerissene Kufe."),
        text("Compressor, accumulator and control box in the closed chamber behind the partition, second motor rail, stem caps, bleach line, nails and grain of the pallet.", "Verdichter, Sammler und Elektrokasten in der geschlossenen Kammer hinter der Trennwand, zweiter Motorträger, Spindelkappen, Bleichlinie, Nägel und Maserung der Palette."),
    )


def toy(k):
    k.pen = 0.075
    for tag, z in (("near", -0.450), ("mid", 0.0), ("far", 0.450)):
        k.box("bearer-" + tag, "pallet", "shade", WOOD, 0.300, 0.033, z, 0.296, 0.033, 0.050)
    for j, x in enumerate((0.080, 0.300, 0.520)):
        k.box("deck-board-%d" % (j + 1), "pallet", "sunflower", WOOD, x, 0.080, 0.0, 0.080, 0.020, 0.500)
    for tag, z in (("near", -0.190), ("far", 0.350)):
        k.box("foot-" + tag, "unit", "sky", ZINC, 0.170, 0.118, z, 0.140, 0.018, 0.040)
    k.box("base-pan", "unit", "sky", ZINC, 0.163, 0.158, 0.080, 0.133, 0.028, 0.380)
    k.box("pan-shadow", "unit", "shade", ZINC, 0.160, 0.187, -0.030, 0.095, 0.005, 0.230)
    k.box("coil-back", "unit", "shade", FINS, 0.050, 0.392, -0.040, 0.020, 0.216, 0.258)
    k.box("coil-side", "unit", "shade", FINS, 0.143, 0.392, -0.281, 0.113, 0.216, 0.019)
    k.bead("dent-side", "unit", "sky", FINS, (0.140, 0.476, -0.301), (0.048, 0.066, 0.004))
    for tag, points in (
        ("1", [(0.074, 0.196), (0.074, 0.350), (0.070, 0.420), (0.066, 0.480), (0.074, 0.594)]),
        ("2", [(0.140, 0.196), (0.140, 0.390)]),
        ("3", [(0.206, 0.196), (0.206, 0.350), (0.210, 0.420), (0.214, 0.480), (0.206, 0.594)]),
    ):
        k.bend("fin-side-" + tag, "unit", "ink", FINS, [(x, y, -0.301, 0.006) for x, y in points])
    k.bead("dent-back", "unit", "sky", FINS, (0.029, 0.350, -0.120), (0.004, 0.072, 0.090))
    for tag, z in (("1", -0.250), ("3", 0.040), ("5", 0.140)):
        k.bar("fin-back-" + tag, "unit", "ink", FINS, (0.031, 0.196, z), (0.031, 0.590, z), 0.006)
    k.box("back-panel", "unit", "cream", COAT, 0.050, 0.392, 0.335, 0.020, 0.224, 0.120)
    k.box("side-panel", "unit", "cream", COAT, 0.160, 0.392, 0.440, 0.120, 0.224, 0.020)
    k.box("partition", "unit", "shade", ZINC, 0.160, 0.392, 0.236, 0.090, 0.216, 0.015)
    k.box("motor-post", "unit", "shade", ZINC, 0.098, 0.385, -0.030, 0.018, 0.210, 0.034)
    k.egg("fan-motor", "unit", "ink", ZINC, "x", [(0.106, 0.400, 0.040, 0.040), (0.118, 0.400, 0.052, 0.052), (0.178, 0.400, 0.052, 0.052), (0.190, 0.400, 0.040, 0.040)], cz=-0.030)
    sickles(k, 0.224, (72, 192, 312), [(0.040, -6, 0.024, 0.012), (0.062, -3, 0.041, 0.018), (0.092, 3, 0.055, 0.019), (0.124, 11, 0.060, 0.019), (0.150, 19, 0.052, 0.018), (0.166, 26, 0.036, 0.014), (0.174, 32, 0.015, 0.008)])
    k.bead("fan-hub", "fan", "sunflower", FAN, (0.234, 0.400, -0.030), (0.028, 0.068, 0.068))
    k.box("top-panel", "unit", "cream", COAT, 0.162, 0.627, 0.080, 0.134, 0.021, 0.380)
    for tag, z in (("1", -0.120), ("3", 0.280)):
        k.bar("lid-rib-" + tag, "unit", "cream", COAT, (0.085, 0.633, z), (0.225, 0.633, z), 0.017)
    mask(k, "front-panel", 0.277, 0.019, 0.196, 0.398, 0.080, 0.238, 0.380, 12)
    hoop(k, "guard-rim", 0.301, 0.206, 0.010, 12)
    spokes(k, (45, 135, 225, 315), (0.313, 0.012), (0.302, 0.203), 0.006)
    k.bead("guard-cap", "unit", "ink", WIRE, (0.312, 0.400, -0.030), (0.010, 0.022, 0.022))
    k.box("label-ghost", "unit", "shade", COAT, 0.297, 0.510, 0.325, 0.004, 0.056, 0.072)
    k.bar("rust-run-corner", "unit", "cherry", COAT, (0.290, 0.302, 0.382), (0.278, 0.214, 0.386), 0.014, 0.025)
    k.box("side-cover", "unit", "shade", COVER, 0.165, 0.440, 0.472, 0.080, 0.116, 0.016)
    for tag, y, r in (("liquid", 0.202, 0.024), ("gas", 0.268, 0.028)):
        k.bar(tag + "-valve", "unit", "sunflower", BRASS, (0.190, y, 0.458), (0.190, y, 0.499 - r * 0.92), r)
    for tag in ("near", "far"):
        bone = "bracket-" + tag
        k.own("arm-" + tag, bone, "cream", ARM, [(0.002, -0.023, 0.021, 0.025), (0.030, -0.023, 0.023, 0.028), (0.390, -0.023, 0.023, 0.028), (0.420, -0.023, 0.021, 0.025)], exponent=7)
        k.own_rope("strut-" + tag, bone, "cream", ARM, (0.040, -0.252, 0.0), (0.306, -0.046, 0.0), 0.017)
        k.own_rope("leg-" + tag, bone, "cream", ARM, (0.026, -0.056, 0.0), (0.026, -0.275, 0.0), 0.025)
        k.own_rope("leg-rust-" + tag, bone, "cherry", ARM, (0.026, -0.244, 0.0), (0.026, -0.273, 0.0), 0.0265)
        k.own_rope("anchor-" + tag, bone, "ink", ANCHOR, (0.050, -0.128, 0.0), (0.082, -0.128, 0.0), 0.011)
    return (
        text("The toy: the cream soap bar with its cherry propeller eye behind a black cross of wires, the cocoa coil end with one sky-blue dent, and two cream brackets standing on their heads with red toecaps.", "Das Spielzeug: das cremefarbene Seifenstück mit seinem kirschroten Propellerauge hinter einem schwarzen Drahtkreuz, das kakaobraune Registerende mit einer himmelblauen Delle und zwei cremefarbene Konsolen auf dem Kopf mit roten Schuhspitzen."),
        text("Panels 38 to 42 mm, guard wires 12 and 20 mm, blades up to 120 mm wide, hub 136 mm, pan 56 mm high, bracket channels 46 to 56 mm with a strut of 34 mm, valves 48 and 56 mm, deck boards 160 mm wide and 40 mm thick. Pen 0.075 (0.19 mm contour).", "Bleche 38 bis 42 mm, Gitterdrähte 12 und 20 mm, Flügel bis 120 mm breit, Nabe 136 mm, Wanne 56 mm hoch, Konsolenprofile 46 bis 56 mm mit einer Strebe von 34 mm, Ventile 48 und 56 mm, Deckbretter 160 mm breit und 40 mm dick. Stift 0,075 (Kontur 0,19 mm)."),
        text("Hollow casing as at 1:50. Three deck boards for five, three ribs for five, four spokes and the rim for the guard, one fat stub per valve, one anchor per bracket. Traces: both dents, label ghost, one rust run, rusted bracket tips, cut anchors.", "Hohles Gehäuse wie in 1:50. Drei Deckbretter für fünf, drei Rippen für fünf, vier Speichen und der Rand für das Gitter, ein dicker Stutzen je Ventil, ein Anker je Konsole. Spuren: beide Dellen, Etikettschatten, ein Rostläufer, verrostete Konsolenspitzen, abgetrennte Anker."),
        text("Corner strip, guard ring, flare caps, anchor nuts, label scrap, second rust run, split of the bearer, middle lid rib.", "Eckstreifen, Gitterring, Bördelkappen, Ankermuttern, Etikettrest, zweiter Rostläufer, Riss der Kufe, mittlere Deckelsicke."),
    )


def pictogram(k):
    k.pen = 0.05
    for tag, z in (("near", -0.440), ("mid", 0.0), ("far", 0.440)):
        k.box("bearer-" + tag, "pallet", "shade", WOOD, 0.300, 0.028, z, 0.294, 0.028, 0.060)
    k.box("deck", "pallet", "sunflower", WOOD, 0.300, 0.075, 0.0, 0.300, 0.025, 0.500)
    k.box("base-pan", "unit", "sky", ZINC, 0.163, 0.138, 0.080, 0.133, 0.038, 0.380)
    k.box("pan-shadow", "unit", "shade", ZINC, 0.158, 0.177, -0.030, 0.085, 0.006, 0.226)
    k.box("coil-back", "unit", "shade", FINS, 0.055, 0.390, -0.040, 0.025, 0.220, 0.256)
    k.box("coil-side", "unit", "shade", FINS, 0.137, 0.390, -0.276, 0.107, 0.220, 0.024)
    k.bead("dent-side", "unit", "sky", FINS, (0.134, 0.482, -0.300), (0.056, 0.072, 0.006))
    k.box("back-panel", "unit", "cream", COAT, 0.055, 0.390, 0.335, 0.025, 0.224, 0.120)
    k.box("side-panel", "unit", "cream", COAT, 0.155, 0.390, 0.435, 0.115, 0.224, 0.025)
    sickles(k, 0.196, (72, 192, 312), [(0.040, -4, 0.030, 0.016), (0.072, 0, 0.053, 0.024), (0.110, 6, 0.066, 0.026), (0.144, 14, 0.062, 0.022), (0.166, 22, 0.042, 0.016), (0.176, 28, 0.018, 0.009)])
    k.bead("fan-hub", "fan", "sunflower", FAN, (0.210, 0.400, -0.030), (0.032, 0.070, 0.070))
    k.box("top-panel", "unit", "cream", COAT, 0.162, 0.623, 0.080, 0.134, 0.027, 0.380)
    mask(k, "front-panel", 0.270, 0.026, 0.194, 0.396, 0.080, 0.236, 0.380, 12)
    hoop(k, "guard-rim", 0.299, 0.204, 0.012, 12)
    spokes(k, (45, 135, 225, 315), (0.307, 0.012), (0.300, 0.200), 0.006)
    k.box("label-ghost", "unit", "shade", COAT, 0.297, 0.500, 0.325, 0.005, 0.064, 0.076)
    k.bead("rust-run-corner", "unit", "cherry", COAT, (0.297, 0.258, 0.330), (0.006, 0.066, 0.042))
    k.bar("valve-block", "unit", "sunflower", BRASS, (0.190, 0.210, 0.462), (0.190, 0.264, 0.462), 0.036)
    for tag in ("near", "far"):
        bone = "bracket-" + tag
        k.own("arm-" + tag, bone, "cream", ARM, [(0.002, -0.027, 0.025, 0.028), (0.034, -0.027, 0.027, 0.032), (0.386, -0.027, 0.027, 0.032), (0.420, -0.027, 0.025, 0.028)], exponent=7)
        k.own_rope("strut-" + tag, bone, "cream", ARM, (0.044, -0.240, 0.0), (0.296, -0.050, 0.0), 0.021)
        k.own_rope("leg-" + tag, bone, "cream", ARM, (0.032, -0.060, 0.0), (0.032, -0.269, 0.0), 0.031)
        k.own_rope("leg-rust-" + tag, bone, "cherry", ARM, (0.032, -0.226, 0.0), (0.032, -0.267, 0.0), 0.033)
    return (
        text("The pictogram: a cream box with one big cherry propeller eye behind a black cross, a cocoa coil end with a blue dent, two red-tipped brackets standing on their heads, a yellow pallet.", "Das Piktogramm: eine cremefarbene Kiste mit einem großen kirschroten Propellerauge hinter schwarzem Kreuz, ein kakaobraunes Registerende mit blauer Delle, zwei Konsolen mit roten Spitzen auf dem Kopf, eine gelbe Palette."),
        text("Walls 48 to 54 mm, blades up to 132 mm wide, hub 140 mm, guard wires 12 and 24 mm, plinth 76 mm high, bracket profiles 54 to 64 mm with a strut of 42 mm, valves one bean of 72 mm. Pen 0.05 (0.125 mm contour).", "Wände 48 bis 54 mm, Flügel bis 132 mm breit, Nabe 140 mm, Gitterdrähte 12 und 24 mm, Sockel 76 mm hoch, Konsolenprofile 54 bis 64 mm mit einer Strebe von 42 mm, Ventile eine Bohne von 72 mm. Stift 0,05 (Kontur 0,125 mm)."),
        text("The casing stays hollow. The deck is one slab, feet and pan are one plinth, both valves one bean. Traces: the side dent, label ghost, one rust bean, rusted bracket tips.", "Das Gehäuse bleibt hohl. Das Deck ist eine Platte, Füße und Wanne sind ein Sockel, beide Ventile eine Bohne. Spuren: die seitliche Delle, Etikettschatten, eine Rostbohne, verrostete Konsolenspitzen."),
        text("Ribs of the coil, back dent, partition, motor, lid ribs, guard cap, side cover, anchors.", "Rippen des Registers, hintere Delle, Trennwand, Motor, Deckelsicken, Gitterkappe, Klemmenabdeckung, Anker."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("deck", "pallet", "sunflower", WOOD, 0.300, 0.050, 0.0, 0.300, 0.050, 0.500)
    k.box("base-pan", "unit", "sky", ZINC, 0.163, 0.148, 0.080, 0.133, 0.048, 0.380)
    k.box("coil-side", "unit", "shade", FINS, 0.114, 0.390, -0.045, 0.084, 0.205, 0.253)
    k.box("back-panel", "unit", "cream", COAT, 0.114, 0.390, 0.332, 0.084, 0.205, 0.124)
    k.box("front-panel", "unit", "cream", COAT, 0.244, 0.415, 0.080, 0.050, 0.225, 0.380)
    k.box("top-panel", "unit", "cream", COAT, 0.162, 0.610, 0.080, 0.132, 0.040, 0.380)
    k.bead("fan-well", "unit", "ink", WIRE, (0.290, 0.400, -0.030), (0.012, 0.196, 0.196))
    k.bead("fan-disc", "fan", "cherry", FAN, (0.300, 0.400, -0.030), (0.016, 0.158, 0.158))
    k.bead("fan-hub", "fan", "sunflower", FAN, (0.314, 0.400, -0.030), (0.014, 0.070, 0.070))
    k.bead("rust-run-corner", "unit", "cherry", COAT, (0.294, 0.300, 0.325), (0.008, 0.080, 0.060))
    k.box("label-ghost", "unit", "shade", COAT, 0.295, 0.530, 0.320, 0.006, 0.058, 0.072)
    for tag in ("near", "far"):
        bone = "bracket-" + tag
        k.own("arm-" + tag, bone, "cream", ARM, [(0.002, -0.042, 0.038, 0.040), (0.050, -0.042, 0.042, 0.046), (0.370, -0.042, 0.042, 0.046), (0.420, -0.042, 0.038, 0.040)], exponent=7)
        k.own_rope("leg-" + tag, bone, "cherry", ARM, (0.046, -0.080, 0.0), (0.046, -0.255, 0.0), 0.045)
    return (
        text("The confetti: a cream block with one cherry eye, a cocoa end and two small brackets with red legs in the air on a yellow slab.", "Das Konfetti: ein cremefarbener Block mit einem kirschroten Auge, einem kakaobraunen Ende und zwei kleinen Konsolen mit roten Beinen in der Luft auf einer gelben Platte."),
        text("Fan eye 392 mm over its black ring, hub 140 mm, plinth 96 mm high, bracket profiles 84 to 92 mm, label ghost 144 x 116 mm, rust 120 x 160 mm. Pen 0.04 (0.1 mm contour), the thinnest that prints.", "Lüfterauge 392 mm über dem schwarzen Ring, Nabe 140 mm, Sockel 96 mm hoch, Konsolenprofile 84 bis 92 mm, Etikettschatten 144 x 116 mm, Rost 120 x 160 mm. Stift 0,04 (Kontur 0,1 mm), der dünnste, der druckt."),
        text("Pallet one slab, casing four closed blocks, guard one black ring, blades one cherry disc, each bracket an arm and a rusted leg on its own bone.", "Palette eine Platte, Gehäuse vier geschlossene Blöcke, Gitter ein schwarzer Ring, Flügel eine kirschrote Scheibe, jede Konsole ein Arm und ein verrostetes Bein am eigenen Knochen."),
        text("Bearers, wires, struts, dents, valves and every smaller part.", "Kufen, Drähte, Streben, Dellen, Ventile und alle kleineren Teile."),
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
