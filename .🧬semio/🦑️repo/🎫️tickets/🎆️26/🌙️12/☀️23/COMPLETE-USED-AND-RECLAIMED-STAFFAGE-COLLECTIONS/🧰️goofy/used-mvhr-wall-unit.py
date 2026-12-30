"""🌬️ Goofy used residential heat recovery unit: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 used-mvhr-wall-unit.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-mvhr-wall-unit.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/used-mvhr-wall-unit"
PAINT, FOAM, PLATES, DUST, BLACK, WHITE, HOSE, DUCT, ZINC, RUBBER, GLASS, LABEL, PINE, SPRUCE = "painted-steel-aged", "epp-foam", "ps-plate", "filter-media-dusty", "pp-black", "pp-white", "pe-hose", "galv-duct", "galv", "epdm", "display-glass", "paper-label", "pallet-pine", "spruce"


def lip(k, id, sw, x, y, z, radius, r, near):
    """⭕ A closed hose lying about the mouth of a duct: centre, radius of its centre line, radius of the hose."""
    sections = []
    for turn in range(0, 361, 30):
        c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
        sections.append({"at": k.point("unit", (x + radius * c, y, z + radius * s)), "rx": r, "ry": r, "rotation": k.rotation("unit", (c, 0, s), (0, 1, 0))})
    k._both(id, "unit", sw, DUCT, "body", sections, (x, y, z), near)


def tube(k, id, x, z, middle, radius, wall, tall, flare):
    """🧻 An open duct stub: one standing band of sheet around its mouth; height of its middle, radius there, half wall, half height, flare in degrees."""
    sections, a = [], math.radians(flare)
    for turn in range(0, 361, 30):
        c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
        sections.append({"at": k.point("unit", (x + radius * c, middle, z + radius * s)), "rx": wall, "ry": tall, "exponent": 5, "rotation": k.rotation("unit", (c * math.cos(a), -math.sin(a), s * math.cos(a)), (c * math.sin(a), math.cos(a), s * math.sin(a)))})
    k._both(id, "unit", "sky", DUCT, "body", sections, (x, middle, z), {})


def foremost(k):
    """🥇 Ranks the parts in front and plan by their nearest point, as the engine does when the cover, the filter or the unit moves."""
    for id in k.centre:
        shape = k.flat[("f", id)][0]
        reach = [-9.0, -9.0]
        for section in shape["sections"]:
            x, y, z, w = section.get("rotation", (0, 0, 0, 1))
            across = (1 - 2 * (y * y + z * z), 2 * (x * y + z * w), 2 * (x * z - y * w))
            along = (2 * (x * y - z * w), 1 - 2 * (x * x + z * z), 2 * (y * z + x * w))
            for turn in range(0, 360, 10):
                c, s, e = math.cos(math.radians(turn)), math.sin(math.radians(turn)), 2 / section.get("exponent", 2)
                a, b = (math.copysign(abs(t) ** e, t) * r for t, r in ((c, section["rx"]), (s, section["ry"])))
                point = k.world(shape["bone"], [section["at"][i] + across[i] * a + along[i] * b for i in range(3)])
                reach = [max(reach[i], point[i]) for i in range(2)]
        k.centre[id] = (*reach, k.centre[id][2])


def character(k):
    k.pen = 0.10
    for tag, z, rz in (("a", -0.3275, 0.072), ("b", -0.164, 0.048), ("c", 0.0, 0.072), ("d", 0.164, 0.048), ("e", 0.3275, 0.072)):
        k.box("deck-" + tag, "pallet", "sunflower", PINE, 0.0, 0.131, z, 0.600, 0.013, rz)
    for row, x in (("rear", -0.5275), ("mid", 0.0), ("front", 0.5275)):
        k.box("stringer-" + row, "pallet", "shade", PINE, x, 0.107, 0.0, 0.072, 0.012, 0.400)
        for tag, z, rz in (("right", -0.348, 0.050), ("centre", 0.0, 0.072), ("left", 0.348, 0.050)):
            k.box("block-%s-%s" % (row, tag), "pallet", "shade", PINE, x, 0.060, z, 0.072, 0.036, rz)
    for tag, z, rz in (("right", -0.348, 0.052), ("centre", 0.0, 0.074), ("left", 0.348, 0.052)):
        k.box("skid-" + tag, "pallet", "sunflower", PINE, 0.0, 0.013, z, 0.600, 0.013, rz)
    k.box("stamp", "pallet", "cream", PINE, 0.0, 0.062, -0.398, 0.042, 0.018, 0.002)
    for tag, x in (("back", -0.220), ("front", 0.190)):
        k.box("bearer-" + tag, "pallet", "shade", SPRUCE, x, 0.184, 0.0, 0.034, 0.040, 0.380)
        k.bead("bearer-end-" + tag, "pallet", "cream", SPRUCE, (x, 0.184, -0.380), (0.020, 0.025, 0.004))
    k.box("wall-back", "unit", "cream", PAINT, -0.262, 0.640, 0.0, 0.018, 0.410, 0.370)
    k.box("wall-bottom", "unit", "cream", PAINT, -0.015, 0.243, 0.0, 0.265, 0.019, 0.350)
    k.box("wall-right", "unit", "cream", PAINT, -0.015, 0.632, -0.3565, 0.265, 0.408, 0.0185)
    k.box("wall-left", "unit", "cream", PAINT, -0.015, 0.632, 0.3565, 0.265, 0.408, 0.0185)
    k.box("roof", "unit", "cream", PAINT, -0.015, 1.054, 0.0, 0.265, 0.020, 0.375)
    k.box("foam", "unit", "shade", FOAM, -0.018, 0.648, 0.0, 0.230, 0.392, 0.345)
    k.box("fascia", "unit", "cream", PAINT, 0.244, 0.998, 0.0, 0.026, 0.076, 0.375)
    k.near["fascia"] = dict(e=0.50, p=0.002)
    k.egg("exchanger", "unit", "sky", PLATES, "y", [(0.338, 0.214, 0.014, 0.014), (0.346, 0.214, 0.022, 0.036), (0.396, 0.214, 0.028, 0.116), (0.446, 0.214, 0.029, 0.180), (0.468, 0.214, 0.029, 0.194), (0.560, 0.214, 0.029, 0.198), (0.652, 0.214, 0.029, 0.194), (0.674, 0.214, 0.029, 0.180), (0.724, 0.214, 0.028, 0.116), (0.774, 0.214, 0.022, 0.036), (0.782, 0.214, 0.014, 0.014)], exponent=4)
    for tag, y, half in (("1", 0.416, 0.096), ("2", 0.488, 0.156), ("3", 0.560, 0.162), ("4", 0.632, 0.156), ("5", 0.704, 0.096)):
        k.bar("plate-" + tag, "unit", "cream", PLATES, (0.236, y, -half), (0.236, y, half), 0.0125)
    for tag, z in (("right", -0.254), ("left", 0.254)):
        k.bead("fan-cover-" + tag, "unit", "ink", BLACK, (0.219, 0.352, z), (0.022, 0.082, 0.082))
        k.bar("fan-slot-up-" + tag, "unit", "cream", BLACK, (0.236, 0.316, z), (0.236, 0.388, z), 0.010)
        k.bar("fan-slot-across-" + tag, "unit", "cream", BLACK, (0.237, 0.352, z - 0.036), (0.237, 0.352, z + 0.036), 0.010)
    k.bend("lime-run", "unit", "cream", FOAM, [(0.214, 0.418, 0.150, 0.006), (0.214, 0.396, 0.140, 0.011), (0.214, 0.350, 0.132, 0.013), (0.214, 0.306, 0.124, 0.018), (0.214, 0.284, 0.122, 0.010)])
    k.box("filter-cap-fixed", "unit", "ink", BLACK, 0.276, 1.002, -0.190, 0.010, 0.035, 0.132)
    k.box("filter-slot", "unit", "ink", BLACK, 0.270, 1.002, 0.190, 0.004, 0.035, 0.132)
    for j, x in enumerate((0.120, 0.165, 0.210, 0.255, 0.300, 0.345, 0.390)):
        k.bar("pleat-%d" % (j + 1), "filter", "cream" if j % 2 else "shade", DUST, (x, 1.004, 0.092), (x, 1.004, 0.288), 0.024)
    k.box("filter-cap", "filter", "ink", BLACK, 0.4245, 1.004, 0.190, 0.0110, 0.037, 0.134)
    k.box("display", "unit", "sky", GLASS, 0.271, 1.002, -0.002, 0.004, 0.019, 0.038)
    k.box("label-ghost", "unit", "shade", LABEL, -0.128, 0.372, -0.376, 0.064, 0.040, 0.003)
    k.box("type-plate", "unit", "sunflower", LABEL, -0.158, 0.336, -0.379, 0.062, 0.038, 0.003)
    k.bend("scratch", "unit", "shade", PAINT, [(-0.140, 0.720, -0.374, 0.005), (-0.095, 0.790, -0.374, 0.010), (-0.010, 0.860, -0.374, 0.005)])
    k.bar("scuff", "unit", "shade", PAINT, (0.055, 0.300, -0.372), (0.175, 0.326, -0.372), 0.012, 0.007)
    k.bead("dust-edge", "unit", "shade", PAINT, (-0.256, 1.074, 0.010), (0.013, 0.004, 0.300))
    k.egg("trap", "unit", "cream", WHITE, "y", [(0.170, 0.100, 0.020, 0.020), (0.180, 0.100, 0.031, 0.031), (0.205, 0.100, 0.034, 0.034), (0.226, 0.100, 0.030, 0.030)], cz=0.150)
    k.bar("cut-hose", "unit", "grass", HOSE, (0.100, 0.178, 0.150), (0.100, 0.164, 0.150), 0.017)
    for tag, x, z, top, middle, tall in (("outdoor", -0.145, -0.190, 1.202, 1.144, 0.058), ("exhaust", -0.145, 0.190, 1.252, 1.169, 0.083), ("supply", 0.115, -0.190, 1.182, 1.134, 0.048), ("extract", 0.115, 0.190, 1.222, 1.154, 0.068)):
        k.egg("collar-" + tag, "unit", "ink", BLACK, "y", [(1.072, x, 0.086, 0.086), (1.077, x, 0.095, 0.095), (1.090, x, 0.095, 0.095), (1.096, x, 0.088, 0.088)], cz=z)
        tube(k, "duct-" + tag, x, z, middle, 0.081, 0.008, tall, 5)
        k.bead("well-" + tag, "unit", "ink", DUCT, (x, 1.099, z), (0.071, 0.006, 0.071), near=dict(e=-0.3))
        lip(k, "sawn-lip-" + tag, "cream", x, top, z, 0.086, 0.012, {})
    k.box("rail", "bracket", "sky", ZINC, -0.289, 1.022, 0.0, 0.009, 0.026, 0.300)
    for tag, z in (("right", -0.270), ("left", 0.270)):
        k.box("spacer-" + tag, "unit", "ink", RUBBER, -0.288, 0.275, z, 0.009, 0.026, 0.026)
    k.own("cover", "cover", "cream", PAINT, [(0.001, 0.014, 0.0120, 0.362), (0.032, 0.014, 0.014, 0.375), (0.668, 0.014, 0.014, 0.375), (0.699, 0.014, 0.0120, 0.362)], exponent=7)
    k.own("cover-lining", "cover", "shade", FOAM, [(0.048, 0.0275, 0.004, 0.315), (0.075, 0.0275, 0.005, 0.327), (0.625, 0.0275, 0.005, 0.327), (0.652, 0.0275, 0.004, 0.315)], exponent=7, near=dict(p=0.047))
    k.own_rope("cover-scuff-low", "cover", "shade", PAINT, (0.130, 0.006, -0.230), (0.200, 0.006, -0.110), 0.011, near=dict(e=-0.5, f=0.085))
    k.own_rope("cover-scuff-high", "cover", "shade", PAINT, (0.500, 0.006, 0.110), (0.540, 0.006, 0.260), 0.011, near=dict(e=-0.6, f=0.025))
    return (
        text("The character: a cream cupboard without its door looks out with a big sky-blue honeycomb belly and two black button eyes low in a cocoa face; four stubby blue pipes of unequal height with bright sawn lips stand on its head and a dusty accordion filter sticks out like a tongue.", "Der Charakter: Ein cremefarbener Schrank ohne Tür schaut mit einem großen himmelblauen Wabenbauch und zwei schwarzen Knopfaugen tief in einem kakaobraunen Gesicht heraus; vier blaue Rohrstummel ungleicher Höhe mit hellen Sägelippen stehen auf seinem Kopf, und ein staubiger Akkordeonfilter ragt wie eine Zunge hervor."),
        text("Casing walls 37 mm thick instead of 15 mm, the foam face 35 mm behind their edge instead of 10 mm; exchanger 396 mm wide instead of 340 mm; duct stubs flare to 184 mm with a lip hose of 24 mm; seven filter folds of 48 mm. Overall size of casing and pallet is the real one. Pen 0.10 (0.25 mm contour).", "Gehäusewände 37 mm dick statt 15 mm, die Schaumfront 35 mm hinter deren Kante statt 10 mm; Wärmetauscher 396 mm breit statt 340 mm; Rohrstummel weiten sich auf 184 mm mit einem Lippenschlauch von 24 mm; sieben Filterfalten von 48 mm. Gesamtmaße von Gehäuse und Palette sind die echten. Stift 0,10 (Kontur 0,25 mm)."),
        text("The casing is five soap-bar walls around one foam body, each duct an open tube of one round band with a dark well. Five cream hoses stand for the stacked plates. Traces of use: sawn stubs, missing cover leaning behind, dusty filter, cut green hose, forgotten rail, lime run, label ghost, scratch, two scuffs, dust edge.", "Das Gehäuse besteht aus fünf Seifenstückwänden um einen Schaumkörper, jeder Kanal ist ein offenes Rohr aus einem runden Band mit dunklem Schacht. Fünf cremefarbene Schläuche stehen für die gestapelten Platten. Gebrauchsspuren: abgesägte Stummel, fehlende, dahinter lehnende Abdeckung, staubiger Filter, abgeschnittener grüner Schlauch, vergessene Schiene, Kalkspur, Etikettenschatten, Kratzer, zwei Schrammen, Staubkante."),
        text("Air passages in the foam, holes in the roof under the stubs, spiral seams of the ducts, screws, print on the plates.", "Luftwege im Schaum, Löcher im Dach unter den Stummeln, Wickelfalze der Rohre, Schrauben, Aufdruck der Schilder."),
    )


def toy(k):
    k.pen = 0.075
    for tag, z, rz in (("right", -0.288, 0.110), ("centre", 0.0, 0.126), ("left", 0.288, 0.110)):
        k.box("deck-" + tag, "pallet", "sunflower", PINE, 0.0, 0.123, z, 0.600, 0.021, rz)
    for row, x in (("rear", -0.520), ("mid", 0.0), ("front", 0.520)):
        for tag, z, rz in (("right", -0.332, 0.060), ("centre", 0.0, 0.070), ("left", 0.332, 0.060)):
            k.box("block-%s-%s" % (row, tag), "pallet", "shade", PINE, x, 0.071, z, 0.078, 0.033, rz)
    for tag, z, rz in (("right", -0.332, 0.068), ("centre", 0.0, 0.074), ("left", 0.332, 0.068)):
        k.box("skid-" + tag, "pallet", "sunflower", PINE, 0.0, 0.020, z, 0.600, 0.020, rz)
    for tag, x in (("back", -0.215), ("front", 0.185)):
        k.box("bearer-" + tag, "pallet", "shade", SPRUCE, x, 0.184, 0.0, 0.044, 0.041, 0.380)
    k.box("wall-back", "unit", "cream", PAINT, -0.257, 0.640, 0.0, 0.023, 0.400, 0.365)
    k.box("wall-bottom", "unit", "cream", PAINT, -0.015, 0.248, 0.0, 0.265, 0.024, 0.345)
    k.box("wall-right", "unit", "cream", PAINT, -0.015, 0.628, -0.351, 0.265, 0.404, 0.024)
    k.box("wall-left", "unit", "cream", PAINT, -0.015, 0.628, 0.351, 0.265, 0.404, 0.024)
    k.box("roof", "unit", "cream", PAINT, -0.015, 1.049, 0.0, 0.265, 0.025, 0.375)
    k.box("foam", "unit", "shade", FOAM, -0.020, 0.650, 0.0, 0.225, 0.385, 0.336)
    k.box("fascia", "unit", "cream", PAINT, 0.238, 0.994, 0.0, 0.032, 0.080, 0.375)
    k.near["fascia"] = dict(e=0.50, p=0.002)
    k.egg("exchanger", "unit", "sky", PLATES, "y", [(0.332, 0.210, 0.016, 0.018), (0.342, 0.210, 0.028, 0.044), (0.440, 0.210, 0.033, 0.188), (0.466, 0.210, 0.034, 0.204), (0.648, 0.210, 0.034, 0.204), (0.674, 0.210, 0.033, 0.188), (0.772, 0.210, 0.028, 0.044), (0.782, 0.210, 0.016, 0.018)], exponent=4)
    for tag, y, half in (("low", 0.452, 0.118), ("mid", 0.557, 0.158), ("high", 0.662, 0.118)):
        k.bar("plate-" + tag, "unit", "cream", PLATES, (0.226, y, -half), (0.226, y, half), 0.021)
    for tag, z in (("right", -0.242), ("left", 0.242)):
        k.bead("fan-cover-" + tag, "unit", "ink", BLACK, (0.216, 0.352, z), (0.028, 0.078, 0.078))
    k.box("filter-cap-fixed", "unit", "ink", BLACK, 0.273, 0.999, -0.194, 0.012, 0.040, 0.132)
    k.box("filter-slot", "unit", "ink", BLACK, 0.270, 0.999, 0.194, 0.004, 0.040, 0.132)
    for j, x in enumerate((0.132, 0.198, 0.264, 0.330, 0.390)):
        k.bar("pleat-%d" % (j + 1), "filter", "cream" if j % 2 else "shade", DUST, (x, 1.004, 0.102), (x, 1.004, 0.286), 0.033)
    k.box("filter-cap", "filter", "ink", BLACK, 0.422, 1.004, 0.194, 0.014, 0.043, 0.134)
    k.box("display", "unit", "sky", GLASS, 0.271, 0.999, 0.0, 0.005, 0.028, 0.044)
    k.box("type-plate", "unit", "sunflower", LABEL, -0.140, 0.350, -0.377, 0.078, 0.050, 0.004)
    k.bar("scratch", "unit", "shade", PAINT, (-0.130, 0.735, -0.366), (0.000, 0.850, -0.366), 0.016, 0.011)
    k.bar("trap", "unit", "cream", WHITE, (0.090, 0.206, 0.150), (0.090, 0.184, 0.150), 0.032)
    for tag, x, z, top, middle, tall in (("outdoor", -0.145, -0.188, 1.198, 1.132, 0.066), ("exhaust", -0.145, 0.188, 1.248, 1.157, 0.091), ("supply", 0.115, -0.188, 1.178, 1.122, 0.056), ("extract", 0.115, 0.188, 1.218, 1.142, 0.076)):
        tube(k, "duct-" + tag, x, z, middle, 0.080, 0.012, tall, 5)
        k.bead("well-" + tag, "unit", "ink", DUCT, (x, 1.082, z), (0.068, 0.007, 0.068), near=dict(e=-0.3))
        lip(k, "sawn-lip-" + tag, "cream", x, top, z, 0.085, 0.016, {})
    k.box("rail", "bracket", "sky", ZINC, -0.288, 1.020, 0.0, 0.010, 0.030, 0.300)
    k.own("cover", "cover", "cream", PAINT, [(0.001, 0.014, 0.0125, 0.360), (0.036, 0.014, 0.0145, 0.375), (0.664, 0.014, 0.0145, 0.375), (0.699, 0.014, 0.0125, 0.360)], exponent=7)
    k.own("cover-lining", "cover", "shade", FOAM, [(0.060, 0.0280, 0.005, 0.300), (0.090, 0.0280, 0.007, 0.314), (0.610, 0.0280, 0.007, 0.314), (0.640, 0.0280, 0.005, 0.300)], exponent=7, near=dict(p=0.060))
    k.own_bead("cover-scuff", "cover", "shade", PAINT, (0.510, 0.000, 0.170), (0.022, 0.005, 0.095), near=dict(e=-0.6, f=0.030))
    return (
        text("The toy: a cream box with a cocoa face, a blue honeycomb belly with three cream stripes, two black button eyes, four blue pipe stubs with cream lips and a striped filter tongue, on a yellow pallet.", "Das Spielzeug: eine cremefarbene Kiste mit kakaobraunem Gesicht, blauem Wabenbauch mit drei hellen Streifen, zwei schwarzen Knopfaugen, vier blauen Rohrstummeln mit hellen Lippen und gestreifter Filterzunge, auf einer gelben Palette."),
        text("Casing walls 48 mm, exchanger 408 mm wide, stubs 188 mm with a lip hose of 32 mm, filter folds 66 mm, bearers 88 mm wide, scratch 32 mm. Pen 0.075 (0.19 mm contour).", "Gehäusewände 48 mm, Wärmetauscher 408 mm breit, Stummel 188 mm mit einem Lippenschlauch von 32 mm, Filterfalten 66 mm, Kanthölzer 88 mm breit, Kratzer 32 mm. Stift 0,075 (Kontur 0,19 mm)."),
        text("Hollow casing of five walls around the foam. Three deck boards stand for five, three plates for five, five filter folds for seven; trap and hose are one drop, collars belong to the stubs. Traces: sawn stubs, leaning cover, dusty filter, forgotten rail, one scratch, one scuff on the cover.", "Hohles Gehäuse aus fünf Wänden um den Schaum. Drei Deckbretter stehen für fünf, drei Platten für fünf, fünf Filterfalten für sieben; Siphon und Schlauch sind ein Tropfen, die Stutzen gehören zu den Stummeln. Spuren: abgesägte Stummel, lehnende Abdeckung, staubiger Filter, vergessene Schiene, ein Kratzer, eine Schramme auf der Abdeckung."),
        text("Crosses of the fan covers, lime run, label ghost, dust edge, pallet stamp, end grain, stringers, wall spacers.", "Kreuze der Ventilatordeckel, Kalkspur, Etikettenschatten, Staubkante, Palettenstempel, Hirnholz, Querbretter, Wandabstandhalter."),
    )


def pictogram(k):
    k.pen = 0.05
    k.box("deck", "pallet", "sunflower", PINE, 0.0, 0.114, 0.0, 0.600, 0.030, 0.400)
    for row, x in (("rear", -0.462), ("mid", 0.0), ("front", 0.462)):
        for tag, z in (("right", -0.285), ("left", 0.285)):
            k.box("block-%s-%s" % (row, tag), "pallet", "shade", PINE, x, 0.044, z, 0.090, 0.044, 0.085)
    for tag, x in (("back", -0.205), ("front", 0.175)):
        k.box("bearer-" + tag, "pallet", "shade", SPRUCE, x, 0.184, 0.0, 0.055, 0.044, 0.375)
    k.box("wall-back", "unit", "cream", PAINT, -0.250, 0.635, 0.0, 0.030, 0.395, 0.360)
    k.box("wall-bottom", "unit", "cream", PAINT, -0.015, 0.254, 0.0, 0.265, 0.030, 0.340)
    k.box("wall-right", "unit", "cream", PAINT, -0.015, 0.624, -0.344, 0.265, 0.400, 0.031)
    k.box("wall-left", "unit", "cream", PAINT, -0.015, 0.624, 0.344, 0.265, 0.400, 0.031)
    k.box("roof", "unit", "cream", PAINT, -0.015, 1.043, 0.0, 0.265, 0.031, 0.375)
    k.box("foam", "unit", "shade", FOAM, -0.025, 0.650, 0.0, 0.220, 0.380, 0.325)
    k.box("fascia", "unit", "cream", PAINT, 0.230, 0.986, 0.0, 0.040, 0.088, 0.375)
    k.near["fascia"] = dict(e=0.50, p=0.002)
    k.egg("exchanger", "unit", "sky", PLATES, "y", [(0.336, 0.205, 0.022, 0.026), (0.352, 0.205, 0.034, 0.056), (0.458, 0.205, 0.040, 0.210), (0.682, 0.205, 0.040, 0.210), (0.788, 0.205, 0.034, 0.056), (0.804, 0.205, 0.022, 0.026)], exponent=4)
    for tag, z in (("right", -0.232), ("left", 0.232)):
        k.bead("fan-cover-" + tag, "unit", "ink", BLACK, (0.212, 0.364, z), (0.034, 0.074, 0.074))
    k.box("filter-cap-fixed", "unit", "ink", BLACK, 0.269, 0.990, -0.194, 0.015, 0.042, 0.130)
    k.box("filter-slot", "unit", "ink", BLACK, 0.270, 0.990, 0.194, 0.006, 0.042, 0.130)
    for tag, x, sw in (("inner", 0.140, "shade"), ("mid", 0.232, "cream"), ("outer", 0.324, "shade")):
        k.bar("pleat-" + tag, "filter", sw, DUST, (x, 1.004, 0.112), (x, 1.004, 0.276), 0.046)
    k.box("filter-cap", "filter", "ink", BLACK, 0.395, 1.004, 0.194, 0.030, 0.050, 0.136)
    k.box("type-plate", "unit", "sunflower", LABEL, -0.125, 0.372, -0.376, 0.092, 0.062, 0.006)
    k.bar("trap", "unit", "cream", WHITE, (0.000, 0.206, 0.150), (0.000, 0.188, 0.150), 0.040)
    for tag, x, z, middle, tall in (("outdoor", -0.146, -0.186, 1.134, 0.072), ("exhaust", -0.146, 0.186, 1.163, 0.100), ("supply", 0.116, -0.186, 1.122, 0.060), ("extract", 0.116, 0.186, 1.146, 0.084)):
        tube(k, "duct-" + tag, x, z, middle, 0.079, 0.021, tall, 5)
        k.bead("well-" + tag, "unit", "ink", DUCT, (x, 1.080, z), (0.060, 0.008, 0.060), near=dict(e=-0.3))
    k.box("rail", "bracket", "sky", ZINC, -0.284, 1.012, 0.0, 0.014, 0.036, 0.300)
    k.own("cover", "cover", "cream", PAINT, [(0.001, 0.017, 0.014, 0.355), (0.045, 0.017, 0.018, 0.375), (0.655, 0.017, 0.018, 0.375), (0.699, 0.017, 0.014, 0.355)], exponent=7)
    k.own_bead("cover-scuff", "cover", "shade", PAINT, (0.500, 0.000, 0.160), (0.032, 0.006, 0.110), near=dict(e=-0.6, f=0.030))
    return (
        text("The pictogram: a cream box with a cocoa opening, a blue honeycomb, two black dots, four blue pipe stubs of unequal height and a filter tongue, its cover leaning behind.", "Das Piktogramm: eine cremefarbene Kiste mit kakaobrauner Öffnung, blauer Wabe, zwei schwarzen Punkten, vier blauen Rohrstummeln ungleicher Höhe und einer Filterzunge, dahinter lehnt die Abdeckung."),
        text("Casing walls 62 mm, exchanger 420 mm wide, stubs 200 mm with walls of 42 mm, filter folds 92 mm, bearers 110 mm wide, label 184 x 124 mm, cover 36 mm. Pen 0.05 (0.125 mm contour).", "Gehäusewände 62 mm, Wärmetauscher 420 mm breit, Stummel 200 mm mit Wänden von 42 mm, Filterfalten 92 mm, Kanthölzer 110 mm breit, Schild 184 x 124 mm, Abdeckung 36 mm. Stift 0,05 (Kontur 0,125 mm)."),
        text("The pallet is one slab on six blocks, the sawn lip belongs to the tube, three folds stand for the filter. Traces: sawn stubs, leaning cover with one scuff, dusty filter, forgotten rail.", "Die Palette ist eine Platte auf sechs Klötzen, die Sägelippe gehört zum Rohr, drei Falten stehen für den Filter. Spuren: abgesägte Stummel, lehnende Abdeckung mit einer Schramme, staubiger Filter, vergessene Schiene."),
        text("Plates of the exchanger, display, scratch, lining of the cover, skids and every smaller part.", "Platten des Wärmetauschers, Anzeige, Kratzer, Futter der Abdeckung, Kufen und alle kleineren Teile."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("pallet", "pallet", "sunflower", PINE, 0.0, 0.072, 0.0, 0.600, 0.072, 0.400)
    k.box("bearers", "pallet", "shade", SPRUCE, -0.015, 0.180, 0.0, 0.215, 0.050, 0.350)
    k.box("casing", "unit", "cream", PAINT, -0.018, 0.649, 0.0, 0.262, 0.425, 0.375)
    k.box("open-front", "unit", "shade", FOAM, 0.243, 0.588, 0.0, 0.014, 0.300, 0.300)
    k.egg("exchanger", "unit", "sky", PLATES, "y", [(0.350, 0.250, 0.012, 0.034), (0.468, 0.250, 0.020, 0.218), (0.708, 0.250, 0.020, 0.218), (0.826, 0.250, 0.012, 0.034)], exponent=4)
    k.bar("filter", "filter", "shade", DUST, (0.150, 0.985, 0.190), (0.335, 0.985, 0.190), 0.066)
    k.box("filter-cap", "filter", "ink", BLACK, 0.385, 0.985, 0.190, 0.050, 0.074, 0.140)
    for tag, x, z, middle, tall in (("outdoor", -0.150, -0.190, 1.135, 0.076), ("exhaust", -0.150, 0.190, 1.161, 0.102), ("supply", 0.112, -0.190, 1.124, 0.064), ("extract", 0.112, 0.190, 1.148, 0.088)):
        tube(k, "duct-" + tag, x, z, middle, 0.080, 0.032, tall, 4)
        k.bead("well-" + tag, "unit", "ink", DUCT, (x, 1.080, z), (0.050, 0.008, 0.050), near=dict(e=-0.3))
    k.own("cover", "cover", "cream", PAINT, [(0.002, 0.038, 0.030, 0.345), (0.070, 0.038, 0.038, 0.375), (0.630, 0.038, 0.038, 0.375), (0.698, 0.038, 0.030, 0.345)], exponent=7)
    return (
        text("The confetti: a cream block with a blue honeycomb in a cocoa window, four blue pipe stubs on its head and a black filter tongue, on a yellow slab.", "Das Konfetti: ein cremefarbener Block mit blauer Wabe im kakaobraunen Fenster, vier blauen Rohrstummeln auf dem Kopf und einer schwarzen Filterzunge, auf einer gelben Platte."),
        text("Exchanger 436 mm wide, stubs 228 mm, filter 132 mm high with a cap of 148 mm, cover 76 mm. Pen 0.04 (0.1 mm contour), the thinnest that prints.", "Wärmetauscher 436 mm breit, Stummel 228 mm, Filter 132 mm hoch mit einer Kappe von 148 mm, Abdeckung 76 mm. Stift 0,04 (Kontur 0,1 mm), der dünnste, der druckt."),
        text("The pallet is one slab, both bearers are one pad, the casing is one block with the open front as a cocoa window. Traces: sawn stubs of unequal height, the pulled filter and the leaning cover.", "Die Palette ist eine Platte, beide Kanthölzer sind ein Polster, das Gehäuse ist ein Block mit der offenen Front als kakaobraunem Fenster. Spuren: abgesägte Stummel ungleicher Höhe, der gezogene Filter und die lehnende Abdeckung."),
        text("Fan covers, second filter cap, label, rail, trap, scuffs and every smaller part.", "Ventilatordeckel, zweite Filterkappe, Schild, Schiene, Siphon, Schrammen und alle kleineren Teile."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    foremost(k)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
