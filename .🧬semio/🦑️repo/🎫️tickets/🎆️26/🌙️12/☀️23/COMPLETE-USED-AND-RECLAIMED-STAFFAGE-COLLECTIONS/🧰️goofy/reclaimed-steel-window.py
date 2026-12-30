"""🪟 Goofy reclaimed industrial steel window: every number placed by hand (rest-pose metres: ahead, up, left; the window stands upright at rest and leans in the stored pose).

Usage: python3 reclaimed-steel-window.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/reclaimed-steel-window.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/reclaimed-steel-window"
GLASS, STEEL, PUTTY, RACK, WOOD = "sheet-glass", "rusted-window-steel", "linseed-putty", "rack-steel", "bearer-softwood"
MOVING = ("window", "vent", "latch")
PLAN = {200: {"vent-glass": -0.01}, 500: {"vent": 0.30, "vent-glass": 0.29}}


def upright(k, id, bone, sw, mat, x, z, y0, y1, rx, rz, s=0.03):
    """🧼 A soap bar standing between two heights: centre ahead and left, half width and half depth."""
    k.egg(id, bone, sw, mat, "y", [(y0, x, rx * 0.95, rz * 0.95), (y0 + s, x, rx, rz), (y1 - s, x, rx, rz), (y1, x, rx * 0.95, rz * 0.95)], exponent=7, cz=z)


def level(k, id, bone, sw, mat, y, z, x0, x1, ry, rz, s=0.03):
    """🧼 A soap bar lying between two places ahead: centre up and left, half height and half depth."""
    k.egg(id, bone, sw, mat, "x", [(x0, y, ry * 0.95, rz * 0.95), (x0 + s, y, ry, rz), (x1 - s, y, ry, rz), (x1, y, ry * 0.95, rz * 0.95)], exponent=7, cz=z)


def pane(k, id, bone, sw, mat, x, y, rx, ry, z, rz, exponent=5):
    """🫧 A bubble sheet in the plane of the window: centre ahead and up, half width and half height, centre left and half thickness."""
    k.egg(id, bone, sw, mat, "z", [(z - rz, x, rx * 0.97, ry * 0.97), (z - rz * 0.4, x, rx, ry), (z + rz * 0.4, x, rx, ry), (z + rz, x, rx * 0.97, ry * 0.97)], exponent=exponent, cz=y)


def character(k):
    k.pen = 0.13
    for tag, x in (("a", 0.45), ("b", 1.55)):
        k.box("runner-" + tag, "rack", "grass", RACK, x, 0.04, 0.30, 0.045, 0.04, 0.50)
        k.bar("post-" + tag, "rack", "grass", RACK, (x, 0.105, 0.040), (x, 2.118, 0.217), 0.034)
        k.bar("strut-" + tag, "rack", "grass", RACK, (x, 0.115, 0.715), (x, 1.470, 0.192), 0.028)
        k.box("bearer-" + tag, "bearer-" + tag, "sunflower", WOOD, x, 0.12, -0.09, 0.06, 0.04, 0.10)
    k.bar("top-rail", "rack", "grass", RACK, (0.47, 1.575, 0.166), (1.53, 1.575, 0.166), 0.026)
    k.bar("base-tie-front", "rack", "grass", RACK, (0.47, 0.030, -0.10), (1.53, 0.030, -0.10), 0.027)
    k.bar("base-tie-rear", "rack", "grass", RACK, (0.47, 0.030, 0.65), (1.53, 0.030, 0.65), 0.027)
    upright(k, "frame-jamb-left", "window", "shade", STEEL, 0.040, -0.002, 0.16, 2.66, 0.040, 0.045)
    upright(k, "frame-jamb-right", "window", "shade", STEEL, 1.960, -0.002, 0.16, 2.66, 0.040, 0.045)
    level(k, "frame-sill", "window", "shade", STEEL, 0.200, -0.002, 0.0, 2.0, 0.040, 0.045)
    level(k, "frame-head", "window", "shade", STEEL, 2.620, -0.002, 0.0, 2.0, 0.040, 0.045)
    upright(k, "bar-v05", "window", "shade", STEEL, 0.500, -0.005, 0.22, 2.60, 0.030, 0.030)
    upright(k, "bar-v15", "window", "shade", STEEL, 1.500, -0.005, 0.22, 2.60, 0.030, 0.030)
    upright(k, "bar-v10-lower", "window", "shade", STEEL, 1.000, -0.005, 0.22, 1.17, 0.030, 0.030)
    upright(k, "bar-v10-upper", "window", "shade", STEEL, 1.000, -0.005, 2.15, 2.60, 0.030, 0.030)
    level(k, "bar-h05", "window", "shade", STEEL, 0.660, -0.005, 0.06, 1.94, 0.030, 0.030)
    level(k, "bar-h10", "window", "shade", STEEL, 1.160, -0.005, 0.06, 1.94, 0.030, 0.030)
    level(k, "bar-h15-left", "window", "shade", STEEL, 1.660, -0.005, 0.06, 0.51, 0.030, 0.030)
    level(k, "bar-h15-right", "window", "shade", STEEL, 1.660, -0.005, 1.49, 1.94, 0.030, 0.030)
    level(k, "bar-h20", "window", "shade", STEEL, 2.160, -0.005, 0.06, 1.94, 0.030, 0.030)
    for row, y, ry, columns in (("1", 0.435, 0.210, "123"), ("2", 0.910, 0.235, "1234"), ("3", 1.410, 0.235, "14"), ("4", 1.910, 0.235, "14"), ("5", 2.385, 0.210, "1234")):
        for column, x, rx in (("1", 0.275, 0.210), ("2", 0.750, 0.235), ("3", 1.250, 0.235), ("4", 1.725, 0.210)):
            if column in columns:
                pane(k, "pane-" + row + "-" + column, "window", "sky", GLASS, x, y, rx, ry, 0.016, 0.006)
    k.egg("shard", "window", "sky", GLASS, "y", [(0.225, 1.835, 0.095, 0.006), (0.300, 1.868, 0.066, 0.006), (0.390, 1.905, 0.034, 0.006), (0.470, 1.928, 0.010, 0.006)], cz=0.016)
    k.bend("crack", "window", "ink", GLASS, [(0.090, 2.560, 0.016, 0.011), (0.190, 2.470, 0.016, 0.012), (0.250, 2.360, 0.016, 0.012), (0.390, 2.270, 0.016, 0.011)])
    k.bar("crack-branch", "window", "ink", GLASS, (0.195, 2.455, 0.016), (0.130, 2.300, 0.016), 0.012, 0.010)
    k.bar("putty-sill", "window", "cream", PUTTY, (0.580, 0.258, 0.000), (0.860, 0.258, 0.000), 0.017)
    k.bar("putty-jamb", "window", "cream", PUTTY, (0.098, 0.760, 0.000), (0.098, 1.040, 0.000), 0.017)
    k.bar("putty-bar", "window", "cream", PUTTY, (1.580, 1.208, 0.000), (1.800, 1.208, 0.000), 0.017)
    k.bar("putty-head", "window", "cream", PUTTY, (1.080, 2.562, 0.000), (1.330, 2.562, 0.000), 0.017)
    for tag, x, far, s in (("left", -0.036, -0.058, -1), ("right", 2.036, 2.058, 1)):
        for i, y in (("1", 0.51), ("2", 1.41), ("3", 2.31)):
            if tag + i == "left1":
                k.bead("lug-left-1", "window", "cherry", STEEL, (-0.014, y, 0.010), (0.034, 0.036, 0.020))
                k.bead("lug-cut", "window", "ink", STEEL, (-0.045, y - 0.004, 0.010), (0.014, 0.027, 0.016))
            else:
                k.bead("lug-" + tag + "-" + i, "window", "cherry", STEEL, (x, y, 0.010), (0.052, 0.036, 0.020))
    k.bead("mortar-left-3", "window", "cream", STEEL, (-0.058, 2.322, -0.012), (0.030, 0.034, 0.028))
    k.bead("mortar-right-1", "window", "cream", STEEL, (2.058, 0.500, -0.012), (0.030, 0.034, 0.028))
    k.bead("mortar-right-2", "window", "cream", STEEL, (2.056, 1.424, -0.012), (0.032, 0.030, 0.028))
    k.bead("rust-sill", "window", "cherry", STEEL, (0.760, 0.196, -0.048), (0.110, 0.028, 0.004))
    k.bead("rust-jamb", "window", "cherry", STEEL, (1.962, 1.830, -0.048), (0.028, 0.130, 0.004))
    k.bead("rust-head", "window", "cherry", STEEL, (0.330, 2.622, -0.048), (0.080, 0.027, 0.004))
    upright(k, "vent-stile-left", "vent", "cherry", STEEL, 0.565, -0.006, 1.185, 2.135, 0.040, 0.040)
    upright(k, "vent-stile-right", "vent", "cherry", STEEL, 1.435, -0.006, 1.185, 2.135, 0.040, 0.040)
    level(k, "vent-rail-bottom", "vent", "cherry", STEEL, 1.225, -0.006, 0.525, 1.475, 0.040, 0.040)
    level(k, "vent-rail-top", "vent", "cherry", STEEL, 2.095, -0.006, 0.525, 1.475, 0.040, 0.040)
    upright(k, "vent-bar-upright", "vent", "shade", STEEL, 1.000, -0.004, 1.25, 2.07, 0.028, 0.030)
    level(k, "vent-bar-pivot", "vent", "shade", STEEL, 1.660, -0.004, 0.59, 1.41, 0.028, 0.030)
    for tag, x, y in (("lower-left", 0.7885, 1.4485), ("lower-right", 1.2115, 1.4485), ("upper-left", 0.7885, 1.8715), ("upper-right", 1.2115, 1.8715)):
        pane(k, "vent-pane-" + tag, "vent", "sky", GLASS, x, y, 0.200, 0.200, 0.012, 0.006)
    k.bead("pivot-pin-left", "vent", "sunflower", STEEL, (0.516, 1.660, -0.014), (0.030, 0.030, 0.030))
    k.bead("pivot-pin-right", "vent", "sunflower", STEEL, (1.484, 1.660, -0.014), (0.030, 0.030, 0.030))
    k.bar("latch-lever", "latch", "ink", STEEL, (1.000, 1.215, 0.052), (1.000, 1.110, 0.052), 0.014)
    k.bead("latch-knob", "latch", "sunflower", STEEL, (1.000, 1.100, 0.075), (0.030, 0.030, 0.030))
    return (
        text("The character: a tall grid of fat cocoa bars over sky bubbles with a cherry-red vent in its middle leans in a grass-green rack on two yellow bearers, cherry lugs with mortar lumps sticking out of both jambs and one bay empty.", "Die Figur: ein hohes Gitter aus dicken kakaobraunen Sprossen über himmelblauen Blasen mit einem kirschroten Lüftungsflügel in der Mitte lehnt in einem grasgrünen Gestell auf zwei gelben Lagerhölzern, kirschrote Maueranker mit Mörtelklumpen ragen aus beiden Pfosten und ein Feld ist leer."),
        text("Frame 80 mm wide and 90 mm deep instead of 35 to 40 mm, glazing bars 60 mm instead of 35 mm, vent frame 80 mm, lugs 72 mm high and 40 mm thick instead of 40 by 8 mm, pivot pins grown into knobs of 60 mm, latch knob 60 mm instead of 18 mm, rack members as hoses of 52 to 68 mm; the outer box is the realistic one. Pen 0.13 (0.33 mm contour) so that bars, putty and the stripes of the leaning plan keep their colour.", "Rahmen 80 mm breit und 90 mm tief statt 35 bis 40 mm, Sprossen 60 mm statt 35 mm, Flügelrahmen 80 mm, Maueranker 72 mm hoch und 40 mm dick statt 40 auf 8 mm, Drehzapfen zu Knöpfen von 60 mm gewachsen, Riegelknauf 60 mm statt 18 mm, Gestellstäbe als Schläuche von 52 bis 68 mm; der Außenkasten ist der realistische. Stift 0,13 (0,33 mm Kontur), damit Sprossen, Kitt und die Streifen des geneigten Grundrisses ihre Farbe behalten."),
        text("Every member is one soap bar, every pane one bubble behind the bars; the vent is a red frame with a cocoa cross and four bubbles on its own bone. Traces of use: the empty bay at the bottom right with one sky shard left in its corner and the green rack post showing through; the ink crack with a branch in the top left pane; four cream rests of putty with gaps between; the short flame-cut lug with its black end at the lower left; cream mortar lumps on three lugs; three cherry rust blooms on sill, jamb and head.", "Jeder Stab ist ein Seifenstück, jede Scheibe eine Blase hinter den Sprossen; der Flügel ist ein roter Rahmen mit kakaobraunem Kreuz und vier Blasen auf eigenem Knochen. Gebrauchsspuren: das leere Feld unten rechts mit einer himmelblauen Scherbe in der Ecke und dem grünen Gestellpfosten dahinter; der Tuscheriss mit Ast in der Scheibe oben links; vier cremeweiße Kittreste mit Lücken dazwischen; der kurze, brenngeschnittene Anker mit schwarzem Ende unten links; cremeweiße Mörtelklumpen an drei Ankern; drei kirschrote Rostblüten an Schwelle, Pfosten und Kopf."),
        text("Root radii and flanges of the sections, the notched flange, weather stops, the putty fillets as such, latch stud and the stay of the vent.", "Ausrundungen und Flansche der Profile, der ausgeklinkte Flansch, Wetterleisten, die Kittfasen als solche, Riegelbolzen und der Feststeller des Flügels."),
    )


def toy(k):
    k.pen = 0.10
    for tag, x in (("a", 0.45), ("b", 1.55)):
        k.box("runner-" + tag, "rack", "grass", RACK, x, 0.04, 0.30, 0.05, 0.04, 0.50)
        k.bar("post-" + tag, "rack", "grass", RACK, (x, 0.108, 0.042), (x, 2.114, 0.217), 0.036)
        k.bar("strut-" + tag, "rack", "grass", RACK, (x, 0.118, 0.712), (x, 1.468, 0.192), 0.031)
        k.box("bearer-" + tag, "bearer-" + tag, "sunflower", WOOD, x, 0.12, -0.09, 0.065, 0.04, 0.10)
    k.bar("base-tie-front", "rack", "grass", RACK, (0.47, 0.032, -0.10), (1.53, 0.032, -0.10), 0.030)
    k.bar("base-tie-rear", "rack", "grass", RACK, (0.47, 0.032, 0.65), (1.53, 0.032, 0.65), 0.030)
    upright(k, "frame-jamb-left", "window", "shade", STEEL, 0.050, -0.002, 0.16, 2.66, 0.050, 0.050, 0.04)
    upright(k, "frame-jamb-right", "window", "shade", STEEL, 1.950, -0.002, 0.16, 2.66, 0.050, 0.050, 0.04)
    level(k, "frame-sill", "window", "shade", STEEL, 0.210, -0.002, 0.0, 2.0, 0.050, 0.050, 0.04)
    level(k, "frame-head", "window", "shade", STEEL, 2.610, -0.002, 0.0, 2.0, 0.050, 0.050, 0.04)
    upright(k, "bar-v05", "window", "shade", STEEL, 0.500, -0.005, 0.24, 2.58, 0.040, 0.036, 0.04)
    upright(k, "bar-v15", "window", "shade", STEEL, 1.500, -0.005, 0.24, 2.58, 0.040, 0.036, 0.04)
    upright(k, "bar-v10-lower", "window", "shade", STEEL, 1.000, -0.005, 0.24, 1.17, 0.040, 0.036, 0.04)
    level(k, "bar-h05", "window", "shade", STEEL, 0.660, -0.005, 0.08, 1.92, 0.040, 0.036, 0.04)
    level(k, "bar-h10", "window", "shade", STEEL, 1.160, -0.005, 0.08, 1.92, 0.040, 0.036, 0.04)
    level(k, "bar-h20", "window", "shade", STEEL, 2.160, -0.005, 0.08, 1.92, 0.040, 0.036, 0.04)
    for column, x, rx in (("1", 0.280, 0.200), ("2", 0.750, 0.225), ("3", 1.250, 0.225)):
        pane(k, "pane-1-" + column, "window", "sky", GLASS, x, 0.440, rx, 0.200, 0.018, 0.007)
    for column, x, rx in (("1", 0.280, 0.200), ("2", 0.750, 0.225), ("3", 1.250, 0.225), ("4", 1.720, 0.200)):
        pane(k, "pane-2-" + column, "window", "sky", GLASS, x, 0.910, rx, 0.225, 0.018, 0.007)
    pane(k, "pane-side-left", "window", "sky", GLASS, 0.280, 1.660, 0.200, 0.480, 0.018, 0.007)
    pane(k, "pane-side-right", "window", "sky", GLASS, 1.720, 1.660, 0.200, 0.480, 0.018, 0.007)
    pane(k, "pane-top-left", "window", "sky", GLASS, 0.280, 2.380, 0.200, 0.200, 0.018, 0.007)
    pane(k, "pane-top-middle", "window", "sky", GLASS, 1.000, 2.380, 0.480, 0.200, 0.018, 0.007)
    pane(k, "pane-top-right", "window", "sky", GLASS, 1.720, 2.380, 0.200, 0.200, 0.018, 0.007)
    k.bend("crack", "window", "ink", GLASS, [(0.130, 2.530, 0.018, 0.015), (0.215, 2.440, 0.018, 0.016), (0.275, 2.340, 0.018, 0.016), (0.400, 2.260, 0.018, 0.015)])
    for tag, x in (("left", -0.032), ("right", 2.032)):
        for i, y in (("1", 0.51), ("2", 1.41), ("3", 2.31)):
            if tag + i == "left1":
                k.bead("lug-left-1", "window", "cherry", STEEL, (-0.006, y, 0.010), (0.040, 0.045, 0.024))
            else:
                k.bead("lug-" + tag + "-" + i, "window", "cherry", STEEL, (x, y, 0.010), (0.058, 0.045, 0.024))
    k.bead("mortar-left-3", "window", "cream", STEEL, (-0.054, 2.324, -0.014), (0.036, 0.040, 0.032))
    k.bead("mortar-right-1", "window", "cream", STEEL, (2.054, 0.498, -0.014), (0.036, 0.040, 0.032))
    k.bead("rust-sill", "window", "cherry", STEEL, (0.760, 0.208, -0.053), (0.130, 0.036, 0.004))
    upright(k, "vent-stile-left", "vent", "cherry", STEEL, 0.590, -0.006, 1.20, 2.12, 0.050, 0.045, 0.04)
    upright(k, "vent-stile-right", "vent", "cherry", STEEL, 1.410, -0.006, 1.20, 2.12, 0.050, 0.045, 0.04)
    level(k, "vent-rail-bottom", "vent", "cherry", STEEL, 1.250, -0.006, 0.54, 1.46, 0.050, 0.045, 0.04)
    level(k, "vent-rail-top", "vent", "cherry", STEEL, 2.070, -0.006, 0.54, 1.46, 0.050, 0.045, 0.04)
    upright(k, "vent-bar-upright", "vent", "shade", STEEL, 1.000, -0.004, 1.28, 2.04, 0.036, 0.034, 0.04)
    level(k, "vent-bar-pivot", "vent", "shade", STEEL, 1.660, -0.004, 0.62, 1.38, 0.036, 0.034, 0.04)
    pane(k, "vent-glass", "vent", "sky", GLASS, 1.000, 1.660, 0.385, 0.385, 0.012, 0.007)
    k.bar("latch-lever", "latch", "ink", STEEL, (1.000, 1.220, 0.058), (1.000, 1.110, 0.058), 0.018)
    k.bead("latch-knob", "latch", "sunflower", STEEL, (1.000, 1.100, 0.082), (0.036, 0.036, 0.036))
    return (
        text("The toy: the leaning grid of cocoa bars over sky bubbles with its cherry vent, green rack and yellow bearers, every main part of the 1:50 figure with calmer outlines.", "Das Spielzeug: das lehnende Gitter aus kakaobraunen Sprossen über himmelblauen Blasen mit seinem kirschroten Flügel, grünem Gestell und gelben Lagerhölzern, jedes Hauptteil der 1:50-Figur mit ruhigeren Umrissen."),
        text("Frame 100 mm wide and deep, bars 80 mm, vent frame 100 mm, lugs 90 mm high, mortar lumps 80 mm, crack a hose of 32 mm, latch knob 72 mm, rack hoses 62 to 72 mm so that each survives the contour; pen 0.10 (0.25 mm contour).", "Rahmen 100 mm breit und tief, Sprossen 80 mm, Flügelrahmen 100 mm, Maueranker 90 mm hoch, Mörtelklumpen 80 mm, Riss ein Schlauch von 32 mm, Riegelknauf 72 mm, Gestellschläuche 62 bis 72 mm, damit jedes die Kontur übersteht; Stift 0,10 (0,25 mm Kontur)."),
        text("Six bars instead of nine: the short bars beside the vent and the one above it are gone, so the panes beside the vent and the one above it are one tall and one wide bubble; the vent keeps its cross over one bubble. Traces of use: the empty bay with the rack post behind it, the crack in the top left pane, the short lug at the lower left, mortar lumps on two lugs, one rust bloom on the sill.", "Sechs statt neun Sprossen: die kurzen Sprossen neben dem Flügel und die über ihm entfallen, die Scheiben neben dem Flügel und die über ihm sind je eine hohe und eine breite Blase; der Flügel behält sein Kreuz über einer Blase. Gebrauchsspuren: das leere Feld mit dem Gestellpfosten dahinter, der Riss in der Scheibe oben links, der kurze Anker unten links, Mörtelklumpen an zwei Ankern, eine Rostblüte an der Schwelle."),
        text("Top rail of the rack (hidden behind the window), putty rests, shard, crack branch, the black end of the cut lug, pivot pins, rust blooms on jamb and head and everything omitted at 1:50.", "Oberer Riegel des Gestells (hinter dem Fenster verdeckt), Kittreste, Scherbe, Rissast, das schwarze Ende des geschnittenen Ankers, Drehzapfen, Rostblüten an Pfosten und Kopf und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.075
    for tag, x in (("a", 0.40), ("b", 1.60)):
        k.box("runner-" + tag, "rack", "grass", RACK, x, 0.04, 0.30, 0.06, 0.04, 0.50)
        k.bar("post-" + tag, "rack", "grass", RACK, (x, 0.115, 0.055), (x, 2.095, 0.222), 0.055)
        k.bar("strut-" + tag, "rack", "grass", RACK, (x, 0.125, 0.690), (x, 1.450, 0.200), 0.050)
        k.box("bearer-" + tag, "bearer-" + tag, "sunflower", WOOD, x, 0.115, -0.09, 0.08, 0.045, 0.10)
    upright(k, "frame-jamb-left", "window", "shade", STEEL, 0.065, -0.002, 0.16, 2.66, 0.065, 0.060, 0.05)
    upright(k, "frame-jamb-right", "window", "shade", STEEL, 1.935, -0.002, 0.16, 2.66, 0.065, 0.060, 0.05)
    level(k, "frame-sill", "window", "shade", STEEL, 0.225, -0.002, 0.0, 2.0, 0.065, 0.060, 0.05)
    level(k, "frame-head", "window", "shade", STEEL, 2.595, -0.002, 0.0, 2.0, 0.065, 0.060, 0.05)
    upright(k, "bar-v05", "window", "shade", STEEL, 0.500, -0.005, 0.26, 2.56, 0.050, 0.042, 0.05)
    upright(k, "bar-v15", "window", "shade", STEEL, 1.470, -0.005, 0.26, 2.56, 0.050, 0.042, 0.05)
    level(k, "bar-h10", "window", "shade", STEEL, 1.160, -0.005, 0.10, 1.90, 0.050, 0.042, 0.05)
    level(k, "bar-h20", "window", "shade", STEEL, 2.160, -0.005, 0.10, 1.90, 0.050, 0.042, 0.05)
    pane(k, "pane-left", "window", "sky", GLASS, 0.290, 1.410, 0.200, 1.160, 0.022, 0.009)
    pane(k, "pane-bottom", "window", "sky", GLASS, 0.985, 0.700, 0.475, 0.450, 0.022, 0.009)
    pane(k, "pane-top", "window", "sky", GLASS, 0.985, 2.370, 0.475, 0.200, 0.022, 0.009)
    pane(k, "pane-right", "window", "sky", GLASS, 1.695, 1.845, 0.215, 0.725, 0.022, 0.009)
    k.bend("crack", "window", "ink", GLASS, [(0.170, 2.490, 0.022, 0.021), (0.250, 2.390, 0.022, 0.022), (0.300, 2.300, 0.022, 0.022), (0.400, 2.250, 0.022, 0.021)])
    k.bead("lug-left-1", "window", "cherry", STEEL, (-0.010, 0.510, 0.010), (0.050, 0.060, 0.034))
    k.bead("lug-left-3", "window", "cherry", STEEL, (-0.030, 2.310, 0.010), (0.060, 0.060, 0.034))
    k.bead("lug-right-1", "window", "cherry", STEEL, (2.030, 0.510, 0.010), (0.060, 0.060, 0.034))
    k.bead("lug-right-3", "window", "cherry", STEEL, (2.030, 2.310, 0.010), (0.060, 0.060, 0.034))
    k.bead("mortar-right-1", "window", "cream", STEEL, (2.045, 0.495, -0.016), (0.045, 0.048, 0.042))
    k.bead("rust-sill", "window", "cherry", STEEL, (0.760, 0.225, -0.063), (0.160, 0.046, 0.004))
    pane(k, "vent", "vent", "cherry", STEEL, 0.985, 1.660, 0.430, 0.445, -0.006, 0.052, 7)
    pane(k, "vent-glass", "vent", "sky", GLASS, 0.985, 1.660, 0.325, 0.340, -0.006, 0.057)
    return (
        text("The pictogram: a cocoa frame with two bars each way over sky sheets, a cherry vent with a sky eye in the middle, cherry ears at the jambs, leaning on green props over two yellow blocks.", "Das Piktogramm: ein kakaobrauner Rahmen mit je zwei Sprossen über himmelblauen Flächen, ein kirschroter Flügel mit himmelblauem Auge in der Mitte, kirschrote Ohren an den Pfosten, an grüne Stützen gelehnt über zwei gelben Klötzen."),
        text("Frame 130 mm wide (3.5 times), bars 100 mm (2.9 times), vent frame 105 mm, lugs 120 mm high, mortar lump 96 mm, crack a hose of 44 mm, rack hoses 100 to 110 mm (1.7 times the 1:50 radius); the empty bay is two bays high so that it survives; rack and second upright bar are moved 30 to 50 mm so that the post shows in the bay; pen 0.075 (0.19 mm contour).", "Rahmen 130 mm breit (3,5-fach), Sprossen 100 mm (2,9-fach), Flügelrahmen 105 mm, Maueranker 120 mm hoch, Mörtelklumpen 96 mm, Riss ein Schlauch von 44 mm, Gestellschläuche 100 bis 110 mm (1,7-facher Radius von 1:50); das leere Feld ist zwei Felder hoch, damit es bleibt; Gestell und zweite senkrechte Sprosse sind um 30 bis 50 mm verschoben, damit der Pfosten im Feld sichtbar ist; Stift 0,075 (0,19 mm Kontur)."),
        text("Only the four bars that frame the vent remain, the glass is four sheets; the vent is one red soap slab with one sky sheet standing proud on both faces; two lugs per jamb. Traces of use: the empty bay with the rack post behind, the crack at the top left, the short lug at the lower left, one mortar lump, one rust bloom on the sill.", "Nur die vier Sprossen, die den Flügel rahmen, bleiben, das Glas besteht aus vier Flächen; der Flügel ist ein rotes Seifenstück mit einer himmelblauen Fläche, die auf beiden Seiten vorsteht; zwei Maueranker je Pfosten. Gebrauchsspuren: das leere Feld mit dem Gestellpfosten dahinter, der Riss oben links, der kurze Anker unten links, ein Mörtelklumpen, eine Rostblüte an der Schwelle."),
        text("Base ties, the other bars, vent cross, latch, middle lugs, second mortar lump and everything omitted at 1:100.", "Fußriegel, die übrigen Sprossen, Flügelkreuz, Riegel, mittlere Maueranker, zweiter Mörtelklumpen und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.pen = 0.04
    for tag, x in (("a", 0.34), ("b", 1.66)):
        k.box("runner-" + tag, "rack", "grass", RACK, x, 0.045, 0.34, 0.07, 0.045, 0.46)
        k.bar("post-" + tag, "rack", "grass", RACK, (x, 0.130, 0.070), (x, 2.075, 0.232), 0.075)
        k.bar("strut-" + tag, "rack", "grass", RACK, (x, 0.140, 0.660), (x, 1.430, 0.215), 0.068)
        k.box("bearer-" + tag, "bearer-" + tag, "sunflower", WOOD, x, 0.08, -0.095, 0.10, 0.08, 0.10)
    upright(k, "frame-jamb-left", "window", "shade", STEEL, 0.080, -0.002, 0.16, 2.66, 0.080, 0.068, 0.06)
    upright(k, "frame-jamb-right", "window", "shade", STEEL, 1.920, -0.002, 0.16, 2.66, 0.080, 0.068, 0.06)
    level(k, "frame-sill", "window", "shade", STEEL, 0.240, -0.002, 0.0, 2.0, 0.080, 0.068, 0.06)
    level(k, "frame-head", "window", "shade", STEEL, 2.580, -0.002, 0.0, 2.0, 0.080, 0.068, 0.06)
    upright(k, "bar-v15", "window", "shade", STEEL, 1.450, -0.005, 0.28, 1.20, 0.065, 0.050, 0.06)
    level(k, "bar-h10", "window", "shade", STEEL, 1.160, -0.005, 0.12, 1.88, 0.065, 0.050, 0.06)
    pane(k, "pane-upper", "window", "sky", GLASS, 1.000, 1.865, 0.860, 0.665, 0.026, 0.012)
    pane(k, "pane-lower", "window", "sky", GLASS, 0.770, 0.700, 0.640, 0.430, 0.026, 0.012)
    k.bead("lug-left", "window", "cherry", STEEL, (-0.020, 1.410, -0.030), (0.070, 0.100, 0.046))
    k.bead("lug-right", "window", "cherry", STEEL, (2.020, 1.410, -0.030), (0.070, 0.100, 0.046))
    pane(k, "vent", "vent", "cherry", STEEL, 0.985, 1.700, 0.420, 0.420, -0.006, 0.060, 7)
    pane(k, "vent-glass", "vent", "sky", GLASS, 0.985, 1.700, 0.270, 0.270, -0.006, 0.066)
    return (
        text("The confetti: a cocoa frame around sky with a cherry square and its sky eye in the middle, one bay empty at the bottom right, two cherry ears, on green props and two yellow blocks.", "Das Konfetti: ein kakaobrauner Rahmen um Himmelblau mit einem kirschroten Quadrat und seinem himmelblauen Auge in der Mitte, unten rechts ein leeres Feld, zwei kirschrote Ohren, auf grünen Stützen und zwei gelben Klötzen."),
        text("Frame 160 mm wide (4.3 times) and 136 mm deep, the two bars 130 mm, vent ring 150 mm, lugs 200 mm high and 90 mm thick, rack hoses 136 to 150 mm (2.2 times the 1:50 radius), bearers grown into blocks 160 mm high that swallow the runner ends; pen 0.04 (0.1 mm contour).", "Rahmen 160 mm breit (4,3-fach) und 136 mm tief, die zwei Sprossen 130 mm, Flügelring 150 mm, Maueranker 200 mm hoch und 90 mm dick, Gestellschläuche 136 bis 150 mm (2,2-facher Radius von 1:50), Lagerhölzer zu 160 mm hohen Klötzen gewachsen, die die Kufenenden verschlucken; Stift 0,04 (0,1 mm Kontur)."),
        text("Frame of four bars, two sky sheets, the vent one red slab with a sky sheet, one lug per jamb, the rack two runners, two posts and two struts. The one trace of use that survives is the empty bay at the bottom right, edged by the two remaining bars, with the green rack post showing through.", "Rahmen aus vier Stäben, zwei himmelblaue Flächen, der Flügel ein rotes Seifenstück mit himmelblauer Fläche, ein Maueranker je Pfosten, das Gestell zwei Kufen, zwei Pfosten und zwei Streben. Als einzige Gebrauchsspur bleibt das leere Feld unten rechts, gefasst von den zwei verbliebenen Sprossen, mit dem grünen Gestellpfosten dahinter."),
        text("The other bars, crack, mortar, rust bloom, further lugs and every smaller part.", "Die übrigen Sprossen, Riss, Mörtel, Rostblüte, weitere Maueranker und alle kleineren Teile."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    rest = {solid["id"]: k.centre[solid["id"]][2] for solid in k.solids if solid["bone"] in MOVING}
    k.carried()
    for id, z in rest.items():
        k.near[id].update(e=k.centre[id][2] - z + (0.03 if id.startswith("crack") else 0.0))
    for id, p in PLAN.get(scale, {}).items():
        k.near[id].update(p=p)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
