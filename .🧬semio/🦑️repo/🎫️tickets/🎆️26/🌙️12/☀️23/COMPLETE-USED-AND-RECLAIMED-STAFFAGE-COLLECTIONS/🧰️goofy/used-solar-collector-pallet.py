"""☀️ Goofy used solar collector pallet: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 used-solar-collector-pallet.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-solar-collector-pallet.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from c_kit import X, Y, n
from objects_board import Board, text

SLUG = "🧱️components/used-solar-collector-pallet"
WOOD, ALU, SHEET, ABSORBER, GLASS, COPPER, NYLON = "softwood", "anodised-aluminium", "aluminium-sheet", "selective-absorber", "solar-glass", "copper", "polyamide"


def tyre(k, tag, bone, x, low, high, half, corner, r):
    """🛟 The frame of a loose collector: four cream hoses, each one side and the bend after it, chased round an upright rectangle (centre line from `low` to `high`, `half` to each side)."""
    arc = lambda y, z, start: [(y + corner * math.sin(math.radians(start + a)), z + corner * math.cos(math.radians(start + a))) for a in (0, 22.5, 45, 67.5, 90)]
    sides = (
        ("foot", [(low, corner - half)] + arc(low + corner, half - corner, -90)),
        ("far", [(low + corner, half)] + arc(high - corner, half - corner, 0)),
        ("head", [(high, half - corner)] + arc(high - corner, corner - half, 90)),
        ("near", [(high - corner, -half)] + arc(low + corner, corner - half, 180)),
    )
    for side, path in sides:
        id = "frame-%s-%s" % (tag, side)
        k.bend(id, bone, "cream", ALU, [(x, y, z, r) for y, z in path], sagittal=False)
        k.centre[id] = (x, 0.675, 0.0)
        k.near[id].update(e=0.95, f=0.025, p=0.05)


def cloud(k, id, x, thick, rows):
    """☁️ The fogged patch: a flat cream cloud on the pane from rows of (left, bottom, top)."""
    q = k.rotation("collector-a", X, Y)
    sections = [{"at": k.point("collector-a", (x, (low + high) / 2, z)), "rx": n(thick), "ry": n((high - low) / 2), "rotation": q} for z, low, high in rows]
    k._both(id, "collector-a", "cream", GLASS, "body", sections, (x, 0.35, -0.4), None)


def lilo(k, id, x, rx, low, high, half):
    """🧼 A packed collector: an upright cream slab with drawn-in corners."""
    k.egg(id, "stack", "cream", ALU, "y", [(low, x, rx * 0.95, half - 0.130), (low + 0.030, x, rx, half - 0.062), (low + 0.075, x, rx, half - 0.022), (low + 0.140, x, rx, half), (high - 0.140, x, rx, half), (high - 0.075, x, rx, half - 0.022), (high - 0.030, x, rx, half - 0.062), (high, x, rx * 0.95, half - 0.130)], exponent=7)


def caps(k, tag, bone, x, heights, z, r, half):
    for level, y in heights:
        for end, side in (("near", -1), ("far", 1)):
            k.bead("cap-%s-%s-%s" % (tag, level, end), bone, "cherry", COPPER, (x, y, side * z), (r, r, half))


def character(k):
    k.pen = 0.12
    for tag, z in (("near", -0.850), ("middle", 0.0), ("far", 0.850)):
        k.box("bearer-" + tag, "frame", "sunflower", WOOD, 0.430, 0.050, z, 0.430, 0.050, 0.060)
    for tag, x in (("back", 0.050), ("front", 0.810)):
        k.box("sole-" + tag, "frame", "shade", WOOD, x, 0.122, 0.0, 0.034, 0.024, 1.130)
        for end, z in (("near", -1.100), ("far", 1.100)):
            k.box("post-%s-%s" % (tag, end), "frame", "sunflower", WOOD, x, 0.590, z, 0.034, 0.450, 0.034)
    for end, z in (("near", -1.100), ("far", 1.100)):
        k.box("top-rail-" + end, "frame", "sunflower", WOOD, 0.430, 1.068, z, 0.415, 0.036, 0.036)
    k.box("fence-back", "frame", "sunflower", WOOD, 0.098, 0.820, 0.0, 0.022, 0.048, 1.120)
    k.box("fence-front", "frame", "sunflower", WOOD, 0.764, 0.820, 0.0, 0.022, 0.048, 1.120)
    for end, z in (("near", -1.138), ("far", 1.138)):
        k.egg("brace-" + end, "frame", "shade", WOOD, "x", [(0.022, 0.192, 0.044, 0.011), (0.060, 0.229, 0.054, 0.012), (0.430, 0.590, 0.050, 0.012), (0.800, 0.951, 0.054, 0.012), (0.838, 0.988, 0.044, 0.011)], exponent=5, cz=z)
    for tag, x, y in (("low", 0.052, 0.221), ("high", 0.808, 0.959)):
        k.bead("nail-brace-" + tag, "frame", "ink", WOOD, (x, y, -1.150), (0.013, 0.013, 0.004))
    for end, z in (("near", -1.100), ("far", 1.100)):
        k.bead("nail-fence-" + end, "frame", "ink", WOOD, (0.845, 0.820, z), (0.004, 0.014, 0.014))
    k.box("pack-back", "stack", "shade", SHEET, 0.120, 0.675, 0.0, 0.004, 0.510, 0.960)
    for tag, x in (("1", 0.165), ("2", 0.255), ("3", 0.345), ("4", 0.435)):
        lilo(k, "pack-" + tag, x, 0.043, 0.100, 1.250, 1.022)
        caps(k, "pack-" + tag, "stack", x, (("low", 0.180), ("high", 1.170)), 1.040, 0.029, 0.027)
    k.box("pack-pane", "stack", "sky", GLASS, 0.479, 0.675, 0.0, 0.004, 0.510, 0.960)
    for tag, bone, x in (("b", "collector-b", 0.520), ("a", "collector-a", 0.650)):
        for side, z in (("near", -0.600), ("far", 0.600)):
            k.bar("rail-%s-%s" % (tag, side), bone, "sky", ALU, (x - 0.020, 0.140, z), (x - 0.020, 1.210, z), 0.020)
            k.bead("rail-cap-%s-%s-low" % (tag, side), bone, "ink", NYLON, (x - 0.020, 0.123, z), (0.022, 0.022, 0.026))
            k.bead("rail-cap-%s-%s-high" % (tag, side), bone, "ink", NYLON, (x - 0.020, 1.227, z), (0.022, 0.022, 0.026))
        k.box("back-" + tag, bone, "shade", SHEET, x + 0.012, 0.675, 0.0, 0.007, 0.530, 0.990)
        k.box("pane-" + tag, bone, "sky", GLASS, x + 0.064, 0.675, 0.0, 0.010, 0.530, 0.990)
        for j, z in enumerate((-0.720, -0.360, 0.0, 0.360, 0.720)):
            k.box("absorber-stripe-%s-%d" % (tag, j + 1), bone, "shade", ABSORBER, x + 0.075, 0.675, z, 0.003, 0.440, 0.026)
        k.box("dirt-band-" + tag, bone, "shade", GLASS, x + 0.075, 0.226, 0.0, 0.004, 0.022, 0.890)
        tyre(k, tag, bone, x + 0.045, 0.145, 1.205, 0.980, 0.075, 0.045)
        caps(k, tag, bone, x + 0.045, (("low", 0.180), ("high", 1.170)), 1.040, 0.029, 0.027)
        k.bead("type-plate-" + tag, bone, "sky", ALU, (x + 0.045, 0.440, -1.026), (0.026, 0.056, 0.005))
    cloud(k, "fog-patch", 0.733, 0.006, [(-0.915, 0.320, 0.390), (-0.895, 0.280, 0.450), (-0.820, 0.262, 0.510), (-0.720, 0.262, 0.500), (-0.655, 0.262, 0.480), (-0.560, 0.262, 0.580), (-0.430, 0.262, 0.610), (-0.310, 0.262, 0.560), (-0.240, 0.262, 0.480), (-0.130, 0.262, 0.500), (-0.020, 0.262, 0.460), (0.050, 0.262, 0.390), (0.150, 0.262, 0.390), (0.230, 0.275, 0.360), (0.255, 0.300, 0.335)])
    return (
        text("The character: six fat lilos in a sunflower crate. Two loose collectors are cream tyres bent to rounded rectangles round a sky-blue pane with cocoa stripes, four more stand behind them as cream soap bars, all with cherry noses at their corners. The front one has caught a cloud under its glass.", "Die Figur: sechs dicke Luftmatratzen in einer sonnengelben Kiste. Zwei lose Kollektoren sind cremeweiße, zu runden Rechtecken gebogene Schläuche um eine himmelblaue Scheibe mit kakaobraunen Streifen, vier weitere stehen als cremeweiße Seifenstücke dahinter, alle mit kirschroten Nasen an den Ecken. Der vorderste hat eine Wolke unter dem Glas gefangen."),
        text("The frame lip is a 90 mm hose instead of a 25 mm lip on a 90 mm frame, stub and cap together one cherry ball of 58 mm instead of 28 mm, the fence rails 96 mm instead of 80 mm high, nineteen risers became five stripes of 52 mm. The outer box is that of the real pallet.", "Der Rahmen ist ein 90-mm-Schlauch statt einer 25-mm-Lippe an einem 90-mm-Rahmen, Stutzen und Kappe zusammen eine kirschrote Kugel von 58 mm statt 28 mm, die Längsholme 96 mm statt 80 mm hoch, aus neunzehn Steigrohren wurden fünf Streifen von 52 mm. Der äußere Umriss ist der der echten Palette."),
        text("The loose collectors are open rings with a pane sunk behind the lip and a cocoa back sheet; the packed four are closed bars, with one pane on the front face and one sheet on the back. Traces of use: the cream cloud of the fogged pane on collector A only, the dirt band along the lower glass edge, the closed copper caps, the blank type plates, the weathered cocoa braces and soles, four nail heads.", "Die losen Kollektoren sind offene Ringe mit einer hinter der Lippe versenkten Scheibe und einem kakaobraunen Rückblech; die vier gepackten sind geschlossene Körper mit einer Scheibe vorn und einem Blech hinten. Gebrauchsspuren: die cremeweiße Wolke der beschlagenen Scheibe nur an Kollektor A, das Schmutzband an der unteren Glaskante, die verschlossenen Kupferkappen, die leeren Typenschilder, die verwitterten kakaobraunen Streben und Schwellen, vier Nagelköpfe."),
        text("Stubs as separate parts, the hollow section of the rails, inner panes of the pack, wood grain.", "Stutzen als eigene Teile, das Hohlprofil der Schienen, die inneren Scheiben des Pakets, Holzmaserung."),
    )


def toy(k):
    k.pen = 0.08
    for tag, z in (("near", -0.850), ("middle", 0.0), ("far", 0.850)):
        k.box("bearer-" + tag, "frame", "sunflower", WOOD, 0.430, 0.050, z, 0.430, 0.050, 0.070)
    for tag, x in (("back", 0.055), ("front", 0.805)):
        k.box("sole-" + tag, "frame", "shade", WOOD, x, 0.125, 0.0, 0.038, 0.028, 1.130)
        for end, z in (("near", -1.096), ("far", 1.096)):
            k.box("post-%s-%s" % (tag, end), "frame", "sunflower", WOOD, x, 0.590, z, 0.038, 0.450, 0.038)
    for end, z in (("near", -1.096), ("far", 1.096)):
        k.box("top-rail-" + end, "frame", "sunflower", WOOD, 0.430, 1.062, z, 0.415, 0.042, 0.040)
    k.box("fence-back", "frame", "sunflower", WOOD, 0.096, 0.820, 0.0, 0.026, 0.054, 1.115)
    k.box("fence-front", "frame", "sunflower", WOOD, 0.766, 0.820, 0.0, 0.026, 0.054, 1.115)
    for end, z in (("near", -1.136), ("far", 1.136)):
        k.egg("brace-" + end, "frame", "shade", WOOD, "x", [(0.022, 0.196, 0.050, 0.013), (0.070, 0.240, 0.058, 0.014), (0.790, 0.940, 0.058, 0.014), (0.838, 0.984, 0.050, 0.013)], exponent=5, cz=z)
    k.box("pack-back", "stack", "shade", SHEET, 0.120, 0.675, 0.0, 0.005, 0.490, 0.940)
    for tag, x in (("1", 0.165), ("2", 0.255), ("3", 0.345), ("4", 0.435)):
        lilo(k, "pack-" + tag, x, 0.043, 0.100, 1.250, 1.022)
        caps(k, "pack-" + tag, "stack", x, (("high", 1.160),), 1.038, 0.034, 0.030)
    k.box("pack-pane", "stack", "sky", GLASS, 0.479, 0.675, 0.0, 0.005, 0.490, 0.940)
    for tag, bone, x in (("b", "collector-b", 0.520), ("a", "collector-a", 0.650)):
        for side, z in (("near", -0.600), ("far", 0.600)):
            k.bar("rail-%s-%s" % (tag, side), bone, "sky", ALU, (x - 0.018, 0.140, z), (x - 0.018, 1.210, z), 0.024)
        k.box("back-" + tag, bone, "shade", SHEET, x + 0.012, 0.675, 0.0, 0.008, 0.525, 0.985)
        k.box("pane-" + tag, bone, "sky", GLASS, x + 0.062, 0.675, 0.0, 0.012, 0.525, 0.985)
        for j, z in enumerate((-0.560, 0.0, 0.560)):
            k.box("absorber-stripe-%s-%d" % (tag, j + 1), bone, "shade", ABSORBER, x + 0.075, 0.675, z, 0.004, 0.420, 0.038)
        k.box("dirt-band-" + tag, bone, "shade", GLASS, x + 0.075, 0.240, 0.0, 0.004, 0.028, 0.870)
        tyre(k, tag, bone, x + 0.045, 0.147, 1.203, 0.978, 0.080, 0.047)
        caps(k, tag, bone, x + 0.045, (("low", 0.190), ("high", 1.160)), 1.038, 0.034, 0.030)
    cloud(k, "fog-patch", 0.734, 0.006, [(-0.905, 0.330, 0.420), (-0.870, 0.295, 0.500), (-0.770, 0.284, 0.550), (-0.660, 0.284, 0.500), (-0.540, 0.284, 0.630), (-0.400, 0.284, 0.650), (-0.270, 0.284, 0.550), (-0.190, 0.284, 0.500), (-0.060, 0.284, 0.520), (0.070, 0.284, 0.450), (0.190, 0.288, 0.430), (0.250, 0.325, 0.385)])
    return (
        text("The toy: the same sunflower crate with six fat slabs, two of them cream tyres round striped sky-blue panes, cherry noses at the corners and one cloud in the front pane.", "Das Spielzeug: dieselbe sonnengelbe Kiste mit sechs dicken Platten, zwei davon cremeweiße Schläuche um gestreifte himmelblaue Scheiben, kirschrote Nasen an den Ecken und eine Wolke in der vorderen Scheibe."),
        text("Posts and rails 76 to 84 mm instead of 60 mm, fence rails 108 mm instead of 80 mm high, caps 68 mm instead of 28 mm, dirt band 56 mm, three stripes of 76 mm. The outer box is unchanged.", "Pfosten und Riegel 76 bis 84 mm statt 60 mm, Längsholme 108 mm statt 80 mm hoch, Kappen 68 mm statt 28 mm, Schmutzband 56 mm, drei Streifen von 76 mm. Der äußere Umriss ist unverändert."),
        text("Three stripes per pane instead of five, the packed collectors keep only their upper caps, the cloud has fewer bumps. The loose collectors stay open rings with a sunk pane and a back sheet.", "Drei Streifen je Scheibe statt fünf, die gepackten Kollektoren behalten nur die oberen Kappen, die Wolke hat weniger Buckel. Die losen Kollektoren bleiben offene Ringe mit versenkter Scheibe und Rückblech."),
        text("Nail heads, type plates, rail end caps, lower caps of the pack.", "Nagelköpfe, Typenschilder, Endkappen der Schienen, untere Kappen des Pakets."),
    )


def pictogram(k):
    k.pen = 0.05
    for tag, z in (("near", -0.840), ("middle", 0.0), ("far", 0.840)):
        k.box("bearer-" + tag, "frame", "sunflower", WOOD, 0.430, 0.052, z, 0.430, 0.052, 0.090)
    for tag, x in (("back", 0.062), ("front", 0.798)):
        k.box("sole-" + tag, "frame", "shade", WOOD, x, 0.125, 0.0, 0.045, 0.034, 1.125)
        for end, z in (("near", -1.090), ("far", 1.090)):
            k.box("post-%s-%s" % (tag, end), "frame", "sunflower", WOOD, x, 0.570, z, 0.045, 0.470, 0.045)
    for end, z in (("near", -1.090), ("far", 1.090)):
        k.box("top-rail-" + end, "frame", "sunflower", WOOD, 0.430, 1.052, z, 0.415, 0.050, 0.048)
    k.box("fence-back", "frame", "sunflower", WOOD, 0.090, 0.820, 0.0, 0.032, 0.062, 1.100)
    k.box("fence-front", "frame", "sunflower", WOOD, 0.772, 0.820, 0.0, 0.032, 0.062, 1.100)
    for end, z in (("near", -1.132), ("far", 1.132)):
        k.egg("brace-" + end, "frame", "shade", WOOD, "x", [(0.024, 0.206, 0.056, 0.016), (0.080, 0.258, 0.064, 0.018), (0.780, 0.922, 0.064, 0.018), (0.836, 0.974, 0.056, 0.016)], exponent=5, cz=z)
    for tag, x in (("1", 0.210), ("3", 0.390)):
        lilo(k, "pack-" + tag, x, 0.088, 0.100, 1.250, 1.020)
        caps(k, "pack-" + tag, "stack", x, (("high", 1.165),), 1.032, 0.046, 0.036)
    k.box("pack-pane", "stack", "sky", GLASS, 0.478, 0.675, 0.0, 0.006, 0.470, 0.920)
    for tag, bone, x in (("b", "collector-b", 0.520), ("a", "collector-a", 0.650)):
        for side, z in (("near", -0.600), ("far", 0.600)):
            k.bar("rail-%s-%s" % (tag, side), bone, "sky", ALU, (x - 0.010, 0.150, z), (x - 0.010, 1.200, z), 0.030)
        k.box("back-" + tag, bone, "shade", SHEET, x + 0.014, 0.675, 0.0, 0.010, 0.520, 0.980)
        k.box("pane-" + tag, bone, "sky", GLASS, x + 0.058, 0.675, 0.0, 0.014, 0.520, 0.980)
        for j, z in ((1, -0.200), (3, 0.560)):
            k.box("absorber-stripe-%s-%d" % (tag, j), bone, "shade", ABSORBER, x + 0.073, 0.675, z, 0.005, 0.400, 0.055)
        tyre(k, tag, bone, x + 0.045, 0.155, 1.195, 0.970, 0.090, 0.055)
        caps(k, tag, bone, x + 0.045, (("high", 1.165),), 1.032, 0.046, 0.036)
    cloud(k, "fog-patch", 0.735, 0.006, [(-0.880, 0.300, 0.440), (-0.820, 0.240, 0.560), (-0.690, 0.230, 0.570), (-0.540, 0.230, 0.680), (-0.360, 0.230, 0.680), (-0.200, 0.230, 0.540), (-0.040, 0.230, 0.530), (0.120, 0.235, 0.470), (0.220, 0.300, 0.380)])
    return (
        text("The pictogram: a sunflower crate with a cocoa slash across each end and fat cream slabs in it; the front one is a tyre round a sky-blue pane with a cloud.", "Das Piktogramm: eine sonnengelbe Kiste mit einem kakaobraunen Schrägstrich an jedem Ende und dicken cremeweißen Platten darin; die vorderste ist ein Schlauch um eine himmelblaue Scheibe mit Wolke."),
        text("Posts 90 mm and top rails 100 mm instead of 60 mm, fence rails 124 mm instead of 80 mm, frame hoses 110 mm, caps 92 mm instead of 28 mm, the cloud 450 mm high instead of 385 mm.", "Pfosten 90 mm und Riegel 100 mm statt 60 mm, Längsholme 124 mm statt 80 mm, Rahmenschläuche 110 mm, Kappen 92 mm statt 28 mm, die Wolke 450 mm hoch statt 385 mm."),
        text("The pack of four is two double slabs with one cap per end, each loose collector has two stripes and two caps. Both loose collectors keep ring, sunk pane, back sheet and rails, because they leave the crate.", "Das Viererpaket sind zwei Doppelplatten mit einer Kappe je Ende, jeder lose Kollektor hat zwei Streifen und zwei Kappen. Beide losen Kollektoren behalten Ring, versenkte Scheibe, Rückblech und Schienen, weil sie die Kiste verlassen."),
        text("Dirt bands, lower caps, back sheet of the pack.", "Schmutzbänder, untere Kappen, Rückblech des Pakets."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("bearer-middle", "frame", "sunflower", WOOD, 0.430, 0.065, 0.0, 0.430, 0.065, 1.140)
    for tag, x in (("back", 0.070), ("front", 0.790)):
        for end, z in (("near", -1.090), ("far", 1.090)):
            k.box("post-%s-%s" % (tag, end), "frame", "sunflower", WOOD, x, 0.580, z, 0.056, 0.480, 0.058)
    for end, z in (("near", -1.090), ("far", 1.090)):
        k.box("top-rail-" + end, "frame", "sunflower", WOOD, 0.430, 1.035, z, 0.415, 0.065, 0.060)
    k.box("fence-back", "frame", "sunflower", WOOD, 0.080, 0.800, 0.0, 0.045, 0.085, 1.080)
    k.box("fence-front", "frame", "sunflower", WOOD, 0.785, 0.800, 0.0, 0.045, 0.085, 1.080)
    k.box("pack-1", "stack", "cream", ALU, 0.300, 0.690, 0.0, 0.175, 0.560, 1.020)
    k.box("pack-pane", "stack", "sky", GLASS, 0.474, 0.690, 0.0, 0.008, 0.440, 0.900)
    for tag, bone, x in (("b", "collector-b", 0.546), ("a", "collector-a", 0.676)):
        k.box("frame-" + tag, bone, "cream", ALU, x, 0.690, 0.0, 0.062, 0.560, 1.020)
        k.box("pane-" + tag, bone, "sky", GLASS, x + 0.061, 0.690, 0.0, 0.008, 0.440, 0.900)
    k.bead("fog-patch", "collector-a", "cream", GLASS, (0.748, 0.470, -0.420), (0.008, 0.190, 0.400))
    return (
        text("The confetti: a sunflower crate and three cream slabs with sky-blue faces, one cream cloud on the front one.", "Das Konfetti: eine sonnengelbe Kiste und drei cremeweiße Platten mit himmelblauen Gesichtern, eine cremeweiße Wolke auf der vordersten."),
        text("Posts 112 mm and top rails 130 mm instead of 60 mm, fence rails 170 mm instead of 80 mm, each loose collector with its rails one slab of 124 mm, the cloud a ball 380 mm high.", "Pfosten 112 mm und Riegel 130 mm statt 60 mm, Längsholme 170 mm statt 80 mm, jeder lose Kollektor mit seinen Schienen eine Platte von 124 mm, die Wolke eine 380 mm hohe Kugel."),
        text("The three bearers are one plinth, the pack of four is one block, frame ring and back are one slab with the pane on its face. Each loose collector stays a figure of its own.", "Die drei Lagerhölzer sind ein Sockel, das Viererpaket ist ein Block, Rahmenring und Rückseite sind eine Platte mit der Scheibe auf dem Gesicht. Jeder lose Kollektor bleibt eine eigene Figur."),
        text("Braces, caps, stripes, rails, dirt bands.", "Streben, Kappen, Streifen, Schienen, Schmutzbänder."),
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
