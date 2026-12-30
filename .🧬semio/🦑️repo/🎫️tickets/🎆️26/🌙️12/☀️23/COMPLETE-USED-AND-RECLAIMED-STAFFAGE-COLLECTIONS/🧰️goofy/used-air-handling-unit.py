"""🌬️ Goofy used modular air handling unit: every number placed by hand (rest-pose metres: ahead with the air, up, left; the operating side with doors, gauge and isolator looks to −z, the hand stacker stands behind at +z).

Usage: python3 used-air-handling-unit.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-air-handling-unit.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/used-air-handling-unit"
COAT, GALV, PLATE, GHOST, ALU, AMIDE, MEDIA, PAINT, MOTOR, FABRIC, SOFT, STEEL, RUBBER, FOAM, CABLE = "coated-steel", "galvanised-steel", "galvanised-plate", "label-ghost", "aluminium", "polyamide", "filter-media", "painted-steel", "motor-casing", "connector-fabric", "softwood", "stacker-steel", "rubber", "sealing-foam", "cable-sheath"
F, N, FD, ND, ST, FK = "filter-section", "fan-section", "filter-door", "fan-door", "stacker", "stacker-forks"


def cage(k, pre, bone, x0, x1, t):
    """🖼️ The twelve blue frame bars of one section between x0 and x1, each t thick, flush with the casing faces."""
    h = t / 2
    for tag, x in (("a", x0 + h), ("b", x1 - h)):
        for side, z in (("r", h - 0.5), ("l", 0.5 - h)):
            k.box("%s-post-%s%s" % (pre, tag, side), bone, "sky", ALU, x, 0.70, z, h, 0.50, h)
        for lev, y in (("lo", 0.20 + h), ("hi", 1.20 - h)):
            k.box("%s-end-rail-%s-%s" % (pre, tag, lev), bone, "sky", ALU, x, y, 0.0, h, h, 0.51 - t)
    for side, z in (("r", h - 0.5), ("l", 0.5 - h)):
        for lev, y in (("lo", 0.20 + h), ("hi", 1.20 - h)):
            k.box("%s-rail-%s-%s" % (pre, side, lev), bone, "sky", ALU, (x0 + x1) / 2, y, z, (x1 - x0) / 2 - t + 0.01, h, h)


def knobs(k, pre, bone, x0, x1, d, r):
    """⚫ The eight swollen black corner pieces of one section, centred d inside the casing corner."""
    for i, (x, y, z) in enumerate((x, y, z) for x in (x0 + d, x1 - d) for y in (0.20 + d, 1.20 - d) for z in (d - 0.5, 0.5 - d)):
        k.bead("%s-corner-%d" % (pre, i), bone, "ink", AMIDE, (x, y, z), (r, r, r), near=dict(e=0.07, f=0.07, p=0.07))


def rag(k, id, bone, along, cz, inner, rows, r):
    """✂️ One side of a sawn fabric stub: rows of (place along the side, ragged outer edge ahead) from the flange face `inner`."""
    k.egg(id, bone, "shade", FABRIC, along, [(a, (inner + o) / 2, abs(inner - o) / 2, r) for a, o in rows], cz=cz)


def mark(k, id, bone, sw, mat, rows, z):
    """🩹 A flat tapering mark on a face of the operating side: rows of (ahead, centre height, half height)."""
    k.egg(id, bone, sw, mat, "x", [(x, y, r, 0.004) for x, y, r in rows], cz=z)


def character(k):
    for i, x in enumerate((0.23, 0.83, 1.48, 2.58)):
        k.box("bearer-%d" % i, "bearers", "sunflower", SOFT, x, 0.05, 0.0, 0.05, 0.05, 0.60)
    k.box("f-base", F, "shade", GALV, 0.53, 0.15, 0.0, 0.45, 0.05, 0.50)
    cage(k, "f", F, 0.08, 0.98, 0.07)
    knobs(k, "f", F, 0.08, 0.98, 0.048, 0.050)
    k.box("f-mullion-r", F, "sky", ALU, 0.705, 0.70, -0.465, 0.035, 0.44, 0.035)
    k.box("f-mullion-l", F, "sky", ALU, 0.705, 0.70, 0.465, 0.035, 0.44, 0.035)
    k.box("f-mullion-top", F, "sky", ALU, 0.705, 1.165, 0.0, 0.035, 0.035, 0.44)
    k.box("f-top", F, "cream", COAT, 0.53, 1.158, 0.0, 0.385, 0.028, 0.435)
    k.box("f-floor", F, "cream", GALV, 0.53, 0.242, 0.0, 0.385, 0.028, 0.435)
    k.box("f-back", F, "cream", COAT, 0.53, 0.70, 0.458, 0.385, 0.435, 0.028)
    k.box("f-panel", F, "cream", COAT, 0.825, 0.70, -0.458, 0.090, 0.435, 0.028)
    k.box("f-end-top", F, "cream", COAT, 0.122, 1.090, 0.0, 0.028, 0.045, 0.435)
    k.box("f-end-bottom", F, "cream", COAT, 0.122, 0.310, 0.0, 0.028, 0.045, 0.435)
    k.box("f-end-r", F, "cream", COAT, 0.122, 0.70, -0.392, 0.028, 0.36, 0.045)
    k.box("f-end-l", F, "cream", COAT, 0.122, 0.70, 0.392, 0.028, 0.36, 0.045)
    k.box("f-wall", F, "sky", GALV, 0.215, 0.70, 0.0, 0.015, 0.44, 0.44)
    for i, (y, ry, z, rz) in enumerate(((0.550, 0.260, -0.150, 0.260), (1.000, 0.110, -0.150, 0.260), (0.550, 0.260, 0.300, 0.110), (1.000, 0.110, 0.300, 0.110))):
        k.box("f-mouth-%d" % i, F, "shade", MEDIA, 0.196, y, z, 0.004, ry, rz)
    for i, (y, ry, z, rz) in enumerate(((0.550, 0.275, -0.150, 0.275), (1.000, 0.125, -0.150, 0.275), (0.550, 0.275, 0.300, 0.125), (1.000, 0.125, 0.300, 0.125))):
        k.egg("f-bag-%d" % i, F, "shade", MEDIA, "x", [(0.232, y, ry, rz), (0.40, y, ry * 1.03, rz * 1.03), (0.60, y - 0.012, ry * 0.86, rz * 0.88), (0.73, y - 0.03, ry * 0.45, rz * 0.55)], exponent=4, cz=z)
    k.box("f-gauge", F, "ink", AMIDE, 0.825, 0.93, -0.512, 0.052, 0.088, 0.026)
    k.bead("f-gauge-dial", F, "cream", AMIDE, (0.825, 0.955, -0.540), (0.034, 0.034, 0.004))
    rag(k, "f-stub-r", F, "y", -0.35, 0.085, [(0.33, 0.045), (0.42, 0.012), (0.52, 0.030), (0.63, 0.000), (0.74, 0.022), (0.85, 0.004), (0.96, 0.034), (1.07, 0.050)], 0.035)
    rag(k, "f-stub-l", F, "y", 0.35, 0.085, [(0.33, 0.050), (0.45, 0.020), (0.58, 0.004), (0.70, 0.030), (0.83, 0.000), (0.95, 0.026), (1.07, 0.048)], 0.035)
    rag(k, "f-stub-top", F, "z", 1.05, 0.085, [(-0.37, 0.050), (-0.24, 0.016), (-0.10, 0.034), (0.04, 0.002), (0.18, 0.028), (0.30, 0.010), (0.37, 0.048)], 0.035)
    rag(k, "f-stub-bottom", F, "z", 0.35, 0.085, [(-0.37, 0.048), (-0.22, 0.024), (-0.06, 0.004), (0.10, 0.032), (0.24, 0.012), (0.37, 0.050)], 0.035)
    k.bead("f-gasket-0", F, "ink", FOAM, (0.981, 0.62, -0.465), (0.004, 0.13, 0.022))
    k.bead("f-gasket-1", F, "ink", FOAM, (0.981, 1.165, 0.14), (0.004, 0.022, 0.15))
    k.box("f-door", FD, "cream", COAT, 0.41, 0.70, -0.478, 0.27, 0.44, 0.030)
    k.bar("f-handle-0", FD, "ink", AMIDE, (0.195, 0.43, -0.534), (0.195, 0.57, -0.534), 0.024, 0.020)
    k.bar("f-handle-1", FD, "ink", AMIDE, (0.195, 0.80, -0.534), (0.195, 0.94, -0.534), 0.024, 0.020)
    k.bead("f-hinge-0", FD, "ink", AMIDE, (0.652, 0.38, -0.512), (0.024, 0.045, 0.012))
    k.bead("f-hinge-1", FD, "ink", AMIDE, (0.652, 1.03, -0.512), (0.024, 0.045, 0.012))
    k.box("n-base", N, "shade", GALV, 2.03, 0.15, 0.0, 0.75, 0.05, 0.50)
    mark(k, "n-scratch-0", N, "cream", GALV, [(1.74, 0.166, 0.006), (1.79, 0.160, 0.018), (1.85, 0.150, 0.020), (1.90, 0.142, 0.007)], -0.502)
    mark(k, "n-scratch-1", N, "cream", GALV, [(2.19, 0.138, 0.006), (2.24, 0.146, 0.019), (2.29, 0.156, 0.017), (2.33, 0.164, 0.006)], -0.502)
    cage(k, "n", N, 1.28, 2.78, 0.07)
    knobs(k, "n", N, 1.28, 2.78, 0.048, 0.050)
    for i, x in enumerate((1.665, 2.405)):
        k.box("n-mullion-r-%d" % i, N, "sky", ALU, x, 0.70, -0.465, 0.035, 0.44, 0.035)
        k.box("n-mullion-l-%d" % i, N, "sky", ALU, x, 0.70, 0.465, 0.035, 0.44, 0.035)
        k.box("n-mullion-top-%d" % i, N, "sky", ALU, x, 1.165, 0.0, 0.035, 0.035, 0.44)
    k.box("n-top", N, "cream", COAT, 2.03, 1.158, 0.0, 0.685, 0.028, 0.435)
    k.box("n-floor", N, "cream", GALV, 2.03, 0.242, 0.0, 0.685, 0.028, 0.435)
    k.box("n-back", N, "cream", COAT, 2.03, 0.70, 0.458, 0.685, 0.435, 0.028)
    k.box("n-panel-0", N, "cream", COAT, 1.490, 0.70, -0.458, 0.145, 0.435, 0.028)
    k.box("n-panel-1", N, "cream", COAT, 2.575, 0.70, -0.458, 0.140, 0.435, 0.028)
    mark(k, "n-dent", N, "shade", COAT, [(1.370, 0.612, 0.008), (1.420, 0.622, 0.028), (1.500, 0.626, 0.034), (1.570, 0.617, 0.026), (1.615, 0.611, 0.008)], -0.489)
    k.box("n-end-top", N, "cream", COAT, 2.738, 1.040, 0.0, 0.028, 0.095, 0.435)
    k.box("n-end-bottom", N, "cream", COAT, 2.738, 0.360, 0.0, 0.028, 0.095, 0.435)
    k.box("n-end-r", N, "cream", COAT, 2.738, 0.70, -0.392, 0.028, 0.26, 0.045)
    k.box("n-end-l", N, "cream", COAT, 2.738, 0.70, 0.392, 0.028, 0.26, 0.045)
    k.box("n-bulkhead", N, "sky", PLATE, 1.656, 0.70, 0.0, 0.012, 0.44, 0.44)
    k.bead("n-cone-mouth", N, "ink", GALV, (1.641, 0.70, 0.0), (0.004, 0.19, 0.19))
    k.egg("n-cone", N, "cream", GALV, "x", [(1.668, 0.70, 0.25, 0.25), (1.70, 0.70, 0.21, 0.21), (1.74, 0.70, 0.185, 0.185), (1.78, 0.70, 0.17, 0.17)])
    k.egg("n-impeller", N, "cherry", PAINT, "x", [(1.782, 0.70, 0.21, 0.21), (1.805, 0.70, 0.255, 0.255), (1.925, 0.70, 0.255, 0.255), (1.955, 0.70, 0.22, 0.22)])
    k.egg("n-motor", N, "grass", MOTOR, "x", [(1.957, 0.70, 0.085, 0.085), (1.99, 0.70, 0.12, 0.12), (2.27, 0.70, 0.12, 0.12), (2.32, 0.70, 0.128, 0.128), (2.36, 0.70, 0.10, 0.10)])
    k.box("n-terminal-box", N, "cream", MOTOR, 2.135, 0.842, 0.0, 0.062, 0.040, 0.062)
    k.box("n-pedestal", N, "shade", PAINT, 2.14, 0.452, 0.0, 0.17, 0.135, 0.13)
    k.bar("n-skid-r", N, "ink", PAINT, (1.96, 0.298, -0.125), (2.32, 0.298, -0.125), 0.028)
    k.bar("n-skid-l", N, "ink", PAINT, (1.96, 0.298, 0.125), (2.32, 0.298, 0.125), 0.028)
    k.box("n-ghost", N, "shade", GHOST, 2.510, 0.862, -0.489, 0.058, 0.044, 0.004)
    k.bead("n-rivet-0", N, "ink", GHOST, (2.468, 0.862, -0.494), (0.011, 0.011, 0.003))
    k.bead("n-rivet-1", N, "ink", GHOST, (2.552, 0.862, -0.494), (0.011, 0.011, 0.003))
    k.box("n-isolator", N, "sunflower", AMIDE, 2.660, 0.910, -0.530, 0.052, 0.075, 0.040)
    k.bead("n-isolator-knob", N, "cherry", AMIDE, (2.660, 0.915, -0.578), (0.034, 0.034, 0.020))
    k.bar("n-cable", N, "ink", CABLE, (2.660, 0.835, -0.535), (2.672, 0.705, -0.546), 0.016, 0.012)
    rag(k, "n-stub-r", N, "y", -0.35, 2.775, [(0.43, 2.815), (0.50, 2.846), (0.58, 2.828), (0.66, 2.860), (0.75, 2.838), (0.84, 2.857), (0.91, 2.826), (0.97, 2.812)], 0.035)
    rag(k, "n-stub-l", N, "y", 0.35, 2.775, [(0.43, 2.812), (0.52, 2.840), (0.62, 2.858), (0.72, 2.830), (0.82, 2.860), (0.90, 2.834), (0.97, 2.814)], 0.035)
    rag(k, "n-stub-top", N, "z", 0.95, 2.775, [(-0.37, 2.812), (-0.25, 2.846), (-0.11, 2.826), (0.03, 2.859), (0.17, 2.832), (0.29, 2.850), (0.37, 2.814)], 0.035)
    rag(k, "n-stub-bottom", N, "z", 0.45, 2.775, [(-0.37, 2.814), (-0.21, 2.838), (-0.05, 2.858), (0.11, 2.828), (0.25, 2.848), (0.37, 2.812)], 0.035)
    k.box("n-door", ND, "cream", COAT, 2.04, 0.70, -0.478, 0.34, 0.44, 0.030)
    k.bar("n-handle-0", ND, "ink", AMIDE, (1.755, 0.43, -0.534), (1.755, 0.57, -0.534), 0.024, 0.020)
    k.bar("n-handle-1", ND, "ink", AMIDE, (1.755, 0.80, -0.534), (1.755, 0.94, -0.534), 0.024, 0.020)
    k.bead("n-hinge-0", ND, "ink", AMIDE, (2.352, 0.38, -0.512), (0.024, 0.045, 0.012))
    k.bead("n-hinge-1", ND, "ink", AMIDE, (2.352, 1.03, -0.512), (0.024, 0.045, 0.012))
    for tag, x in (("a", 1.65), ("b", 2.41)):
        k.box("s-leg-" + tag, ST, "shade", STEEL, x, 0.050, 0.21, 0.045, 0.035, 0.57)
        k.bead("s-roller-" + tag, ST, "ink", AMIDE, (x, 0.040, -0.410), (0.040, 0.040, 0.050))
    k.box("s-crossbeam", ST, "shade", STEEL, 2.03, 0.070, 0.74, 0.34, 0.040, 0.040)
    k.box("s-post-a", ST, "shade", STEEL, 1.775, 0.63, 0.74, 0.030, 0.52, 0.040)
    k.box("s-post-b", ST, "shade", STEEL, 2.285, 0.63, 0.74, 0.030, 0.52, 0.040)
    k.box("s-top-bar", ST, "shade", STEEL, 2.03, 1.120, 0.74, 0.285, 0.030, 0.035)
    k.bar("s-cylinder", ST, "sky", STEEL, (2.03, 0.14, 0.74), (2.03, 0.57, 0.74), 0.040)
    k.box("s-pump", ST, "shade", STEEL, 2.03, 0.186, 0.835, 0.080, 0.075, 0.055)
    k.bead("s-castor-a", ST, "ink", AMIDE, (1.78, 0.050, 0.860), (0.045, 0.050, 0.045))
    k.bead("s-castor-b", ST, "ink", AMIDE, (2.28, 0.050, 0.860), (0.045, 0.050, 0.045))
    k.box("s-castor-plate-a", ST, "shade", STEEL, 1.78, 0.096, 0.8175, 0.040, 0.014, 0.0475)
    k.box("s-castor-plate-b", ST, "shade", STEEL, 2.28, 0.096, 0.8175, 0.040, 0.014, 0.0475)
    k.bar("s-drawbar", ST, "shade", STEEL, (2.03, 0.27, 0.835), (2.03, 1.05, 0.835), 0.025)
    k.bar("s-grip", ST, "ink", RUBBER, (1.89, 1.072, 0.835), (2.17, 1.072, 0.835), 0.026)
    for tag, x in (("a", 1.81), ("b", 2.25)):
        k.box("s-fork-" + tag, FK, "ink", STEEL, x, 0.076, 0.065, 0.060, 0.024, 0.585)
        k.box("s-shank-" + tag, FK, "ink", STEEL, x, 0.375, 0.635, 0.060, 0.275, 0.022)
    k.box("s-carriage-0", FK, "shade", STEEL, 2.03, 0.190, 0.675, 0.28, 0.035, 0.030)
    k.box("s-carriage-1", FK, "shade", STEEL, 2.03, 0.600, 0.675, 0.28, 0.035, 0.030)
    k.bar("s-rod", FK, "cream", GALV, (2.03, 0.24, 0.74), (2.03, 0.63, 0.74), 0.022)
    return (
        text("The character: two cream boxes of unequal length in a fat blue frame with swollen black corner knobs, on cocoa plinths and four yellow timbers, a gap between them; each wears one proud door with two black levers, the short one a black gauge with a cream dial, the long one a yellow isolator with a red knob and a chopped cable; ragged cocoa fabric collars hang at both ends, behind stands the quiet cocoa stacker with black forks under the long box.", "Die Figur: zwei cremeweisse Kisten ungleicher Länge in einem dicken blauen Rahmen mit geschwollenen schwarzen Eckknöpfen, auf kakaobraunen Sockeln und vier gelben Kanthölzern, dazwischen eine Lücke; jede trägt eine vorstehende Tür mit zwei schwarzen Hebeln, die kurze ein schwarzes Manometer mit cremeweissem Zifferblatt, die lange einen gelben Reparaturschalter mit rotem Knauf und gekapptem Kabel; an beiden Enden hängen ausgefranste kakaobraune Stoffkragen, dahinter steht der stille kakaobraune Hochhubwagen mit schwarzen Gabeln unter der langen Kiste."),
        text("Frame bars 70 mm instead of 50 mm, corner knobs balls of 100 mm, doors 60 mm thick and 8 mm proud of the frame, panels 14 mm recessed, handles 48 mm thick, gauge 104 × 176 mm, isolator 104 × 150 mm with a 68 mm knob, cable 32 mm, collars 85 mm long and 70 mm fat (flange and fabric are one part), motor 240 mm instead of 190 mm, impeller 510 mm, stacker legs 90 × 70 mm, castors 100 mm under cocoa plates of 80 × 95 mm that tie them to the crossbeam, grip 52 mm. Outer box as the realistic one.", "Rahmenstäbe 70 mm statt 50 mm, Eckknöpfe als Kugeln von 100 mm, Türen 60 mm dick und 8 mm vor dem Rahmen, Paneele 14 mm zurückgesetzt, Griffe 48 mm dick, Manometer 104 × 176 mm, Reparaturschalter 104 × 150 mm mit 68-mm-Knauf, Kabel 32 mm, Kragen 85 mm lang und 70 mm dick (Flansch und Stoff sind ein Teil), Motor 240 mm statt 190 mm, Laufrad 510 mm, Hubwagenbeine 90 × 70 mm, Lenkrollen 100 mm unter kakaobraunen Platten von 80 × 95 mm, die sie an den Querträger binden, Griff 52 mm. Hüllkasten wie beim realistischen."),
        text("Both casings are really hollow: twelve frame bars, recessed panels as separate walls, open joint faces and end walls of four strips around the openings; behind the filter door four cocoa bag pillows on a blue filter wall with their four cocoa mouths towards the intake, behind the fan door the blue bulkhead with black cone mouth and cream cone, the red impeller, the green motor with cream terminal box on a cocoa pedestal on black skids. Traces of use: the cocoa dent across the panel left of the fan door, the ragged collars, the chopped cable, the cocoa type-plate ghost with two rivet holes, two cream fork scratches on the fan plinth, two black gasket remnants on the joint face.", "Beide Gehäuse sind wirklich hohl: zwölf Rahmenstäbe, zurückgesetzte Paneele als einzelne Wände, offene Stossflächen und Stirnwände aus vier Streifen um die Öffnungen; hinter der Filtertür vier kakaobraune Taschenkissen an einer blauen Filterwand mit ihren vier kakaobraunen Mündern zum Einlass, hinter der Ventilatortür die blaue Trennwand mit schwarzem Düsenmund und cremeweisser Düse, das rote Laufrad, der grüne Motor mit cremeweissem Klemmenkasten auf kakaobraunem Sockel auf schwarzen Kufen. Gebrauchsspuren: die kakaobraune Delle quer über das Paneel links der Ventilatortür, die ausgefransten Kragen, das gekappte Kabel, der kakaobraune Typenschildschatten mit zwei Nietlöchern, zwei cremeweisse Gabelkratzer am Ventilatorsockel, zwei schwarze Dichtungsreste auf der Stossfläche."),
        text("Flange frames as parts of their own, hinge halves at the posts, rubber mounts, motor feet and fins, impeller blades, mast profile, castor yokes, roller cheeks, rod head, mineral wool, bag pleats.", "Flanschrahmen als eigene Teile, Bandhälften an den Pfosten, Gummipuffer, Motorfüsse und Rippen, Laufradschaufeln, Mastprofil, Rollengabeln, Rollenwangen, Stangenkopf, Mineralwolle, Taschenfalten."),
    )


def toy(k):
    k.pen = 0.14
    for i, x in enumerate((0.23, 0.83, 1.48, 2.58)):
        k.box("bearer-%d" % i, "bearers", "sunflower", SOFT, x, 0.05, 0.0, 0.055, 0.05, 0.60)
    k.box("f-base", F, "shade", GALV, 0.53, 0.15, 0.0, 0.45, 0.05, 0.50)
    cage(k, "f", F, 0.08, 0.98, 0.09)
    knobs(k, "f", F, 0.08, 0.98, 0.058, 0.060)
    k.box("f-mullion-r", F, "sky", ALU, 0.705, 0.70, -0.455, 0.045, 0.42, 0.045)
    k.box("f-mullion-top", F, "sky", ALU, 0.705, 1.155, 0.0, 0.045, 0.045, 0.42)
    k.box("f-top", F, "cream", COAT, 0.53, 1.146, 0.0, 0.365, 0.036, 0.415)
    k.box("f-floor", F, "cream", GALV, 0.53, 0.254, 0.0, 0.365, 0.036, 0.415)
    k.box("f-back", F, "cream", COAT, 0.53, 0.70, 0.446, 0.365, 0.415, 0.036)
    k.box("f-panel", F, "cream", COAT, 0.820, 0.70, -0.446, 0.075, 0.415, 0.036)
    k.box("f-end-top", F, "cream", COAT, 0.134, 1.070, 0.0, 0.036, 0.045, 0.415)
    k.box("f-end-bottom", F, "cream", COAT, 0.134, 0.330, 0.0, 0.036, 0.045, 0.415)
    k.box("f-end-r", F, "cream", COAT, 0.134, 0.70, -0.370, 0.036, 0.34, 0.045)
    k.box("f-end-l", F, "cream", COAT, 0.134, 0.70, 0.370, 0.036, 0.34, 0.045)
    k.box("f-wall", F, "sky", GALV, 0.230, 0.70, 0.0, 0.018, 0.41, 0.41)
    k.box("f-mouth-0", F, "shade", MEDIA, 0.207, 0.70, -0.135, 0.005, 0.365, 0.240)
    k.box("f-mouth-2", F, "shade", MEDIA, 0.207, 0.70, 0.285, 0.005, 0.365, 0.100)
    k.egg("f-bag-0", F, "shade", MEDIA, "x", [(0.250, 0.70, 0.385, 0.255), (0.42, 0.70, 0.395, 0.265), (0.62, 0.685, 0.33, 0.225), (0.74, 0.66, 0.17, 0.14)], exponent=4, cz=-0.135)
    k.egg("f-bag-2", F, "shade", MEDIA, "x", [(0.250, 0.70, 0.385, 0.115), (0.42, 0.70, 0.395, 0.120), (0.62, 0.685, 0.33, 0.105), (0.74, 0.66, 0.17, 0.075)], exponent=4, cz=0.285)
    k.box("f-gauge", F, "ink", AMIDE, 0.820, 0.93, -0.512, 0.055, 0.092, 0.032)
    rag(k, "f-stub-r", F, "y", -0.34, 0.090, [(0.34, 0.050), (0.46, 0.010), (0.60, 0.036), (0.74, 0.000), (0.88, 0.030), (0.98, 0.006), (1.06, 0.052)], 0.042)
    rag(k, "f-stub-l", F, "y", 0.34, 0.090, [(0.34, 0.052), (0.50, 0.018), (0.66, 0.002), (0.84, 0.034), (0.96, 0.008), (1.06, 0.050)], 0.042)
    rag(k, "f-stub-top", F, "z", 1.04, 0.090, [(-0.36, 0.052), (-0.20, 0.014), (-0.02, 0.036), (0.16, 0.002), (0.36, 0.050)], 0.042)
    rag(k, "f-stub-bottom", F, "z", 0.36, 0.090, [(-0.36, 0.050), (-0.16, 0.022), (0.04, 0.004), (0.22, 0.034), (0.36, 0.052)], 0.042)
    k.box("f-door", FD, "cream", COAT, 0.415, 0.70, -0.474, 0.255, 0.42, 0.036)
    k.bar("f-handle-0", FD, "ink", AMIDE, (0.215, 0.42, -0.540), (0.215, 0.56, -0.540), 0.030, 0.026)
    k.bar("f-handle-1", FD, "ink", AMIDE, (0.215, 0.82, -0.540), (0.215, 0.96, -0.540), 0.030, 0.026)
    k.box("n-base", N, "shade", GALV, 2.03, 0.15, 0.0, 0.75, 0.05, 0.50)
    mark(k, "n-scratch-1", N, "cream", GALV, [(2.15, 0.134, 0.008), (2.22, 0.146, 0.026), (2.30, 0.158, 0.024), (2.36, 0.168, 0.008)], -0.502)
    cage(k, "n", N, 1.28, 2.78, 0.09)
    knobs(k, "n", N, 1.28, 2.78, 0.058, 0.060)
    for i, x in enumerate((1.665, 2.405)):
        k.box("n-mullion-r-%d" % i, N, "sky", ALU, x, 0.70, -0.455, 0.045, 0.42, 0.045)
        k.box("n-mullion-top-%d" % i, N, "sky", ALU, x, 1.155, 0.0, 0.045, 0.045, 0.42)
    k.box("n-top", N, "cream", COAT, 2.03, 1.146, 0.0, 0.665, 0.036, 0.415)
    k.box("n-floor", N, "cream", GALV, 2.03, 0.254, 0.0, 0.665, 0.036, 0.415)
    k.box("n-back", N, "cream", COAT, 2.03, 0.70, 0.446, 0.665, 0.415, 0.036)
    k.box("n-panel-0", N, "cream", COAT, 1.495, 0.70, -0.446, 0.130, 0.415, 0.036)
    k.box("n-panel-1", N, "cream", COAT, 2.570, 0.70, -0.446, 0.125, 0.415, 0.036)
    mark(k, "n-dent", N, "shade", COAT, [(1.385, 0.612, 0.012), (1.440, 0.624, 0.036), (1.510, 0.628, 0.042), (1.570, 0.618, 0.030), (1.605, 0.611, 0.012)], -0.485)
    k.box("n-end-top", N, "cream", COAT, 2.726, 1.030, 0.0, 0.036, 0.085, 0.415)
    k.box("n-end-bottom", N, "cream", COAT, 2.726, 0.370, 0.0, 0.036, 0.085, 0.415)
    k.box("n-end-r", N, "cream", COAT, 2.726, 0.70, -0.370, 0.036, 0.26, 0.045)
    k.box("n-end-l", N, "cream", COAT, 2.726, 0.70, 0.370, 0.036, 0.26, 0.045)
    k.box("n-bulkhead", N, "sky", PLATE, 1.656, 0.70, 0.0, 0.018, 0.41, 0.41)
    k.bead("n-cone-mouth", N, "ink", GALV, (1.634, 0.70, 0.0), (0.005, 0.20, 0.20))
    k.egg("n-cone", N, "cream", GALV, "x", [(1.674, 0.70, 0.26, 0.26), (1.72, 0.70, 0.20, 0.20), (1.77, 0.70, 0.175, 0.175)])
    k.egg("n-impeller", N, "cherry", PAINT, "x", [(1.772, 0.70, 0.21, 0.21), (1.80, 0.70, 0.26, 0.26), (1.925, 0.70, 0.26, 0.26), (1.955, 0.70, 0.22, 0.22)])
    k.egg("n-motor", N, "grass", MOTOR, "x", [(1.957, 0.70, 0.09, 0.09), (1.995, 0.70, 0.13, 0.13), (2.30, 0.70, 0.135, 0.135), (2.36, 0.70, 0.10, 0.10)])
    k.box("n-pedestal", N, "shade", PAINT, 2.15, 0.440, 0.0, 0.16, 0.145, 0.135)
    k.box("n-ghost", N, "shade", GHOST, 2.505, 0.870, -0.485, 0.050, 0.050, 0.005)
    k.box("n-isolator", N, "sunflower", AMIDE, 2.640, 0.905, -0.528, 0.060, 0.085, 0.045)
    k.bead("n-isolator-knob", N, "cherry", AMIDE, (2.640, 0.912, -0.578), (0.040, 0.040, 0.020))
    k.bar("n-cable", N, "ink", CABLE, (2.640, 0.815, -0.535), (2.656, 0.680, -0.548), 0.020, 0.016)
    rag(k, "n-stub-r", N, "y", -0.34, 2.770, [(0.44, 2.810), (0.54, 2.850), (0.66, 2.824), (0.78, 2.860), (0.88, 2.830), (0.96, 2.808)], 0.042)
    rag(k, "n-stub-l", N, "y", 0.34, 2.770, [(0.44, 2.808), (0.56, 2.838), (0.70, 2.860), (0.84, 2.826), (0.96, 2.810)], 0.042)
    rag(k, "n-stub-top", N, "z", 0.94, 2.770, [(-0.36, 2.808), (-0.18, 2.848), (0.00, 2.822), (0.18, 2.858), (0.36, 2.810)], 0.042)
    rag(k, "n-stub-bottom", N, "z", 0.46, 2.770, [(-0.36, 2.810), (-0.14, 2.836), (0.06, 2.858), (0.22, 2.826), (0.36, 2.808)], 0.042)
    k.box("n-door", ND, "cream", COAT, 2.035, 0.70, -0.474, 0.335, 0.42, 0.036)
    k.bar("n-handle-0", ND, "ink", AMIDE, (1.775, 0.42, -0.540), (1.775, 0.56, -0.540), 0.030, 0.026)
    k.bar("n-handle-1", ND, "ink", AMIDE, (1.775, 0.82, -0.540), (1.775, 0.96, -0.540), 0.030, 0.026)
    for tag, x in (("a", 1.65), ("b", 2.41)):
        k.box("s-leg-" + tag, ST, "shade", STEEL, x, 0.050, 0.21, 0.050, 0.040, 0.57)
        k.bead("s-roller-" + tag, ST, "ink", AMIDE, (x, 0.045, -0.405), (0.045, 0.045, 0.055))
    k.box("s-crossbeam", ST, "shade", STEEL, 2.03, 0.070, 0.745, 0.34, 0.045, 0.045)
    k.box("s-post-a", ST, "shade", STEEL, 1.78, 0.63, 0.745, 0.040, 0.52, 0.045)
    k.box("s-post-b", ST, "shade", STEEL, 2.28, 0.63, 0.745, 0.040, 0.52, 0.045)
    k.box("s-top-bar", ST, "shade", STEEL, 2.03, 1.110, 0.745, 0.29, 0.040, 0.040)
    k.bar("s-cylinder", ST, "sky", STEEL, (2.03, 0.15, 0.745), (2.03, 0.56, 0.745), 0.046)
    k.box("s-pump", ST, "shade", STEEL, 2.03, 0.190, 0.840, 0.090, 0.080, 0.055)
    k.bead("s-castor-a", ST, "ink", AMIDE, (1.78, 0.052, 0.855), (0.050, 0.052, 0.048))
    k.bead("s-castor-b", ST, "ink", AMIDE, (2.28, 0.052, 0.855), (0.050, 0.052, 0.048))
    k.box("s-castor-plate-a", ST, "shade", STEEL, 1.78, 0.098, 0.820, 0.045, 0.016, 0.045)
    k.box("s-castor-plate-b", ST, "shade", STEEL, 2.28, 0.098, 0.820, 0.045, 0.016, 0.045)
    k.bar("s-drawbar", ST, "shade", STEEL, (2.03, 0.28, 0.845), (2.03, 1.03, 0.845), 0.035)
    k.bar("s-grip", ST, "ink", RUBBER, (1.88, 1.062, 0.845), (2.18, 1.062, 0.845), 0.035)
    for tag, x in (("a", 1.81), ("b", 2.25)):
        k.box("s-fork-" + tag, FK, "ink", STEEL, x, 0.072, 0.065, 0.068, 0.028, 0.585)
        k.box("s-shank-" + tag, FK, "ink", STEEL, x, 0.375, 0.630, 0.068, 0.275, 0.026)
    k.box("s-carriage-0", FK, "shade", STEEL, 2.03, 0.400, 0.672, 0.29, 0.060, 0.030)
    k.bar("s-rod", FK, "cream", GALV, (2.03, 0.26, 0.745), (2.03, 0.62, 0.745), 0.026)
    return (
        text("The toy: the two cream boxes in their fat blue frame with black corner knobs on cocoa plinths and yellow timbers, a proud door with two black levers on each, the black gauge, the yellow isolator with red knob and chopped cable, the ragged cocoa collars at both ends and the cocoa stacker with black forks behind.", "Das Spielzeug: die zwei cremeweissen Kisten in ihrem dicken blauen Rahmen mit schwarzen Eckknöpfen auf kakaobraunen Sockeln und gelben Kanthölzern, an jeder eine vorstehende Tür mit zwei schwarzen Hebeln, das schwarze Manometer, der gelbe Reparaturschalter mit rotem Knauf und gekapptem Kabel, die ausgefransten kakaobraunen Kragen an beiden Enden und dahinter der kakaobraune Hochhubwagen mit schwarzen Gabeln."),
        text("Frame bars 90 mm, corner knobs 120 mm, doors 72 mm thick, handles 60 mm thick, gauge 110 × 184 mm, isolator 120 × 170 mm with an 80 mm knob, cable 40 mm, collars 84 mm fat, motor 270 mm, impeller 520 mm, stacker legs 100 × 80 mm, drawbar and grip 70 mm, forks 136 mm wide; pen 0.14 (0.35 mm contour) set by hand so that the frame does not drown the panels.", "Rahmenstäbe 90 mm, Eckknöpfe 120 mm, Türen 72 mm dick, Griffe 60 mm dick, Manometer 110 × 184 mm, Reparaturschalter 120 × 170 mm mit 80-mm-Knauf, Kabel 40 mm, Kragen 84 mm dick, Motor 270 mm, Laufrad 520 mm, Hubwagenbeine 100 × 80 mm, Deichsel und Griff 70 mm, Gabeln 136 mm breit; Stift 0,14 (0,35 mm Kontur) von Hand gesetzt, damit der Rahmen die Paneele nicht ertränkt."),
        text("The casings stay hollow with separate walls and open joint faces; mullions only on the operating side and the roof; two bag pillows stand for four, the cone is three rings, the pedestal swallows the skids, one carriage bar stands for two. Traces of use: the cocoa dent, the ragged collars, the chopped cable, the cocoa type-plate ghost, one cream fork scratch.", "Die Gehäuse bleiben hohl mit einzelnen Wänden und offenen Stossflächen; Zwischenpfosten nur auf der Bedienseite und dem Dach; zwei Taschenkissen stehen für vier, die Düse hat drei Ringe, der Sockel schluckt die Kufen, ein Trägerbalken steht für zwei. Gebrauchsspuren: die kakaobraune Delle, die ausgefransten Kragen, das gekappte Kabel, der kakaobraune Typenschildschatten, ein cremeweisser Gabelkratzer."),
        text("Hinges, gauge dial, rivet holes, gasket remnants, terminal box, skids, rear mullions, second scratch and everything omitted at 1:50.", "Bänder, Zifferblatt, Nietlöcher, Dichtungsreste, Klemmenkasten, Kufen, hintere Zwischenpfosten, zweiter Kratzer und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.08
    for i, x in enumerate((0.23, 0.83, 1.48, 2.58)):
        k.box("bearer-%d" % i, "bearers", "sunflower", SOFT, x, 0.05, 0.0, 0.060, 0.05, 0.60)
    k.box("f-base", F, "shade", GALV, 0.53, 0.15, 0.0, 0.45, 0.05, 0.50)
    cage(k, "f", F, 0.08, 0.98, 0.10)
    knobs(k, "f", F, 0.08, 0.98, 0.062, 0.065)
    k.box("f-top", F, "cream", COAT, 0.53, 1.140, 0.0, 0.355, 0.040, 0.405)
    k.box("f-floor", F, "cream", GALV, 0.53, 0.260, 0.0, 0.355, 0.040, 0.405)
    k.box("f-back", F, "cream", COAT, 0.53, 0.70, 0.440, 0.355, 0.405, 0.040)
    k.box("f-panel", F, "cream", COAT, 0.790, 0.70, -0.440, 0.095, 0.405, 0.040)
    k.box("f-wall", F, "sky", GALV, 0.240, 0.70, 0.0, 0.020, 0.40, 0.40)
    k.box("f-mouth-0", F, "shade", MEDIA, 0.214, 0.70, 0.0, 0.006, 0.335, 0.335)
    k.egg("f-bag-0", F, "shade", MEDIA, "x", [(0.262, 0.70, 0.36, 0.37), (0.45, 0.70, 0.375, 0.385), (0.65, 0.68, 0.30, 0.32), (0.80, 0.65, 0.15, 0.17)], exponent=4)
    rag(k, "f-stub-r", F, "y", -0.33, 0.095, [(0.36, 0.045), (0.52, 0.004), (0.70, 0.036), (0.88, 0.000), (1.04, 0.048)], 0.048)
    rag(k, "f-stub-l", F, "y", 0.33, 0.095, [(0.36, 0.048), (0.56, 0.010), (0.74, 0.034), (0.90, 0.002), (1.04, 0.046)], 0.048)
    rag(k, "f-stub-top", F, "z", 1.03, 0.095, [(-0.35, 0.046), (-0.14, 0.006), (0.04, 0.034), (0.20, 0.000), (0.35, 0.048)], 0.048)
    rag(k, "f-stub-bottom", F, "z", 0.37, 0.095, [(-0.35, 0.048), (-0.18, 0.012), (0.02, 0.000), (0.18, 0.032), (0.35, 0.046)], 0.048)
    k.box("f-door", FD, "cream", COAT, 0.425, 0.70, -0.470, 0.255, 0.41, 0.040)
    k.bar("f-handle-0", FD, "ink", AMIDE, (0.245, 0.60, -0.545), (0.245, 0.80, -0.545), 0.036, 0.030)
    k.box("n-base", N, "shade", GALV, 2.03, 0.15, 0.0, 0.75, 0.05, 0.50)
    cage(k, "n", N, 1.28, 2.78, 0.10)
    knobs(k, "n", N, 1.28, 2.78, 0.062, 0.065)
    k.box("n-top", N, "cream", COAT, 2.03, 1.140, 0.0, 0.655, 0.040, 0.405)
    k.box("n-floor", N, "cream", GALV, 2.03, 0.260, 0.0, 0.655, 0.040, 0.405)
    k.box("n-back", N, "cream", COAT, 2.03, 0.70, 0.440, 0.655, 0.405, 0.040)
    k.box("n-panel-0", N, "cream", COAT, 1.540, 0.70, -0.440, 0.165, 0.405, 0.040)
    k.box("n-panel-1", N, "cream", COAT, 2.530, 0.70, -0.440, 0.155, 0.405, 0.040)
    mark(k, "n-dent", N, "shade", COAT, [(1.400, 0.610, 0.015), (1.465, 0.622, 0.046), (1.545, 0.626, 0.052), (1.630, 0.616, 0.036), (1.675, 0.610, 0.015)], -0.483)
    k.box("n-end-top", N, "cream", COAT, 2.720, 1.030, 0.0, 0.040, 0.075, 0.405)
    k.box("n-end-bottom", N, "cream", COAT, 2.720, 0.370, 0.0, 0.040, 0.075, 0.405)
    k.box("n-bulkhead", N, "sky", PLATE, 1.660, 0.70, 0.0, 0.022, 0.40, 0.40)
    k.bead("n-cone-mouth", N, "ink", GALV, (1.632, 0.70, 0.0), (0.006, 0.21, 0.21))
    k.egg("n-impeller", N, "cherry", PAINT, "x", [(1.684, 0.70, 0.20, 0.20), (1.74, 0.70, 0.265, 0.265), (1.92, 0.70, 0.265, 0.265), (1.955, 0.70, 0.22, 0.22)])
    k.egg("n-motor", N, "grass", MOTOR, "x", [(1.957, 0.70, 0.10, 0.10), (2.00, 0.70, 0.145, 0.145), (2.30, 0.70, 0.15, 0.15), (2.37, 0.70, 0.11, 0.11)])
    k.box("n-pedestal", N, "shade", PAINT, 2.16, 0.430, 0.0, 0.15, 0.125, 0.14)
    k.box("n-isolator", N, "sunflower", AMIDE, 2.630, 0.900, -0.535, 0.070, 0.095, 0.045)
    k.bead("n-isolator-knob", N, "cherry", AMIDE, (2.630, 0.905, -0.582), (0.046, 0.046, 0.017))
    rag(k, "n-stub-r", N, "y", -0.33, 2.765, [(0.46, 2.812), (0.58, 2.856), (0.70, 2.822), (0.82, 2.860), (0.94, 2.814)], 0.048)
    rag(k, "n-stub-l", N, "y", 0.33, 2.765, [(0.46, 2.814), (0.60, 2.848), (0.72, 2.860), (0.84, 2.824), (0.94, 2.812)], 0.048)
    rag(k, "n-stub-top", N, "z", 0.93, 2.765, [(-0.35, 2.812), (-0.16, 2.854), (0.02, 2.824), (0.18, 2.860), (0.35, 2.814)], 0.048)
    rag(k, "n-stub-bottom", N, "z", 0.47, 2.765, [(-0.35, 2.814), (-0.14, 2.840), (0.04, 2.860), (0.20, 2.826), (0.35, 2.812)], 0.048)
    k.box("n-door", ND, "cream", COAT, 2.040, 0.70, -0.470, 0.330, 0.41, 0.040)
    k.bar("n-handle-0", ND, "ink", AMIDE, (1.790, 0.60, -0.545), (1.790, 0.80, -0.545), 0.036, 0.030)
    k.box("s-leg-a", ST, "shade", STEEL, 1.65, 0.050, 0.20, 0.055, 0.045, 0.56)
    k.box("s-leg-b", ST, "shade", STEEL, 2.41, 0.050, 0.20, 0.055, 0.045, 0.56)
    k.box("s-crossbeam", ST, "shade", STEEL, 2.03, 0.100, 0.800, 0.36, 0.090, 0.090)
    k.box("s-post-a", ST, "shade", STEEL, 1.79, 0.66, 0.760, 0.045, 0.49, 0.045)
    k.box("s-post-b", ST, "shade", STEEL, 2.27, 0.66, 0.760, 0.045, 0.49, 0.045)
    k.box("s-top-bar", ST, "shade", STEEL, 2.03, 1.105, 0.760, 0.285, 0.045, 0.045)
    k.bar("s-drawbar", ST, "ink", RUBBER, (2.03, 0.24, 0.852), (2.03, 1.03, 0.852), 0.038)
    k.box("s-fork-a", FK, "ink", STEEL, 1.81, 0.068, 0.060, 0.075, 0.032, 0.58)
    k.box("s-fork-b", FK, "ink", STEEL, 2.25, 0.068, 0.060, 0.075, 0.032, 0.58)
    k.box("s-carriage-0", FK, "shade", STEEL, 2.03, 0.380, 0.665, 0.30, 0.280, 0.040)
    return (
        text("The pictogram: two cream boxes, a short and a long one, in a fat blue frame with black corner dots on cocoa plinths and yellow timbers, one proud door with one black lever each, a yellow switch with a red knob, cocoa collars at both ends, a cocoa mast with black forks behind.", "Das Piktogramm: zwei cremeweisse Kisten, eine kurze und eine lange, in einem dicken blauen Rahmen mit schwarzen Eckpunkten auf kakaobraunen Sockeln und gelben Kanthölzern, je eine vorstehende Tür mit einem schwarzen Hebel, ein gelber Schalter mit rotem Knauf, kakaobraune Kragen an beiden Enden, dahinter ein kakaobrauner Mast mit schwarzen Gabeln."),
        text("Frame bars 100 mm, corner knobs 130 mm, doors 80 mm thick, one handle of 72 mm on each door, isolator 140 × 190 mm with a 92 mm knob, collars 96 mm fat, motor 300 mm, impeller 530 mm, dent 104 mm high, stacker legs 110 × 90 mm, drawbar 76 mm, forks 150 mm wide; pen 0.08 (0.2 mm contour) set by hand.", "Rahmenstäbe 100 mm, Eckknöpfe 130 mm, Türen 80 mm dick, ein Griff von 72 mm an jeder Tür, Reparaturschalter 140 × 190 mm mit 92-mm-Knauf, Kragen 96 mm dick, Motor 300 mm, Laufrad 530 mm, Delle 104 mm hoch, Hubwagenbeine 110 × 90 mm, Deichsel 76 mm, Gabeln 150 mm breit; Stift 0,08 (0,2 mm Kontur) von Hand gesetzt."),
        text("The casings stay hollow: the door closes directly against the fixed panels without mullions, the frame bars themselves edge the intake, two strips narrow the discharge; one bag pillow stands for four, impeller and motor sit behind a blue bulkhead with a black mouth, the pedestal is a block; the stacker is two legs, a chassis block, two posts with a top bar and a black drawbar, the forks carry one carriage plate. Traces of use: the cocoa dent and the ragged collars.", "Die Gehäuse bleiben hohl: die Tür schliesst ohne Zwischenpfosten direkt an die festen Paneele, die Rahmenstäbe selbst säumen den Einlass, zwei Streifen verengen den Auslass; ein Taschenkissen steht für vier, Laufrad und Motor sitzen hinter einer blauen Trennwand mit schwarzem Mund, der Sockel ist ein Klotz; der Hubwagen besteht aus zwei Beinen, einem Fahrwerkklotz, zwei Pfosten mit Querbalken und einer schwarzen Deichsel, die Gabeln tragen eine Trägerplatte. Gebrauchsspuren: die kakaobraune Delle und die ausgefransten Kragen."),
        text("Gauge, cable, type-plate ghost, scratches, cone, all mullions, second handles, rollers, castors, cylinder, pump, shanks and everything omitted at 1:100.", "Manometer, Kabel, Typenschildschatten, Kratzer, Düse, alle Zwischenpfosten, zweite Griffe, Rollen, Lenkrollen, Zylinder, Pumpe, Gabelrücken und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.pen = 0.04
    for i, x in enumerate((0.23, 0.83, 1.48, 2.58)):
        k.box("bearer-%d" % i, "bearers", "sunflower", SOFT, x, 0.05, 0.0, 0.070, 0.05, 0.60)
    k.box("f-base", F, "shade", GALV, 0.53, 0.15, 0.0, 0.45, 0.05, 0.50)
    k.box("f-post-ar", F, "sky", ALU, 0.53, 0.698, 0.0, 0.45, 0.496, 0.494)
    k.box("f-top", F, "cream", COAT, 0.53, 1.192, 0.0, 0.32, 0.008, 0.37)
    k.box("f-back", F, "cream", COAT, 0.53, 0.70, 0.494, 0.32, 0.37, 0.006)
    k.box("f-panel", F, "cream", COAT, 0.805, 0.70, -0.494, 0.075, 0.37, 0.006)
    k.box("f-stub-r", F, "shade", FABRIC, 0.046, 0.70, 0.0, 0.046, 0.36, 0.36)
    k.box("f-door", FD, "cream", COAT, 0.395, 0.70, -0.505, 0.225, 0.37, 0.025)
    k.bead("f-handle-0", FD, "ink", AMIDE, (0.250, 0.70, -0.548), (0.050, 0.100, 0.030))
    k.box("n-base", N, "shade", GALV, 2.03, 0.15, 0.0, 0.75, 0.05, 0.50)
    k.box("n-post-ar", N, "sky", ALU, 2.03, 0.698, 0.0, 0.75, 0.496, 0.494)
    k.box("n-top", N, "cream", COAT, 2.03, 1.192, 0.0, 0.62, 0.008, 0.37)
    k.box("n-back", N, "cream", COAT, 2.03, 0.70, 0.494, 0.62, 0.37, 0.006)
    k.box("n-panel-0", N, "cream", COAT, 1.505, 0.70, -0.494, 0.115, 0.37, 0.006)
    k.box("n-panel-1", N, "cream", COAT, 2.570, 0.70, -0.494, 0.100, 0.37, 0.006)
    k.bead("n-dent", N, "shade", COAT, (1.505, 0.625, -0.501), (0.095, 0.070, 0.004))
    k.box("n-stub-r", N, "shade", FABRIC, 2.813, 0.70, 0.0, 0.043, 0.28, 0.36)
    k.bead("n-impeller", N, "cherry", PAINT, (2.856, 0.70, 0.0), (0.004, 0.21, 0.21))
    k.box("n-door", ND, "cream", COAT, 2.040, 0.70, -0.505, 0.320, 0.37, 0.025)
    k.bead("n-handle-0", ND, "ink", AMIDE, (1.810, 0.70, -0.548), (0.050, 0.100, 0.030))
    k.box("s-leg-a", ST, "shade", STEEL, 1.65, 0.050, 0.20, 0.065, 0.050, 0.56)
    k.box("s-leg-b", ST, "shade", STEEL, 2.41, 0.050, 0.20, 0.065, 0.050, 0.56)
    k.box("s-post-a", ST, "shade", STEEL, 2.03, 0.575, 0.790, 0.33, 0.575, 0.100)
    k.box("s-fork-a", FK, "ink", STEEL, 2.03, 0.062, 0.060, 0.30, 0.038, 0.58)
    k.box("s-carriage-0", FK, "shade", STEEL, 2.03, 0.380, 0.655, 0.30, 0.280, 0.035)
    return (
        text("The confetti: a short and a long blue block with cream panels and one proud cream door with a black dot each, on cocoa plinths and four yellow timbers, a cocoa collar at each end with the red impeller dot in the discharge, a cocoa mast with a black fork table behind.", "Das Konfetti: ein kurzer und ein langer blauer Klotz mit cremeweissen Paneelen und je einer vorstehenden cremeweissen Tür mit schwarzem Punkt, auf kakaobraunen Sockeln und vier gelben Kanthölzern, ein kakaobrauner Kragen an jedem Ende mit dem roten Laufradpunkt im Auslass, dahinter ein kakaobrauner Mast mit schwarzem Gabeltisch."),
        text("The frame is the blue block itself, showing 90 to 130 mm around the cream panels; doors 50 mm thick and 30 mm proud, handles swollen to dots of 100 × 200 mm, dent 190 × 140 mm, collars 90 mm long, impeller dot 420 mm, timbers 140 mm wide, stacker legs 130 × 100 mm, mast a block of 0.66 × 0.20 m; pen 0.04 (0.1 mm contour, the thinnest that prints) set by hand because the figure is just above the small-figure limit.", "Der Rahmen ist der blaue Klotz selbst, 90 bis 130 mm sichtbar um die cremeweissen Paneele; Türen 50 mm dick und 30 mm vorstehend, Griffe zu Punkten von 100 × 200 mm geschwollen, Delle 190 × 140 mm, Kragen 90 mm lang, Laufradpunkt 420 mm, Kanthölzer 140 mm breit, Hubwagenbeine 130 × 100 mm, Mast ein Klotz von 0,66 × 0,20 m; Stift 0,04 (0,1 mm Kontur, die dünnste druckbare) von Hand gesetzt, weil die Figur knapp über der Kleinfigurengrenze liegt."),
        text("The casings are closed blocks with flat cream panels on the operating side, the roof and the back; each collar is one cocoa block, the impeller a flat red dot on it; the stacker is two legs and one mast block, the forks one table with the carriage plate. Every bone that moves alone keeps its figure: both doors, the fork table, both sections. Trace of use: the swollen cocoa dent left of the fan door.", "Die Gehäuse sind geschlossene Klötze mit flachen cremeweissen Paneelen auf der Bedienseite, dem Dach und der Rückseite; jeder Kragen ist ein kakaobrauner Klotz, das Laufrad ein flacher roter Punkt darauf; der Hubwagen besteht aus zwei Beinen und einem Mastklotz, die Gabeln aus einem Tisch mit der Trägerplatte. Jeder Knochen, der sich allein bewegt, behält seine Figur: beide Türen, der Gabeltisch, beide Sektionen. Gebrauchsspur: die geschwollene kakaobraune Delle links der Ventilatortür."),
        text("Corner knobs, mullions, the hollow with bags, bulkhead, motor and pedestal, isolator, ragged edges, drawbar and everything omitted at 1:200.", "Eckknöpfe, Zwischenpfosten, die Höhlung mit Taschen, Trennwand, Motor und Sockel, Reparaturschalter, ausgefranste Ränder, Deichsel und alles bei 1:200 Weggelassene."),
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
