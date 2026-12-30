"""🛒 A used deep-tray wheelbarrow: one open faceted navy wedge over a cyan wheel light, splayed blade handles with a magenta tape wad, the bent front lip as a cyan strip.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from math import hypot
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import r4
from fine_lines import fine_lines
from paint_order import paint_order

AXLE_X, AXLE_Y = 0.45, 0.2


def outline(points):
    """🪢 The convex outline of flat points, counter-clockwise."""
    points = sorted(set(points))
    turn = lambda o, a, b: (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    lower, upper = [], []
    for chain, run in ((lower, points), (upper, reversed(points))):
        for q in run:
            while len(chain) > 1 and turn(chain[-2], chain[-1], q) <= 1e-9:
                chain.pop()
            chain.append(q)
    return lower[:-1] + upper[:-1]


def loft(sheet, bone, sid, swatch, start, end, mat=None):
    """💎 A faceted gem between two flat rings of equally many rest-pose points (ahead, up, left): one convex polyhedron on its bone and its true outline in every view, so walls may lean in two directions at once."""
    f = sheet.fig.frames[bone]
    local = [[sum((p[i] - f["o"][i]) * f[axis][i] for i in range(3)) for axis in "uvw"] for p in start + end]
    n = len(start)
    faces = [[0, i, i + 1] for i in range(1, n - 1)] + [[n, n + i + 1, n + i] for i in range(1, n - 1)]
    for i in range(n):
        j = (i + 1) % n
        faces += [[i, j, n + j], [i, n + j, n + i]]
    middle = [sum(p[k] for p in local) / len(local) for k in range(3)]
    triangles = []
    for face in faces:
        p, q, r = (local[i] for i in face)
        a, b = [q[k] - p[k] for k in range(3)], [r[k] - p[k] for k in range(3)]
        normal = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
        outward = sum(normal[k] * ((p[k] + q[k] + r[k]) / 3 - middle[k]) for k in range(3))
        triangles.append(face if outward >= 0 else [face[0], face[2], face[1]])
    sheet._solid(bone, sid, swatch, mat, "body", {"kind": "polyhedron", "vertices": [[r4(c) for c in p] for p in local], "triangles": triangles})
    order = sheet._order(bone, local, 0)
    for view, i, j, k, sweep, shift in (("e", 0, 1, 2, "w", f["o"][2]), ("f", 1, 2, 0, "u", 0), ("p", 0, 2, 1, "v", 0)):
        span = {"z0": r4(shift + min(p[k] for p in local)), "z1": r4(shift + max(p[k] for p in local))}
        sheet._shape(bone, sid, swatch, "body", order, {"kind": "poly", "points": [[r4(a), r4(b)] for a, b in outline([(p[i], p[j]) for p in local])], "closed": True, "solid": {"kind": "extruded", "sweep": sweep, **span}}, view)


def spar(sheet, bone, sid, swatch, p0, p1, tall, wide, mat=None):
    """🗡️ A blade from `p0` to `p1` (rest pose), `tall` half its height and `wide` half its breadth, free to rise and splay at once."""
    dx, dz = p1[0] - p0[0], p1[2] - p0[2]
    reach = hypot(dx, dz)
    nx, nz = -dz / reach * wide, dx / reach * wide
    ring = lambda p: [(p[0] - nx, p[1] - tall, p[2] - nz), (p[0] + nx, p[1] - tall, p[2] + nz), (p[0] + nx, p[1] + tall, p[2] + nz), (p[0] - nx, p[1] + tall, p[2] - nz)]
    loft(sheet, bone, sid, swatch, ring(p0), ring(p1), mat)


def octagon(x0, x1, half, corner, y=None):
    """🛑 A long octagon in plan (ahead, left) or, with `y`, level in space."""
    flat = [(x0, -half + corner), (x0 + corner, -half), (x1 - corner, -half), (x1, -half + corner), (x1, half - corner), (x1 - corner, half), (x0 + corner, half), (x0, half - corner)]
    return flat if y is None else [(x, y, z) for x, z in flat]


def rim_half(x0, x1, half, corner, band, side, lip, dent=None):
    """🥏 One half of the rolled rim in plan: from the end of the lip round the corner to the middle of the back, with the dent as a facet pushed into it."""
    inner = corner - 0.586 * band
    kink = [] if dent is None else [(dent[1], half), (dent[0] / 2 + dent[1] / 2, half - dent[2]), (dent[0], half)]
    outer = [(x1, lip), (x1, half - corner), (x1 - corner, half)] + kink + [(x0 + corner, half), (x0, half - corner), (x0, 0)]
    back = [(x0 + band, 0), (x0 + band, half - band - inner), (x0 + band + inner, half - band)] + [(x, z - band) for x, z in reversed(kink)] + [(x1 - band - inner, half - band), (x1 - band, half - band - inner), (x1 - band, lip)]
    return [(x - AXLE_X, side * z) for x, z in outer + back]


def tray(sheet, rim, lower, bed, inset, thick, mat):
    """🥣 The open tray: eight leaning wall plates between the rim octagon and the floor ring `lower`, each with an inner skin `inset` behind the rim that runs down to the ring `bed`, and the sloping floor plate of `thick` that closes them; every plate is a gem of its own, so the plan shows the inside and the floor."""
    x0, x1, half, corner, top = rim
    outer, inner = octagon(x0, x1, half, corner, top), octagon(x0 + inset, x1 - inset, half - inset, corner - .586 * inset, top)
    mirror = lambda ring: [(x, y, -z) for x, y, z in ring] + list(reversed(ring))
    foot, base = mirror(lower), mirror(bed)
    for i, (sid, swatch) in enumerate(WALLS):
        j = (i + 1) % 8
        loft(sheet, "chassis", sid, swatch, [outer[i], outer[j], inner[j], inner[i]], [foot[i], foot[j], base[j], base[i]], mat)
    loft(sheet, "chassis", "tray-floor", "holo", base, [tuple(a + (b - a) * thick / (q[1] - p[1]) for a, b in zip(p, q)) for p, q in zip(base, inner)], mat)


s = Plant("used-wheelbarrow", "steel-frame-painted", "steel-tray-weathered", "🪑️objects")
s.cut("""
sail tray lip C|-.24 .24 .686 .66 .731 .66 .731 .676 .722 .683 .686 .683|-.22 .22 .676 .655 .731 .655 .731 .674 .721 .683 .676 .683|-.198 .198 .674 .655 .734 .655 .734 .689 .674 .689|-.238 .238 .653 .65 .731 .65 .731 .689 .653 .689
sail chassis leg-l D|.205 .245 -.204 .47 -.151 0 .011 0 .126 .44 .098 .44 -.012 .028 -.125 .028 -.176 .47|.20 .245 -.207 .47 -.154 0 .014 0 .129 .44 .095 .44 -.014 .034 -.124 .034 -.173 .47|.19 .245 -.215 .48 -.16 0 .02 0 .14 .45 .09 .45 -.02 .05 -.11 .05 -.165 .48|.17 .245 -.1075 .47 -.1075 0 -.0325 0 -.0325 .47
sail chassis leg-r D|-.245 -.205 -.204 .47 -.151 0 .011 0 .126 .44 .098 .44 -.012 .028 -.125 .028 -.176 .47|-.245 -.20 -.207 .47 -.154 0 .014 0 .129 .44 .095 .44 -.014 .034 -.124 .034 -.173 .47|-.245 -.19 -.215 .48 -.16 0 .02 0 .14 .45 .09 .45 -.02 .05 -.11 .05 -.165 .48|-.245 -.17 -.1075 .47 -.1075 0 -.0325 0 -.0325 .47
sail chassis strut-l D|.078 .108 .497 .26 .523 .26 .603 .58 .577 .58|.07 .11 .495 .26 .525 .26 .605 .58 .575 .58|-|-
sail chassis strut-r D|-.108 -.078 .497 .26 .523 .26 .603 .58 .577 .58|-.11 -.07 .495 .26 .525 .26 .605 .58 .575 .58|-|-
sail chassis bracket-l L|.071 .101 .42 .262 .48 .262 .468 .172 .432 .172|-|-|-
sail chassis bracket-r L|-.101 -.071 .42 .262 .48 .262 .468 .172 .432 .172|-|-|-
slab chassis nose-bow H|.049 .076 -.02 -.101 .235 -.101 .28 -.052 .28 .052 .235 .101 -.02 .101 -.02 .069 .222 .069 .252 .039 .252 -.039 .222 -.069 -.02 -.069|.049 .077 -.02 -.101 .235 -.101 .28 -.052 .28 .052 .235 .101 -.02 .101 -.02 .067 .221 .067 .25 .038 .25 -.038 .221 -.067 -.02 -.067|.044 .085 -.03 -.11 .23 -.11 .276 -.056 .276 .056 .23 .11 -.03 .11 -.03 .06 .21 .06 .234 .036 .234 -.036 .21 -.06 -.03 -.06|-
slab chassis brace L|-.063 -.05 -.609 .245 -.595 .03 -.609 -.245 -.596 -.245 -.582 .03 -.596 .245|-|-|-
facet axle axle-rod O@steel-frame-painted|-.102 .102 .012 -.005 .012 .005 .005 .012 -.005 .012 -.012 .005 -.012 -.005 -.005 -.012 .005 -.012|-|-|-
facet wheel tyre-upper D@tyre-rubber|-.05 .05 .2 0 .1414 .1414 0 .2 -.1414 .1414 -.2 0 -.114 0 -.0806 .0806 0 .114 .0806 .0806 .114 0|-.05 .05 .2 0 .1414 .1414 0 .2 -.1414 .1414 -.2 0 -.114 0 -.0806 .0806 0 .114 .0806 .0806 .114 0|-|-
facet wheel tyre-lower D@tyre-rubber|-.05 .05 .2 0 .1414 -.1414 0 -.2 -.1414 -.1414 -.2 0 -.114 0 -.0806 -.0806 0 -.114 .0806 -.0806 .114 0|-.05 .05 .2 0 .1414 -.1414 0 -.2 -.1414 -.1414 -.2 0 -.114 0 -.0806 -.0806 0 -.114 .0806 -.0806 .114 0|-|-
facet wheel web H@steel-rim-painted|-.014 .014 .076 0 .0537 .0537 0 .076 -.0537 .0537 -.076 0 -.0537 -.0537 0 -.076 .0537 -.0537|-.02 .02 .076 0 .0537 .0537 0 .076 -.0537 .0537 -.076 0 -.0537 -.0537 0 -.076 .0537 -.0537|-|-
facet wheel hub L@steel-rim-painted|-.046 .046 .028 0 .0198 .0198 0 .028 -.0198 .0198 -.028 0 -.0198 -.0198 0 -.028 .0198 -.0198|-|-|-
""")
TRAY = "steel-tray-weathered"
GRIP = "grip-pvc-taped"
FLOOR = {
    50: [(-.09, .463, .20), (-.04, .4462, .25), (.20, .3658, .217), (.25, .349, .167)],
    100: [(-.09, .463, .20), (-.04, .4462, .25), (.20, .3658, .217), (.25, .349, .167)],
    200: [(-.11, .47, .19), (-.05, .45, .245), (.20, .362, .21), (.26, .342, .15)],
    500: [(-.11, .47, .19), (-.05, .45, .245), (.20, .362, .21), (.26, .342, .15)],
}
RIM = {50: (-.221, .731, .341, .10, .668), 100: (-.221, .731, .341, .12, .668), 200: (-.218, .728, .338, .14, .683), 500: (-.218, .728, .338, .10, .683)}
BAND = {50: .028, 100: .034}
LIP = {50: .24, 100: .22}
WALLS = [("tray-back-r", "hull-deep"), ("tray-right", "hull"), ("tray-front-r", "hull-deep"), ("tray-front", "hull"), ("tray-front-l", "hull-deep"), ("tray-left", "hull"), ("tray-back-l", "hull-deep"), ("tray-back", "hull")]
BED = {
    50: (.028, .02, [(-.068, .4556, .191), (-.032, .4436, .227), (.19, .3691, .196), (.228, .3564, .158)]),
    100: (.034, .03, [(-.06, .4529, .188), (-.03, .4429, .218), (.186, .3705, .189), (.22, .3591, .155)]),
    200: (.06, .05, [(-.06, .4527, .168), (-.034, .4437, .192), (.176, .3711, .163), (.21, .3593, .129)]),
}
CRUST = [(.02, .4461, -.05), (.09, .4226, -.11), (.17, .3958, -.09), (.20, .3858, .01), (.15, .4025, .09), (.05, .4361, .08)]
RING = {50: (.105, .07, .04, "steel-rim-painted"), 100: (.105, .07, .04, "steel-rim-painted"), 200: (.2, .1, .05, "tyre-rubber"), 500: (.2, .125, .05, "tyre-rubber")}
ARMS = {
    50: [("grip-l", "hull-deep", (-.729, .555, .31), (-.615, .548, .3055), .021, .021, GRIP), ("tape-l", "magenta", (-.705, .5535, .309), (-.655, .5505, .307), .027, .027, GRIP), ("shaft-l", "hull", (-.615, .548, .3055), (-.33, .53, .29), .016, .016, None), ("handle-l", "hull-lift", (-.33, .53, .29), (.45, .26, .085), .017, .015, None),
         ("grip-r", "hull-deep", (-.729, .58, -.29), (-.615, .565, -.29), .021, .021, GRIP), ("tape-r", "holo", (-.70, .576, -.29), (-.675, .573, -.29), .026, .026, GRIP), ("shaft-r", "hull", (-.615, .565, -.29), (-.33, .53, -.29), .016, .016, None), ("handle-r", "hull-lift", (-.33, .53, -.29), (.45, .26, -.085), .017, .015, None)],
    100: [("tape-l", "magenta", (-.71, .554, .309), (-.63, .549, .305), .028, .028, GRIP), ("shaft-l", "hull", (-.729, .555, .31), (-.33, .53, .29), .017, .017, None), ("handle-l", "hull-lift", (-.33, .53, .29), (.45, .26, .085), .017, .017, None),
          ("shaft-r", "hull", (-.729, .58, -.29), (-.33, .53, -.29), .017, .017, None), ("handle-r", "hull-lift", (-.33, .53, -.29), (.45, .26, -.085), .017, .017, None)],
    200: [("shaft-l", "hull", (-.729, .55, .31), (-.33, .53, .29), .025, .025, None), ("handle-l", "hull-lift", (-.33, .53, .29), (.45, .26, .085), .025, .025, None),
          ("shaft-r", "hull", (-.729, .58, -.29), (-.33, .53, -.29), .025, .025, None), ("handle-r", "hull-lift", (-.33, .53, -.29), (.45, .26, -.085), .025, .025, None)],
    500: [("handle-l", "hull-lift", (-.709, .545, .30), (.45, .27, .10), .0375, .0375, None), ("handle-r", "hull-lift", (-.709, .575, -.30), (.45, .27, -.10), .0375, .0375, None)],
}
for sheet in s.sheets:
    x0, x1, half, corner, top = RIM[sheet.scale]
    floor = FLOOR[sheet.scale]
    if sheet.scale in BED:
        inset, thick, bed = BED[sheet.scale]
        tray(sheet, RIM[sheet.scale], floor, bed, inset, thick, TRAY)
    else:
        loft(sheet, "chassis", "tray-hull", "hull", octagon(x0, x1, half, corner, top), [(x, y, -z) for x, y, z in floor] + [(x, y, z) for x, y, z in reversed(floor)], TRAY)
    if sheet.scale == 50:
        loft(sheet, "chassis", "crust", "hull-deep", [(x, y - .004, z) for x, y, z in CRUST], [(x, y + .01, z) for x, y, z in CRUST], TRAY)
    if sheet.scale in BAND:
        band = BAND[sheet.scale]
        sheet.slab("chassis", "rim-l", "hull-lift", rim_half(x0, x1, half, corner, band, 1, LIP[sheet.scale]), .455, .483, mat=TRAY, role="body")
        sheet.slab("chassis", "rim-r", "hull-lift", rim_half(x0, x1, half, corner, band, -1, LIP[sheet.scale], (.15, .35, .045 if sheet.scale == 50 else .06)), .455, .483, mat=TRAY, role="body")
    for sid, swatch, p0, p1, tall, wide, mat in ARMS[sheet.scale]:
        spar(sheet, "chassis", sid, swatch, p0, p1, tall, wide, mat)
    outer, inner, reach, mat = RING[sheet.scale]
    sheet.ring("wheel", "light-ring", "cyan", (0, 0), outer, inner, -reach, reach, mat=mat, role="body")
s.finish(
    ["A used deep-tray wheelbarrow of a parks depot: one faceted navy wedge overhanging a single wheel that glows as a cyan ring, the bent front lip a cyan strip.",
     "Eine gebrauchte Tiefmuldenkarre eines Grünflächenbauhofs: ein facettierter marineblauer Keil, der über ein einzelnes Rad mit zyanblauem Lichtring auskragt, die verbogene Vorderkante ein zyanblauer Streifen.",
     "The tray is wider and longer at the rim than at its sloping floor, the two handles splay from the axle to the grips and kink behind the tray, two leg bows stand under its rear, the nose bow passes in front of the tyre.",
     "Die Mulde ist am Rand breiter und länger als an ihrem geneigten Boden, die beiden Holme spreizen sich von der Achse zu den Griffen und knicken hinter der Mulde, zwei Stützbügel stehen unter ihrem hinteren Teil, der Kippbügel läuft vor dem Reifen durch."],
    [["Tray open: eight leaning wall plates of 28 mm in two navy steps round a sloping holo floor of 20 mm, the rolled rim as two raised half frames on their crest; handles as blades in three navy steps that rise and splay, each leg bow one U plate, nose bow one U plate, tyre as two half octagons round a true light ring, web and hub. Traces: the dent as a facet pushed into the right rim, the bent lip in cyan, the heavy tape wad on the lower left grip in magenta, the lighter one on the right in holo, the crust as a deep patch on the floor, the bowed brace rod.",
      "Mulde offen: acht geneigte Wandplatten von 28 mm in zwei Marinestufen um einen geneigten Holo-Boden von 20 mm, der Rollrand als zwei erhabene Halbrahmen auf ihrer Krone; Holme als Klingen in drei Marinestufen, die steigen und sich spreizen, jeder Stützbügel eine U-Platte, der Kippbügel eine U-Platte, Reifen als zwei halbe Achtecke um einen echten Lichtring, Radscheibe und Nabe. Spuren: die Delle als in den rechten Rand gedrückte Facette, die verbogene Kante in Zyan, der dicke Klebebandwulst am tieferen linken Griff in Magenta, der leichtere rechts in Holo, die Kruste als dunkler Fleck auf dem Boden, die durchgebogene Spreizstange.",
      "Bolts, axle nuts, valve, rust runs under the rim and the rounding of all tubes.",
      "Schrauben, Achsmuttern, Ventil, Rostläufer unter dem Rand und die Rundung aller Rohre."],
     ["Grip and rear tube fused into one blade per side, tubes, legs and struts widened to 30 to 34 mm, rim band and tray walls 34 mm with a deeper dent, floor 30 mm, plan corners of the tray cut at 120 mm; the magenta wad grows to 80 mm, the web closes the wheel without a hub.",
      "Griff und hinteres Rohr je Seite zu einer Klinge verschmolzen, Rohre, Stützen und Streben auf 30 bis 34 mm verbreitert, Randband und Muldenwände 34 mm mit tieferer Delle, Boden 30 mm, Grundrissecken der Mulde mit 120 mm gebrochen; der Magentawulst wächst auf 80 mm, die Radscheibe schliesst das Rad ohne Nabe.",
      "Grips as parts of their own, right tape, crust, brace rod, axle brackets, axle, hub.",
      "Griffe als eigene Teile, rechtes Klebeband, Kruste, Spreizstange, Achslaschen, Achse, Nabe."],
     ["The tray stays open down to its holo floor of 50 mm between eight wall plates of 60 mm that reach its full height, the lip a 60 mm cyan bar across its front; tyre and rim fused into one cyan light ring of 100 mm, blades, leg bows and nose bow 50 mm.",
      "Die Mulde bleibt offen bis auf ihren Holo-Boden von 50 mm zwischen acht Wandplatten von 60 mm, die ihre volle Höhe erreichen, die Kante ein zyanblauer Balken von 60 mm quer über die Front; Reifen und Felge zu einem zyanblauen Lichtring von 100 mm verschmolzen, Klingen, Stützbügel und Kippbügel 50 mm.",
      "Rim frames, dent, tape wad, struts, web.",
      "Randrahmen, Delle, Klebebandwulst, Streben, Radscheibe."],
     ["Seven parts: the wedge as one closed gem, the lip as a full-width cyan band of 75 mm, one straight 75 mm blade per handle, one 75 mm post per leg bow and the wheel as a cyan ring of 75 mm.",
      "Sieben Teile: der Keil als ein geschlossener Kristall, die Kante als zyanblaues Band von 75 mm über die ganze Breite, je Holm eine gerade Klinge von 75 mm, je Stützbügel ein Pfosten von 75 mm und das Rad als zyanblauer Ring von 75 mm.",
      "The hollow of the tray, nose bow, the kink of the handles, the foot of the leg bows.",
      "Die Höhlung der Mulde, Kippbügel, der Knick der Holme, der Fuss der Stützbügel."]])
fine_lines(s, {100: 0.12, 200: 0.08, 500: 0.04}, {500: 0.08})
paint_order(s)
