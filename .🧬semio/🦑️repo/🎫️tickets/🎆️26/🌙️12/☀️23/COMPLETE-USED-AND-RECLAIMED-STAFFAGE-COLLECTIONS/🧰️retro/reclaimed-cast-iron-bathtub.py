"""🛁️ Retro: reclaimed roll-top cast-iron bath upside down on two bearers, its four claw feet in a crate, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/reclaimed-cast-iron-bathtub.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "reclaimed-cast-iron-bathtub", "🧱️components/reclaimed-cast-iron-bathtub"
TUB, CRATE, BL, BR = "tub", "crate", "bearer-l", "bearer-r"
ENAMEL, PAINTED, RUST, BRASS, WOOD = "cast-iron-enamelled", "cast-iron-painted", "cast-iron-rusted", "brass-tarnished", "softwood"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
FEET = ("tap-l", "tap-r", "head-l", "head-r")
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the reclaimed cast-iron bath: a teal shell with a cream enamel lining and a fat cream roll, upside down on burnt-orange bearers, orange lug bosses and a mustard brass waste on the upturned bottom, brown-black claw feet with mustard balls in a mustard and orange crate.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Gusseisenwanne gezeichnet: eine petrolfarbene Schale mit cremefarbener Emailauskleidung und dickem cremefarbenem Wulst, kopfüber auf orangefarbenen Kanthölzern, orangefarbene Knaggen und ein senfgelber Messingablauf auf dem nach oben gekehrten Boden, braunschwarze Klauenfüsse mit senfgelben Kugeln in einer senfgelb-orangefarbenen Kiste."}


def order(z, x, y):
    """🧭️ Paint order of a part from its near lateral face (the elevation is seen from -z), its forward and its upper face."""
    return (2 - z, x, y)


def ring(half):
    """⭕️ A closed plan outline of the bath (along from the head end, left) from its hand-set left half."""
    return list(half) + [(a, -c) for a, c in reversed(half)]


def hoop(f, id, outer, inner, v0, v1, z, ink=CR, role="detail", pen=None):
    """🍩️ A ring plate of the bath (roll, shadow under the roll, tide line) between hand-set outer and inner half outlines: a plate with a hole as body and plan, its outer outline in the elevations."""
    rim, hole = ring(outer), ring(inner)
    hint = {"kind": "extruded", "sweep": "v", "z0": v0, "z1": v1}
    d = lambda points: "M" + " L".join(f"{kit.r4(a)} {kit.r4(c)}" for a, c in points) + " Z"
    f.shape(("elevation", "front"), {**f.base(id, TUB, ink, z, role, pen=pen), "kind": "poly", "points": kit.pts(rim, kit.r4), "closed": True, "solid": hint})
    f.shape(("plan",), {**f.base(id, TUB, ink, z, role, pen=pen), "kind": "path", "d": d(rim) + " " + d(list(reversed(hole))), "solid": hint})
    f.solid(id, "extrude", TUB, ink, ENAMEL, role, {"profile": kit.pts([(c, a) for a, c in rim]), "holes": [kit.pts([(c, a) for a, c in hole])], "plane": "zx", "from": v0, "to": v1})


def facet(f, id, levels, i, t0, t1, ink, sink=0.0, role="body"):
    """🧱️ One flat piece of the cast wall: edge i of the hand-set plan rings of every level (depth below the bottom, ring), from t0 to t1 inside the outer face."""
    sections, near, ahead, top = [], 9, -9, -9
    for b, points in levels:
        p, q = points[i], points[(i + 1) % len(points)]
        length = math.hypot(q[0] - p[0], q[1] - p[1])
        d = ((q[0] - p[0]) / length, (q[1] - p[1]) / length)
        n = (-d[1], d[0])
        centre = (sum(a for a, _ in points) / len(points), 0)
        if n[0] * (centre[0] - p[0]) + n[1] * (centre[1] - p[1]) < 0:
            n = (d[1], -d[0])
        m = ((p[0] + q[0]) / 2 + n[0] * (t0 + t1) / 2, (p[1] + q[1]) / 2 + n[1] * (t0 + t1) / 2)
        along = (-d[0], 0, d[1])
        sections.append(f.section(TUB, (.85 - m[0], .57 - b, m[1]), length / 2 + .004, (t1 - t0) / 2, 10, along, kit.cross(kit.Y, along)))
        near, ahead, top = min(near, p[1], q[1]), max(ahead, .85 - p[0], .85 - q[0]), max(top, .57 - b)
    f._loft(id, TUB, sections, ink, ENAMEL, order(near + sink, ahead - sink, top - sink), role, kit.VIEWS, True, {})


def shell(f, levels, names, t):
    """🥣️ The cast wall as a ring of flat pieces: a teal skin outside, the cream enamel lining inside, set one wall thickness deeper at both ends so that its key line never lies on an edge of the skin."""
    inner = [(levels[0][0] + t, levels[0][1])] + levels[1:-1] + [(levels[-1][0] + t, levels[-1][1])]
    for i, name in enumerate(names):
        facet(f, f"wall-{name}", levels, i, 0, t, TE)
        facet(f, f"lining-{name}", inner, i, t, 2 * t, CR, .09, "detail")


def s50():
    f = Fig(SLUG, FOLDER, 50)
    for bone, a, b in [(BL, .26, .36), (BR, -.36, -.26)]:
        f.slab(bone, bone, [(-.95, .012), (-.938, 0), (1.388, 0), (1.4, .012), (1.4, .088), (1.388, .1), (-.938, .1), (-.95, .088)], a, b, OR, WOOD, order(a, 1.4, .1))
    f.path("bearer-r-check", BR, [(-.93, .034, -.361, .004), (-.8, .041, -.361, .004), (-.71, .038, -.361, .004)], BB, WOOD, order(-.365, -.71, .045), slender=True)
    f.path("bearer-l-check", BL, [(1.38, .062, .361, .004), (1.27, .056, .361, .004), (1.2, .06, .361, .004)], BB, WOOD, order(.357, 1.38, .066), slender=True)
    rim = ring([(.026, .125), (.075, .25), (.19, .325), (.4, .349), (1.33, .349), (1.52, .325), (1.628, .25), (1.672, .125)])
    waist = ring([(.11, .118), (.155, .238), (.262, .312), (.46, .336), (1.31, .336), (1.495, .312), (1.598, .238), (1.64, .118)])
    floor = ring([(.29, .095), (.328, .195), (.415, .262), (.58, .284), (1.26, .284), (1.41, .262), (1.508, .195), (1.546, .095)])
    shell(f, [(.4, rim), (.21, waist), (.02, floor)], [f"l-{i}" for i in range(7)] + ["tap"] + [f"r-{6 - i}" for i in range(7)] + ["head"], .01)
    f.board("bottom", TUB, floor, 0, .04, TE, ENAMEL, (1.9, .56, .57))
    hoop(f, "roll", [(0, .135), (.052, .272), (.172, .35), (.39, .375), (1.34, .375), (1.535, .35), (1.652, .272), (1.7, .135)], [(.062, .108), (.105, .224), (.208, .292), (.412, .314), (1.318, .314), (1.502, .292), (1.597, .224), (1.636, .108)], .4, .452, (2.375, .85, .6))
    hoop(f, "roll-crest", [(.01, .13), (.06, .265), (.178, .34), (.392, .365), (1.338, .365), (1.53, .34), (1.644, .265), (1.69, .13)], [(.054, .112), (.098, .23), (.203, .3), (.41, .322), (1.32, .322), (1.507, .3), (1.604, .23), (1.644, .112)], .452, .47, (2.365, .84, .59))
    hoop(f, "roll-shadow", [(.044, .119), (.09, .24), (.198, .309), (.404, .332), (1.326, .332), (1.512, .309), (1.612, .24), (1.654, .119)], [(.062, .108), (.105, .224), (.208, .292), (.412, .314), (1.318, .314), (1.502, .292), (1.597, .224), (1.636, .108)], .385, .4, (1.9, .5, .58), BB, "body")
    hoop(f, "tide-line", [(.058, .12), (.103, .24), (.21, .31), (.42, .33), (1.32, .33), (1.5, .31), (1.6, .24), (1.645, .12)], [(.07, .114), (.112, .231), (.215, .3), (.422, .32), (1.318, .32), (1.495, .3), (1.591, .231), (1.633, .114)], .355, .365, (1.9, .5, .57), MU, "body")
    for tag, x in [("tap", -.48), ("head", .41)]:
        for side, zc in [("l", .2), ("r", -.2)]:
            f.stack(f"lug-{tag}-{side}", TUB, [(.55, x, .056, .056, 6), (.572, x, .056, .056, 6), (.582, x, .047, .047, 6)], OR, ENAMEL, order(zc - .056, x + .056, .582), zc=zc)
    f.stack("waste-flange", TUB, [(.521, -.35, .035, .035, 2), (.531, -.35, .035, .035, 2)], MU, BRASS, order(-.035, -.315, .531))
    f.stack("waste-backnut", TUB, [(.57, -.35, .034, .034, 5), (.588, -.35, .032, .032, 5)], OR, BRASS, order(-.034, -.316, .588))
    f.stack("waste-tail", TUB, [(.588, -.35, .025, .025, 2), (.607, -.35, .024, .024, 2), (.615, -.35, .02, .02, 2)], MU, BRASS, order(-.025, -.325, .615))
    f.orb("overflow", TUB, (-.816, .21, 0), (.012, .03, .03), MU, BRASS, order(-.03, -.804, .24))
    f.orb("overflow-grid", TUB, (-.792, .21, 0), (.005, .02, .02), BB, BRASS, order(-.02, -.787, .23))
    f.orb("rim-chip", TUB, (.23, .144, -.369), (.035, .013, .006), OR, RUST, (2.376, .265, .63), role="detail")
    f.slab("flake-1", TUB, [(.29, .262), (.325, .245), (.39, .25), (.43, .275), (.412, .302), (.35, .296), (.305, .288)], -.347, -.335, OR, RUST, (2.351, .43, .62))
    f.slab("flake-2", TUB, [(-.27, .372), (-.235, .356), (-.17, .36), (-.13, .385), (-.15, .41), (-.215, .404), (-.255, .395)], -.341, -.326, OR, RUST, (2.351, -.13, .62))
    f.slab("flake-3", TUB, [(-.53, .238), (-.5, .222), (-.455, .226), (-.43, .246), (-.445, .265), (-.495, .26)], -.35, -.338, OR, RUST, (2.351, -.43, .62))
    f.path("rust-run-1", TUB, [(.35, .3, -.341, .0025), (.353, .35, -.337, .0025), (.35, .4, -.328, .0025)], OR, RUST, (2.352, .357, .62), slender=True)
    f.path("rust-run-2", TUB, [(-.2, .405, -.325, .0025), (-.203, .45, -.312, .0025), (-.2, .485, -.302, .0025)], OR, RUST, (2.352, -.196, .62), slender=True)
    for i, (zc, ink) in enumerate([(-.264, OR), (-.132, MU), (0, OR), (.132, MU), (.264, OR)]):
        f.slab(f"crate-board-{i}", CRATE, [(.968, .1), (1.312, .1), (1.312, .118), (.968, .118)], zc - .058, zc + .058, ink, WOOD, order(zc - .058, 1.312, .118))
    for i, (x, z) in enumerate([(.9855, -.3045), (.9855, .3045), (1.2945, -.3045), (1.2945, .3045)]):
        f.stack(f"crate-post-{i}", CRATE, [(.118, x, .0175, .0175, 9), (.35, x, .0175, .0175, 9)], BB, WOOD, order(z - .0175, x + .0175, .35), zc=z)
    for j, (y, ink) in enumerate([(.1, MU), (.19, OR), (.28, MU)]):
        f.slab(f"crate-slat-back-{j}", CRATE, [(.95, y), (.968, y), (.968, y + .07), (.95, y + .07)], -.34, .34, ink, WOOD, order(-.34, .968, y + .07))
        f.slab(f"crate-slat-front-{j}", CRATE, [(1.312, y), (1.33, y), (1.33, y + .07), (1.312, y + .07)], -.34, .34, ink, WOOD, order(-.34, 1.33, y + .07))
        f.slab(f"crate-slat-r-{j}", CRATE, [(.968, y), (1.312, y), (1.312, y + .07), (.968, y + .07)], -.34, -.322, ink, WOOD, order(-.34, 1.312, y + .07))
        f.slab(f"crate-slat-l-{j}", CRATE, [(.968, y), (1.312, y), (1.312, y + .07), (.968, y + .07)], .322, .34, ink, WOOD, order(.322, 1.312, y + .07))
    for tag in FEET:
        bone, sv, sw = f"foot-{tag}", 1 if "tap" in tag else -1, 1 if tag.endswith("l") else -1
        o = order(.2 * sw - .05, 1.139 if "tap" in tag else 1.276, .2147)
        f.limb(f"{bone}-plate", bone, [(0, 0, .048, .05, 8), (.012, 0, .048, .05, 8)], MU, PAINTED, o)
        f.limb(f"{bone}-leg", bone, [(.012, sv * .002, .03, .034, 3, sw * .003), (.036, sv * .008, .033, .036, 3, sw * .012), (.06, sv * .008, .026, .028, 3, sw * .013), (.084, sv * .004, .02, .021, 2.5, sw * .008), (.102, sv * .002, .017, .018, 2, sw * .004)], BB, PAINTED, o, fine=2)
        f.limb(f"{bone}-ball", bone, [(.098, sv * .004, .012, .012, 2, sw * .006), (.108, sv * .004, .027, .027, 2, sw * .006), (.12, sv * .004, .031, .031, 2, sw * .006), (.13, sv * .004, .026, .026, 2, sw * .006), (.135, sv * .004, .014, .014, 2, sw * .006)], MU, PAINTED, o)
        for k, turn in enumerate([-55, 0, 55]):
            c, s = math.cos(math.atan2(sw, sv) + math.radians(turn)), math.sin(math.atan2(sw, sv) + math.radians(turn))
            f.limb(f"{bone}-claw-{k}", bone, [(.1, sv * .004 + .016 * c, .005, .005, 2, sw * .006 + .016 * s), (.112, sv * .004 + .027 * c, .006, .006, 2, sw * .006 + .027 * s), (.124, sv * .004 + .03 * c, .006, .006, 2, sw * .006 + .03 * s), (.133, sv * .004 + .022 * c, .005, .005, 2, sw * .006 + .022 * s)], BB, PAINTED, tuple(v + .001 for v in o))
    drawn = decisions(
        ("The roll-top bath upside down as a teal cut-out with a fat cream roll on two burnt-orange bearers, the long slipper slope of the head end against the steep tap end, orange lug bosses and the mustard waste tail on top; beside it the slatted crate in mustard and orange with four brown-black claw feet on mustard balls.", "Die Rollrandwanne kopfüber als petrolfarbener Scherenschnitt mit dickem cremefarbenem Wulst auf zwei orangefarbenen Kanthölzern, die lange Schräge des Kopfendes gegen das steile Armaturenende, orangefarbene Knaggen und der senfgelbe Ablaufstutzen obenauf; daneben die Lattenkiste in Senfgelb und Orange mit vier braunschwarzen Klauenfüssen auf senfgelben Kugeln."),
        ("Envelope 2.35 x 0.75 x 0.615 m. The roll is 70 mm high (true 47 mm), grown downwards, with an 18 mm crest step and stands 26 mm proud of the wall; the head end leans back by 264 mm, the tap end by 126 mm, the sides bulge 13 mm at half depth; the wall is drawn 20 mm thick (true 7 mm), thickened inwards; knees are 72 mm above 34 mm ankles and 62 mm balls.", "Hüllmass 2,35 x 0,75 x 0,615 m. Der Wulst ist 70 mm hoch (wahr 47 mm), nach unten gewachsen, mit einer 18-mm-Stufe am Scheitel und steht 26 mm vor der Wand; das Kopfende neigt sich um 264 mm, das Armaturenende um 126 mm, die Seiten bauchen in halber Tiefe um 13 mm aus; die Wand ist 20 mm stark gezeichnet (wahr 7 mm), nach innen verdickt; die Knie messen 72 mm über 34-mm-Fesseln und 62-mm-Kugeln."),
        ("The cast wall is a ring of sixteen flat pieces, each a teal skin with a cream lining, so the bath is hollow when it is turned; the roll is one ring plate with a stepped crest; the enamel floor is teal like the bottom so that the hollow reads; paint flakes are three orange rust plates on the near wall with two rust runs of 5 mm, the chip an orange bead of 70 mm on the flank of the roll, the limescale a mustard tide ring of 10 mm inside the lining 105 mm below the crest, the shadow under the roll a dark ring of 15 mm inside, the weathering one dark check on each bearer; each claw is a dark tapered finger of 12 mm on the ball.", "Die Gusswand ist ein Ring aus sechzehn ebenen Stücken, jedes eine petrolfarbene Haut mit cremefarbener Auskleidung, so ist die Wanne beim Wenden hohl; der Wulst ist eine Ringplatte mit gestuftem Scheitel; der Emailboden ist petrolfarben wie der Boden, damit die Höhlung lesbar ist; Farbabplatzer sind drei orangefarbene Rostplatten an der vorderen Wand mit zwei Rostläufern von 5 mm, die Abplatzung eine orangefarbene Perle von 70 mm an der Wulstflanke, der Kalk ein senfgelber Rand von 10 mm innen in der Auskleidung 105 mm unter dem Scheitel, der Schatten unter dem Wulst ein dunkler Ring von 15 mm innen, die Verwitterung je ein dunkler Riss pro Kantholz; jede Klaue ist ein dunkler verjüngter Finger von 12 mm auf der Kugel."),
        ("Bolt holes of the lugs, thread of the waste, plug chain, nails and grain of the crate, the roll shadow line.", "Schraubenlöcher der Knaggen, Gewinde des Ablaufs, Stopfenkette, Nägel und Maserung der Kiste, die Schattenlinie des Wulstes."))
    modelled = decisions(
        ("The same cut-out in the round: 101 unlit solids on bath, four feet, two bearers and crate.", "Derselbe Scherenschnitt als Körper: 101 unbeleuchtete Volumen an Wanne, vier Füssen, zwei Kanthölzern und Kiste."),
        ("Wall pieces are thin boxy lofts through three hand-set plan rings (rim, waist, floor); roll, crest, shadow and tide ring are extruded plates with a hole, the bottom an extruded plate; lugs, waste and posts stacked sections; feet lofts along their bones.", "Wandstücke sind dünne kantige Lofts durch drei von Hand gesetzte Grundrissringe (Rand, Bauch, Boden); Wulst, Scheitel, Schatten und Kalkrand sind extrudierte Platten mit Loch, der Boden eine extrudierte Platte; Knaggen, Ablauf und Pfosten gestapelte Querschnitte; die Füsse Lofts entlang ihrer Knochen."),
        ("The round ends are faceted; skin and lining are 10 mm each; flakes are 12 mm plates standing 4 to 8 mm proud of the leaning wall.", "Die runden Enden sind facettiert; Haut und Auskleidung sind je 10 mm stark; die Abplatzer sind 12-mm-Platten, die 4 bis 8 mm vor der geneigten Wand stehen."),
        ("Bolt holes, thread, chain, nails and the roll shadow have no solid.", "Schraubenlöcher, Gewinde, Kette, Nägel und der Wulstschatten haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    for bone, a, b in [(BL, .26, .36), (BR, -.36, -.26)]:
        f.slab(bone, bone, [(-.95, 0), (1.4, 0), (1.4, .1), (-.95, .1)], a, b, OR, WOOD, order(a, 1.4, .1))
    rim = ring([(.026, .14), (.1, .285), (.36, .349), (1.36, .349), (1.6, .285), (1.672, .14)])
    waist = ring([(.11, .13), (.175, .272), (.42, .336), (1.335, .336), (1.57, .272), (1.64, .13)])
    floor = ring([(.29, .105), (.345, .225), (.55, .284), (1.28, .284), (1.49, .225), (1.546, .105)])
    shell(f, [(.41, rim), (.21, waist), (.03, floor)], [f"l-{i}" for i in range(5)] + ["tap"] + [f"r-{4 - i}" for i in range(5)] + ["head"], .015)
    f.board("bottom", TUB, floor, 0, .06, TE, ENAMEL, (1.9, .56, .57))
    hoop(f, "roll", [(0, .15), (.075, .31), (.35, .375), (1.37, .375), (1.63, .31), (1.7, .15)], [(.076, .112), (.14, .24), (.378, .299), (1.342, .299), (1.56, .24), (1.622, .112)], .41, .47, (2.375, .85, .6))
    hoop(f, "roll-shadow", [(.05, .13), (.118, .268), (.365, .325), (1.355, .325), (1.582, .268), (1.648, .13)], [(.076, .112), (.14, .24), (.378, .299), (1.342, .299), (1.56, .24), (1.622, .112)], .38, .41, (1.9, .5, .58), BB, "body")
    for tag, x in [("tap", -.48), ("head", .41)]:
        for side, zc in [("l", .2), ("r", -.2)]:
            f.stack(f"lug-{tag}-{side}", TUB, [(.545, x, .055, .055, 6), (.582, x, .055, .055, 6)], OR, ENAMEL, order(zc - .055, x + .055, .582), zc=zc)
    f.stack("waste-collar", TUB, [(.57, -.35, .034, .034, 2), (.59, -.35, .034, .034, 2)], OR, BRASS, order(-.034, -.316, .59))
    f.stack("waste-tail", TUB, [(.59, -.35, .024, .024, 2), (.615, -.35, .021, .021, 2)], MU, BRASS, order(-.024, -.326, .615))
    f.orb("overflow", TUB, (-.814, .21, 0), (.015, .032, .032), MU, BRASS, order(-.032, -.799, .242))
    f.orb("rim-chip", TUB, (.23, .135, -.365), (.045, .017, .01), OR, RUST, (2.376, .275, .63), role="detail")
    f.slab("flake-1", TUB, [(.27, .25), (.36, .235), (.44, .27), (.41, .31), (.3, .3)], -.356, -.326, OR, RUST, (2.357, .44, .62))
    f.slab("flake-2", TUB, [(-.29, .37), (-.2, .35), (-.12, .385), (-.15, .42), (-.25, .41)], -.35, -.32, OR, RUST, (2.357, -.12, .62))
    f.slab("crate-bottom", CRATE, [(.968, .1), (1.312, .1), (1.312, .12), (.968, .12)], -.322, .322, OR, WOOD, order(-.322, 1.312, .12))
    for i, (x, z) in enumerate([(.9855, -.3045), (.9855, .3045), (1.2945, -.3045), (1.2945, .3045)]):
        f.stack(f"crate-post-{i}", CRATE, [(.12, x, .0175, .0175, 9), (.35, x, .0175, .0175, 9)], BB, WOOD, order(z - .0175, x + .0175, .35), zc=z)
    for j, (y, ink) in enumerate([(.1, MU), (.19, OR), (.28, MU)]):
        f.slab(f"crate-slat-back-{j}", CRATE, [(.948, y), (.968, y), (.968, y + .07), (.948, y + .07)], -.34, .34, ink, WOOD, order(-.34, .968, y + .07))
        f.slab(f"crate-slat-front-{j}", CRATE, [(1.312, y), (1.332, y), (1.332, y + .07), (1.312, y + .07)], -.34, .34, ink, WOOD, order(-.34, 1.332, y + .07))
        f.slab(f"crate-slat-r-{j}", CRATE, [(.968, y), (1.312, y), (1.312, y + .07), (.968, y + .07)], -.34, -.32, ink, WOOD, order(-.34, 1.312, y + .07))
        f.slab(f"crate-slat-l-{j}", CRATE, [(.968, y), (1.312, y), (1.312, y + .07), (.968, y + .07)], .32, .34, ink, WOOD, order(.32, 1.312, y + .07))
    for tag in FEET:
        bone, sv, sw = f"foot-{tag}", 1 if "tap" in tag else -1, 1 if tag.endswith("l") else -1
        o = order(.2 * sw - .05, 1.139 if "tap" in tag else 1.276, .2147)
        f.limb(f"{bone}-plate", bone, [(0, 0, .048, .05, 8), (.02, 0, .048, .05, 8)], MU, PAINTED, o)
        f.limb(f"{bone}-leg", bone, [(.02, sv * .004, .032, .035, 3, sw * .008), (.045, sv * .008, .032, .035, 3, sw * .013), (.08, sv * .004, .021, .022, 2.5, sw * .009), (.102, sv * .002, .018, .018, 2, sw * .005)], BB, PAINTED, o)
        f.limb(f"{bone}-ball", bone, [(.1, sv * .004, .016, .016, 2, sw * .006), (.112, sv * .004, .031, .031, 2, sw * .006), (.127, sv * .004, .031, .031, 2, sw * .006), (.135, sv * .004, .018, .018, 2, sw * .006)], MU, PAINTED, o)
    drawn = decisions(
        ("Poster cut: the upturned teal bath with its cream roll on two orange bearers, slipper slope and steep tap end, orange lugs and the mustard waste on top, the three-rung crate with the dark feet on mustard balls.", "Plakatschnitt: die umgedrehte petrolfarbene Wanne mit cremefarbenem Wulst auf zwei orangefarbenen Kanthölzern, Kopfschräge und steiles Armaturenende, orangefarbene Knaggen und der senfgelbe Ablauf obenauf, die dreireihige Kiste mit den dunklen Füssen auf senfgelben Kugeln."),
        ("Envelope 2.35 x 0.75 x 0.615 m. The roll is one 60 mm plate; the wall is drawn 30 mm thick (true 7 mm), thickened inwards; foot plates are 20 mm (true 12 mm), ankles 36 mm, balls 62 mm; crate slats are 20 mm (true 18 mm), thickened inwards except 2 mm at both crate ends.", "Hüllmass 2,35 x 0,75 x 0,615 m. Der Wulst ist eine 60-mm-Platte; die Wand ist 30 mm stark gezeichnet (wahr 7 mm), nach innen verdickt; die Fussplatten messen 20 mm (wahr 12 mm), die Fesseln 36 mm, die Kugeln 62 mm; die Kistenlatten sind 20 mm stark (wahr 18 mm), nach innen verdickt ausser 2 mm an beiden Kistenenden."),
        ("Against 1:50: the wall ring has twelve pieces instead of sixteen; roll and crest are one ring plate, the shadow ring under it grows to 30 mm, the tide ring is dropped; the five bottom boards of the crate are one orange plate; backnut and flange of the waste are one 68 mm collar; flakes counted down from three to two of 170 mm, the chip enlarged to 90 x 34 mm; a foot is plate, leg and ball.", "Gegenüber 1:50: der Wandring hat zwölf statt sechzehn Stücke; Wulst und Scheitel sind eine Ringplatte, der Schattenring darunter wächst auf 30 mm, der Kalkrand entfällt; die fünf Bodenbretter der Kiste sind eine orangefarbene Platte; Gegenmutter und Flansch des Ablaufs sind ein 68-mm-Bund; die Abplatzer sind von drei auf zwei von 170 mm reduziert, die Abplatzung am Wulst auf 90 x 34 mm vergrössert; ein Fuss ist Platte, Bein und Kugel."),
        ("Claws, rust runs, the tide ring, the inner overflow grid, the waste flange inside, bearer checks and chamfers.", "Klauen, Rostläufer, der Kalkrand, das innere Überlaufsieb, der Ablaufflansch innen, Risse und Fasen der Kanthölzer."))
    modelled = decisions(
        ("The poster cut in the round: 68 unlit solids.", "Der Plakatschnitt als Körper: 68 unbeleuchtete Volumen."),
        ("Twelve wall pieces through three plan rings, each a 15 mm teal skin and a 15 mm cream lining; ring plates for roll and shadow, a 60 mm teal bottom plate; square bearers.", "Zwölf Wandstücke durch drei Grundrissringe, jedes eine 15-mm-Haut in Petrol und eine 15-mm-Auskleidung in Creme; Ringplatten für Wulst und Schatten, eine 60-mm-Bodenplatte in Petrol; scharfkantige Kanthölzer."),
        ("Flakes are 30 mm plates sunk into the leaning wall; the chip is a 20 mm bead.", "Die Abplatzer sind 30-mm-Platten, in die geneigte Wand eingelassen; die Abplatzung ist eine 20-mm-Perle."),
        ("Claws, rust runs, tide ring, overflow grid and waste flange have no solid.", "Klauen, Rostläufer, Kalkrand, Überlaufsieb und Ablaufflansch haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for bone, a, b in [(BL, .26, .36), (BR, -.36, -.26)]:
        f.slab(bone, bone, [(-.95, 0), (1.4, 0), (1.4, .1), (-.95, .1)], a, b, OR, WOOD, order(a, 1.4, .1))
    rim = ring([(.026, .2), (.2, .349), (1.5, .349), (1.672, .2)])
    waist = ring([(.11, .19), (.27, .336), (1.475, .336), (1.64, .19)])
    floor = ring([(.29, .15), (.43, .284), (1.42, .284), (1.546, .15)])
    shell(f, [(.4, rim), (.21, waist), (.05, floor)], ["l-0", "l-1", "l-2", "tap", "r-2", "r-1", "r-0", "head"], .025)
    f.board("bottom", TUB, floor, 0, .08, TE, ENAMEL, (1.9, .56, .57))
    hoop(f, "roll", [(0, .21), (.19, .375), (1.51, .375), (1.7, .21)], [(.11, .15), (.25, .26), (1.45, .26), (1.59, .15)], .4, .47, (2.375, .85, .6))
    hoop(f, "roll-shadow", [(.07, .175), (.22, .3), (1.48, .3), (1.626, .175)], [(.11, .15), (.25, .26), (1.45, .26), (1.59, .15)], .35, .4, (1.9, .5, .58), BB, "body")
    f.stack("waste", TUB, [(.56, -.35, .028, .028, 2), (.615, -.35, .026, .026, 2)], MU, BRASS, order(-.028, -.322, .615))
    f.orb("rim-chip", TUB, (.23, .135, -.355), (.06, .025, .02), OR, RUST, (2.376, .29, .63), role="detail")
    f.slab("crate-bottom", CRATE, [(.95, .1), (1.33, .1), (1.33, .15), (.95, .15)], -.29, .29, OR, WOOD, order(-.29, 1.33, .15))
    f.slab("crate-wall-back", CRATE, [(.95, .15), (1, .15), (1, .35), (.95, .35)], -.34, .34, MU, WOOD, order(-.34, 1, .35))
    f.slab("crate-wall-front", CRATE, [(1.28, .15), (1.33, .15), (1.33, .35), (1.28, .35)], -.34, .34, MU, WOOD, order(-.34, 1.33, .35))
    f.slab("crate-wall-r", CRATE, [(.95, .1), (1.33, .1), (1.33, .35), (.95, .35)], -.34, -.29, MU, WOOD, order(-.34, 1.33, .35))
    f.slab("crate-wall-l", CRATE, [(.95, .1), (1.33, .1), (1.33, .35), (.95, .35)], .29, .34, MU, WOOD, order(.29, 1.33, .35))
    for tag in FEET:
        bone, sv, sw = f"foot-{tag}", 1 if "tap" in tag else -1, 1 if tag.endswith("l") else -1
        o = order(.2 * sw - .05, 1.139 if "tap" in tag else 1.308, .2157)
        f.limb(f"{bone}-leg", bone, [(-.032, 0, .046, .048, 6), (-.008, 0, .046, .048, 6), (.03, sv * .006, .034, .036, 3, sw * .01), (.075, sv * .004, .022, .023, 2.5, sw * .008), (.1, 0, .018, .018, 2, sw * .005)], TE, PAINTED, o)
        f.limb(f"{bone}-ball", bone, [(.096, 0, .02, .02, 2, sw * .005), (.112, 0, .031, .031, 2, sw * .005), (.126, 0, .031, .031, 2, sw * .005), (.135, 0, .02, .02, 2, sw * .005)], MU, PAINTED, o)
    drawn = decisions(
        ("Stencil: a teal bowl with a cream roll on two orange bearers, the slope of the head end, the mustard waste stub on top and a mustard box with the feet in it.", "Schablone: eine petrolfarbene Schale mit cremefarbenem Wulst auf zwei orangefarbenen Kanthölzern, die Schräge des Kopfendes, der senfgelbe Ablaufstutzen obenauf und ein senfgelber Kasten mit den Füssen darin."),
        ("Envelope 2.35 x 0.75 x 0.615 m. The roll is 70 mm high (true 47 mm), grown downwards; the wall is drawn 50 mm thick (true 7 mm) and the bottom 80 mm, both thickened inwards; the waste stub is 56 mm (true 48 mm); crate walls and bottom are 50 mm (true 18 mm), thickened inwards; ankles 36 mm.", "Hüllmass 2,35 x 0,75 x 0,615 m. Der Wulst ist 70 mm hoch (wahr 47 mm), nach unten gewachsen; die Wand ist 50 mm stark gezeichnet (wahr 7 mm), der Boden 80 mm, beide nach innen verdickt; der Ablaufstutzen misst 56 mm (wahr 48 mm); Kistenwände und Kistenboden sind 50 mm stark (wahr 18 mm), nach innen verdickt; Fesseln 36 mm."),
        ("Against 1:100: the wall ring has eight pieces instead of twelve; the lug bosses are part of the legs, which reach 32 mm higher and take the teal of the bath; collar and tail of the waste are one stub; the slats of each crate side are one closed mustard wall, the posts are inside them; the chip is one orange bead enlarged to 120 x 50 mm.", "Gegenüber 1:100: der Wandring hat acht statt zwölf Stücke; die Knaggen sind Teil der Beine, die 32 mm höher reichen und das Petrol der Wanne annehmen; Bund und Stutzen des Ablaufs sind ein Stutzen; die Latten jeder Kistenseite sind eine geschlossene senfgelbe Wand, die Pfosten stecken darin; die Abplatzung ist eine auf 120 x 50 mm vergrösserte orangefarbene Perle."),
        ("Overflow, paint flakes, foot plates, slat gaps and crate posts.", "Überlauf, Farbabplatzer, Fussplatten, Lattenfugen und Kistenpfosten."))
    modelled = decisions(
        ("The stencil in the round: 36 unlit solids in teal, burnt orange and mustard with cream enamel and one dark shadow ring.", "Die Schablone als Körper: 36 unbeleuchtete Volumen in Petrol, Orange und Senfgelb mit cremefarbenem Email und einem dunklen Schattenring."),
        ("Eight wall pieces through three plan rings, a 25 mm skin and a 25 mm lining each; one roll ring and its 50 mm shadow ring; the crate four walls and a bottom.", "Acht Wandstücke durch drei Grundrissringe, je eine 25-mm-Haut und eine 25-mm-Auskleidung; ein Wulstring und sein 50-mm-Schattenring; die Kiste vier Wände und ein Boden."),
        ("The bath stays hollow; a foot is a tapered leg with the boss and a ball.", "Die Wanne bleibt hohl; ein Fuss ist ein verjüngtes Bein mit Knagge und eine Kugel."),
        ("Overflow, flakes, foot plates and posts have no solid.", "Überlauf, Abplatzer, Fussplatten und Pfosten haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    for bone, a, b in [(BL, .26, .36), (BR, -.36, -.26)]:
        f.slab(bone, bone, [(-.95, 0), (1.4, 0), (1.4, .1), (-.95, .1)], a, b, OR, WOOD, order(a, 1.4, .1))
    f.stack("bowl", TUB, [(.2, .001, .823, .349, 3), (.37, -.025, .765, .336, 3), (.57, -.068, .628, .284, 3)], TE, ENAMEL, order(-.349, .824, .57))
    hoop(f, "roll", [(0, .2), (.2, .375), (1.5, .375), (1.7, .2)], [(.12, .14), (.26, .26), (1.44, .26), (1.58, .14)], .37, .47, (2.375, .85, .6), pen=.1)
    f.stack("waste", TUB, [(.54, -.35, .04, .04, 2), (.615, -.35, .038, .038, 2)], MU, BRASS, order(-.04, -.31, .615))
    f.slab("crate-block", CRATE, [(.95, .1), (1.33, .1), (1.33, .32), (1.3, .35), (.98, .35), (.95, .32)], -.34, .34, MU, WOOD, order(-.34, 1.33, .35))
    for tag in FEET:
        bone, sw = f"foot-{tag}", 1 if tag.endswith("l") else -1
        f.limb(bone, bone, [(-.032, 0, .06, .062, 6), (.06, 0, .044, .046, 4), (.135, 0, .04, .04, 3)], TE, PAINTED, order(.2 * sw - .062, 1.139 if "tap" in tag else 1.308, .2264))
    drawn = decisions(
        ("Pictogram: a teal bowl under a cream roll on two orange bars, a mustard stub on top and a mustard block beside it.", "Piktogramm: eine petrolfarbene Schale unter einem cremefarbenen Wulst auf zwei orangefarbenen Balken, ein senfgelber Stutzen obenauf und ein senfgelber Block daneben."),
        ("Envelope 2.35 x 0.75 x 0.615 m. The roll is drawn 100 mm high and at least 115 mm wide (true 47 x 26 mm), grown downwards and inwards; the waste is widened to 80 mm (true 48 mm), as the realistic 1:500 widens it to 76 mm; a foot is a block of 124 mm tapering to an 80 mm pad (true ball 60 mm).", "Hüllmass 2,35 x 0,75 x 0,615 m. Der Wulst ist 100 mm hoch und mindestens 115 mm breit gezeichnet (wahr 47 x 26 mm), nach unten und innen gewachsen; der Ablauf ist auf 80 mm verbreitert (wahr 48 mm), so wie ihn die realistische Fassung 1:500 auf 76 mm verbreitert; ein Fuss ist ein Block von 124 mm, der sich auf eine 80-mm-Standfläche verjüngt (wahre Kugel 60 mm)."),
        ("Against 1:200: skin, lining and bottom are one solid teal bowl of three sections, its top lies 100 mm below the roll crest and shows in the opening of the roll ring; the shadow ring is dropped; the crate with its walls is one mustard block that encloses the feet; leg and ball of a foot are one teal block; the bath no longer shows its hollow.", "Gegenüber 1:200: Haut, Auskleidung und Boden sind eine massive petrolfarbene Schale aus drei Querschnitten, ihre Oberseite liegt 100 mm unter dem Wulstscheitel und zeigt sich in der Öffnung des Wulstrings; der Schattenring entfällt; die Kiste mit ihren Wänden ist ein senfgelber Block, der die Füsse umschliesst; Bein und Kugel eines Fusses sind ein petrolfarbener Block; die Wanne zeigt ihre Höhlung nicht mehr."),
        ("Chip, lug bosses, overflow, every trace of paint and rust, the mustard of the balls.", "Abplatzung, Knaggen, Überlauf, alle Farb- und Rostspuren, das Senfgelb der Kugeln."))
    modelled = decisions(
        ("The pictogram in the round: 10 unlit solids in teal, burnt orange and mustard under a cream roll.", "Das Piktogramm als Körper: 10 unbeleuchtete Volumen in Petrol, Orange und Senfgelb unter einem cremefarbenen Wulst."),
        ("One superelliptic loft for the bowl, one roll ring, a turned stub, four tapered foot blocks, two square bars and a chamfered block.", "Ein superelliptischer Loft für die Schale, ein Wulstring, ein gedrehter Stutzen, vier verjüngte Fussblöcke, zwei Vierkantbalken und ein gefaster Block."),
        ("The bowl is solid; the feet lie inside the crate block while they are stored.", "Die Schale ist massiv; die Füsse liegen im Kistenblock, solange sie gelagert sind."),
        ("Chip, lugs, overflow and all traces have no solid.", "Abplatzung, Knaggen, Überlauf und alle Spuren haben kein Volumen."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
