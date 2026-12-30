"""🍄 Goofy used park pavilion: every number placed by hand (rest-pose metres: ahead to the entrance, up, left; side k looks 45·k degrees from ahead towards left).

Usage: python3 used-park-pavilion.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-park-pavilion.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/used-park-pavilion"
GREY, BROWN, WORN, SHINGLE, FRESH, MOSS, ZINC, STEEL, CONCRETE = "larch-weathered", "larch-sheltered", "larch-worn", "shingle-weathered", "shingle-fresh", "moss", "zinc-weathered", "steel-galvanised", "concrete-weathered"
UP = (0.0, 1.0, 0.0)
CORNER = 2.089


def spot(side, out, along, up):
    """📍 The point `out` metres from the centre on the normal of a side, `along` metres to its left, `up` metres high."""
    a = math.radians(45 * side)
    return (out * math.cos(a) - along * math.sin(a), up, out * math.sin(a) + along * math.cos(a))


def tile(k, id, bone, sw, mat, side, rows, along=0.0, exponent=6, lift=0.0):
    """🍕 A slab lying on a roof side: rows of (distance from the centre, height, half thickness, half width) from the eave to the apex."""
    a = math.radians(45 * side)
    q = k.rotation(bone, UP, (-math.sin(a), 0.0, math.cos(a)))
    sections = [{"at": k.point(bone, spot(side, out, along, up)), "rx": thick, "ry": wide, "exponent": exponent, "rotation": q} for out, up, thick, wide in rows]
    x, _, z = spot(side, rows[0][0], along, 0.0)
    k._both(id, bone, sw, mat, "body", sections, (x, 4.0, z), {"e": lift, "f": lift, "p": lift})


def plank(k, id, bone, sw, mat, side, out, up, half, deep, high):
    """🪵 A soap-bar timber lying along a side: centre distance and height, half length, half depth, half height."""
    a = math.radians(45 * side)
    q = k.rotation(bone, UP, (math.cos(a), 0.0, math.sin(a)))
    sections = [{"at": k.point(bone, spot(side, out, along, up)), "rx": high * s, "ry": deep * s, "exponent": 7, "rotation": q} for along, s in ((-half, 0.94), (-half + 0.03, 1.0), (half - 0.03, 1.0), (half, 0.94))]
    k._both(id, bone, sw, mat, "body", sections, spot(side, out, 0.0, up), None)


def stick(k, id, bone, sw, mat, side, out, along, rows, exponent=2):
    """🥢 An upright turned or squared stick: rows of (height, radius)."""
    x, _, z = spot(side, out, along, 0.0)
    k.egg(id, bone, sw, mat, "y", [(up, x, r, r) for up, r in rows], exponent=exponent, cz=z)


def strut(k, id, bone, sw, mat, side, p, q, r0, r1=None):
    """🦴 A hose between two points (distance, along, height) of a side."""
    k.bar(id, bone, sw, mat, spot(side, *p), spot(side, *q), r0, r1)


def hat(k, cone, finial):
    k.egg("apex-cap", "finial", "sky", ZINC, "y", [(up, 0.0, r, r) for up, r in cone])
    k.near["apex-cap"].update(e=5.0, f=5.0, p=1.0)
    if finial:
        k.egg("finial", "finial", "shade", GREY, "y", [(up, 0.0, r, r) for up, r in finial])
        k.near["finial"].update(e=5.0, f=5.0, p=1.0)


def character(k):
    k.egg("slab", "slab", "shade", CONCRETE, "y", [(0.0, 0.0, 2.18, 2.18), (0.03, 0.0, 2.24, 2.24), (0.075, 0.0, 2.24, 2.24), (0.10, 0.0, 2.20, 2.20)])
    for j in range(8):
        stick(k, "post-%d" % j, "post-%d" % j, "shade", GREY, j + 0.5, CORNER, 0.0, [(0.20, 0.090), (0.30, 0.105), (1.20, 0.095), (2.20, 0.105), (2.31, 0.090)], exponent=4)
        stick(k, "shoe-%d" % j, "post-%d" % j, "sky", STEEL, j + 0.5, CORNER, 0.0, [(0.10, 0.115), (0.13, 0.135), (0.24, 0.135), (0.27, 0.120)], exponent=4)
        plank(k, "beam-%d" % j, "beam-%d" % j, "shade", GREY, j, 1.93, 2.40, 0.86, 0.09, 0.10)
        strut(k, "brace-%d-a" % j, "beam-%d" % j, "shade", GREY, j, (1.93, -0.72, 1.66), (1.93, -0.15, 2.30), 0.065, 0.050)
        strut(k, "brace-%d-b" % j, "beam-%d" % j, "shade", GREY, j, (1.93, 0.72, 1.66), (1.93, 0.15, 2.30), 0.065, 0.050)
        strut(k, "rafter-%d" % j, "roof-%d" % j, "sunflower", BROWN, j, (2.36, 0.0, 2.250), (1.80, 0.0, 2.640), 0.055)
        tile(k, "shingles-%d" % j, "roof-%d" % j, "cherry", SHINGLE, j, [(2.45, 2.325, 0.035, 0.900), (2.40, 2.350, 0.070, 0.962), (2.00, 2.640, 0.085, 0.798), (1.30, 3.140, 0.100, 0.508), (0.60, 3.620, 0.085, 0.218), (0.22, 3.876, 0.060, 0.061)])
        k.bar("hip-cap-%d" % j, "roof-%d" % j, "shade", SHINGLE, spot(j + 0.5, 2.54, 0.0, 2.470), spot(j + 0.5, 0.27, 0.0, 3.940), 0.100, 0.060)
        k.near["hip-cap-%d" % j].update(e=1.0, f=1.0, p=0.3)
        k.centre["hip-cap-%d" % j] = spot(j + 0.5, 2.54, 0.0, 4.0)
    tile(k, "moss-5", "roof-5", "grass", MOSS, 5, [(2.50, 2.270, 0.035, 0.100), (2.47, 2.300, 0.050, 0.140), (2.40, 2.440, 0.050, 0.200), (2.10, 2.660, 0.055, 0.340), (1.80, 2.875, 0.050, 0.260), (1.60, 3.010, 0.040, 0.120)], along=0.20, exponent=2, lift=0.4)
    tile(k, "moss-5-top", "roof-5", "grass", MOSS, 5, [(1.25, 3.265, 0.030, 0.080), (1.10, 3.375, 0.050, 0.160), (0.90, 3.500, 0.030, 0.090)], along=-0.10, exponent=2, lift=0.4)
    tile(k, "moss-4", "roof-4", "grass", MOSS, 4, [(2.42, 2.400, 0.040, 0.250), (2.20, 2.575, 0.055, 0.450), (1.90, 2.800, 0.055, 0.400), (1.60, 3.020, 0.040, 0.180)], along=0.10, exponent=2, lift=0.4)
    tile(k, "moss-3", "roof-3", "grass", MOSS, 3, [(2.30, 2.500, 0.040, 0.160), (2.00, 2.730, 0.055, 0.320), (1.60, 3.020, 0.055, 0.260), (1.30, 3.240, 0.035, 0.100)], along=-0.20, exponent=2, lift=0.4)
    tile(k, "moss-2", "roof-2", "grass", MOSS, 2, [(2.25, 2.535, 0.030, 0.080), (2.10, 2.650, 0.050, 0.140), (1.95, 2.760, 0.030, 0.080)], along=-0.45, exponent=2, lift=0.4)
    tile(k, "fresh-patch", "roof-7", "sunflower", FRESH, 7, [(1.92, 2.790, 0.035, 0.340), (1.88, 2.820, 0.045, 0.360), (1.25, 3.280, 0.045, 0.360), (1.21, 3.310, 0.035, 0.340)], along=0.05, exponent=5, lift=0.4)
    k.box("king", "king", "sunflower", BROWN, 0.0, 3.58, 0.0, 0.11, 0.30, 0.11)
    k.egg("king-pendant", "king", "sunflower", BROWN, "y", [(3.08, 0.0, 0.02, 0.02), (3.12, 0.0, 0.08, 0.08), (3.19, 0.0, 0.11, 0.11), (3.25, 0.0, 0.07, 0.07), (3.30, 0.0, 0.10, 0.10)])
    hat(k, [(3.86, 0.40), (3.89, 0.45), (3.95, 0.36), (4.06, 0.22), (4.15, 0.11), (4.19, 0.05)], [(4.15, 0.05), (4.20, 0.075), (4.27, 0.14), (4.33, 0.15), (4.39, 0.10), (4.44, 0.045), (4.5025, 0.012)])
    for j in range(1, 8):
        plank(k, "seat-%d-1" % j, "bench-%d" % j, "sunflower", WORN, j, 1.36, 0.515, 0.52, 0.095, 0.035)
        plank(k, "seat-%d-2" % j, "bench-%d" % j, "sunflower", WORN, j, 1.57, 0.515, 0.61, 0.095, 0.035)
        stick(k, "leg-%d-a" % j, "bench-%d" % j, "shade", GREY, j, 1.46, -0.38, [(0.10, 0.050), (0.14, 0.060), (0.40, 0.055), (0.485, 0.060)])
        stick(k, "leg-%d-b" % j, "bench-%d" % j, "shade", GREY, j, 1.46, 0.38, [(0.10, 0.050), (0.14, 0.060), (0.40, 0.055), (0.485, 0.060)])
        plank(k, "rail-low-%d" % j, "rail-%d" % j, "shade", GREY, j, 1.93, 0.655, 0.70, 0.045, 0.045)
        plank(k, "rail-top-%d" % j, "rail-%d" % j, "shade", GREY, j, 1.93, 1.010, 0.70, 0.075, 0.045)
        for i, (along, belly) in enumerate(((-0.52, 0.045), (-0.26, 0.048), (0.0, 0.044), (0.26, 0.047), (0.52, 0.045))):
            stick(k, "baluster-%d-%d" % (j, i + 1), "balusters-%d" % j, "shade", GREY, j, 1.93, along, [(0.69, 0.030), (0.76, belly), (0.88, 0.032), (0.975, 0.036)])
    k.bar("heart-a", "post-0", "cream", GREY, (2.010, 1.250, 0.799), (2.010, 1.345, 0.757), 0.014, 0.042)
    k.bar("heart-b", "post-0", "cream", GREY, (2.010, 1.250, 0.799), (2.010, 1.345, 0.841), 0.014, 0.042)
    k.bar("initials-a", "post-6", "cream", GREY, (0.745, 1.320, -2.015), (0.853, 1.320, -2.015), 0.026)
    k.bar("initials-b", "post-6", "cream", GREY, (0.799, 1.265, -2.015), (0.799, 1.375, -2.015), 0.026)
    k.bend("tag", "post-5", "sky", GREY, [(-0.865, 1.060, -2.030, 0.026), (-0.815, 1.200, -2.030, 0.026), (-0.775, 1.050, -2.030, 0.026), (-0.730, 1.190, -2.030, 0.026)])
    k.bend("check-7", "post-7", "ink", GREY, [(1.920, 1.950, -0.900, 0.012), (1.945, 1.620, -0.900, 0.014), (1.925, 1.300, -0.900, 0.012)])
    k.bend("check-4", "post-4", "ink", GREY, [(-1.940, 1.000, -0.900, 0.012), (-1.920, 0.750, -0.900, 0.014), (-1.935, 0.500, -0.900, 0.012)])
    return (
        text("The character: a fat red pumpkin of a roof in eight pillow sides between cocoa ridges, under a blue witch-hat cap with an onion on top; eight stout posts in blue boots, a flat arch of two braces in every bay, yellow benches behind a comb of bowling-pin balusters, the entrance bay open.", "Die Figur: ein dicker roter Kürbis von Dach aus acht Kissenseiten zwischen kakaobraunen Graten, unter einem blauen Hexenhut mit Zwiebel obenauf; acht stämmige Pfosten in blauen Stiefeln, in jedem Feld ein flacher Bogen aus zwei Kopfbändern, gelbe Bänke hinter einem Kamm kegelförmiger Staketen, das Eingangsfeld offen."),
        text("Roof sides 0.14 to 0.20 m thick and bulging 0.06 m instead of 0.07 m flat, ridges 0.12 to 0.20 m thick with a knob at the eave; posts 0.21 m instead of 0.14 m, braces 0.10 to 0.13 m instead of 0.08 m, rails 0.09 m, balusters 0.09 m instead of 0.035 m, five instead of eleven per side; the cap 0.90 m wide instead of 0.64 m, the onion 0.30 m instead of 0.18 m; shoes are boots 0.27 m wide and 0.17 m high. The weathered shingles are painted cherry like every goofy roof, the wood kept dry under it sunflower.", "Dachseiten 0,14 bis 0,20 m dick und 0,06 m gewölbt statt 0,07 m flach, Grate 0,12 bis 0,20 m dick mit Knauf an der Traufe; Pfosten 0,21 m statt 0,14 m, Kopfbänder 0,10 bis 0,13 m statt 0,08 m, Riegel 0,09 m, Staketen 0,09 m statt 0,035 m, fünf statt elf je Seite; der Hut 0,90 m breit statt 0,64 m, die Zwiebel 0,30 m statt 0,18 m; die Pfostenschuhe sind 0,27 m breite und 0,17 m hohe Stiefel. Die verwitterten Schindeln sind kirschrot wie jedes Goofy-Dach, das trocken gebliebene Holz darunter sonnengelb."),
        text("The octagonal plinth is a round cake, boarding and shingles one pillow per side, hip rafter and ridge shingles one ridge hose, one rafter tail per side, two seat boards instead of three, bearers and ledger merged into the seat. Traces of use: green moss cushions on the back roof sides 3, 4 and 5 (one hanging over the eave like a tongue) and a small one on side 2, the bright sunflower shingle patch on side 7, a cream carved heart on the right entrance post, a cream carved cross on post 6, a blue spray tag on post 5, two ink drying checks.", "Der achteckige Sockel ist ein runder Kuchen, Schalung und Schindeln ein Kissen je Seite, Gratsparren und Gratschindeln ein Gratschlauch, ein Sparrenkopf je Seite, zwei Sitzbretter statt drei, Träger und Streichbalken mit dem Sitz verschmolzen. Gebrauchsspuren: grüne Moospolster auf den hinteren Dachseiten 3, 4 und 5 (eines hängt wie eine Zunge über die Traufe) und ein kleines auf Seite 2, der helle sonnengelbe Schindelflicken auf Seite 7, ein cremeweisses geschnitztes Herz am rechten Eingangspfosten, ein cremeweisses geschnitztes Kreuz an Pfosten 6, ein blauer Sprühschriftzug an Pfosten 5, zwei Tinten-Trockenrisse."),
        text("Six balusters per side, third seat board, bearers, ledgers, shoe stems, single shingles, letters of the initials; the worn hollow in front of the entrance belongs to the ground.", "Sechs Staketen je Seite, drittes Sitzbrett, Träger, Streichbalken, Schuhstege, einzelne Schindeln, Buchstaben der Initialen; die ausgetretene Mulde vor dem Eingang gehört zum Boden."),
    )


def toy(k):
    k.egg("slab", "slab", "shade", CONCRETE, "y", [(0.0, 0.0, 2.18, 2.18), (0.03, 0.0, 2.25, 2.25), (0.075, 0.0, 2.25, 2.25), (0.10, 0.0, 2.21, 2.21)])
    for j in range(8):
        stick(k, "post-%d" % j, "post-%d" % j, "shade", GREY, j + 0.5, CORNER, 0.0, [(0.20, 0.100), (0.30, 0.115), (1.20, 0.105), (2.20, 0.115), (2.31, 0.100)], exponent=4)
        stick(k, "shoe-%d" % j, "post-%d" % j, "sky", STEEL, j + 0.5, CORNER, 0.0, [(0.10, 0.130), (0.14, 0.150), (0.27, 0.150), (0.30, 0.135)], exponent=4)
        plank(k, "beam-%d" % j, "beam-%d" % j, "shade", GREY, j, 1.93, 2.40, 0.86, 0.10, 0.11)
        strut(k, "brace-%d-a" % j, "beam-%d" % j, "shade", GREY, j, (1.93, -0.71, 1.65), (1.93, -0.15, 2.29), 0.070, 0.055)
        strut(k, "brace-%d-b" % j, "beam-%d" % j, "shade", GREY, j, (1.93, 0.71, 1.65), (1.93, 0.15, 2.29), 0.070, 0.055)
        tile(k, "shingles-%d" % j, "roof-%d" % j, "cherry", SHINGLE, j, [(2.45, 2.320, 0.040, 0.900), (2.38, 2.360, 0.080, 0.950), (1.90, 2.710, 0.095, 0.750), (1.10, 3.280, 0.100, 0.420), (0.30, 3.820, 0.070, 0.090)])
        k.bar("hip-cap-%d" % j, "roof-%d" % j, "shade", SHINGLE, spot(j + 0.5, 2.52, 0.0, 2.490), spot(j + 0.5, 0.30, 0.0, 3.930), 0.120, 0.070)
        k.near["hip-cap-%d" % j].update(e=1.0, f=1.0, p=0.3)
        k.centre["hip-cap-%d" % j] = spot(j + 0.5, 2.52, 0.0, 4.0)
    tile(k, "moss-5", "roof-5", "grass", MOSS, 5, [(2.50, 2.270, 0.045, 0.130), (2.40, 2.440, 0.060, 0.240), (2.00, 2.730, 0.060, 0.360), (1.60, 3.030, 0.045, 0.140)], along=0.20, exponent=2, lift=0.4)
    tile(k, "moss-4", "roof-4", "grass", MOSS, 4, [(2.42, 2.410, 0.045, 0.260), (2.10, 2.655, 0.060, 0.460), (1.70, 2.950, 0.045, 0.200)], along=0.10, exponent=2, lift=0.4)
    tile(k, "moss-3", "roof-3", "grass", MOSS, 3, [(2.30, 2.500, 0.045, 0.170), (1.95, 2.770, 0.060, 0.330), (1.50, 3.090, 0.040, 0.120)], along=-0.20, exponent=2, lift=0.4)
    tile(k, "fresh-patch", "roof-7", "sunflower", FRESH, 7, [(1.94, 2.780, 0.040, 0.360), (1.88, 2.825, 0.055, 0.380), (1.22, 3.300, 0.055, 0.380), (1.16, 3.345, 0.040, 0.360)], along=0.05, exponent=5, lift=0.4)
    k.box("king", "king", "sunflower", BROWN, 0.0, 3.58, 0.0, 0.12, 0.30, 0.12)
    hat(k, [(3.86, 0.42), (3.90, 0.47), (4.00, 0.32), (4.12, 0.14), (4.19, 0.05)], [(4.15, 0.06), (4.22, 0.11), (4.30, 0.17), (4.38, 0.11), (4.5025, 0.015)])
    for j in range(1, 8):
        plank(k, "seat-%d-1" % j, "bench-%d" % j, "sunflower", WORN, j, 1.47, 0.505, 0.58, 0.20, 0.045)
        stick(k, "leg-%d-a" % j, "bench-%d" % j, "shade", GREY, j, 1.47, 0.0, [(0.10, 0.070), (0.16, 0.085), (0.47, 0.085)])
        plank(k, "rail-low-%d" % j, "rail-%d" % j, "shade", GREY, j, 1.93, 0.655, 0.70, 0.050, 0.050)
        plank(k, "rail-top-%d" % j, "rail-%d" % j, "shade", GREY, j, 1.93, 1.010, 0.70, 0.080, 0.050)
        for i, along in enumerate((-0.44, 0.0, 0.44)):
            stick(k, "baluster-%d-%d" % (j, i + 1), "balusters-%d" % j, "shade", GREY, j, 1.93, along, [(0.69, 0.040), (0.78, 0.055), (0.90, 0.042), (0.975, 0.045)])
    k.bar("heart-a", "post-0", "cream", GREY, (2.015, 1.220, 0.799), (2.015, 1.345, 0.748), 0.016, 0.050)
    k.bar("heart-b", "post-0", "cream", GREY, (2.015, 1.220, 0.799), (2.015, 1.345, 0.850), 0.016, 0.050)
    k.bead("tag", "post-5", "sky", GREY, (-0.799, 1.130, -2.040), (0.075, 0.100, 0.012))
    return (
        text("The toy: the red pumpkin roof under its blue hat and onion, eight fat posts in blue boots with their arches, yellow benches and three bowling-pin balusters per side.", "Das Spielzeug: das rote Kürbisdach unter blauem Hut mit Zwiebel, acht dicke Pfosten in blauen Stiefeln mit ihren Bögen, gelbe Bänke und drei Kegelstaketen je Seite."),
        text("Roof sides 0.16 to 0.20 m thick, ridges 0.14 to 0.24 m, posts 0.23 m (1.1 times the 1:50 post), boots 0.30 m, braces 0.11 to 0.14 m, rails 0.10 m, balusters 0.11 m (1.2 times), the heart 0.20 m wide, so that every colour survives the 0.4 mm contour.", "Dachseiten 0,16 bis 0,20 m dick, Grate 0,14 bis 0,24 m, Pfosten 0,23 m (1,1-mal der Pfosten von 1:50), Stiefel 0,30 m, Kopfbänder 0,11 bis 0,14 m, Riegel 0,10 m, Staketen 0,11 m (1,2-mal), das Herz 0,20 m breit, damit jede Farbe die 0,4-mm-Kontur übersteht."),
        text("One seat board on one fat leg per bench, three balusters stand for eleven, the spray tag is one blue blob. Traces of use: moss on the roof sides 3, 4 and 5 with the tongue over the eave, the sunflower shingle patch, the carved cream heart, the blue tag.", "Ein Sitzbrett auf einem dicken Bein je Bank, drei Staketen stehen für elf, der Sprühschriftzug ist ein blauer Klecks. Gebrauchsspuren: Moos auf den Dachseiten 3, 4 und 5 mit der Zunge über der Traufe, der sonnengelbe Schindelflicken, das geschnitzte cremeweisse Herz, der blaue Schriftzug."),
        text("Rafter tails, pendant, second seat board and leg, two balusters per side, small moss cushions, carved cross, drying checks.", "Sparrenköpfe, Hängezapfen, zweites Sitzbrett und Bein, zwei Staketen je Seite, kleine Moospolster, geschnitztes Kreuz, Trockenrisse."),
    )


def pictogram(k):
    k.egg("slab", "slab", "shade", CONCRETE, "y", [(0.0, 0.0, 2.19, 2.19), (0.04, 0.0, 2.26, 2.26), (0.08, 0.0, 2.26, 2.26), (0.12, 0.0, 2.21, 2.21)])
    for j in range(8):
        stick(k, "post-%d" % j, "post-%d" % j, "shade", GREY, j + 0.5, CORNER, 0.0, [(0.10, 0.115), (0.16, 0.130), (2.20, 0.130), (2.31, 0.115)], exponent=4)
        plank(k, "beam-%d" % j, "beam-%d" % j, "shade", GREY, j, 1.93, 2.40, 0.88, 0.11, 0.12)
        strut(k, "brace-%d-a" % j, "beam-%d" % j, "shade", GREY, j, (1.93, -0.70, 1.62), (1.93, -0.16, 2.28), 0.070)
        strut(k, "brace-%d-b" % j, "beam-%d" % j, "shade", GREY, j, (1.93, 0.70, 1.62), (1.93, 0.16, 2.28), 0.070)
        tile(k, "shingles-%d" % j, "roof-%d" % j, "cherry", SHINGLE, j, [(2.45, 2.310, 0.050, 0.900), (2.36, 2.370, 0.090, 0.940), (1.50, 2.990, 0.110, 0.580), (0.35, 3.790, 0.080, 0.100)])
        k.bar("hip-cap-%d" % j, "roof-%d" % j, "shade", SHINGLE, spot(j + 0.5, 2.50, 0.0, 2.500), spot(j + 0.5, 0.32, 0.0, 3.920), 0.130, 0.080)
        k.near["hip-cap-%d" % j].update(e=1.0, f=1.0, p=0.3)
        k.centre["hip-cap-%d" % j] = spot(j + 0.5, 2.50, 0.0, 4.0)
    tile(k, "moss-5", "roof-5", "grass", MOSS, 5, [(2.50, 2.270, 0.060, 0.160), (2.36, 2.470, 0.070, 0.300), (1.90, 2.805, 0.070, 0.400), (1.50, 3.100, 0.050, 0.160)], along=0.20, exponent=2, lift=0.4)
    tile(k, "moss-4", "roof-4", "grass", MOSS, 4, [(2.40, 2.430, 0.060, 0.300), (2.00, 2.730, 0.070, 0.500), (1.60, 3.030, 0.050, 0.220)], along=0.10, exponent=2, lift=0.4)
    tile(k, "fresh-patch", "roof-7", "sunflower", FRESH, 7, [(1.95, 2.770, 0.050, 0.380), (1.88, 2.820, 0.065, 0.400), (1.20, 3.325, 0.065, 0.400), (1.13, 3.375, 0.050, 0.380)], along=0.03, exponent=5, lift=0.4)
    hat(k, [(3.86, 0.44), (3.91, 0.50), (4.05, 0.28), (4.19, 0.06)], [(4.15, 0.07), (4.30, 0.19), (4.42, 0.09), (4.5025, 0.02)])
    for j in range(1, 8):
        plank(k, "seat-%d-1" % j, "bench-%d" % j, "sunflower", WORN, j, 1.47, 0.36, 0.58, 0.20, 0.24)
        plank(k, "rail-top-%d" % j, "rail-%d" % j, "shade", GREY, j, 1.93, 1.000, 0.70, 0.090, 0.060)
        for i, along in enumerate((-0.30, 0.30)):
            stick(k, "baluster-%d-%d" % (j, i + 1), "balusters-%d" % j, "shade", GREY, j, 1.93, along, [(0.10, 0.060), (0.20, 0.070), (0.96, 0.070)])
    return (
        text("The pictogram: the red eight-sided roof with cocoa ridges under a blue hat, eight posts with arches, a yellow bench block and two pales under a rail in each closed bay.", "Das Piktogramm: das rote achtseitige Dach mit kakaobraunen Graten unter blauem Hut, acht Pfosten mit Bögen, in jedem geschlossenen Feld ein gelber Bankblock und zwei Pfähle unter einem Riegel."),
        text("Roof sides 0.18 to 0.22 m thick, ridges 0.16 to 0.26 m, posts 0.26 m (1.25 times the 1:50 post), braces 0.14 m, rail 0.12 m, pales 0.14 m (1.5 times the 1:50 baluster), the onion 0.38 m, so that every colour survives the 0.3 mm contour.", "Dachseiten 0,18 bis 0,22 m dick, Grate 0,16 bis 0,26 m, Pfosten 0,26 m (1,25-mal der Pfosten von 1:50), Kopfbänder 0,14 m, Riegel 0,12 m, Pfähle 0,14 m (1,5-mal die Stakete von 1:50), die Zwiebel 0,38 m, damit jede Farbe die 0,3-mm-Kontur übersteht."),
        text("Posts stand on the plinth without boots, the bench is one yellow block from plinth to seat, two pales from plinth to top rail stand for lower rail and balusters. Traces of use: moss on the roof sides 4 and 5 with the tongue over the eave and the sunflower shingle patch.", "Die Pfosten stehen ohne Stiefel auf dem Sockel, die Bank ist ein gelber Block vom Sockel bis zum Sitz, zwei Pfähle vom Sockel bis zum Handlauf stehen für unteren Riegel und Staketen. Gebrauchsspuren: Moos auf den Dachseiten 4 und 5 mit der Zunge über der Traufe und der sonnengelbe Schindelflicken."),
        text("King post, boots, bench legs, lower rails, moss on side 3, heart, tag and every smaller trace.", "Firstsäule, Stiefel, Bankbeine, untere Riegel, Moos auf Seite 3, Herz, Schriftzug und alle kleineren Spuren."),
    )


def confetti(k):
    k.egg("slab", "slab", "shade", CONCRETE, "y", [(0.0, 0.0, 2.19, 2.19), (0.04, 0.0, 2.26, 2.26), (0.08, 0.0, 2.26, 2.26), (0.12, 0.0, 2.21, 2.21)])
    for j in range(8):
        stick(k, "post-%d" % j, "post-%d" % j, "shade", GREY, j + 0.5, CORNER, 0.0, [(0.10, 0.110), (0.20, 0.125), (2.20, 0.125), (2.31, 0.110)], exponent=4)
        plank(k, "beam-%d" % j, "beam-%d" % j, "shade", GREY, j, 1.93, 2.40, 0.90, 0.12, 0.13)
        tile(k, "shingles-%d" % j, "roof-%d" % j, "cherry", SHINGLE, j, [(2.45, 2.300, 0.060, 0.980), (2.34, 2.390, 0.110, 0.969), (1.40, 3.070, 0.130, 0.580), (0.40, 3.760, 0.090, 0.166)])
    tile(k, "moss-5", "roof-5", "grass", MOSS, 5, [(2.50, 2.260, 0.080, 0.220), (2.34, 2.500, 0.100, 0.420), (1.80, 2.900, 0.100, 0.460), (1.35, 3.210, 0.070, 0.200)], along=0.15, exponent=2, lift=0.4)
    tile(k, "fresh-patch", "roof-7", "sunflower", FRESH, 7, [(1.95, 2.780, 0.070, 0.400), (1.85, 2.870, 0.090, 0.420), (1.20, 3.345, 0.090, 0.420), (1.10, 3.410, 0.070, 0.380)], exponent=5, lift=0.4)
    hat(k, [(3.86, 0.46), (3.93, 0.54), (4.10, 0.28), (4.22, 0.16), (4.33, 0.21), (4.5025, 0.03)], None)
    for j in range(1, 8):
        plank(k, "seat-%d-1" % j, "bench-%d" % j, "sunflower", WORN, j, 1.45, 0.36, 0.56, 0.22, 0.26)
        plank(k, "rail-top-%d" % j, "rail-%d" % j, "shade", GREY, j, 1.93, 0.84, 0.68, 0.110, 0.240)
    return (
        text("The confetti: a red eight-petal roof with a blue knob, eight cocoa posts under a ring of plates, a parapet and a yellow bench block in seven bays, one green moss tongue and one yellow patch.", "Das Konfetti: ein rotes Dach aus acht Blättern mit blauem Knauf, acht kakaobraune Pfosten unter einem Kranz von Pfetten, Brüstung und gelber Bankblock in sieben Feldern, eine grüne Mooszunge und ein gelber Flicken."),
        text("Roof sides 0.22 to 0.26 m thick, posts 0.25 m, plates 0.26 m, parapet 0.22 m thick and 0.48 m high, bench blocks 0.44 m deep, moss and patch 0.9 m wide and 0.2 m thick, cap and onion one knob 1.08 m wide: every colour is at least twice the 0.2 mm contour.", "Dachseiten 0,22 bis 0,26 m dick, Pfosten 0,25 m, Pfetten 0,26 m, Brüstung 0,22 m dick und 0,48 m hoch, Bankblöcke 0,44 m tief, Moos und Flicken 0,9 m breit und 0,2 m dick, Hut und Zwiebel ein 1,08 m breiter Knauf: jede Farbe misst mindestens das Doppelte der 0,2-mm-Kontur."),
        text("Ridges merged into the roof sides, braces into the plates, rails and balusters into one parapet per bay, cap and finial into one blue knob on the lifting bone. Traces of use: the moss tongue over the eave of side 5 and the sunflower shingle patch on side 7.", "Grate mit den Dachseiten verschmolzen, Kopfbänder mit den Pfetten, Riegel und Staketen zu einer Brüstung je Feld, Hut und Bekrönung zu einem blauen Knauf auf dem Hubknochen. Gebrauchsspuren: die Mooszunge über der Traufe von Seite 5 und der sonnengelbe Schindelflicken auf Seite 7."),
        text("Ridges, braces, balusters, second moss cushion and every smaller part.", "Grate, Kopfbänder, Staketen, zweites Moospolster und alle kleineren Teile."),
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
