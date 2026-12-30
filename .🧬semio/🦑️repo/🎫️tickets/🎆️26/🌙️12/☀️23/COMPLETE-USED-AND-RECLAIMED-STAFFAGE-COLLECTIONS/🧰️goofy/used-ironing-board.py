"""👕 Goofy used ironing board: every number placed by hand in the frame of its bone (board: metres from the nose tip, towards the cover, to the left; legs: metres down the leg from hinge or rivet, off the leg plane, to the left).

Usage: python3 used-ironing-board.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-ironing-board.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🪑️objects/used-ironing-board"
TUBE, ZINC, COVER, SCORCH, CAP, RUBBER = "steel-painted", "steel-galvanised", "cotton-cover", "cotton-scorched", "pp-white", "rubber-black"
SIDES = (("right", -1), ("left", 1))


def tube(k, id, bone, sw, mat, p, q, r0, r1=None):
    """🌭 A hose between two points of the frame of its bone, tapering from r0 to r1."""
    k.bar(id, bone, sw, mat, k.world(bone, p), k.world(bone, q), r0, r1)


def character(k):
    k.pen = 0.10
    k.own("cover", "board", "sunflower", COVER, [(-0.004, 0.026, 0.008, 0.006), (0.03, 0.034, 0.018, 0.050), (0.10, 0.038, 0.022, 0.104), (0.24, 0.044, 0.028, 0.145), (0.40, 0.046, 0.030, 0.172), (0.60, 0.046, 0.030, 0.190), (0.80, 0.046, 0.030, 0.194), (1.00, 0.044, 0.028, 0.194), (1.17, 0.041, 0.025, 0.194), (1.205, 0.039, 0.022, 0.186)], exponent=4)
    k.own("tray", "board", "sky", ZINC, [(0.01, 0.005, 0.008, 0.012), (0.10, 0.005, 0.012, 0.098), (0.24, 0.005, 0.012, 0.139), (0.40, 0.005, 0.012, 0.166), (0.60, 0.005, 0.012, 0.184), (0.80, 0.005, 0.012, 0.188), (1.17, 0.005, 0.012, 0.188), (1.20, 0.005, 0.011, 0.180)], exponent=5)
    k.own("scorch", "board", "shade", SCORCH, [(0.418, 0.078, 0.002, 0.006), (0.445, 0.078, 0.004, 0.034), (0.50, 0.078, 0.004, 0.052), (0.57, 0.078, 0.004, 0.060), (0.615, 0.078, 0.004, 0.056), (0.632, 0.078, 0.003, 0.044)], w=0.045)
    for i, (u, w) in enumerate(((0.50, 0.045), (0.565, 0.020), (0.565, 0.070))):
        k.own_bead("steam-hole-%d" % (i + 1), "board", "ink", SCORCH, (u, 0.082, w), (0.008, 0.002, 0.008))
    k.own_bead("faded-patch", "board", "cream", COVER, (0.72, 0.078, -0.075), (0.055, 0.004, 0.070))
    k.own("rest", "board", "sky", ZINC, [(1.19, 0.008, 0.010, 0.085), (1.215, 0.008, 0.012, 0.100), (1.44, 0.008, 0.012, 0.100), (1.468, 0.008, 0.010, 0.088)], exponent=5)
    k.own("rail", "board", "sky", ZINC, [(0.82, -0.012, 0.009, 0.014), (0.85, -0.012, 0.011, 0.018), (1.16, -0.012, 0.011, 0.018), (1.19, -0.012, 0.009, 0.014)], exponent=5)
    for side, s in SIDES:
        tube(k, "rest-rod-" + side, "board", "sky", ZINC, (1.13, -0.012, s * 0.07), (1.43, -0.012, s * 0.07), 0.007)
        k.own_bead("clip-" + side, "board", "sky", ZINC, (0.36, -0.016, s * 0.10), (0.020, 0.016, 0.012))
    tube(k, "lever", "board", "sky", ZINC, (0.775, -0.006, -0.200), (0.775, -0.006, -0.020), 0.007)
    tube(k, "lever-grip", "board", "ink", RUBBER, (0.765, -0.010, -0.207), (0.845, -0.010, -0.207), 0.012)
    for side, s in SIDES:
        tube(k, "inner-tube-" + side, "leg-inner", "cream", TUBE, (0.0, 0.0, s * 0.14), (1.125, 0.0, s * 0.14), 0.014)
        tube(k, "outer-tube-" + side, "leg-outer", "cream", TUBE, (-0.40, 0.0, s * 0.165), (0.725, 0.0, s * 0.165), 0.014)
        k.own_bead("rivet-" + side, "leg-inner", "sky", ZINC, (0.40, 0.0, s * 0.1525), (0.018, 0.018, 0.030))
    tube(k, "inner-top", "leg-inner", "cream", TUBE, (0.0, 0.0, -0.14), (0.0, 0.0, 0.14), 0.014)
    tube(k, "outer-top", "leg-outer", "cream", TUBE, (-0.40, 0.0, -0.165), (-0.40, 0.0, 0.165), 0.014)
    tube(k, "inner-foot", "leg-inner", "cream", TUBE, (1.14, 0.0, -0.20), (1.14, 0.0, 0.20), 0.013)
    tube(k, "outer-foot", "leg-outer", "cream", TUBE, (0.74, 0.0, -0.20), (0.74, 0.0, 0.20), 0.013)
    k.own_bead("inner-cap-right", "leg-inner", "cream", CAP, (1.14, 0.005, -0.208), (0.013, 0.020, 0.022))
    k.own_bead("inner-cap-left", "leg-inner", "ink", RUBBER, (1.14, 0.005, 0.210), (0.013, 0.020, 0.026))
    k.own_bead("outer-cap-right", "leg-outer", "cream", CAP, (0.737, -0.003, -0.208), (0.020, 0.013, 0.022))
    k.own_bead("outer-cap-left", "leg-outer", "cream", CAP, (0.737, -0.003, 0.208), (0.020, 0.013, 0.022))
    return (
        text("The character: a fat yellow cushion with a long round nose leans folded against the wall, a cocoa iron print with three steam holes burnt into it, a blue tongue for the iron below, cream hoses for legs with their two foot bars sticking out left and right, and one black cap among three white ones.", "Die Figur: ein dickes gelbes Polster mit langer runder Nase lehnt zusammengeklappt an der Wand, ein kakaobrauner Bügeleisenabdruck mit drei Dampflöchern ist hineingebrannt, darunter eine blaue Zunge für das Eisen, cremeweiße Schläuche als Beine, deren zwei Fußstangen links und rechts herausstehen, und eine schwarze Kappe unter drei weißen."),
        text("Cover a cushion 60 mm thick in the belly instead of 22 mm, tray 24 mm instead of 20 mm, tubes 28 mm instead of 22 mm, caps swollen to 40 by 44 mm (the black one 52 mm long), rivets as knobs of 36 mm, lever grip 24 mm; pen 0.10 (0.25 mm contour), because the folded pack is 0.1 m thick; the outer box is the realistic one.", "Bezug ein Polster, im Bauch 60 mm dick statt 22 mm, Wanne 24 mm statt 20 mm, Rohre 28 mm statt 22 mm, Kappen auf 40 mal 44 mm geschwollen (die schwarze 52 mm lang), Nieten als Knäufe von 36 mm, Hebelgriff 24 mm; Stift 0,10 (0,25 mm Kontur), weil das geklappte Paket 0,1 m dick ist; der Außenkasten ist der realistische."),
        text("Rim and expanded metal of the tray are one sky soap bar, the notched rail a plain bar, every tube a hose. Traces of use: the cocoa scorch mark in the shape of a soleplate with three ink steam holes, the yellowed cover in sunflower with one cream washed-out patch, and the single black rubber cap on the left end of the rear foot.", "Rand und Streckmetall der Wanne sind ein himmelblaues Seifenstück, die Rastschiene ein glatter Stab, jedes Rohr ein Schlauch. Gebrauchsspuren: der kakaobraune Brandfleck in Form einer Bügelsohle mit drei Dampflöchern in Tusche, der vergilbte Bezug in Sonnengelb mit einem cremeweißen ausgewaschenen Fleck und die einzelne schwarze Gummikappe am linken Ende des hinteren Fußes."),
        text("Notches of the rail, diamond pattern of the expanded metal, weave and drawstring of the cover; the scorch mark is not turned by its 12 degrees.", "Rasten der Schiene, Rautenmuster des Streckmetalls, Gewebe und Kordel des Bezugs; der Brandfleck ist nicht um seine 12 Grad gedreht."),
    )


def toy(k):
    k.pen = 0.07
    k.own("cover", "board", "sunflower", COVER, [(-0.004, 0.032, 0.008, 0.006), (0.03, 0.042, 0.020, 0.052), (0.10, 0.047, 0.025, 0.106), (0.24, 0.054, 0.032, 0.146), (0.40, 0.058, 0.036, 0.173), (0.60, 0.058, 0.036, 0.190), (0.80, 0.058, 0.036, 0.194), (1.00, 0.052, 0.030, 0.194), (1.17, 0.044, 0.022, 0.194), (1.205, 0.042, 0.019, 0.186)], exponent=4)
    k.own("tray", "board", "sky", ZINC, [(0.01, 0.006, 0.010, 0.012), (0.10, 0.006, 0.016, 0.098), (0.24, 0.006, 0.016, 0.139), (0.40, 0.006, 0.016, 0.166), (0.60, 0.006, 0.016, 0.184), (0.80, 0.006, 0.016, 0.188), (1.17, 0.006, 0.016, 0.188), (1.20, 0.006, 0.014, 0.180)], exponent=5)
    k.own("scorch", "board", "shade", SCORCH, [(0.40, 0.096, 0.002, 0.008), (0.435, 0.096, 0.004, 0.040), (0.50, 0.096, 0.004, 0.060), (0.58, 0.096, 0.004, 0.068), (0.63, 0.096, 0.004, 0.062), (0.648, 0.096, 0.003, 0.048)], w=0.045)
    k.own_bead("steam-hole-1", "board", "ink", SCORCH, (0.50, 0.100, 0.045), (0.011, 0.002, 0.011))
    k.own_bead("steam-hole-2", "board", "ink", SCORCH, (0.585, 0.100, 0.045), (0.011, 0.002, 0.011))
    k.own_bead("faded-patch", "board", "cream", COVER, (0.76, 0.096, -0.080), (0.060, 0.004, 0.075))
    k.own("rest", "board", "sky", ZINC, [(1.19, 0.008, 0.010, 0.085), (1.215, 0.008, 0.012, 0.100), (1.44, 0.008, 0.012, 0.100), (1.468, 0.008, 0.010, 0.088)], exponent=5)
    tube(k, "lever-grip", "board", "ink", RUBBER, (0.76, -0.012, -0.208), (0.85, -0.012, -0.208), 0.014)
    for side, s in SIDES:
        tube(k, "inner-tube-" + side, "leg-inner", "cream", TUBE, (0.0, -0.010, s * 0.14), (1.12, -0.004, s * 0.14), 0.018, 0.014)
        tube(k, "outer-tube-" + side, "leg-outer", "cream", TUBE, (-0.40, 0.010, s * 0.165), (0.70, 0.002, s * 0.165), 0.018, 0.014)
        k.own_bead("rivet-" + side, "leg-inner", "sky", ZINC, (0.40, -0.005, s * 0.1525), (0.024, 0.022, 0.032))
    tube(k, "inner-foot", "leg-inner", "cream", TUBE, (1.135, 0.0, -0.195), (1.135, 0.0, 0.195), 0.016)
    tube(k, "outer-foot", "leg-outer", "cream", TUBE, (0.735, -0.003, -0.195), (0.735, -0.003, 0.195), 0.016)
    k.own_bead("inner-cap-right", "leg-inner", "cream", CAP, (1.130, 0.004, -0.205), (0.020, 0.024, 0.025))
    k.own_bead("inner-cap-left", "leg-inner", "ink", RUBBER, (1.130, 0.004, 0.208), (0.020, 0.024, 0.028))
    k.own_bead("outer-cap-right", "leg-outer", "cream", CAP, (0.735, -0.006, -0.205), (0.024, 0.020, 0.025))
    k.own_bead("outer-cap-left", "leg-outer", "cream", CAP, (0.735, -0.006, 0.205), (0.024, 0.020, 0.025))
    return (
        text("The toy: the yellow cushion with its cocoa iron print, the blue tongue and the cream leg hoses with their foot bars, every main part of the 1:50 figure with a fatter belly.", "Das Spielzeug: das gelbe Polster mit seinem kakaobraunen Bügeleisenabdruck, die blaue Zunge und die cremeweißen Beinschläuche mit ihren Fußstangen, jedes Hauptteil der 1:50-Figur mit dickerem Bauch."),
        text("Cushion 72 mm thick in the belly, tray 32 mm, tubes 36 mm tapering to 28 mm at the feet, caps 48 by 50 mm, rivet knobs 48 mm, steam holes 22 mm, grip 28 mm; pen 0.07 (0.18 mm contour) instead of the library's 0.16, with which the side view was one ink bar.", "Polster im Bauch 72 mm dick, Wanne 32 mm, Rohre 36 mm, zu den Füßen auf 28 mm verjüngt, Kappen 48 mal 50 mm, Nietknäufe 48 mm, Dampflöcher 22 mm, Griff 28 mm; Stift 0,07 (0,18 mm Kontur) statt der 0,16 der Bibliothek, mit denen die Seitenansicht ein Tuschebalken war."),
        text("The cross tubes at the hinge and at the rail are merged into the leg hoses, the lever into its grip, two steam holes stand for three. Traces of use: the scorch mark with two steam holes, the washed-out patch and the black cap.", "Die Querrohre am Gelenk und an der Schiene sind mit den Beinschläuchen verschmolzen, der Hebel mit seinem Griff, zwei Dampflöcher stehen für drei. Gebrauchsspuren: der Brandfleck mit zwei Dampflöchern, der ausgewaschene Fleck und die schwarze Kappe."),
        text("Rail, rods of the rest, hinge brackets, lever wire and everything omitted at 1:50.", "Schiene, Stäbe der Ablage, Gelenklaschen, Hebeldraht und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.05
    k.own("cover", "board", "sunflower", COVER, [(-0.004, 0.036, 0.008, 0.006), (0.04, 0.050, 0.024, 0.060), (0.12, 0.058, 0.032, 0.115), (0.26, 0.066, 0.040, 0.150), (0.42, 0.071, 0.045, 0.176), (0.62, 0.071, 0.045, 0.191), (0.82, 0.068, 0.042, 0.194), (1.02, 0.056, 0.030, 0.194), (1.17, 0.046, 0.020, 0.194), (1.205, 0.044, 0.017, 0.186)], exponent=4)
    k.own("tray", "board", "sky", ZINC, [(0.01, 0.006, 0.012, 0.014), (0.12, 0.006, 0.020, 0.108), (0.26, 0.006, 0.020, 0.144), (0.42, 0.006, 0.020, 0.170), (0.62, 0.006, 0.020, 0.185), (1.17, 0.006, 0.020, 0.188), (1.20, 0.006, 0.017, 0.180)], exponent=5)
    k.own("scorch", "board", "shade", SCORCH, [(0.41, 0.118, 0.002, 0.010), (0.45, 0.118, 0.004, 0.050), (0.52, 0.118, 0.004, 0.070), (0.60, 0.118, 0.004, 0.070), (0.635, 0.118, 0.003, 0.050)], w=0.045)
    k.own("rest", "board", "sky", ZINC, [(1.19, 0.007, 0.011, 0.085), (1.215, 0.007, 0.013, 0.100), (1.44, 0.007, 0.013, 0.100), (1.468, 0.007, 0.011, 0.088)], exponent=5)
    for side, s in SIDES:
        tube(k, "inner-tube-" + side, "leg-inner", "cream", TUBE, (0.0, -0.020, s * 0.14), (1.10, -0.006, s * 0.14), 0.024, 0.016)
        tube(k, "outer-tube-" + side, "leg-outer", "cream", TUBE, (-0.40, 0.020, s * 0.165), (0.68, 0.004, s * 0.165), 0.024, 0.015)
    tube(k, "inner-foot", "leg-inner", "cream", TUBE, (1.130, 0.0, -0.19), (1.130, 0.0, 0.19), 0.020)
    tube(k, "outer-foot", "leg-outer", "cream", TUBE, (0.730, -0.008, -0.19), (0.730, -0.008, 0.19), 0.020)
    k.own_bead("inner-cap-right", "leg-inner", "cream", CAP, (1.125, 0.009, -0.200), (0.026, 0.030, 0.030))
    k.own_bead("inner-cap-left", "leg-inner", "ink", RUBBER, (1.125, 0.009, 0.204), (0.026, 0.030, 0.032))
    k.own_bead("outer-cap-right", "leg-outer", "cream", CAP, (0.728, -0.012, -0.200), (0.030, 0.024, 0.030))
    k.own_bead("outer-cap-left", "leg-outer", "cream", CAP, (0.728, -0.012, 0.200), (0.030, 0.024, 0.030))
    return (
        text("The pictogram: a yellow tongue with a pot belly and a cocoa iron print, a blue stub below, four cream hoses behind it and two foot bars with ball caps, one of them black.", "Das Piktogramm: eine gelbe Zunge mit Kugelbauch und kakaobraunem Bügeleisenabdruck, darunter ein blauer Stummel, dahinter vier cremeweiße Schläuche und zwei Fußstangen mit Kugelkappen, eine davon schwarz."),
        text("Cushion 90 mm thick in the belly (four times), tray 40 mm, tubes 48 mm tapering to 30 mm, caps balls of 60 mm, scorch mark 140 mm wide; pen 0.05 (0.125 mm contour) instead of the library's 0.12.", "Polster im Bauch 90 mm dick (vierfach), Wanne 40 mm, Rohre 48 mm, auf 30 mm verjüngt, Kappen Kugeln von 60 mm, Brandfleck 140 mm breit; Stift 0,05 (0,125 mm Kontur) statt der 0,12 der Bibliothek."),
        text("The steam holes are merged into the scorch mark, the rivets into the leg hoses. Traces of use: the scorch mark and the black cap.", "Die Dampflöcher sind mit dem Brandfleck verschmolzen, die Nieten mit den Beinschläuchen. Gebrauchsspuren: der Brandfleck und die schwarze Kappe."),
        text("Washed-out patch, lever grip and everything omitted at 1:100.", "Ausgewaschener Fleck, Hebelgriff und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.pen = 0.04
    k.own("cover", "board", "sunflower", COVER, [(-0.004, 0.012, 0.012, 0.008), (0.05, 0.030, 0.030, 0.070), (0.14, 0.042, 0.042, 0.125), (0.28, 0.055, 0.055, 0.155), (0.44, 0.065, 0.065, 0.178), (0.62, 0.065, 0.065, 0.191), (0.82, 0.058, 0.058, 0.194), (1.02, 0.043, 0.043, 0.194), (1.17, 0.033, 0.033, 0.194), (1.205, 0.030, 0.030, 0.186)], exponent=4)
    k.own("scorch", "board", "shade", SCORCH, [(0.40, 0.132, 0.002, 0.012), (0.45, 0.132, 0.004, 0.060), (0.53, 0.132, 0.004, 0.080), (0.61, 0.132, 0.004, 0.080), (0.645, 0.132, 0.003, 0.060)], w=0.040)
    k.own("rest", "board", "sky", ZINC, [(1.19, 0.008, 0.010, 0.085), (1.215, 0.008, 0.012, 0.100), (1.44, 0.008, 0.012, 0.100), (1.468, 0.008, 0.010, 0.088)], exponent=5)
    k.own("inner-tube-right", "leg-inner", "cream", TUBE, [(0.0, -0.012, 0.012, 0.120), (0.30, -0.016, 0.016, 0.150), (0.80, -0.016, 0.016, 0.150), (1.10, -0.006, 0.012, 0.150)], exponent=4)
    k.own("outer-tube-right", "leg-outer", "cream", TUBE, [(-0.40, 0.030, 0.018, 0.140), (-0.10, 0.042, 0.028, 0.175), (0.45, 0.040, 0.026, 0.175), (0.70, 0.004, 0.012, 0.175)], exponent=4)
    tube(k, "inner-foot", "leg-inner", "cream", TUBE, (1.125, 0.007, -0.20), (1.125, 0.007, 0.17), 0.027)
    tube(k, "outer-foot", "leg-outer", "cream", TUBE, (0.720, -0.012, -0.20), (0.720, -0.012, 0.20), 0.026)
    k.own_bead("inner-cap-left", "leg-inner", "ink", RUBBER, (1.115, 0.011, 0.200), (0.036, 0.036, 0.036))
    return (
        text("The confetti: a yellow pot-bellied tongue with a cocoa spot and a blue stub, two cream paddles behind it, two fat foot bars and one black ball.", "Das Konfetti: eine gelbe Zunge mit Kugelbauch, kakaobraunem Fleck und blauem Stummel, dahinter zwei cremeweiße Paddel, zwei dicke Fußstangen und eine schwarze Kugel."),
        text("Cushion 130 mm thick in the belly (six times) so that a yellow core survives the contour in the side view, scorch mark 160 by 245 mm, foot bars 52 to 54 mm, the black cap a ball of 72 mm; pen 0.04 (0.1 mm contour, the thinnest that prints) instead of the library's 0.08.", "Polster im Bauch 130 mm dick (sechsfach), damit in der Seitenansicht ein gelber Kern die Kontur übersteht, Brandfleck 160 mal 245 mm, Fußstangen 52 bis 54 mm, die schwarze Kappe eine Kugel von 72 mm; Stift 0,04 (0,1 mm Kontur, die dünnste druckbare) statt der 0,08 der Bibliothek."),
        text("The tray is merged into the cushion, the two tubes of each leg frame into one paddle on its bone, the white caps into the foot bars. Traces of use: the scorch mark and the black cap.", "Die Wanne ist mit dem Polster verschmolzen, die zwei Rohre jedes Beinrahmens zu einem Paddel an seinem Knochen, die weißen Kappen mit den Fußstangen. Gebrauchsspuren: der Brandfleck und die schwarze Kappe."),
        text("Everything omitted at 1:200.", "Alles bei 1:200 Weggelassene."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    for solid in k.solids:
        id = solid["id"]
        if id.startswith(("scorch", "faded")):
            k.near[id].update(f=0.4, p=0.3)
        elif id.startswith("steam"):
            k.near[id].update(f=0.45, p=0.35)
        elif id == "cover":
            k.near[id].update(f=0.3)
        elif id == "rest":
            k.near[id].update(f=0.25, p=-0.1)
        elif id == "tray":
            k.near[id].update(f=0.2, p=-0.2)
        elif solid["bone"] == "board":
            k.near[id].update(f=0.1, p=-0.3)
        else:
            k.near[id].update(p=-0.6, **({"e": 0.19} if id.endswith("-foot") else {}))
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
