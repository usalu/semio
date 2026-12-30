"""🪟 Goofy reclaimed roof window: every number placed by hand (pallet and rest in rest-pose metres: ahead, up, left; window in the frame of its bone: up the window, towards the room, left).

Usage: python3 reclaimed-roof-window.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/reclaimed-roof-window.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from c_kit import LIMB, n
from objects_board import Board, text

SLUG = "🧱️components/reclaimed-roof-window"
PINE, COAT, GLASS, STEEL, ANODISED, PALLET = "pine-lacquered", "aluminium-coated", "glass", "steel-galvanised", "aluminium-anodised", "softwood-weathered"
PIVOT = (0.4619, 0.7348)


def lean(k, id, bone, sw, mat, rows, exponent=2):
    """🪜 A stack of sections up the window: rows of (up, towards the room, left, half depth, half width) in the frame of the bone."""
    sections = [{"at": [n(u), n(v), n(w)], "rx": n(rv), "ry": n(rw), **({"exponent": exponent} if exponent != 2 else {}), "rotation": LIMB} for u, v, w, rv, rw in rows]
    k._both(id, bone, sw, mat, "body", sections, k.world(bone, tuple(sum(row[i] for row in rows) / len(rows) for i in range(3))), None)


def span(k, id, bone, sw, mat, rows, exponent=7):
    """↔️ A stack of sections across the window: rows of (left, up, towards the room, half height, half depth) in the frame of the bone."""
    sections = [{"at": [n(u), n(v), n(w)], "rx": n(ru), "ry": n(rv), **({"exponent": exponent} if exponent != 2 else {})} for w, u, v, ru, rv in rows]
    k._both(id, bone, sw, mat, "body", sections, k.world(bone, tuple(sum(row[i] for row in rows) / len(rows) for i in (1, 2, 0))), None)


def stave(k, id, bone, sw, mat, w, v, u0, u1, rv, rw):
    """🧼 A soap bar up the window between two heights."""
    lean(k, id, bone, sw, mat, [(u0, v, w, rv * 0.95, rw * 0.95), (u0 + 0.03, v, w, rv, rw), (u1 - 0.03, v, w, rv, rw), (u1, v, w, rv * 0.95, rw * 0.95)], exponent=7)


def plank(k, id, bone, sw, mat, u, v, w0, w1, ru, rv):
    """🧼 A soap bar across the window between two sides."""
    span(k, id, bone, sw, mat, [(w0, u, v, ru * 0.95, rv * 0.95), (w0 + 0.03, u, v, ru, rv), (w1 - 0.03, u, v, ru, rv), (w1, u, v, ru * 0.95, rv * 0.95)])


def character(k):
    for tag, x, rx in (("rear", 0.05, 0.05), ("mid", 0.40, 0.0725), ("front", 0.75, 0.05)):
        k.box("runner-" + tag, "pallet", "shade", PALLET, x, 0.04, 0.0, rx, 0.04, 0.60)
    for tag, x, rx in (("1", 0.0725, 0.0725), ("2", 0.236, 0.05), ("3", 0.40, 0.0725), ("4", 0.564, 0.05)):
        k.box("deck-" + tag, "pallet", "sunflower", PALLET, x, 0.109, 0.0, rx, 0.035, 0.60)
    k.egg("deck-5", "pallet", "sunflower", PALLET, "z", [(-0.60, 0.7275, 0.070, 0.034), (-0.57, 0.7275, 0.0725, 0.035), (0.47, 0.7275, 0.0725, 0.035), (0.52, 0.722, 0.067, 0.035), (0.56, 0.706, 0.051, 0.035), (0.60, 0.690, 0.035, 0.034)], exponent=7, cz=0.109)
    k.bead("break", "pallet", "cream", PALLET, (0.748, 0.109, 0.568), (0.012, 0.027, 0.030))
    for tag, z in (("right", -0.25), ("left", 0.25)):
        k.bar("base-" + tag, "rest", "shade", PALLET, (0.05, 0.172, z), (0.43, 0.172, z), 0.028)
        k.bar("brace-" + tag, "rest", "shade", PALLET, (0.070, 0.185, z), (0.268, 1.000, z), 0.030)
        k.bar("post-" + tag, "rest", "shade", PALLET, (0.475, 0.186, z), (0.248, 1.257, z), 0.035)
    k.bar("rail-lower", "rest", "shade", PALLET, (0.368, 0.425, -0.27), (0.368, 0.425, 0.27), 0.030)
    k.bar("rail-upper", "rest", "shade", PALLET, (0.222, 1.105, -0.27), (0.222, 1.105, 0.27), 0.030)
    k.box("cleat", "rest", "shade", PALLET, 0.677, 0.169, 0.0, 0.030, 0.025, 0.45)
    for tag, s in (("right", -1), ("left", 1)):
        stave(k, "jamb-" + tag, "frame", "sunflower", PINE, s * 0.360, -0.050, 0.0, 1.18, 0.050, 0.030)
        stave(k, "frame-cover-" + tag, "frame", "cream", COAT, s * 0.357, -0.105, 0.0, 1.18, 0.020, 0.033)
        k.own_bead("bracket-bottom-" + tag, "frame", "sky", STEEL, (0.125, -0.046, s * 0.432), (0.050, 0.022, 0.042))
        k.own_bead("bracket-top-" + tag, "frame", "sky", STEEL, (1.055, -0.046, s * 0.432), (0.050, 0.022, 0.042))
        stave(k, "sash-stile-" + tag, "sash", "sunflower", PINE, s * 0.297, 0.0, -0.55, 0.55, 0.028, 0.030)
        stave(k, "sash-cover-" + tag, "sash", "shade", COAT, s * 0.297, -0.036, -0.55, 0.55, 0.012, 0.030)
    plank(k, "head", "frame", "sunflower", PINE, 1.150, -0.050, -0.33, 0.33, 0.030, 0.050)
    plank(k, "sill", "frame", "sunflower", PINE, 0.030, -0.045, -0.33, 0.33, 0.030, 0.045)
    plank(k, "sill-cover", "frame", "cream", COAT, 0.025, -0.105, -0.324, 0.324, 0.025, 0.020)
    span(k, "hood", "frame", "cream", COAT, [(-0.39, 1.122, -0.114, 0.052, 0.020), (-0.37, 1.122, -0.115, 0.058, 0.023), (0.20, 1.122, -0.115, 0.058, 0.023), (0.27, 1.118, -0.112, 0.055, 0.021), (0.32, 1.108, -0.104, 0.044, 0.014), (0.39, 1.100, -0.100, 0.036, 0.011)], exponent=4)
    k.own_bead("hood-dent", "frame", "shade", COAT, (1.106, -0.124, 0.335), (0.028, 0.004, 0.040))
    k.wheel("pivot-right", "frame", "sky", STEEL, (*PIVOT, -0.432), 0.040, 0.040, 0.050)
    k.wheel("pivot-left", "frame", "sky", STEEL, (*PIVOT, 0.415), 0.040, 0.040, 0.030)
    lean(k, "flashing-right", "frame", "shade", COAT, [(0.24, -0.080, -0.435, 0.022, 0.036), (0.27, -0.080, -0.435, 0.025, 0.040), (0.92, -0.080, -0.435, 0.025, 0.040), (0.95, -0.080, -0.435, 0.022, 0.036)], exponent=7)
    lean(k, "flashing-left", "frame", "shade", COAT, [(0.715, -0.080, 0.403, 0.018, 0.010), (0.750, -0.080, 0.418, 0.024, 0.026), (0.790, -0.080, 0.435, 0.025, 0.040), (0.950, -0.080, 0.435, 0.025, 0.040), (0.980, -0.080, 0.435, 0.022, 0.036)], exponent=7)
    k.own_bend("collar-shred", "frame", "ink", PINE, [(0.470, -0.028, -0.395, 0.012), (0.420, -0.025, -0.408, 0.015), (0.360, -0.018, -0.414, 0.016), (0.310, -0.008, -0.408, 0.011)])
    k.own_rope("staple-lower", "frame", "ink", STEEL, (0.488, -0.042, -0.392), (0.488, -0.014, -0.392), 0.012)
    k.own_rope("staple-upper", "frame", "ink", STEEL, (0.780, -0.040, -0.392), (0.780, -0.012, -0.392), 0.012)
    plank(k, "sash-rail-top", "sash", "sunflower", PINE, 0.520, 0.0, -0.267, 0.267, 0.030, 0.028)
    plank(k, "sash-rail-bottom", "sash", "sunflower", PINE, -0.520, 0.0, -0.267, 0.267, 0.030, 0.028)
    plank(k, "sash-cover-top", "sash", "shade", COAT, 0.520, -0.036, -0.267, 0.267, 0.030, 0.012)
    plank(k, "sash-cover-bottom", "sash", "shade", COAT, -0.515, -0.036, -0.267, 0.267, 0.040, 0.012)
    stave(k, "glass", "sash", "sky", GLASS, 0.0, -0.014, -0.50, 0.50, 0.012, 0.275)
    lean(k, "dirt-run-long", "sash", "shade", GLASS, [(0.500, -0.030, -0.100, 0.003, 0.022), (0.300, -0.030, -0.105, 0.004, 0.025), (0.100, -0.030, -0.098, 0.004, 0.026), (0.020, -0.030, -0.100, 0.004, 0.040), (-0.040, -0.030, -0.100, 0.004, 0.042), (-0.085, -0.030, -0.100, 0.003, 0.020)])
    lean(k, "dirt-run-short", "sash", "shade", GLASS, [(0.500, -0.030, 0.130, 0.003, 0.022), (0.360, -0.030, 0.135, 0.004, 0.025), (0.270, -0.030, 0.130, 0.004, 0.036), (0.220, -0.030, 0.130, 0.004, 0.038), (0.180, -0.030, 0.130, 0.003, 0.018)])
    k.own_rope("control-bar", "sash", "cream", ANODISED, (0.512, 0.042, -0.28), (0.512, 0.042, 0.28), 0.020)
    k.own_rope("bar-worn", "sash", "sky", ANODISED, (0.512, 0.042, -0.08), (0.512, 0.042, 0.08), 0.024)
    return (
        text("The character: a fat-framed roof window with a cream hood and a sky pane leans in a cocoa A-rest on a sunny pallet, four blue bracket ears and two pivot stubs sticking out of its yellow jambs.", "Die Figur: ein dickrahmiges Dachfenster mit cremeweißer Haube und himmelblauer Scheibe lehnt in einem kakaobraunen A-Bock auf einer sonnengelben Palette, vier blaue Winkelohren und zwei Drehzapfen ragen aus den gelben Blendrahmen."),
        text("Jambs 60 mm wide instead of 32 mm, covers 40 mm thick instead of 12 mm, hood 46 mm thick instead of 25 mm, bracket ears 100 by 84 mm and 44 mm thick, pivot hinges grown into stubs 80 mm across that stick 95 mm out of the right jamb, rest timbers as hoses of 56 to 70 mm, pallet deck 70 mm thick instead of 22 mm; the outer box is the realistic one.", "Blendrahmen 60 mm statt 32 mm breit, Abdeckungen 40 mm statt 12 mm dick, Haube 46 mm statt 25 mm dick, Winkelohren 100 auf 84 mm und 44 mm dick, Schwinglager zu Zapfen von 80 mm gewachsen, die rechts 95 mm aus dem Rahmen ragen, Bockhölzer als Schläuche von 56 bis 70 mm, Palettendeck 70 mm statt 22 mm dick; der Außenkasten ist der realistische."),
        text("Each member is one soap bar; the pallet is five deck boards on three cocoa runners. Traces of use: the left end of the hood pressed in, drawn squeezed and sagging with a cocoa shadow; the long cocoa flashing strip on the right and the short slant-cut one on the left; two cocoa dirt runs with fat drops down the pane; an ink shred of the underlay collar under one of two ink staples on the right jamb; the control bar worn blue in the middle; the front deck board with its corner bitten off and a cream break.", "Jedes Holz ist ein Seifenstück; die Palette besteht aus fünf Deckbrettern auf drei kakaobraunen Kufen. Gebrauchsspuren: das eingedrückte linke Haubenende, gequetscht und hängend gezeichnet mit kakaobraunem Schatten; der lange kakaobraune Eindeckstreifen rechts und der kurze schräg geschnittene links; zwei kakaobraune Schmutzläufer mit dicken Tropfen auf der Scheibe; ein Tuschefetzen der Unterdeckmanschette unter einer von zwei Tuscheklammern am rechten Blendrahmen; die in der Mitte blau blank gegriffene Griffleiste; das vordere Deckbrett mit abgebissener Ecke und cremeweißem Bruch."),
        text("Second pane, spacer and edge seal, bar flap, gaskets, catch, screws, pallet blocks and stringers.", "Zweite Scheibe, Abstandhalter und Randverbund, Lüftungsklappe, Dichtungen, Verschluss, Schrauben, Palettenklötze und Längsbretter."),
    )


def toy(k):
    k.pen = 0.12
    for tag, x, rx in (("rear", 0.055, 0.055), ("mid", 0.40, 0.075), ("front", 0.745, 0.055)):
        k.box("runner-" + tag, "pallet", "shade", PALLET, x, 0.04, 0.0, rx, 0.04, 0.60)
    k.box("deck-1", "pallet", "sunflower", PALLET, 0.105, 0.109, 0.0, 0.105, 0.035, 0.60)
    k.box("deck-3", "pallet", "sunflower", PALLET, 0.400, 0.109, 0.0, 0.105, 0.035, 0.60)
    k.egg("deck-5", "pallet", "sunflower", PALLET, "z", [(-0.60, 0.695, 0.100, 0.034), (-0.56, 0.695, 0.105, 0.035), (0.44, 0.695, 0.105, 0.035), (0.50, 0.686, 0.096, 0.035), (0.56, 0.664, 0.074, 0.035), (0.60, 0.645, 0.055, 0.034)], exponent=7, cz=0.109)
    for tag, z in (("right", -0.25), ("left", 0.25)):
        k.bar("brace-" + tag, "rest", "shade", PALLET, (0.072, 0.190, z), (0.266, 0.995, z), 0.032)
        k.bar("post-" + tag, "rest", "shade", PALLET, (0.474, 0.187, z), (0.247, 1.256, z), 0.036)
    k.box("cleat", "rest", "shade", PALLET, 0.690, 0.174, 0.0, 0.040, 0.030, 0.45)
    for tag, s in (("right", -1), ("left", 1)):
        stave(k, "jamb-" + tag, "frame", "sunflower", PINE, s * 0.355, -0.050, 0.0, 1.18, 0.050, 0.035)
        stave(k, "frame-cover-" + tag, "frame", "cream", COAT, s * 0.350, -0.105, 0.0, 1.18, 0.022, 0.040)
        k.own_bead("bracket-bottom-" + tag, "frame", "sky", STEEL, (0.130, -0.046, s * 0.435), (0.055, 0.025, 0.045))
        k.own_bead("bracket-top-" + tag, "frame", "sky", STEEL, (1.050, -0.046, s * 0.435), (0.055, 0.025, 0.045))
        stave(k, "sash-stile-" + tag, "sash", "sunflower", PINE, s * 0.285, 0.0, -0.55, 0.55, 0.028, 0.035)
        stave(k, "sash-cover-" + tag, "sash", "shade", COAT, s * 0.280, -0.036, -0.55, 0.55, 0.013, 0.040)
    plank(k, "sill-cover", "frame", "cream", COAT, 0.035, -0.095, -0.31, 0.31, 0.035, 0.030)
    span(k, "hood", "frame", "cream", COAT, [(-0.39, 1.118, -0.100, 0.056, 0.034), (-0.36, 1.118, -0.100, 0.062, 0.038), (0.19, 1.118, -0.100, 0.062, 0.038), (0.27, 1.112, -0.095, 0.058, 0.034), (0.33, 1.100, -0.085, 0.045, 0.022), (0.39, 1.092, -0.080, 0.038, 0.018)], exponent=4)
    k.own_bead("hood-dent", "frame", "shade", COAT, (1.098, -0.118, 0.335), (0.032, 0.005, 0.040))
    k.wheel("pivot-right", "frame", "sky", STEEL, (*PIVOT, -0.440), 0.048, 0.048, 0.055)
    k.wheel("pivot-left", "frame", "sky", STEEL, (*PIVOT, 0.420), 0.048, 0.048, 0.035)
    lean(k, "flashing-right", "frame", "shade", COAT, [(0.23, -0.080, -0.440, 0.024, 0.040), (0.26, -0.080, -0.440, 0.027, 0.045), (0.92, -0.080, -0.440, 0.027, 0.045), (0.95, -0.080, -0.440, 0.024, 0.040)], exponent=7)
    lean(k, "flashing-left", "frame", "shade", COAT, [(0.700, -0.080, 0.405, 0.020, 0.012), (0.745, -0.080, 0.422, 0.026, 0.030), (0.790, -0.080, 0.440, 0.027, 0.045), (0.950, -0.080, 0.440, 0.027, 0.045), (0.980, -0.080, 0.440, 0.024, 0.040)], exponent=7)
    k.own_bend("collar-shred", "frame", "ink", PINE, [(0.480, -0.030, -0.398, 0.018), (0.420, -0.026, -0.412, 0.021), (0.350, -0.018, -0.418, 0.022), (0.295, -0.008, -0.412, 0.016)])
    plank(k, "sash-rail-top", "sash", "sunflower", PINE, 0.515, 0.0, -0.25, 0.25, 0.035, 0.028)
    plank(k, "sash-rail-bottom", "sash", "sunflower", PINE, -0.515, 0.0, -0.25, 0.25, 0.035, 0.028)
    plank(k, "sash-cover-bottom", "sash", "shade", COAT, -0.505, -0.036, -0.24, 0.24, 0.045, 0.013)
    stave(k, "glass", "sash", "sky", GLASS, 0.0, -0.014, -0.50, 0.50, 0.012, 0.255)
    lean(k, "dirt-run-long", "sash", "shade", GLASS, [(0.500, -0.031, -0.080, 0.004, 0.034), (0.280, -0.031, -0.086, 0.005, 0.040), (0.080, -0.031, -0.078, 0.005, 0.042), (0.000, -0.031, -0.080, 0.005, 0.058), (-0.070, -0.031, -0.080, 0.005, 0.060), (-0.125, -0.031, -0.080, 0.004, 0.030)])
    k.own_rope("control-bar", "sash", "cream", ANODISED, (0.512, 0.040, -0.27), (0.512, 0.040, 0.27), 0.024)
    return (
        text("The toy: the fat roof window with hood, pane and bracket ears in its cocoa rest on the yellow pallet, every main part of the 1:50 figure with calmer outlines.", "Das Spielzeug: das dicke Dachfenster mit Haube, Scheibe und Winkelohren in seinem kakaobraunen Bock auf der gelben Palette, jedes Hauptteil der 1:50-Figur mit ruhigeren Umrissen."),
        text("Proportions of 1:50; jambs 70 mm and covers 80 mm wide, hood 76 mm thick, bracket ears 110 by 90 mm, pivot stubs 96 mm across, flashing strips 90 mm wide, collar shred a hose of 40 mm and the dirt run 80 mm wide with a drop of 120 mm so that each survives the contour; pen 0.12 (0.3 mm contour) because the figure is 13 mm on paper.", "Proportionen wie 1:50; Blendrahmen 70 mm und Abdeckungen 80 mm breit, Haube 76 mm dick, Winkelohren 110 auf 90 mm, Drehzapfen 96 mm, Eindeckstreifen 90 mm breit, Manschettenfetzen ein Schlauch von 40 mm und der Schmutzläufer 80 mm breit mit einem Tropfen von 120 mm, damit jedes die Kontur übersteht; Stift 0,12 (0,3 mm Kontur), weil die Figur 13 mm auf dem Papier misst."),
        text("Deck of three boards instead of five; frame head merged into the hood, frame sill into its cover, the upper sash cover into the rail, the worn middle into the control bar. Traces of use: hood end pressed in with its cocoa shadow, long and short flashing strip, one dirt run, the collar shred, the bitten corner of the front deck board.", "Deck aus drei statt fünf Brettern; Rahmenkopf mit der Haube verschmolzen, Rahmenschwelle mit ihrer Abdeckung, die obere Flügelabdeckung mit dem Flügelholz, die blanke Mitte mit der Griffleiste. Gebrauchsspuren: eingedrücktes Haubenende mit kakaobraunem Schatten, langer und kurzer Eindeckstreifen, ein Schmutzläufer, der Manschettenfetzen, die abgebissene Ecke des vorderen Deckbretts."),
        text("Base battens and rails of the rest, staples, second dirt run, cream break and every part omitted at 1:50.", "Fußhölzer und Riegel des Bocks, Klammern, zweiter Schmutzläufer, cremeweißer Bruch und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.06
    for tag, x in (("rear", 0.06), ("mid", 0.40), ("front", 0.74)):
        k.box("runner-" + tag, "pallet", "shade", PALLET, x, 0.036, 0.0, 0.06, 0.036, 0.60)
    k.egg("deck", "pallet", "sunflower", PALLET, "z", [(-0.60, 0.400, 0.390, 0.040), (-0.55, 0.400, 0.400, 0.042), (0.40, 0.400, 0.400, 0.042), (0.48, 0.390, 0.390, 0.042), (0.55, 0.362, 0.362, 0.042), (0.60, 0.335, 0.335, 0.040)], exponent=7, cz=0.102)
    for tag, z in (("right", -0.25), ("left", 0.25)):
        k.bar("brace-" + tag, "rest", "shade", PALLET, (0.080, 0.195, z), (0.262, 0.980, z), 0.038)
        k.bar("post-" + tag, "rest", "shade", PALLET, (0.466, 0.192, z), (0.240, 1.250, z), 0.043)
    k.box("cleat", "rest", "shade", PALLET, 0.705, 0.184, 0.0, 0.050, 0.040, 0.45)
    for tag, s in (("right", -1), ("left", 1)):
        stave(k, "jamb-" + tag, "frame", "sunflower", PINE, s * 0.335, -0.045, 0.0, 1.18, 0.045, 0.055)
        stave(k, "frame-cover-" + tag, "frame", "cream", COAT, s * 0.335, -0.105, 0.0, 1.18, 0.024, 0.055)
        k.own_bead("bracket-top-" + tag, "frame", "sky", STEEL, (1.030, -0.046, s * 0.438), (0.068, 0.032, 0.052))
    plank(k, "sill-cover", "frame", "cream", COAT, 0.050, -0.090, -0.28, 0.28, 0.050, 0.038)
    span(k, "hood", "frame", "cream", COAT, [(-0.39, 1.108, -0.095, 0.064, 0.038), (-0.35, 1.108, -0.095, 0.072, 0.043), (0.17, 1.108, -0.095, 0.072, 0.043), (0.26, 1.098, -0.088, 0.064, 0.036), (0.33, 1.082, -0.078, 0.050, 0.024), (0.39, 1.072, -0.072, 0.040, 0.018)], exponent=4)
    k.own_bead("hood-dent", "frame", "shade", COAT, (1.080, -0.117, 0.330), (0.036, 0.006, 0.050))
    k.wheel("pivot-right", "frame", "sky", STEEL, (*PIVOT, -0.450), 0.060, 0.060, 0.060)
    k.wheel("pivot-left", "frame", "sky", STEEL, (*PIVOT, 0.425), 0.060, 0.060, 0.038)
    lean(k, "flashing-right", "frame", "shade", COAT, [(0.22, -0.080, -0.447, 0.026, 0.048), (0.26, -0.080, -0.447, 0.030, 0.056), (0.91, -0.080, -0.447, 0.030, 0.056), (0.95, -0.080, -0.447, 0.026, 0.048)], exponent=7)
    plank(k, "sash-cover-bottom", "sash", "shade", COAT, -0.470, -0.030, -0.27, 0.27, 0.065, 0.020)
    stave(k, "glass", "sash", "sky", GLASS, 0.0, -0.014, -0.50, 0.47, 0.013, 0.290)
    lean(k, "dirt-run-long", "sash", "shade", GLASS, [(0.470, -0.032, -0.060, 0.005, 0.050), (0.250, -0.032, -0.066, 0.006, 0.058), (0.090, -0.032, -0.058, 0.006, 0.062), (0.010, -0.032, -0.060, 0.006, 0.082), (-0.080, -0.032, -0.060, 0.006, 0.085), (-0.150, -0.032, -0.060, 0.005, 0.042)])
    k.own_rope("control-bar", "sash", "cream", ANODISED, (0.512, 0.038, -0.26), (0.512, 0.038, 0.26), 0.029)
    return (
        text("The pictogram: a cream-and-yellow frame around a sky pane under a fat hood, leaning on two cocoa props on a yellow slab.", "Das Piktogramm: ein cremeweiß-gelber Rahmen um eine himmelblaue Scheibe unter einer dicken Haube, an zwei kakaobraune Stützen gelehnt auf einer gelben Platte."),
        text("Jambs and covers 110 mm wide (3.4 times), hood 144 mm high and 86 mm thick, bracket ears 136 by 104 mm, pivot stubs 120 mm across, flashing strip 112 mm, rest hoses 1.2 times the 1:50 radius, dirt run 116 mm wide with a drop of 170 mm so that each survives the contour; thin pen (0.15 mm contour) because the figure is 6.6 mm on paper, just above the small-figure limit.", "Blendrahmen und Abdeckungen 110 mm breit (3,4-fach), Haube 144 mm hoch und 86 mm dick, Winkelohren 136 auf 104 mm, Drehzapfen 120 mm, Eindeckstreifen 112 mm, Bockschläuche mit 1,2-fachem Radius von 1:50, Schmutzläufer 116 mm breit mit einem Tropfen von 170 mm, damit jedes die Kontur übersteht; dünner Stift (0,15 mm Kontur), weil die Figur 6,6 mm auf dem Papier misst, knapp über der Grenze der kleinen Figuren."),
        text("Deck is one slab with the bitten corner on three runners; the sash is the pane with its lower cover and the control bar, its side covers and timbers merged into the fat frame covers; one bracket ear per side. Traces of use: hood end pressed in with its shadow, the long flashing strip, one dirt run, the bitten deck corner.", "Das Deck ist eine Platte mit abgebissener Ecke auf drei Kufen; der Flügel ist die Scheibe mit unterer Abdeckung und Griffleiste, seine seitlichen Abdeckungen und Hölzer sind mit den dicken Rahmenabdeckungen verschmolzen; ein Winkelohr je Seite. Gebrauchsspuren: eingedrücktes Haubenende mit Schatten, der lange Eindeckstreifen, ein Schmutzläufer, die abgebissene Deckecke."),
        text("Lower brackets, short flashing strip, collar shred, sash timbers, rest rails and bases and everything omitted at 1:100.", "Untere Winkel, kurzer Eindeckstreifen, Manschettenfetzen, Flügelhölzer, Riegel und Fußhölzer des Bocks und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.egg("deck", "pallet", "sunflower", PALLET, "z", [(-0.60, 0.400, 0.388, 0.070), (-0.54, 0.400, 0.400, 0.072), (0.36, 0.400, 0.400, 0.072), (0.46, 0.385, 0.385, 0.072), (0.54, 0.350, 0.350, 0.072), (0.60, 0.315, 0.315, 0.070)], exponent=7, cz=0.072)
    for tag, z in (("right", -0.25), ("left", 0.25)):
        k.bar("brace-" + tag, "rest", "shade", PALLET, (0.090, 0.200, z), (0.252, 0.960, z), 0.045)
        k.bar("post-" + tag, "rest", "shade", PALLET, (0.456, 0.198, z), (0.232, 1.240, z), 0.052)
        stave(k, "jamb-" + ("right" if z < 0 else "left"), "frame", "sunflower", PINE, z * 1.32, -0.062, 0.0, 1.18, 0.062, 0.060)
    plank(k, "sill-cover", "frame", "cream", COAT, 0.060, -0.075, -0.27, 0.27, 0.060, 0.052)
    span(k, "hood", "frame", "cream", COAT, [(-0.39, 1.102, -0.085, 0.070, 0.048), (-0.34, 1.102, -0.085, 0.078, 0.055), (0.14, 1.102, -0.085, 0.078, 0.055), (0.25, 1.090, -0.076, 0.068, 0.046), (0.33, 1.068, -0.062, 0.052, 0.030), (0.39, 1.055, -0.055, 0.042, 0.022)], exponent=4)
    k.wheel("pivot-right", "frame", "sky", STEEL, (*PIVOT, -0.450), 0.070, 0.070, 0.062)
    k.wheel("pivot-left", "frame", "sky", STEEL, (*PIVOT, 0.435), 0.070, 0.070, 0.047)
    lean(k, "flashing-right", "frame", "shade", COAT, [(0.20, -0.075, -0.450, 0.030, 0.052), (0.25, -0.075, -0.450, 0.035, 0.062), (0.90, -0.075, -0.450, 0.035, 0.062), (0.95, -0.075, -0.450, 0.030, 0.052)], exponent=7)
    stave(k, "glass", "sash", "sky", GLASS, 0.0, -0.020, -0.48, 0.45, 0.020, 0.290)
    k.own_rope("control-bar", "sash", "cream", ANODISED, (0.490, 0.030, -0.24), (0.490, 0.030, 0.24), 0.034)
    return (
        text("The confetti: a sky pane between two yellow bars under a cream hood, two blue pivot dots at its sides, propped by cocoa hoses on a yellow slab.", "Das Konfetti: eine himmelblaue Scheibe zwischen zwei gelben Stäben unter einer cremeweißen Haube, zwei blaue Drehpunkte an den Seiten, von kakaobraunen Schläuchen gestützt auf einer gelben Platte."),
        text("Jambs 120 mm wide and deep (3.8 times), hood 156 mm high and 110 mm thick, pivot stubs 140 mm across, flashing strip 124 mm wide, rest hoses 1.5 times the 1:50 radius, pallet one slab; thin pen (0.1 mm contour) because the figure is 2.7 mm on paper.", "Blendrahmen 120 mm breit und tief (3,8-fach), Haube 156 mm hoch und 110 mm dick, Drehzapfen 140 mm, Eindeckstreifen 124 mm breit, Bockschläuche mit 1,5-fachem Radius von 1:50, Palette eine Platte; dünner Stift (0,1 mm Kontur), weil die Figur 2,7 mm auf dem Papier misst."),
        text("Pallet one slab, the frame two jambs, hood and sill cover, the sash one pane with its control bar. The trace of use that survives is the long cocoa flashing strip on the right jamb; the pressed-in hood end and the bitten deck corner remain in the outlines.", "Palette eine Platte, der Rahmen zwei Blendrahmen, Haube und Schwellenabdeckung, der Flügel eine Scheibe mit Griffleiste. Als Gebrauchsspur bleibt der lange kakaobraune Eindeckstreifen am rechten Blendrahmen; das eingedrückte Haubenende und die abgebissene Deckecke bleiben in den Umrissen."),
        text("Frame covers, brackets, dirt run, hood shadow, runners, cleat and every smaller part.", "Rahmenabdeckungen, Winkel, Schmutzläufer, Haubenschatten, Kufen, Anschlagleiste und alle kleineren Teile."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    on = {solid["id"]: solid["bone"] for solid in k.solids}
    depth = {id: -k.point("frame", k.centre[id])[1] for id in k.centre if on.get(id) in ("frame", "sash")}
    k.carried()
    for id, d in depth.items():
        proud = 0.04 if id.startswith("pivot") else 0.0
        k.near[id].update(f=0.45 + d + proud - k.centre[id][0], p=1.0 + d + proud - k.centre[id][1])
    for id, e in (("hood", 0.45), ("sill-cover", 0.45), ("cleat", 0.46), ("pivot-right", 0.05)):
        if id in k.near:
            k.near[id].update(e=e)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-23")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
