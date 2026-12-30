"""🪨 Goofy reclaimed roof slates in a crate: every number placed by hand (rest-pose metres: ahead, up, left; offered slates and sarking boards in the frame of their own bone: along, across, through).

Usage: python3 reclaimed-slate-crate.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/reclaimed-slate-crate.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from c_kit import LIMB, n
from objects_board import Board, text

SLUG = "🧱️components/reclaimed-slate-crate"
CLEAN, WORN = "slate-clean", "slate-weathered"
PALLET, CRATE, SARKING = "pallet-timber", "crate-timber", "sarking-timber"
TRIM = (0.0, 0.003, 0.0, 0.003, 0.006)
OFFERED = {(0, 0): "sky", (0, 1): "cream", (0, 2): "sky", (1, 0): "cream", (1, 1): "sky", (1, 2): "cream", (2, 0): "sky", (2, 1): "cream", (2, 2): "sky", (3, 0): "cream", (3, 1): "sky", (3, 2): "cream", (4, 0): "sky", (4, 1): "cream", (4, 2): "sky"}


def plate(k, id, bone, sw, mat, v, w, rv, rw, u0, u1):
    """🧼 A soap-bar plate in the frame of its bone: centre across and through, half sizes, from u0 to u1 along."""
    k.own(id, bone, sw, mat, [(u0, v, rv * 0.97, rw * 0.97), (u0 + 0.012, v, rv, rw), (u1 - 0.012, v, rv, rw), (u1, v, rv * 0.97, rw * 0.97)], w=w, exponent=7)


def skin(k, id, bone, sw, rows):
    """👅 A soft plate along an offered slate: rows of (along, across, half width, distance of its middle from the bedding face, half thickness)."""
    sections = [{"at": [n(u), n(v), n(-w)], "rx": n(rv), "ry": n(rw), "exponent": 7, "rotation": LIMB} for u, v, rv, w, rw in rows]
    k._both(id, bone, sw, WORN, "body", sections, k.world(bone, (0.15, 0.10, -rows[0][3])), None)


def tongue(k, course, place, rows):
    """🪨 An offered slate with a round tail, a wedge that thickens towards the tail so that every course lies on the one below: rows of (along, across, half width, thickness)."""
    skin(k, "slate-c%d-%d" % (course, place), "slate-c%d-%d" % (course, place), OFFERED[course, place], [(u - (TRIM[course] if u > 0.29 else 0.0), v, rv, t / 2, t / 2) for u, v, rv, t in rows])


def character(k):
    k.pen = 0.10
    for tag, x, rx in (("rear", 0.052, 0.052), ("middle", 0.40, 0.074), ("front", 0.748, 0.052)):
        k.box("skid-" + tag, "pallet", "shade", PALLET, x, 0.015, 0.0, rx, 0.015, 0.60)
        for side, z in (("right", -0.524), ("centre", 0.0), ("left", 0.524)):
            k.box("block-%s-%s" % (tag, side), "pallet", "sunflower", PALLET, x, 0.066, z, rx - 0.002, 0.038, 0.074)
    for i, (x, rx) in enumerate(((0.074, 0.074), (0.237, 0.052), (0.40, 0.074), (0.563, 0.052), (0.726, 0.074))):
        k.box("deck-%d" % (i + 1), "pallet", "shade", PALLET, x, 0.122, 0.0, rx, 0.022, 0.60)
    for end, x in (("rear", 0.067), ("front", 0.733)):
        for side, z in (("right", -0.533), ("left", 0.533)):
            k.box("post-%s-%s" % (end, side), "crate", "shade", CRATE, x, 0.366, z, 0.037, 0.223, 0.037)
    k.box("cleat-rear", "crate", "shade", CRATE, 0.043, 0.366, 0.0, 0.015, 0.221, 0.037)
    k.box("cleat-front", "crate", "shade", CRATE, 0.757, 0.366, 0.0, 0.015, 0.221, 0.037)
    for i, y in enumerate((0.193, 0.384, 0.538)):
        k.box("slat-rear-%d" % (i + 1), "crate", "sunflower", CRATE, 0.060, y, 0.0, 0.015, 0.047, 0.515)
        k.box("slat-front-%d" % (i + 1), "crate", "cream" if i == 1 else "sunflower", CRATE, 0.740, y, 0.0, 0.015, 0.047, 0.515)
    for i, y in enumerate((0.191, 0.387, 0.536)):
        k.box("slat-right-%d" % (i + 1), "crate", "sunflower", CRATE, 0.40, y, -0.538, 0.330, 0.047, 0.015)
        k.box("slat-left-%d" % (i + 1), "crate", "sunflower", CRATE, 0.40, y, 0.538, 0.330, 0.047, 0.015)
    for i, (z, top) in enumerate(((-0.4755, 0.560), (-0.425, 0.546), (-0.325, 0.566), (-0.223, 0.548), (-0.1215, 0.562), (-0.020, 0.544), (0.082, 0.568), (0.182, 0.552), (0.2325, 0.564), (0.283, 0.545), (0.3335, 0.560), (0.384, 0.570), (0.4345, 0.550), (0.485, 0.563))):
        k.box("tier-2-rear-%d" % (i + 1), "row-t2-a", "shade" if i in (4, 10) else "sky", CLEAN, 0.226, (0.355 + top) / 2, z, 0.147, (top - 0.355) / 2, 0.022)
    for i, (z, top) in enumerate(((-0.4755, 0.548), (-0.425, 0.565), (-0.325, 0.550), (-0.223, 0.567), (-0.1215, 0.546), (-0.020, 0.561), (0.082, 0.549), (0.182, 0.568), (0.2325, 0.547), (0.283, 0.562), (0.3335, 0.551), (0.384, 0.544), (0.4345, 0.566), (0.485, 0.552))):
        k.box("tier-2-front-%d" % (i + 1), "row-t2-b", "shade" if i in (3, 8, 12) else "sky", CLEAN, 0.572, (0.355 + top) / 2, z, 0.147, (top - 0.355) / 2, 0.022)
    for i, (z, rz) in enumerate(((-0.490, 0.028), (-0.430, 0.028), (-0.312, 0.036), (-0.235, 0.036), (-0.109, 0.036), (-0.032, 0.036), (0.095, 0.036), (0.172, 0.036), (0.249, 0.036), (0.326, 0.036), (0.403, 0.036), (0.480, 0.036))):
        k.box("tier-1-rear-%d" % (i + 1), "row-t1-a", "shade" if i == 7 else "sky", CLEAN, 0.226, 0.247, z, 0.147, 0.100, rz)
    for i, z in enumerate((-0.4836, -0.4092, -0.3348, -0.2604, -0.1860, -0.1116, -0.0372, 0.0372, 0.1116, 0.1860, 0.2604, 0.3348, 0.4092, 0.4836)):
        k.box("tier-1-front-%d" % (i + 1), "row-t1-b", "shade" if i in (2, 10) else "sky", CLEAN, 0.572, 0.247, z, 0.147, 0.100, 0.034)
    for n in range(3):
        plate(k, "board-%d" % n, "board-%d" % n, "cherry", SARKING, -0.012, 0.0, 0.015, 0.520, 0.001, 0.139)
    for n in (3, 4):
        plate(k, "board-%d" % n, "board-%d" % n, "cherry", SARKING, -0.008, 0.0, 0.015, 0.520, 0.001, 0.139)
    plate(k, "fillet", "fillet", "sunflower", SARKING, 0.006, 0.0, 0.013, 0.515, 0.0, 0.045)
    whole = [(0.000, 0.100, 0.090, 0.030), (0.025, 0.100, 0.099, 0.032), (0.230, 0.100, 0.099, 0.045), (0.275, 0.100, 0.090, 0.047), (0.300, 0.100, 0.066, 0.045)]
    chipped = [(0.000, 0.100, 0.088, 0.030), (0.025, 0.100, 0.099, 0.032), (0.200, 0.100, 0.099, 0.043), (0.262, 0.086, 0.085, 0.047), (0.300, 0.072, 0.058, 0.045)]
    other = [(0.000, 0.100, 0.090, 0.030), (0.030, 0.100, 0.099, 0.032), (0.215, 0.100, 0.099, 0.044), (0.268, 0.113, 0.086, 0.047), (0.300, 0.124, 0.062, 0.045)]
    for course, forms in enumerate(((whole, chipped, other), (whole, other, whole), (chipped, whole, whole), (whole, chipped, other), (whole, other, whole))):
        for place, form in enumerate(forms):
            tongue(k, course, place, form)
    for place in range(3):
        slate = "slate-c4-%d" % place
        skin(k, slate + "-lapped", slate, "shade", [(0.016, 0.100, 0.080, 0.033, 0.003), (0.030, 0.100, 0.084, 0.034, 0.003), (0.168, 0.100, 0.084, 0.043, 0.003), (0.180, 0.100, 0.080, 0.043, 0.003)])
        k.own_bead(slate + "-hole-1", slate, "ink", WORN, (0.075, 0.052, -0.040), (0.013, 0.013, 0.003))
        k.own_bead(slate + "-hole-2", slate, "ink", WORN, (0.075, 0.148, -0.040), (0.013, 0.013, 0.003))
    for slate, u, v, ru, rv in (("slate-c0-1", 0.252, 0.075, 0.026, 0.044), ("slate-c1-2", 0.245, 0.135, 0.024, 0.040), ("slate-c2-0", 0.256, 0.070, 0.020, 0.036), ("slate-c3-1", 0.240, 0.060, 0.024, 0.034), ("slate-c4-1", 0.238, 0.120, 0.024, 0.042)):
        k.own_bead(slate + "-lichen", slate, "grass", WORN, (u, v, -0.047), (ru, rv, 0.004))
    k.bead("nail-right", "crate", "ink", CRATE, (0.756, 0.384, -0.460), (0.002, 0.012, 0.012))
    k.bead("nail-left", "crate", "ink", CRATE, (0.756, 0.384, 0.460), (0.002, 0.012, 0.012))
    k.bar("split", "crate", "ink", CRATE, (0.110, 0.196, -0.553), (0.250, 0.186, -0.553), 0.007, 0.003)
    k.bead("moss", "crate", "grass", CRATE, (0.733, 0.190, -0.571), (0.026, 0.042, 0.003))
    k.bead("scuff", "pallet", "cream", PALLET, (0.799, 0.122, 0.300), (0.004, 0.016, 0.085))
    return (
        text("The character: a yellow slatted crate with cocoa posts on a chunky pallet, crammed with crooked blue slates like a box of sweets, a cherry-red spine of old boards between the two rows; reinstalled, the blue and cream slates stick out their round tongues over the red boards.", "Die Figur: eine gelbe Lattenkiste mit kakaobraunen Pfosten auf einer klobigen Palette, vollgestopft mit schiefen blauen Schiefern wie eine Bonbonschachtel, dazwischen ein kirschrotes Rückgrat aus alten Brettern; wieder gedeckt strecken die blauen und cremeweißen Schiefer ihre runden Zungen über die roten Bretter."),
        text("Slates 44 mm thick instead of 5 mm, the offered ones wedges of 30 to 47 mm, lower tier 56 to 72 mm, tops uneven by 26 mm; corner posts 74 mm square, slats 30 mm thick; nail holes 26 mm instead of 4 mm; boards 30 mm instead of 22 mm. The outer box is the realistic one; pen 0.10 (0.25 mm contour) so that every slate keeps a core of colour.", "Schiefer 44 mm dick statt 5 mm, die angebotenen Keile von 30 bis 47 mm, untere Lage 56 bis 72 mm, Oberkanten um 26 mm uneben; Eckpfosten 74 mm im Quadrat, Latten 30 mm dick; Nagellöcher 26 mm statt 4 mm; Bretter 30 mm statt 22 mm. Der Außenkasten ist der realistische; Stift 0,10 (0,25 mm Kontur), damit jeder Schiefer einen Farbkern behält."),
        text("54 fat slates stand for the 745 in the rows; the fifteen offered ones keep their own bones, alternately sky and cream. The corner cleats are one post each. Traces of use: tails with lost corners, green lichen on five tails, the dark lapped heads with two nail holes on the top course, one fresh cream slat with two nails, a split slat end, moss on a post, a fork scuff on the deck.", "54 dicke Schiefer stehen für die 745 der Reihen; die fünfzehn angebotenen behalten ihre eigenen Knochen, abwechselnd himmelblau und cremeweiß. Die Eckleisten sind je ein Pfosten. Gebrauchsspuren: Füße mit verlorenen Ecken, grüne Flechten auf fünf Füßen, die dunklen überdeckten Köpfe mit zwei Nagellöchern in der obersten Reihe, eine frische cremeweiße Latte mit zwei Nägeln, ein gespaltenes Lattenende, Moos an einem Pfosten, eine Gabelschramme am Deck."),
        text("Tier laths and cross boards of the pallet (both hidden), nails of the other slats, saw marks.", "Lagenlatten und Querbretter der Palette (beide verdeckt), Nägel der übrigen Latten, Sägespuren."),
    )


def toy(k):
    k.pen = 0.07
    for tag, x, rx in (("rear", 0.058, 0.058), ("middle", 0.40, 0.078), ("front", 0.742, 0.058)):
        for side, z in (("right", -0.520), ("centre", 0.0), ("left", 0.520)):
            k.box("block-%s-%s" % (tag, side), "pallet", "sunflower", PALLET, x, 0.048, z, rx, 0.048, 0.080)
    for i, (x, rx) in enumerate(((0.122, 0.122), (0.40, 0.122), (0.678, 0.122))):
        k.box("deck-%d" % (i + 1), "pallet", "shade", PALLET, x, 0.118, 0.0, rx, 0.026, 0.60)
    for end, x in (("rear", 0.070), ("front", 0.730)):
        for side, z in (("right", -0.530), ("left", 0.530)):
            k.box("post-%s-%s" % (end, side), "crate", "shade", CRATE, x, 0.366, z, 0.040, 0.223, 0.040)
    k.box("cleat-rear", "crate", "shade", CRATE, 0.045, 0.366, 0.0, 0.017, 0.221, 0.042)
    k.box("cleat-front", "crate", "shade", CRATE, 0.755, 0.366, 0.0, 0.017, 0.221, 0.042)
    for i, y in enumerate((0.191, 0.383, 0.539)):
        k.box("slat-rear-%d" % (i + 1), "crate", "sunflower", CRATE, 0.058, y, 0.0, 0.018, 0.046, 0.512)
        k.box("slat-front-%d" % (i + 1), "crate", "cream" if i == 1 else "sunflower", CRATE, 0.742, y, 0.0, 0.018, 0.046, 0.512)
        k.box("slat-right-%d" % (i + 1), "crate", "sunflower", CRATE, 0.40, y, -0.538, 0.326, 0.046, 0.018)
        k.box("slat-left-%d" % (i + 1), "crate", "sunflower", CRATE, 0.40, y, 0.538, 0.326, 0.046, 0.018)
    for i, (z, rz, top, sw) in enumerate(((-0.394, 0.044, 0.533, "sky"), (-0.293, 0.045, 0.541, "shade"), (-0.191, 0.045, 0.528, "sky"), (-0.090, 0.044, 0.540, "sky"), (0.012, 0.045, 0.531, "sky"), (0.113, 0.044, 0.538, "sky"))):
        k.box("fill-rear-%d" % (i + 1), "row-t2-a", sw, CLEAN, 0.226, (0.355 + top) / 2, z, 0.143, (top - 0.355) / 2, rz)
    for i, (z, rz, top, sw) in enumerate(((-0.395, 0.045, 0.540, "sky"), (-0.293, 0.044, 0.529, "sky"), (-0.192, 0.045, 0.538, "sky"), (-0.090, 0.045, 0.530, "shade"), (0.012, 0.044, 0.541, "sky"), (0.113, 0.045, 0.532, "sky"))):
        k.box("fill-front-%d" % (i + 1), "row-t2-b", sw, CLEAN, 0.572, (0.355 + top) / 2, z, 0.143, (top - 0.355) / 2, rz)
    for i, (z, rz, top, sw) in enumerate(((-0.480, 0.034, 0.566, "shade"), (0.204, 0.041, 0.550, "sky"), (0.295, 0.041, 0.568, "shade"), (0.386, 0.041, 0.548, "sky"), (0.473, 0.037, 0.564, "sky"))):
        k.box("tier-2-rear-%d" % (i + 1), "row-t2-a", sw, CLEAN, 0.226, (0.355 + top) / 2, z, 0.146, (top - 0.355) / 2, rz)
    for i, (z, rz, top, sw) in enumerate(((-0.480, 0.034, 0.550, "sky"), (0.204, 0.041, 0.566, "sky"), (0.295, 0.041, 0.547, "sky"), (0.386, 0.041, 0.568, "shade"), (0.473, 0.037, 0.552, "sky"))):
        k.box("tier-2-front-%d" % (i + 1), "row-t2-b", sw, CLEAN, 0.572, (0.355 + top) / 2, z, 0.146, (top - 0.355) / 2, rz)
    for i, (z, rz) in enumerate(((-0.461, 0.050), (-0.350, 0.055), (-0.236, 0.053), (-0.122, 0.055), (-0.010, 0.051), (0.103, 0.056), (0.220, 0.055), (0.336, 0.055), (0.452, 0.055))):
        k.box("tier-1-rear-%d" % (i + 1), "row-t1-a", "shade" if i == 7 else "sky", CLEAN, 0.226, 0.245, z, 0.146, 0.099, rz)
    for i, z in enumerate((-0.458, -0.3435, -0.229, -0.1145, 0.0, 0.1145, 0.229, 0.3435, 0.458)):
        k.box("tier-1-front-%d" % (i + 1), "row-t1-b", "shade" if i == 6 else "sky", CLEAN, 0.572, 0.246, z, 0.146, 0.100, 0.053)
    for n in range(3):
        plate(k, "board-%d" % n, "board-%d" % n, "cherry", SARKING, -0.013, 0.0, 0.019, 0.520, 0.002, 0.138)
    for n in (3, 4):
        plate(k, "board-%d" % n, "board-%d" % n, "cherry", SARKING, -0.008, 0.0, 0.019, 0.520, 0.002, 0.138)
    plate(k, "fillet", "fillet", "sunflower", SARKING, 0.007, 0.0, 0.016, 0.510, 0.0, 0.050)
    whole = [(0.000, 0.100, 0.088, 0.062), (0.030, 0.100, 0.098, 0.064), (0.225, 0.100, 0.098, 0.082), (0.270, 0.100, 0.088, 0.086), (0.300, 0.100, 0.060, 0.084)]
    chipped = [(0.000, 0.100, 0.088, 0.062), (0.030, 0.100, 0.098, 0.064), (0.195, 0.100, 0.098, 0.080), (0.255, 0.082, 0.080, 0.086), (0.300, 0.066, 0.052, 0.084)]
    for course, forms in enumerate(((whole, chipped, whole), (whole, whole, whole), (chipped, whole, whole), (whole, chipped, whole), (whole, whole, whole))):
        for place, form in enumerate(forms):
            tongue(k, course, place, form)
    for place in range(3):
        slate = "slate-c4-%d" % place
        skin(k, slate + "-lapped", slate, "shade", [(0.018, 0.100, 0.078, 0.065, 0.004), (0.034, 0.100, 0.082, 0.066, 0.004), (0.164, 0.100, 0.082, 0.078, 0.004), (0.178, 0.100, 0.078, 0.079, 0.004)])
    for slate, u, v, ru, rv in (("slate-c0-1", 0.248, 0.076, 0.030, 0.050), ("slate-c1-2", 0.243, 0.125, 0.030, 0.048), ("slate-c3-1", 0.240, 0.070, 0.030, 0.044)):
        k.own_bead(slate + "-lichen", slate, "grass", WORN, (u, v, -0.086), (ru, rv, 0.005))
    k.bead("moss", "crate", "grass", CRATE, (0.730, 0.196, -0.571), (0.030, 0.050, 0.004))
    return (
        text("The toy: the yellow crate with cocoa posts on its nine-block pallet, two rows of crooked blue slates with cream ones between them, and the red spine of boards.", "Das Spielzeug: die gelbe Kiste mit kakaobraunen Pfosten auf ihrer Neunklotzpalette, zwei Reihen schiefer blauer Schiefer mit cremeweißen dazwischen und das rote Rückgrat aus Brettern."),
        text("Offered slates 62 to 86 mm thick, packed ones 68 to 112 mm, posts 80 mm, slats 36 mm thick, boards 38 mm, deck planks 244 mm wide; pen 0.07 (0.175 mm contour) so that the comb keeps its colour.", "Angebotene Schiefer 62 bis 86 mm dick, gepackte 68 bis 112 mm, Pfosten 80 mm, Latten 36 mm dick, Bretter 38 mm, Deckbohlen 244 mm breit; Stift 0,07 (0,175 mm Kontur), damit der Kamm seine Farbe behält."),
        text("40 fat slates stand for the 745; those among the offered ones are lower, so that the rows stay a comb when the patch is taken out; three planks for the five deck boards, bottom boards merged into the blocks. Traces of use: tails with lost corners, green lichen on three tails, dark lapped heads on the top course, the fresh cream slat, moss on a post.", "40 dicke Schiefer stehen für die 745; die zwischen den angebotenen sind niedriger, damit die Reihen ein Kamm bleiben, wenn das gedeckte Feld entnommen ist; drei Bohlen für die fünf Deckbretter, die Bodenbretter sind mit den Klötzen verschmolzen. Gebrauchsspuren: Füße mit verlorenen Ecken, grüne Flechten auf drei Füßen, dunkle überdeckte Köpfe in der obersten Reihe, die frische cremeweiße Latte, Moos an einem Pfosten."),
        text("Nail holes, nails, split slat end, fork scuff and everything omitted at 1:50.", "Nagellöcher, Nägel, gespaltenes Lattenende, Gabelschramme und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.05
    for tag, x, rx in (("rear", 0.076, 0.066), ("middle", 0.40, 0.080), ("front", 0.724, 0.066)):
        for side, z in (("right", -0.500), ("centre", 0.0), ("left", 0.500)):
            k.box("block-%s-%s" % (tag, side), "pallet", "sunflower", PALLET, x, 0.045, z, rx, 0.045, 0.090)
    k.box("deck", "pallet", "shade", PALLET, 0.40, 0.114, 0.0, 0.40, 0.030, 0.60)
    for end, x in (("rear", 0.076), ("front", 0.724)):
        for side, z in (("right", -0.524), ("left", 0.524)):
            k.box("post-%s-%s" % (end, side), "crate", "shade", CRATE, x, 0.366, z, 0.046, 0.223, 0.046)
    for i, y in enumerate((0.212, 0.518)):
        k.box("slat-rear-%d" % (i + 1), "crate", "sunflower", CRATE, 0.056, y, 0.0, 0.026, 0.068, 0.505)
        k.box("slat-front-%d" % (i + 1), "crate", "cream" if i == 1 else "sunflower", CRATE, 0.744, y, 0.0, 0.026, 0.068, 0.505)
        k.box("slat-right-%d" % (i + 1), "crate", "sunflower", CRATE, 0.40, y, -0.544, 0.310, 0.068, 0.026)
        k.box("slat-left-%d" % (i + 1), "crate", "sunflower", CRATE, 0.40, y, 0.544, 0.310, 0.068, 0.026)
    for i, z in enumerate((-0.441, -0.294, -0.147, 0.0, 0.147, 0.294, 0.441)):
        k.box("tier-1-rear-%d" % (i + 1), "row-t1-a", "shade" if i == 5 else "sky", CLEAN, 0.226, 0.243, z, 0.142, 0.097, 0.070)
        k.box("tier-1-front-%d" % (i + 1), "row-t1-b", "shade" if i == 2 else "sky", CLEAN, 0.572, 0.243, z, 0.142, 0.097, 0.070)
    for i, (z, top, sw) in enumerate(((-0.394, 0.532, "sky"), (-0.293, 0.542, "sky"), (-0.191, 0.530, "shade"), (-0.090, 0.541, "sky"), (0.012, 0.531, "sky"), (0.113, 0.540, "sky"))):
        k.box("fill-rear-%d" % (i + 1), "row-t2-a", sw, CLEAN, 0.226, (0.350 + top) / 2, z, 0.142, (top - 0.350) / 2, 0.046)
    for i, (z, top, sw) in enumerate(((-0.394, 0.541, "sky"), (-0.293, 0.531, "shade"), (-0.191, 0.540, "sky"), (-0.090, 0.530, "sky"), (0.012, 0.542, "sky"), (0.113, 0.532, "sky"))):
        k.box("fill-front-%d" % (i + 1), "row-t2-b", sw, CLEAN, 0.572, (0.350 + top) / 2, z, 0.142, (top - 0.350) / 2, 0.046)
    for i, (z, sw) in enumerate(((-0.480, "shade"), (0.212, "shade"), (0.316, "cream"), (0.420, "sky"))):
        k.box("ridge-rear-%d" % (i + 1), "row-t2-a", sw, CLEAN, 0.226, 0.462, z, 0.146, 0.100, 0.034 if i == 0 else 0.044)
    for i, (z, sw) in enumerate(((-0.480, "cream"), (0.212, "sky"), (0.316, "shade"), (0.420, "cream"))):
        k.box("ridge-front-%d" % (i + 1), "row-t2-b", sw, CLEAN, 0.572, 0.460, z, 0.146, 0.100, 0.034 if i == 0 else 0.044)
    for n in range(3):
        plate(k, "board-%d" % n, "board-%d" % n, "cherry", SARKING, -0.018, 0.0, 0.028, 0.515, 0.004, 0.136)
    for n in (3, 4):
        plate(k, "board-%d" % n, "board-%d" % n, "cherry", SARKING, -0.006, 0.0, 0.028, 0.515, 0.004, 0.136)
    tail = [(0.000, 0.100, 0.086, 0.064), (0.035, 0.100, 0.096, 0.066), (0.215, 0.100, 0.096, 0.082), (0.265, 0.100, 0.084, 0.086), (0.298, 0.100, 0.054, 0.084)]
    for course in range(5):
        for place in range(3):
            tongue(k, course, place, tail)
    k.own_bead("slate-c0-1-lichen", "slate-c0-1", "grass", WORN, (0.242, 0.100, -0.086), (0.036, 0.060, 0.006))
    k.own_bead("slate-c3-1-lichen", "slate-c3-1", "grass", WORN, (0.240, 0.090, -0.086), (0.036, 0.056, 0.006))
    return (
        text("The pictogram: a yellow box with brown corners on nine yellow feet, a blue filling with cream ridges and a red stripe down the middle.", "Das Piktogramm: ein gelber Kasten mit braunen Ecken auf neun gelben Füßen, eine blaue Füllung mit cremeweißen Rippen und ein roter Strich in der Mitte."),
        text("Slates 64 to 92 mm thick, the lower tier 140 mm, posts 92 mm, two slats of 136 mm per wall instead of three of 95 mm, boards 56 mm, feet 132 to 180 mm; pen 0.05 (0.125 mm contour) so that the ridges keep their colour.", "Schiefer 64 bis 92 mm dick, die untere Lage 140 mm, Pfosten 92 mm, zwei Latten von 136 mm je Wand statt drei von 95 mm, Bretter 56 mm, Füße 132 bis 180 mm; Stift 0,05 (0,125 mm Kontur), damit die Rippen ihre Farbe behalten."),
        text("34 fat slates stand for the 745: seven in each lower row, ten in each upper one, six of them low among the offered ones, so that the rows stay a comb when the patch is taken out; the fifteen offered ones still move alone. Traces of use: green lichen on two tails and the fresh cream slat.", "34 dicke Schiefer stehen für die 745: sieben in jeder unteren Reihe, zehn in jeder oberen, davon sechs niedrige zwischen den angebotenen, damit die Reihen ein Kamm bleiben, wenn das gedeckte Feld entnommen ist; die fünfzehn angebotenen bewegen sich weiterhin einzeln. Gebrauchsspuren: grüne Flechten auf zwei Füßen und die frische cremeweiße Latte."),
        text("Tilting fillet, centre cleats, deck joints, lapped heads, lost corners, moss and everything omitted at 1:100.", "Aufschieblingslatte, Mittelleisten, Deckfugen, überdeckte Köpfe, verlorene Ecken, Moos und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.pen = 0.04
    for tag, x, rx in (("rear", 0.085, 0.085), ("middle", 0.40, 0.085), ("front", 0.715, 0.085)):
        k.box("runner-" + tag, "pallet", "sunflower", PALLET, x, 0.040, 0.0, rx, 0.040, 0.56)
    k.box("deck", "pallet", "shade", PALLET, 0.40, 0.108, 0.0, 0.40, 0.048, 0.60)
    for end, x in (("rear", 0.090), ("front", 0.710)):
        for side, z in (("right", -0.510), ("left", 0.510)):
            k.box("post-%s-%s" % (end, side), "crate", "shade", CRATE, x, 0.368, z, 0.062, 0.221, 0.062)
    for i, y in enumerate((0.222, 0.516)):
        k.box("slat-rear-%d" % (i + 1), "crate", "sunflower", CRATE, 0.076, y, 0.0, 0.046, 0.070, 0.480)
        k.box("slat-front-%d" % (i + 1), "crate", "cream" if i == 1 else "sunflower", CRATE, 0.724, y, 0.0, 0.046, 0.070, 0.480)
        k.box("slat-right-%d" % (i + 1), "crate", "sunflower", CRATE, 0.40, y, -0.524, 0.280, 0.070, 0.046)
        k.box("slat-left-%d" % (i + 1), "crate", "sunflower", CRATE, 0.40, y, 0.524, 0.280, 0.070, 0.046)
    k.box("rows-rear", "row-t2-a", "sky", CLEAN, 0.222, 0.358, 0.0, 0.130, 0.212, 0.490)
    k.box("rows-front", "row-t2-b", "sky", CLEAN, 0.578, 0.358, 0.0, 0.130, 0.212, 0.490)
    k.box("ridge-rear", "row-t2-a", "cream", CLEAN, 0.222, 0.366, -0.170, 0.136, 0.212, 0.060)
    k.box("ridge-front", "row-t2-b", "cream", CLEAN, 0.578, 0.366, 0.170, 0.136, 0.212, 0.060)
    for n in range(3):
        plate(k, "board-%d" % n, "board-%d" % n, "cherry", SARKING, -0.022, 0.0, 0.045, 0.500, 0.004, 0.136)
    for n in (3, 4):
        plate(k, "board-%d" % n, "board-%d" % n, "cherry", SARKING, 0.0, 0.0, 0.045, 0.500, 0.004, 0.136)
    for n, sw in enumerate(("sky", "cream", "sky", "cream", "sky")):
        plate(k, "cover-%d" % n, "board-%d" % n, sw, WORN, 0.072, 0.0, 0.040, 0.350, 0.004, 0.136)
    return (
        text("The confetti: a yellow box with brown corners on a brown slab, blue inside with two cream slates and a red stripe; the patch is a striped blue and cream flag on red boards.", "Das Konfetti: ein gelber Kasten mit braunen Ecken auf einer braunen Platte, innen blau mit zwei cremeweißen Schiefern und einem roten Strich; das gedeckte Feld ist eine blau-cremeweiß gestreifte Fahne auf roten Brettern."),
        text("Posts 124 mm, slats 140 mm high and 92 mm thick, the two slates 120 mm thick, boards 90 mm, each slate course a strip 80 mm thick; pen 0.04 (0.1 mm contour, the thinnest that prints): the crate is 1.6 by 2.4 mm on paper.", "Pfosten 124 mm, Latten 140 mm hoch und 92 mm dick, die zwei Schiefer 120 mm dick, Bretter 90 mm, jede Schieferreihe ein Streifen von 80 mm Dicke; Stift 0,04 (0,1 mm Kontur, die dünnste druckbare): die Kiste misst auf dem Papier 1,6 mal 2,4 mm."),
        text("Both tiers of a row are one block with one cream slate; the fifteen offered slates are five strips, one on each board, and move with it. The one trace of use that survives is the fresh cream slat.", "Beide Lagen einer Reihe sind ein Block mit einem cremeweißen Schiefer; die fünfzehn angebotenen Schiefer sind fünf Streifen, je einer auf jedem Brett, und bewegen sich mit ihm. Als einzige Gebrauchsspur bleibt die frische cremeweiße Latte."),
        text("Single offered slates, separate pallet blocks, lichen and everything omitted at 1:200.", "Einzelne angebotene Schiefer, getrennte Palettenklötze, Flechten und alles bei 1:200 Weggelassene."),
    )


def order(k):
    """🥞 Paint order that holds stored and reinstalled: boards, then the courses from the eaves up, each mark right after its slate, the packed slates of the front row last. In the reinstalled front view the product keeps that order only for a slate that reaches at least 2 mm less far ahead at rest than the one below it (its bone turns by 27 degrees, under the 30 of `TURN_DEG`), hence `TRIM`."""
    for id, (x, y, z) in k.centre.items():
        if id.startswith("slate-"):
            course = int(id[7])
            mark = 0.003 if id.endswith(("lapped", "lichen")) else 0.004 if "-hole-" in id else 0.0
            k.near[id].update(f=0.576 + 0.006 * course + mark - x, p=0.500 + 0.006 * course + mark - y)
        elif id.startswith(("tier-1-front", "tier-2-front")):
            k.near[id].update(f=0.612 - x)
        elif id.startswith("ridge-front-"):
            k.near[id].update(f=0.620 - x)
        elif id.startswith("rows-"):
            k.near[id].update(e=0.45, p=0.17)
        elif id in ("ridge-rear", "ridge-front"):
            k.near[id].update(p=0.18)
        elif id.startswith("slat-") and id.endswith(("-2", "-3")):
            k.near[id].update(p=0.05)
        elif id.startswith("post"):
            k.near[id].update(p=0.30)


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    order(k)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
