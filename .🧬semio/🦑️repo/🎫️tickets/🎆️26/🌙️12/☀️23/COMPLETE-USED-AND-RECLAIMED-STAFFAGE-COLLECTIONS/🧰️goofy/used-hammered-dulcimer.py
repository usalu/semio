"""🪕 Goofy used hammered dulcimer: every number placed by hand in the frame of its bone (dulcimer: metres along the long rail, off the back, towards the short rail; legs: along the rest bar, up the leg, off the leg plane; hammers: across, off the strings, from wrist to head).

Usage: python3 used-hammered-dulcimer.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-hammered-dulcimer.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from board import n, quaternion
from objects_board import Board, text

SLUG = "🪑️objects/used-hammered-dulcimer"
TOP, PLY, MAPLE, BRIDGE, BARE, STRING, NICKEL, LEATHER, HAMMER, BEECH, WEB = "birch-top-aged", "birch-plywood", "maple-lacquered", "maple-bridge", "bare-worn", "string-steel", "nickel-steel", "leather-worn", "maple-hammer", "beech-oiled", "cotton-webbing"
FLAT = quaternion([(1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)])
D = "dulcimer"


def slab(k, id, bone, sw, mat, rows, v, rv, exponent=7, near=None):
    """🧼 A soap-bar plate in the frame of its bone: rows of (lateral, from, to) along the bone, at height v with half thickness rv."""
    sections = [{"at": [n((a + b) / 2), n(v), n(w)], "rx": n((b - a) / 2), "ry": n(rv), "exponent": exponent, "rotation": FLAT} for w, a, b in rows]
    mid = k.world(bone, (sum((a + b) / 2 for _, a, b in rows) / len(rows), v, sum(w for w, _, _ in rows) / len(rows)))
    k._both(id, bone, sw, mat, "body", sections, mid, near)


def tube(k, id, bone, sw, mat, p, q, r0, r1=None, near=None):
    """🌭 A hose between two points of the frame of its bone, tapering from r0 to r1."""
    k.rope(id, bone, sw, mat, k.world(bone, p), k.world(bone, q), r0, r1, near=near)


def mirrored(rows):
    """🪞 The right-hand twin of rows of (lateral, from, to) on the 1.05 m long rail."""
    return [(w, 1.05 - b, 1.05 - a) for w, a, b in rows]


def over(level):
    """🥞 Paints a part lying on the tilted soundboard over the boards below it, seen from the player and from above."""
    return {"e": level, "p": level}


def character(k):
    k.pen = 0.08
    slab(k, "back", D, "shade", PLY, [(-0.224, 0.006, 1.028), (-0.205, 0.014, 1.036), (0.224, 0.281, 0.769)], 0.005, 0.005)
    k.own("long-rail", D, "cherry", MAPLE, [(0.004, 0.044, 0.036, 0.008), (0.03, 0.044, 0.044, 0.011), (1.00, 0.044, 0.044, 0.011), (1.028, 0.044, 0.034, 0.008)], w=-0.214, exponent=7)
    k.own("short-rail", D, "cherry", MAPLE, [(0.285, 0.044, 0.036, 0.008), (0.31, 0.044, 0.044, 0.011), (0.74, 0.044, 0.044, 0.011), (0.765, 0.044, 0.036, 0.008)], w=0.214, exponent=7)
    block = [(-0.222, 0.004, 0.074), (-0.20, 0.0156, 0.0856), (0.20, 0.2644, 0.3344), (0.222, 0.279, 0.349)]
    slab(k, "pin-block-left", D, "cherry", MAPLE, block, 0.047, 0.043)
    slab(k, "pin-block-right", D, "cherry", MAPLE, [(-0.222, 0.966, 1.026), (-0.20, 0.9644, 1.0344), (0.20, 0.7156, 0.7856), (0.222, 0.701, 0.771)], 0.047, 0.043)
    slab(k, "top-near", D, "sunflower", TOP, [(-0.205, 0.0674, 0.9826), (-0.04, 0.1701, 0.8799)], 0.083, 0.005)
    slab(k, "top-far", D, "sunflower", TOP, [(0.04, 0.2199, 0.8301), (0.205, 0.3226, 0.7274)], 0.083, 0.005)
    hole = [(-0.046, 0.166, 0.0), (-0.03, 0.1763, 0.0294), (-0.015, 0.1857, 0.0392), (0.0, 0.195, 0.042), (0.015, 0.2043, 0.0392), (0.03, 0.2137, 0.0294), (0.046, 0.2236, 0.0)]
    slab(k, "top-left", D, "sunflower", TOP, [(w, edge, 0.33 - h) for w, edge, h in hole], 0.083, 0.005)
    slab(k, "top-middle", D, "sunflower", TOP, [(w, 0.33 + h, 0.60 - h) for w, edge, h in hole], 0.083, 0.005)
    slab(k, "top-right", D, "sunflower", TOP, [(w, 0.60 + h, 1.05 - edge) for w, edge, h in hole], 0.083, 0.005)
    slab(k, "bare-treble", D, "cream", BARE, [(-0.17, 0.405, 0.458), (0.17, 0.40, 0.45)], 0.0895, 0.002, exponent=4, near=over(0.1))
    slab(k, "bare-bass", D, "cream", BARE, [(-0.15, 0.725, 0.775), (0.12, 0.655, 0.70)], 0.0895, 0.002, exponent=4, near=over(0.1))
    tube(k, "treble-bridge", D, "cherry", BRIDGE, (0.478, 0.094, -0.19), (0.468, 0.094, 0.19), 0.010, near=over(0.2))
    tube(k, "bass-bridge", D, "cherry", BRIDGE, (0.80, 0.094, -0.19), (0.70, 0.094, 0.17), 0.010, near=over(0.2))
    for i, (w, a) in enumerate(((-0.17, 0.0692), (-0.085, 0.1221), (0.0, 0.175), (0.085, 0.2279), (0.165, 0.2777))):
        tube(k, "string-%d" % (i + 1), D, "ink", STRING, (a, 0.103, w), (1.05 - a, 0.103, w), 0.004, near=over(0.3))
    for i, (w, u) in enumerate(((-0.14, 0.967), (-0.07, 0.924), (0.0, 0.88), (0.07, 0.836), (0.14, 0.793))):
        k.own_bead("pin-%d" % (i + 1), D, "sky", NICKEL, (u, 0.093, w), (0.011, 0.006, 0.011), near=over(0.35))
    k.own_bead("rail-scuff", D, "cream", BARE, (0.30, 0.045, -0.2275), (0.075, 0.022, 0.003))
    k.own("rack", D, "cream", HAMMER, [(0.40, 0.070, 0.009, 0.012), (0.415, 0.070, 0.012, 0.016), (0.535, 0.070, 0.012, 0.016), (0.55, 0.070, 0.009, 0.012)], w=-0.243, exponent=7)
    k.own_bend("handle", D, "shade", LEATHER, [(0.46, 0.042, -0.232, 0.009), (0.475, 0.042, -0.262, 0.009), (0.575, 0.042, -0.262, 0.009), (0.59, 0.042, -0.232, 0.009)])
    for side, u in (("left", 0.30), ("right", 0.75)):
        k.own("cleat-" + side, D, "shade", PLY, [(u - 0.04, -0.012, 0.009, 0.010), (u - 0.03, -0.012, 0.011, 0.012), (u + 0.03, -0.012, 0.011, 0.012), (u + 0.04, -0.012, 0.009, 0.010)], w=-0.125, exponent=7)
    for side, u in (("l", -0.03), ("r", 0.03)):
        tube(k, "hammer-shaft-" + side, "hammer-" + side, "cream", HAMMER, (u, 0.012, 0.06), (u, 0.012, 0.258), 0.007, 0.006, near=over(0.4))
        k.own_bead("hammer-head-" + side, "hammer-" + side, "ink", LEATHER, (u, 0.012, 0.268), (0.011, 0.011, 0.018), near=over(0.45))
    for side, s in (("right", -1), ("left", 1)):
        tube(k, "outer-leg-" + side, "frame-a", "sunflower", BEECH, (s * 0.27, -0.58, 0.0), (s * 0.27, 0.325, 0.0), 0.018)
        tube(k, "outer-foot-" + side, "frame-a", "shade", BEECH, (s * 0.27, -0.650, 0.0), (s * 0.27, -0.585, 0.0), 0.020)
        tube(k, "inner-leg-" + side, "frame-b", "sunflower", BEECH, (s * 0.235, -0.575, 0.0), (s * 0.235, 0.375, 0.0), 0.018)
        tube(k, "inner-foot-" + side, "frame-b", "shade", BEECH, (s * 0.235, -0.643, 0.0), (s * 0.235, -0.58, 0.0), 0.020)
        tube(k, "pivot-bolt-" + side, "frame-a", "sky", NICKEL, (s * 0.222, 0.0, 0.0), (s * 0.29, 0.0, 0.0), 0.010)
        slab(k, "strap-near-" + side, "strap-a", "grass", WEB, [(0.0, s * 0.16 - 0.025, s * 0.16 + 0.025), (0.158, s * 0.16 - 0.025, s * 0.16 + 0.025)], 0.015, 0.003, exponent=4)
        slab(k, "strap-far-" + side, "strap-b", "grass", WEB, [(-0.158, s * 0.16 - 0.025, s * 0.16 + 0.025), (0.0, s * 0.16 - 0.025, s * 0.16 + 0.025)], 0.015, 0.003, exponent=4)
    tube(k, "near-rest-bar", "frame-a", "cream", BEECH, (-0.30, 0.2935, 0.0), (0.30, 0.2935, 0.0), 0.013)
    tube(k, "far-rest-bar", "frame-b", "cream", BEECH, (-0.265, 0.3786, 0.0), (0.265, 0.3786, 0.0), 0.013)
    tube(k, "outer-stretcher", "frame-a", "cream", BEECH, (-0.27, -0.42, 0.0), (0.27, -0.42, 0.0), 0.012)
    tube(k, "inner-stretcher", "frame-b", "cream", BEECH, (-0.235, -0.42, 0.0), (0.235, -0.42, 0.0), 0.012)
    return (
        text("The character: a cherry red trapezoid tray with a sunflower lid of five boards that leave two round sound holes open onto the cocoa back, tilted towards the player on a scissor stand of four yellow hoses with cocoa feet; two cherry bridges run slightly oblique under five ink strings, two cream hammers with black leather heads lie across them.", "Die Figur: eine kirschrote Trapezwanne mit sonnengelbem Deckel aus fünf Brettern, die zwei runde Schalllöcher auf den kakaobraunen Boden offen lassen, zum Spieler geneigt auf einem Scherenständer aus vier gelben Schläuchen mit kakaobraunen Füßen; zwei kirschrote Stege laufen leicht schräg unter fünf Tuschesaiten, zwei cremeweiße Schlägel mit schwarzen Lederköpfen liegen quer darauf."),
        text("Legs hoses of 36 mm instead of 22 by 40 mm, feet 40 mm, bars 24 to 26 mm, bridges hoses of 20 mm, strings 8 mm instead of under 1 mm and five instead of 62, the hammers set 100 mm apart instead of 43 mm so that the bridge shows between them, pins swollen to knobs of 22 mm, hammer heads 22 by 36 mm, sound holes 84 mm; pen 0.08 (0.2 mm contour), so that the strings do not drown the foreshortened top in the elevation; the outer box is the realistic one.", "Beine Schläuche von 36 mm statt 22 mal 40 mm, Füße 40 mm, Stäbe 24 bis 26 mm, Stege Schläuche von 20 mm, Saiten 8 mm statt unter 1 mm und fünf statt 62, die Schlägel 100 mm statt 43 mm auseinander, damit der Steg dazwischen sichtbar bleibt, Wirbel zu Knäufen von 22 mm geschwollen, Schlägelköpfe 22 mal 36 mm, Schalllöcher 84 mm; Stift 0,08 (0,2 mm Kontur), damit die Saiten die verkürzte Decke im Aufriss nicht ertränken; der Außenkasten ist der realistische."),
        text("The box is hollow: back, long rail, short rail and two slanted pin blocks carry a soundboard of five soap bars whose middle row is cut round about the two holes. Side bridges are part of the pin blocks, 62 tuning pins are five sky knobs. Traces of use: a cream bare strip left of each bridge, the cream scuff on the long rail, the near right corner drawn in by 20 mm, the cocoa scuffed feet and the black leather of the hammer heads.", "Der Kasten ist hohl: Boden, lange Zarge, kurze Zarge und zwei schräge Stimmstöcke tragen eine Decke aus fünf Seifenstücken, deren mittlere Reihe um die zwei Löcher rund ausgeschnitten ist. Die Seitenstege gehören zu den Stimmstöcken, 62 Stimmwirbel sind fünf himmelblaue Knäufe. Gebrauchsspuren: je ein cremeweißer blanker Streifen links von jedem Steg, die cremeweiße Scheuerstelle an der langen Zarge, die vordere rechte Ecke um 20 mm eingezogen, die kakaobraun abgestoßenen Füße und das schwarze Leder der Schlägelköpfe."),
        text("Hitch pins, rosettes of the sound holes, bridge caps and course spacing, buckles of the straps, washers of the pivot bolts, the two holes of the rack.", "Anhängestifte, Rosetten der Schalllöcher, Stegauflagen und Chorabstände, Schnallen der Gurte, Scheiben der Gelenkbolzen, die zwei Löcher des Halters."),
    )


def toy(k):
    k.pen = 0.06
    slab(k, "back", D, "shade", PLY, [(-0.224, 0.006, 1.03), (-0.20, 0.016, 1.034), (0.224, 0.281, 0.769)], 0.006, 0.006)
    k.own("long-rail", D, "cherry", MAPLE, [(0.004, 0.045, 0.036, 0.010), (0.04, 0.045, 0.045, 0.014), (0.99, 0.045, 0.045, 0.014), (1.03, 0.045, 0.034, 0.010)], w=-0.211, exponent=7)
    k.own("short-rail", D, "cherry", MAPLE, [(0.285, 0.045, 0.036, 0.010), (0.32, 0.045, 0.045, 0.014), (0.73, 0.045, 0.045, 0.014), (0.765, 0.045, 0.036, 0.010)], w=0.211, exponent=7)
    slab(k, "pin-block-left", D, "cherry", MAPLE, [(-0.222, 0.004, 0.084), (0.222, 0.279, 0.359)], 0.047, 0.043)
    slab(k, "pin-block-right", D, "cherry", MAPLE, [(-0.222, 0.956, 1.03), (-0.19, 0.946, 1.026), (0.222, 0.691, 0.771)], 0.047, 0.043)
    slab(k, "top-near", D, "sunflower", TOP, [(-0.205, 0.0674, 0.9826), (-0.045, 0.167, 0.883)], 0.083, 0.005)
    slab(k, "top-far", D, "sunflower", TOP, [(0.045, 0.223, 0.827), (0.205, 0.3226, 0.7274)], 0.083, 0.005)
    hole = [(-0.05, 0.1639, 0.0), (-0.028, 0.1776, 0.0365), (0.0, 0.195, 0.046), (0.028, 0.2124, 0.0365), (0.05, 0.2261, 0.0)]
    slab(k, "top-left", D, "sunflower", TOP, [(w, edge, 0.33 - h) for w, edge, h in hole], 0.083, 0.005)
    slab(k, "top-middle", D, "sunflower", TOP, [(w, 0.33 + h, 0.60 - h) for w, edge, h in hole], 0.083, 0.005)
    slab(k, "top-right", D, "sunflower", TOP, [(w, 0.60 + h, 1.05 - edge) for w, edge, h in hole], 0.083, 0.005)
    slab(k, "bare-treble", D, "cream", BARE, [(-0.17, 0.395, 0.455), (0.17, 0.39, 0.445)], 0.0895, 0.002, exponent=4, near=over(0.1))
    slab(k, "bare-bass", D, "cream", BARE, [(-0.15, 0.715, 0.772), (0.12, 0.645, 0.697)], 0.0895, 0.002, exponent=4, near=over(0.1))
    tube(k, "treble-bridge", D, "cherry", BRIDGE, (0.478, 0.093, -0.185), (0.468, 0.093, 0.185), 0.013, near=over(0.2))
    tube(k, "bass-bridge", D, "cherry", BRIDGE, (0.80, 0.093, -0.185), (0.70, 0.093, 0.165), 0.013, near=over(0.2))
    for i, (w, a) in enumerate(((-0.16, 0.078), (0.0, 0.178), (0.16, 0.278))):
        tube(k, "string-%d" % (i + 1), D, "ink", STRING, (a, 0.105, w), (1.05 - a, 0.105, w), 0.006, near=over(0.3))
    for i, (w, u) in enumerate(((-0.125, 0.955), (0.0, 0.878), (0.125, 0.80))):
        k.own_bead("pin-%d" % (i + 1), D, "sky", NICKEL, (u, 0.094, w), (0.016, 0.007, 0.016), near=over(0.35))
    k.own_bead("rail-scuff", D, "cream", BARE, (0.28, 0.045, -0.2275), (0.09, 0.028, 0.003))
    k.own("rack", D, "cream", HAMMER, [(0.39, 0.068, 0.010, 0.013), (0.41, 0.068, 0.015, 0.019), (0.54, 0.068, 0.015, 0.019), (0.56, 0.068, 0.010, 0.013)], w=-0.245, exponent=7)
    k.own_bend("handle", D, "shade", LEATHER, [(0.455, 0.036, -0.232, 0.012), (0.475, 0.036, -0.264, 0.012), (0.575, 0.036, -0.264, 0.012), (0.595, 0.036, -0.232, 0.012)])
    for side, u in (("left", 0.30), ("right", 0.75)):
        k.own("cleat-" + side, D, "shade", PLY, [(u - 0.05, -0.013, 0.010, 0.012), (u - 0.035, -0.013, 0.012, 0.015), (u + 0.035, -0.013, 0.012, 0.015), (u + 0.05, -0.013, 0.010, 0.012)], w=-0.12, exponent=7)
    for side, u in (("l", -0.04), ("r", 0.04)):
        tube(k, "hammer-shaft-" + side, "hammer-" + side, "cream", HAMMER, (u, 0.017, 0.06), (u, 0.017, 0.252), 0.0095, 0.008, near=over(0.4))
        k.own_bead("hammer-head-" + side, "hammer-" + side, "ink", LEATHER, (u, 0.017, 0.264), (0.015, 0.014, 0.024), near=over(0.45))
    for side, s in (("right", -1), ("left", 1)):
        tube(k, "outer-leg-" + side, "frame-a", "sunflower", BEECH, (s * 0.27, -0.57, -0.001), (s * 0.27, 0.322, -0.001), 0.021)
        tube(k, "outer-foot-" + side, "frame-a", "shade", BEECH, (s * 0.27, -0.647, -0.003), (s * 0.27, -0.575, -0.003), 0.023)
        tube(k, "inner-leg-" + side, "frame-b", "sunflower", BEECH, (s * 0.235, -0.565, -0.001), (s * 0.235, 0.372, -0.001), 0.021)
        tube(k, "inner-foot-" + side, "frame-b", "shade", BEECH, (s * 0.235, -0.640, -0.003), (s * 0.235, -0.57, -0.003), 0.023)
        slab(k, "strap-near-" + side, "strap-a", "grass", WEB, [(0.0, s * 0.16 - 0.03, s * 0.16 + 0.03), (0.158, s * 0.16 - 0.03, s * 0.16 + 0.03)], 0.0175, 0.003, exponent=4)
        slab(k, "strap-far-" + side, "strap-b", "grass", WEB, [(-0.158, s * 0.16 - 0.03, s * 0.16 + 0.03), (0.0, s * 0.16 - 0.03, s * 0.16 + 0.03)], 0.0175, 0.003, exponent=4)
    tube(k, "near-rest-bar", "frame-a", "cream", BEECH, (-0.30, 0.2935, 0.0), (0.30, 0.2935, 0.0), 0.014)
    tube(k, "far-rest-bar", "frame-b", "cream", BEECH, (-0.265, 0.3786, 0.0), (0.265, 0.3786, 0.0), 0.014)
    tube(k, "outer-stretcher", "frame-a", "cream", BEECH, (-0.27, -0.42, 0.0), (0.27, -0.42, 0.0), 0.015)
    tube(k, "inner-stretcher", "frame-b", "cream", BEECH, (-0.235, -0.42, 0.0), (0.235, -0.42, 0.0), 0.015)
    return (
        text("The toy: the cherry red trapezoid tray with its sunflower lid of five boards and two open sound holes, tilted on four fat yellow legs with cocoa feet; two cherry bridges under three ink strings, three blue tuning knobs, two cream hammers with black heads.", "Das Spielzeug: die kirschrote Trapezwanne mit sonnengelbem Deckel aus fünf Brettern und zwei offenen Schalllöchern, geneigt auf vier dicken gelben Beinen mit kakaobraunen Füßen; zwei kirschrote Stege unter drei Tuschesaiten, drei blaue Stimmknäufe, zwei cremeweiße Schlägel mit schwarzen Köpfen."),
        text("Legs 42 mm, feet 46 mm, bars 28 to 30 mm, bridges 26 mm, three strings of 12 mm, three pins of 32 mm, hammer shafts 19 mm with heads of 30 by 48 mm, sound holes 92 mm, handle 24 mm; pen 0.06 (0.15 mm contour).", "Beine 42 mm, Füße 46 mm, Stäbe 28 bis 30 mm, Stege 26 mm, drei Saiten von 12 mm, drei Wirbel von 32 mm, Schlägelstiele 19 mm mit Köpfen von 30 mal 48 mm, Schalllöcher 92 mm, Griff 24 mm; Stift 0,06 (0,15 mm Kontur)."),
        text("The box stays hollow with back, four rails and a lid of five boards; strings three of five, pins three of five. Traces of use: both bare strips, the scuff of the long rail, the drawn-in near right corner, the cocoa feet.", "Der Kasten bleibt hohl mit Boden, vier Zargen und einem Deckel aus fünf Brettern; Saiten drei von fünf, Wirbel drei von fünf. Gebrauchsspuren: beide blanken Streifen, die Scheuerstelle der langen Zarge, die eingezogene vordere rechte Ecke, die kakaobraunen Füße."),
        text("Pivot bolts, hitch pins, rosettes, strap buckles, the holes of the rack.", "Gelenkbolzen, Anhängestifte, Rosetten, Gurtschnallen, die Löcher des Halters."),
    )


def pictogram(k):
    k.pen = 0.05
    slab(k, "back", D, "shade", PLY, [(-0.223, 0.006, 1.044), (0.223, 0.281, 0.769)], 0.007, 0.007)
    k.own("long-rail", D, "cherry", MAPLE, [(0.006, 0.045, 0.034, 0.012), (0.05, 0.045, 0.045, 0.018), (1.00, 0.045, 0.045, 0.018), (1.044, 0.045, 0.034, 0.012)], w=-0.207, exponent=7)
    k.own("short-rail", D, "cherry", MAPLE, [(0.285, 0.045, 0.034, 0.012), (0.33, 0.045, 0.045, 0.018), (0.72, 0.045, 0.045, 0.018), (0.765, 0.045, 0.034, 0.012)], w=0.207, exponent=7)
    block = [(-0.222, 0.004, 0.094), (0.222, 0.279, 0.369)]
    slab(k, "pin-block-left", D, "cherry", MAPLE, block, 0.047, 0.043)
    slab(k, "pin-block-right", D, "cherry", MAPLE, mirrored(block), 0.047, 0.043)
    slab(k, "top-near", D, "sunflower", TOP, [(-0.20, 0.0756, 0.9744), (-0.055, 0.166, 0.884)], 0.083, 0.006)
    slab(k, "top-far", D, "sunflower", TOP, [(0.055, 0.234, 0.816), (0.20, 0.324, 0.726)], 0.083, 0.006)
    hole = [(-0.058, 0.164, 0.0), (-0.03, 0.181, 0.046), (0.0, 0.20, 0.055), (0.03, 0.219, 0.046), (0.058, 0.236, 0.0)]
    slab(k, "top-left", D, "sunflower", TOP, [(w, edge, 0.33 - h) for w, edge, h in hole], 0.083, 0.006)
    slab(k, "top-middle", D, "sunflower", TOP, [(w, 0.33 + h, 0.61 - h) for w, edge, h in hole], 0.083, 0.006)
    slab(k, "top-right", D, "sunflower", TOP, [(w, 0.61 + h, 1.05 - edge) for w, edge, h in hole], 0.083, 0.006)
    slab(k, "bare-treble", D, "cream", BARE, [(-0.16, 0.385, 0.455), (0.16, 0.38, 0.445)], 0.0905, 0.002, exponent=4, near=over(0.1))
    tube(k, "treble-bridge", D, "cherry", BRIDGE, (0.48, 0.092, -0.175), (0.468, 0.092, 0.175), 0.017, near=over(0.2))
    tube(k, "bass-bridge", D, "cherry", BRIDGE, (0.80, 0.092, -0.175), (0.71, 0.092, 0.15), 0.017, near=over(0.2))
    tube(k, "string-1", D, "ink", STRING, (0.24, 0.106, 0.12), (0.81, 0.106, 0.12), 0.008, near=over(0.3))
    k.own_bead("rail-scuff", D, "cream", BARE, (0.26, 0.045, -0.2275), (0.11, 0.032, 0.003))
    k.own("rack", D, "cream", HAMMER, [(0.38, 0.066, 0.012, 0.014), (0.41, 0.066, 0.018, 0.022), (0.54, 0.066, 0.018, 0.022), (0.57, 0.066, 0.012, 0.014)], w=-0.247, exponent=7)
    k.own_bend("handle", D, "shade", LEATHER, [(0.45, 0.030, -0.232, 0.015), (0.475, 0.030, -0.262, 0.015), (0.575, 0.030, -0.262, 0.015), (0.60, 0.030, -0.232, 0.015)])
    for side, u in (("l", -0.06), ("r", 0.06)):
        tube(k, "hammer-shaft-" + side, "hammer-" + side, "cream", HAMMER, (u, 0.022, 0.06), (u, 0.022, 0.24), 0.016, 0.015, near=over(0.4))
        k.own_bead("hammer-head-" + side, "hammer-" + side, "ink", LEATHER, (u, 0.022, 0.258), (0.024, 0.020, 0.034), near=over(0.45))
    for side, s in (("right", -1), ("left", 1)):
        tube(k, "outer-leg-" + side, "frame-a", "sunflower", BEECH, (s * 0.27, -0.55, -0.006), (s * 0.27, 0.318, -0.006), 0.026)
        tube(k, "outer-foot-" + side, "frame-a", "shade", BEECH, (s * 0.27, -0.639, -0.008), (s * 0.27, -0.56, -0.008), 0.028)
        tube(k, "inner-leg-" + side, "frame-b", "sunflower", BEECH, (s * 0.235, -0.545, -0.006), (s * 0.235, 0.368, -0.006), 0.026)
        tube(k, "inner-foot-" + side, "frame-b", "shade", BEECH, (s * 0.235, -0.637, -0.008), (s * 0.235, -0.555, -0.008), 0.028)
    slab(k, "strap-near", "strap-a", "grass", WEB, [(0.0, -0.06, 0.06), (0.158, -0.06, 0.06)], 0.0185, 0.0035, exponent=4)
    slab(k, "strap-far", "strap-b", "grass", WEB, [(-0.158, -0.06, 0.06), (0.0, -0.06, 0.06)], 0.0185, 0.0035, exponent=4)
    tube(k, "near-rest-bar", "frame-a", "cream", BEECH, (-0.29, 0.2935, 0.0), (0.29, 0.2935, 0.0), 0.015)
    tube(k, "far-rest-bar", "frame-b", "cream", BEECH, (-0.26, 0.3786, 0.0), (0.26, 0.3786, 0.0), 0.015)
    return (
        text("The pictogram: a cherry red trapezoid with a sunflower lid and two open holes, tilted on an X of four fat yellow legs with cocoa feet; two cherry bridges, one ink string, two cream hammers with black heads.", "Das Piktogramm: ein kirschrotes Trapez mit sonnengelbem Deckel und zwei offenen Löchern, geneigt auf einem X aus vier dicken gelben Beinen mit kakaobraunen Füßen; zwei kirschrote Stege, eine Tuschesaite, zwei cremeweiße Schlägel mit schwarzen Köpfen."),
        text("Legs 52 mm, feet 56 mm, rest bars 30 mm, bridges 34 mm, one string of 16 mm, hammer shafts 32 mm with heads of 48 by 68 mm, sound holes 110 mm, handle 30 mm; pen 0.05 (0.125 mm contour).", "Beine 52 mm, Füße 56 mm, Auflagestäbe 30 mm, Stege 34 mm, eine Saite von 16 mm, Schlägelstiele 32 mm mit Köpfen von 48 mal 68 mm, Schalllöcher 110 mm, Griff 30 mm; Stift 0,05 (0,125 mm Kontur)."),
        text("The box stays hollow with back, four rails and a lid of five boards; one strap of 120 mm in two halves stands for the two. Traces of use: the bare strip left of the treble bridge, the scuff of the long rail, the cocoa feet.", "Der Kasten bleibt hohl mit Boden, vier Zargen und einem Deckel aus fünf Brettern; ein Gurt von 120 mm in zwei Hälften steht für die zwei. Gebrauchsspuren: der blanke Streifen links vom Diskantsteg, die Scheuerstelle der langen Zarge, die kakaobraunen Füße."),
        text("Tuning pins, stretchers, cleats, pivot bolts, the bare strip of the bass bridge, the knocked-off corner.", "Stimmwirbel, Streben, Leisten, Gelenkbolzen, der blanke Streifen am Basssteg, die abgestoßene Ecke."),
    )


def confetti(k):
    k.pen = 0.04
    slab(k, "box", D, "cherry", MAPLE, [(-0.222, 0.004, 1.046), (0.222, 0.279, 0.771)], 0.043, 0.043)
    slab(k, "top", D, "sunflower", TOP, [(-0.165, 0.14, 0.91), (0.165, 0.36, 0.69)], 0.090, 0.006, near=over(0.05))
    slab(k, "bare-treble", D, "cream", BARE, [(-0.13, 0.25, 0.45), (0.13, 0.39, 0.46)], 0.097, 0.002, exponent=4, near=over(0.1))
    tube(k, "treble-bridge", D, "cherry", BRIDGE, (0.50, 0.098, -0.13), (0.49, 0.098, 0.12), 0.022, near=over(0.2))
    k.own_bend("handle", D, "shade", LEATHER, [(0.44, 0.045, -0.235, 0.022), (0.47, 0.045, -0.265, 0.022), (0.58, 0.045, -0.265, 0.022), (0.61, 0.045, -0.235, 0.022)])
    tube(k, "hammer-shaft-l", "hammer-l", "cream", HAMMER, (0.10, 0.025, 0.07), (0.10, 0.025, 0.20), 0.030, near=over(0.4))
    k.own_bead("hammer-head-l", "hammer-l", "ink", LEATHER, (0.10, 0.025, 0.245), (0.036, 0.030, 0.045), near=over(0.45))
    tube(k, "hammer-shaft-r", "hammer-r", "cream", HAMMER, (0.20, 0.025, 0.07), (0.20, 0.025, 0.20), 0.030, near=over(0.4))
    k.own_bead("hammer-head-r", "hammer-r", "ink", LEATHER, (0.20, 0.025, 0.245), (0.036, 0.030, 0.045), near=over(0.45))
    for side, s in (("right", -1), ("left", 1)):
        tube(k, "outer-leg-" + side, "frame-a", "sunflower", BEECH, (s * 0.265, -0.611, -0.025), (s * 0.265, 0.28, -0.025), 0.045)
        tube(k, "inner-leg-" + side, "frame-b", "shade", BEECH, (s * 0.16, -0.625, -0.025), (s * 0.16, 0.33, -0.025), 0.045)
    slab(k, "strap-near", "strap-a", "grass", WEB, [(0.0, -0.09, 0.09), (0.158, -0.09, 0.09)], 0.017, 0.005, exponent=4)
    slab(k, "strap-far", "strap-b", "grass", WEB, [(-0.158, -0.09, 0.09), (0.0, -0.09, 0.09)], 0.02, 0.005, exponent=4)
    return (
        text("The confetti: a cherry red trapezoid with a sunflower top on an X of two yellow and two cocoa hoses; one cherry bridge, a cream bare strip beside it and two cream hammers with black heads.", "Das Konfetti: ein kirschrotes Trapez mit sonnengelber Decke auf einem X aus zwei gelben und zwei kakaobraunen Schläuchen; ein kirschroter Steg, daneben ein cremeweißer blanker Streifen und zwei cremeweiße Schlägel mit schwarzen Köpfen."),
        text("Legs 90 mm, the inner pair moved 75 mm inwards so that the two frames read apart, bridge 44 mm, hammer shafts 60 mm with heads of 72 by 90 mm, set 100 mm apart instead of 43 mm and both right of the bridge so that each reads alone, handle 44 mm, one strap of 180 mm; pen 0.04 (0.1 mm contour).", "Beine 90 mm, das innere Paar 75 mm nach innen gerückt, damit die zwei Rahmen getrennt lesbar sind, Steg 44 mm, Schlägelstiele 60 mm mit Köpfen von 72 mal 90 mm, 100 mm statt 43 mm auseinander und beide rechts vom Steg, damit jeder für sich lesbar ist, Griff 44 mm, ein Gurt von 180 mm; Stift 0,04 (0,1 mm Kontur)."),
        text("Box and back are one cherry soap bar under one sunflower top; the inner frame of the stand is cocoa so that the X keeps two colours and both frames stay apart when folded. The one trace of use: the bare strip beside the treble bridge.", "Kasten und Boden sind ein kirschrotes Seifenstück unter einer sonnengelben Decke; der innere Rahmen des Ständers ist kakaobraun, damit das X zwei Farben behält und beide Rahmen zusammengelegt getrennt bleiben. Die eine Gebrauchsspur: der blanke Streifen neben dem Diskantsteg."),
        text("Sound holes, strings, pins, bass bridge, rest bars, stretchers, cleats, rack, scuffs of rail and feet.", "Schalllöcher, Saiten, Wirbel, Basssteg, Auflagestäbe, Streben, Leisten, Halter, Scheuerstellen an Zarge und Füßen."),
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
