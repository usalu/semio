"""🐝️ Retro: used insect hotel on two posts with a torn felt roof, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-insect-hotel.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, X, Y, Z
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-insect-hotel", "🪑️objects/used-insect-hotel"
OLD, NEW, WOOD, CLAY, REED, CONE, FELT, ZINC, PAD = "larch-weathered", "larch-new", "hardwood-drilled", "clay-brick", "reed", "pine-cone", "bitumen-felt", "galv-rusted", "concrete-weathered"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
FALL = .315 / .53
SIDES = (("l", 1), ("r", -1))
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used insect hotel: a teal portal of two tapering posts and a wide roof frames a patchwork of warm fields, target-ring logs, a cream block with holes shrinking from left to right, orange bricks with tall slots, a mustard reed bundle and one brown-black field with three cones; a mustard guard with a torn mesh hangs in front.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Insektenhotels gezeichnet: ein petrolfarbenes Portal aus zwei verjüngten Pfosten und breitem Dach rahmt ein Flickwerk warmer Felder, Baumscheiben als Zielscheiben, einen cremefarbenen Block mit von links nach rechts kleiner werdenden Löchern, orange Ziegel mit hohen Schlitzen, ein senfgelbes Schilfbündel und ein braunschwarzes Fach mit drei Zapfen; davor hängt ein senfgelbes Schutzgitter mit gerissenem Netz."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (10 - near, 10 + ahead, 10 + up)


def box(f, id, bone, x, y, z, ink, material, **kw):
    """📦️ A board, batten or block in world rest metres."""
    (x0, x1), (y0, y1), (z0, z1) = x, y, z
    f.slab(id, bone, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], z0, z1, ink, material, order(z0, x1, y1), **kw)


def column(f, id, bone, sections, ink, material, role="body"):
    """🗼️ A standing body through level sections with a wandering centre: (height, ahead, lateral, half depth, half width, squareness)."""
    z = order(min(s[2] - s[4] for s in sections), max(s[1] + s[3] for s in sections), sections[-1][0])
    f._loft(id, bone, [f.section(bone, (x, y, c), w, d, n, Z, X) for y, x, c, d, w, n in sections], ink, material, z, role, kit.VIEWS, True, {})


def disc(f, id, bone, x, y, z, r, ink, material, role="body"):
    """🎯️ A round lying along the depth between two world x: log, ring, drill hole, bolt."""
    f.run(id, bone, [(x[0], y, r, r, 2), (x[1], y, r, r, 2)], ink, material, order(z - r, x[1], y + r), zc=z, role=role)


def pitch(f, id, stations, low, high, ink, material, rank, role="body"):
    """🏠️ A layer on the roof between two ridge heights through upright stations from left to right: (lateral, ahead from, ahead to)."""
    right = min(s[0] for s in stations) < -1e-6
    sections = [f.section("roof", ((a + b) / 2, (low + high) / 2 - FALL * abs(c), c), (high - low) / 2, (b - a) / 2, 14, Y, X) for c, a, b in stations]
    f._loft(id, "roof", sections, ink, material, (10.53 + rank if right else 10 - rank, 10 + max(s[2] for s in stations), 11.65 + rank), role, kit.VIEWS, True, {})


def wire(f, id, a, b, r, ink=BB, bone="guard", material=ZINC):
    """🕸️ A straight wire or straw between two world points."""
    f.path(id, bone, [(*a, r), (*b, r)], ink, material, order(min(a[2], b[2]) - r, max(a[0], b[0]) + r, max(a[1], b[1]) + r), role="texture", slender=True)


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.18)
    for name, s in SIDES:
        post, c = f"post-{name}", s * .405
        column(f, f"pad-{name}", f"footing-{name}", [(0, 0, c, .15, .15, 14), (.014, 0, c, .15, .15, 14), (.02, 0, c, .143, .143, 14)], CR, PAD, role="detail")
        column(f, f"shoe-{name}-base", post, [(.02, 0, c, .055, .04, 14), (.04, 0, c, .053, .032, 14)], MU, ZINC)
        column(f, post, post, [(.04, 0, c, .045, .045, 14), (.24, 0, c, .045, .045, 14), (1.2, 0, s * .4025, .038, .0425, 14), (1.298, 0, s * .4025, .038, .0425, 14), (1.344, 0, s * .3645, .038, .0045, 14)], TE, OLD)
        column(f, f"shoe-{name}-front", post, [(.04, .049, c, .004, .032, 14), (.175, .049, c, .004, .03, 14), (.2, .049, c, .004, .018, 14)], MU, ZINC)
        column(f, f"shoe-{name}-rear", post, [(.04, -.049, c, .004, .032, 14), (.175, -.049, c, .004, .03, 14), (.2, -.049, c, .004, .018, 14)], MU, ZINC)
        for k, y in enumerate((.085, .155), 1):
            disc(f, f"shoe-{name}-bolt-{k}", post, (.053, .058), y, c, .009, BB, ZINC)
    column(f, "rust-run-l", "post-l", [(.022, .054, .397, .003, .012, 14), (.075, .055, .403, .003, .004, 14)], OR, ZINC)
    column(f, "rust-run-r", "post-r", [(.045, .054, -.413, .003, .009, 14), (.145, .055, -.408, .003, .004, 14)], OR, ZINC)
    for id, bone, y0, y1, c, w in [("check-l-low", "post-l", .3, .56, .392, .006), ("check-l-high", "post-l", .7, 1.06, .417, .005), ("check-r-low", "post-r", .36, .68, -.396, .006), ("check-r-high", "post-r", .82, 1.12, -.415, .005)]:
        column(f, id, bone, [(y0, .0445, c, .004, .001, 14), ((y0 + y1) / 2, .043, c, .004, w, 14), (y1, .0405, c, .004, .001, 14)], BB, OLD)
    column(f, "check-side", "post-r", [(.28, -.016, -.4475, .001, .004, 14), (.5, -.012, -.4463, .007, .004, 14), (.74, -.008, -.445, .001, .004, 14)], BB, OLD)

    box(f, "bottom", "cabinet", (-.1, .1), (.5, .528), (-.36, .36), CR, NEW, role="detail")
    box(f, "top", "cabinet", (-.076, .096), (1.222, 1.25), (-.34, .34), OR, OLD)
    for name, z in (("l", (.34, .36)), ("r", (-.36, -.34))):
        box(f, f"side-{name}", "cabinet", (-.1, .1), (.528, 1.25), z, OR, OLD)
    for i, (z0, z1) in enumerate([(-.34, -.18), (-.18, .01), (.01, .16), (.16, .34)], 1):
        box(f, f"back-{i}", "cabinet", (-.1, -.088), (.528, 1.25), (z0, z1), MU if i % 2 else OR, OLD)
    box(f, "lining", "cabinet", (-.088, -.076), (.528, 1.222), (-.34, .34), BB, OLD)
    box(f, "divider", "cabinet", (-.076, .096), (.528, 1.222), (.064, .088), TE, OLD)
    box(f, "shelf-a", "cabinet", (-.076, .096), (.867, .891), (.088, .34), TE, OLD)
    box(f, "shelf-b", "cabinet", (-.076, .096), (.76, .784), (-.34, .064), TE, OLD)
    box(f, "shelf-c", "cabinet", (-.076, .096), (1.01, 1.034), (-.34, .064), TE, OLD)
    column(f, "gable-rear", "cabinet", [(1.25, -.092, 0, .008, .36, 14), (1.349, -.092, 0, .008, .36, 14), (1.563, -.092, 0, .008, .003, 14)], TE, OLD)
    column(f, "gable-front", "cabinet", [(1.25, .09, 0, .01, .36, 14), (1.349, .09, 0, .01, .36, 14), (1.563, .09, 0, .01, .003, 14)], OR, OLD)
    for id, c, y0, y1 in [("lacewing-slot-1", -.13, 1.285, 1.375), ("lacewing-slot-2", 0, 1.3, 1.44), ("lacewing-slot-3", .13, 1.285, 1.375)]:
        column(f, id, "cabinet", [(y0, .101, c, .003, .007, 14), (y1, .101, c, .003, .012, 14)], BB, OLD)
    for id, c, y0, y1, w in [("water-run-1", -.336, 1.262, 1.345, .01), ("water-run-2", -.296, 1.285, 1.37, .013), ("water-run-3", -.25, 1.27, 1.395, .009), ("water-run-4", -.21, 1.33, 1.42, .007)]:
        column(f, id, "cabinet", [(y0, .101, c, .002, .002, 14), (y0 + .02, .101, c, .002, w, 6), (y1, .101, c, .002, w * .45, 14)], TE, OLD)
    for i, (x, y) in enumerate([(-.075, .6), (.075, .6), (-.075, .89), (.075, .89), (-.075, 1.17), (.075, 1.17)], 1):
        box(f, f"side-screw-{i}", "cabinet", (x - .006, x + .006), (y - .006, y + .006), (-.364, -.36), BB, OLD)
    f.slab("side-check", "cabinet", [(-.07, .66), (-.062, .74), (-.068, .84), (-.076, .74)], -.364, -.36, BB, OLD, order(-.364, -.062, .84))

    pitch(f, "roof-board-l", [(.53, -.13, .18), (0, -.13, .18)], 1.565, 1.586, MU, OLD, 0)
    pitch(f, "roof-board-r", [(0, -.13, .18), (-.53, -.13, .18)], 1.565, 1.586, MU, OLD, 0)
    pitch(f, "felt-l", [(.53, -.13, .18), (0, -.13, .18)], 1.586, 1.594, TE, FELT, .01)
    pitch(f, "felt-r", [(0, -.13, .18), (-.205, -.13, .18), (-.216, -.13, .15), (-.222, -.13, .085), (-.29, -.13, .102), (-.35, -.13, .08), (-.41, -.13, .098), (-.47, -.13, .078), (-.53, -.13, .092)], 1.586, 1.594, TE, FELT, .01)
    pitch(f, "ridge-strip-l", [(.07, -.13, .18), (0, -.13, .18)], 1.594, 1.6, BB, FELT, .03)
    pitch(f, "ridge-strip-r", [(0, -.13, .18), (-.07, -.13, .18)], 1.594, 1.6, BB, FELT, .03)
    pitch(f, "felt-lap-l", [(.276, -.13, .18), (.264, -.13, .18)], 1.594, 1.597, BB, FELT, .02)
    pitch(f, "felt-lap-r", [(-.264, -.13, .092), (-.276, -.13, .094)], 1.594, 1.597, BB, FELT, .02)
    pitch(f, "bare-joint", [(-.23, .134, .138), (-.38, .132, .142), (-.53, .135, .139)], 1.586, 1.589, BB, OLD, .012)
    pitch(f, "felt-shred", [(-.31, .143, .155), (-.335, .128, .17), (-.36, .134, .174), (-.375, .15, .16)], 1.586, 1.593, TE, FELT, .02)
    for i, (c, x) in enumerate([(-.27, .155), (-.44, .118), (-.44, .16), (-.505, .112), (-.505, .163)], 1):
        pitch(f, f"nail-hole-{i}", [(c + .006, x - .006, x + .006), (c - .006, x - .006, x + .006)], 1.586, 1.589, BB, OLD, .015)
    for id, c, x, a, b in [("moss-1", .475, -.1, .045, .028), ("moss-2", .4, -.108, .025, .02), ("moss-3", .5, .045, .022, .03), ("moss-4", -.475, -.095, .042, .032), ("moss-5", -.39, -.112, .022, .016)]:
        pitch(f, id, [(c + a, x - b * .3, x + b * .3), (c + a * .6, x - b * .85, x + b * .8), (c, x - min(b, x + .13), x + b), (c - a * .55, x - min(b * .8, x + .13), x + b * .9), (c - a, x - b * .3, x + b * .4)], 1.593, 1.598, MU, FELT, .025)
    for id, c, x, r in [("lichen-1", .36, .06, .022), ("lichen-2", .17, .12, .016), ("lichen-3", -.16, -.05, .023), ("lichen-4", -.33, .02, .015)]:
        pitch(f, id, [(c + r, x - r * .4, x + r * .4), (c + r * .4, x - r, x + r), (c - r * .4, x - r, x + r), (c - r, x - r * .4, x + r * .4)], 1.593, 1.597, CR, FELT, .025)
    for id, c, x in [("leaf-1", .2, -.02), ("leaf-2", -.125, .09)]:
        pitch(f, id, [(c + .034, x + .004, x + .008), (c + .012, x - .014, x + .018), (c - .01, x - .012, x + .014), (c - .034, x - .01, x - .006)], 1.594, 1.599, OR, FELT, .035)

    box(f, "guard-top", "guard", (.1, .12), (1.205, 1.235), (-.34, .34), MU, OLD)
    box(f, "guard-bottom", "guard", (.1, .12), (.526, .556), (-.34, .34), MU, OLD)
    box(f, "guard-stile-l", "guard", (.1, .12), (.556, 1.205), (.31, .34), MU, OLD)
    box(f, "guard-stile-r", "guard", (.1, .12), (.556, 1.205), (-.34, -.31), MU, OLD)
    for i, z in enumerate((-.05, .05, .15, .25), 1):
        wire(f, f"mesh-upright-{i}", (.108, .55, z), (.108, 1.21, z), .003)
    for i, y in enumerate((.655, .755, .855, .955, 1.055), 1):
        wire(f, f"mesh-cross-{i}", (.112, y, -.315), (.112, y, .315), .003)
    wire(f, "mesh-cross-cut", (.112, 1.155, -.06), (.112, 1.155, .315), .003)
    f.path("mesh-torn-1", "guard", [(.108, .55, -.25, .003), (.108, 1.07, -.25, .003), (.112, 1.1, -.262, .003), (.118, 1.112, -.285, .003)], BB, ZINC, order(-.29, .121, 1.115), role="texture", slender=True)
    f.path("mesh-torn-2", "guard", [(.108, .55, -.15, .003), (.108, 1.06, -.15, .003), (.114, 1.085, -.136, .003), (.12, 1.082, -.112, .003)], BB, ZINC, order(-.16, .123, 1.09), role="texture", slender=True)
    f.path("mesh-torn-3", "guard", [(.108, 1.21, -.2, .003), (.112, 1.17, -.195, .003), (.119, 1.15, -.17, .003)], BB, ZINC, order(-.21, .122, 1.21), role="texture", slender=True)
    for name, s in SIDES:
        box(f, f"hinge-{name}", "guard", (.12, .127), (1.196, 1.243), (s * .24 - .022, s * .24 + .022), BB, ZINC)
    f.path("hook", "guard", [(.122, .55, .02, .005), (.127, .53, .02, .005), (.125, .512, .006, .005), (.12, .52, -.012, .005)], OR, ZINC, order(-.017, .132, .555), slender=True)

    box(f, "case-bottom", "reed-box", (-.076, .08), (.891, .903), (.094, .334), OR, OLD)
    box(f, "case-top", "reed-box", (-.076, .08), (1.199, 1.211), (.094, .334), OR, OLD)
    box(f, "case-l", "reed-box", (-.076, .08), (.903, 1.199), (.322, .334), OR, OLD)
    box(f, "case-r", "reed-box", (-.076, .08), (.903, 1.199), (.094, .106), OR, OLD)
    box(f, "case-back", "reed-box", (-.076, -.064), (.903, 1.199), (.106, .322), BB, OLD)
    box(f, "reed-bundle", "reed-box", (-.064, .074), (.903, 1.066), (.106, .322), MU, REED)
    for j, (y, start) in enumerate([(.922, .126), (.956, .143), (.99, .126), (1.024, .143), (1.05, .126)]):
        for i in range(6 if j % 2 == 0 else 5):
            shut = (i + 2 * j) % 5 == 3
            disc(f, f"stem-{j + 1}-{i + 1}", "reed-box", (.07, .078), y, start + .035 * i, .0095 if j < 4 else .008, CR if shut else BB, REED)
    for i, (y, z, x0, x1, turn) in enumerate([(1.075, .15, -.05, .079, .01), (1.074, .215, -.058, .07, -.012), (1.088, .272, -.05, .079, .02)], 1):
        f.path(f"loose-stem-{i}", "reed-box", [(x0, y, z - turn, .009), (x1, y, z + turn, .008)], CR, REED, order(z - .03, x1, y + .009))

    for k, (y0, ink) in enumerate([(.528, OR), (.641, OR), (.754, OR)], 1):
        top = [(y0 + .111, .0225, .214, .0575, .12, 14)] if k < 3 else [(y0 + .08, .0225, .214, .0575, .12, 14), (y0 + .111, .0225, .198, .0575, .104, 14)]
        column(f, f"brick-{k}", "fill-bricks", [(y0 + .001, .0225, .214, .0575, .12, 14)] + top, ink, CLAY)
        for i, z in enumerate((.122, .183, .244, .305), 1):
            sealed = (k, i) in ((1, 2), (2, 4))
            box(f, f"brick-{k}-slot-{i}", "fill-bricks", (.076, .084), (y0 + .024, y0 + (.074 if (k, i) == (3, 4) else .088)), (z - .014, z + .014), MU if sealed else BB, CLAY)
    f.path("brick-crack", "fill-bricks", [(.081, .642, .2, .002), (.081, .69, .213, .004), (.081, .752, .206, .002)], BB, CLAY, order(.195, .085, .752), slender=True)

    for id, y, z, r, rings in [("log-a", .628, -.238, .1, [(.085, MU, .078), (.056, OR, .081), (.036, MU, .084)]), ("log-b", .623, -.041, .095, [(.081, CR, .078), (.052, MU, .081), (.026, OR, .084)])]:
        f.run(f"{id}-bark", "fill-logs", [(-.07, y, r * .97, r * .97, 2), (0, y, r, r, 2), (.074, y, r * .985, r * .985, 2)], OR if id == "log-a" else TE, WOOD, order(z - r, .074, y + r), zc=z)
        for i, (radius, ink, x1) in enumerate(rings, 1):
            disc(f, f"{id}-ring-{i}", "fill-logs", (.07, x1), y + .002 * i, z + .003 * i, radius, ink, WOOD)
    for i, (y, z, r) in enumerate([(.696, -.232, .009), (.668, -.293, .008), (.6, -.303, .01), (.562, -.25, .008), (.586, -.18, .009), (.652, -.176, .008), (.632, -.23, .012)], 1):
        disc(f, f"log-a-hole-{i}", "fill-logs", (.076, .088), y, z, r, CR if i == 3 else BB, WOOD)
    for i, (y, z, r) in enumerate([(.684, -.058, .008), (.655, .02, .009), (.592, .016, .008), (.56, -.045, .009), (.604, -.103, .008), (.628, -.033, .009)], 1):
        disc(f, f"log-b-hole-{i}", "fill-logs", (.076, .088), y, z, r, MU if i == 4 else BB, WOOD)
    f.path("log-a-crack", "fill-logs", [(.084, .645, -.222, .006), (.084, .676, -.196, .0045), (.082, .703, -.176, .002)], BB, WOOD, order(-.23, .0895, .705))
    f.path("log-b-crack", "fill-logs", [(.084, .638, -.045, .005), (.084, .668, -.08, .004), (.082, .69, -.098, .002)], BB, WOOD, order(-.1, .0885, .692))

    box(f, "block", "fill-block", (-.07, .078), (.785, 1.004), (-.335, .059), CR, WOOD, role="detail")
    for j, y in enumerate((.818, .866, .92, .968)):
        for i, (z, r) in enumerate([(-.284, .017), (-.226, .015), (-.171, .013), (-.119, .011), (-.07, .009), (-.024, .0075), (.02, .006)]):
            disc(f, f"block-hole-{j + 1}-{i + 1}", "fill-block", (.074, .083), y + (.008 if i % 2 else -.004), z, r, MU if (j, i) in ((0, 1), (1, 4), (2, 2), (3, 0), (3, 5)) else BB, WOOD)
    f.slab("block-crack", "fill-block", [(.074, .888), (.082, .888), (.082, .895), (.074, .895)], -.335, -.19, BB, WOOD, order(-.335, .082, .895))

    for i, (x, y, z, rx, ry, rz) in enumerate([(.03, 1.057, -.255, .034, .024, .026), (.045, 1.056, -.12, .024, .023, .038), (-.01, 1.057, -.015, .03, .024, .025)], 1):
        f.orb(f"cone-{i}", "fill-cones", (x, y, z), (rx, ry, rz), OR, CONE, order(z - rz, x + rx, y + ry))
        f.orb(f"cone-{i}-tip", "fill-cones", (x + rx * .72, y + .004, z), (.012, .01, .011), MU, CONE, order(z - .011, x + rx + .008, y + .014))
    for i, (a, b) in enumerate([((.05, 1.04, -.21), (.06, 1.06, -.16)), ((.06, 1.04, -.075), (.05, 1.075, -.045)), ((.0, 1.04, -.32), (.03, 1.085, -.285))], 1):
        wire(f, f"straw-{i}", a, b, .0035, MU, "fill-cones", REED)
    for i, (a, b) in enumerate([((.0, 1.12, -.335), (.0, 1.217, -.24)), ((.0, 1.16, -.335), (.0, 1.217, -.28)), ((.0, 1.217, -.335), (.0, 1.15, -.272))], 1):
        wire(f, f"cobweb-{i}", a, b, .0028, CR, "cabinet", REED)

    f.write(decisions(
        ("A teal portal, two posts and a wide gable roof, holds a cabinet of five fields in four inks: target-ring logs, a cream block with holes shrinking from left to right, orange bricks with tall slots, a mustard reed bundle and the brown-black empty compartment with three cones.", "Ein petrolfarbenes Portal aus zwei Pfosten und breitem Giebeldach hält einen Kasten aus fünf Feldern in vier Farben: Baumscheiben als Zielscheiben, ein cremefarbener Block mit von links nach rechts kleiner werdenden Löchern, orange Ziegel mit hohen Schlitzen, ein senfgelbes Schilfbündel und das leere braunschwarze Fach mit drei Zapfen."),
        ("Envelope 0.33 x 1.11 x 1.60 m. Posts taper from 90 to 76 mm ahead and to 85 mm across, on their inner line; the bottom batten of the guard sits 11 mm higher so that the fresh bottom board shows as a cream band. Drill holes are enlarged to 12 to 34 mm, stem ends to 19 mm, mesh wires to 6 mm at 100 mm spacing instead of 1 mm at 25 mm.", "Hüllmass 0,33 x 1,11 x 1,60 m. Die Pfosten verjüngen sich von 90 auf 76 mm in der Tiefe und auf 85 mm in der Breite, die Innenkante bleibt; die untere Leiste des Schutzgitters sitzt 11 mm höher, damit das neue Bodenbrett als cremefarbenes Band erscheint. Bohrlöcher sind auf 12 bis 34 mm vergrössert, Halmenden auf 19 mm, Gitterdrähte auf 6 mm im Abstand von 100 mm statt 1 mm im Abstand von 25 mm."),
        ("Growth rings are three flat discs of alternating ink, the eight perforations of a brick are four tall slots, moss is five mustard lobes, lichen four cream octagons, the grit of the felt is plain teal. The rear is boarded in mustard and orange in turn. Kept traces: the torn felt with bare mustard board, shred and nail holes, the hole in the mesh with three curled wires, the chipped and cracked bricks, sealed holes in mustard, water runs on the gable, rust under the bolts, drying cracks.", "Jahrringe sind drei flache Scheiben in wechselnder Farbe, die acht Lochungen eines Ziegels vier hohe Schlitze, Moos fünf senfgelbe Lappen, Flechten vier cremefarbene Achtecke, die Besandung der Pappe ist flaches Petrol. Die Rückseite ist abwechselnd senfgelb und orange verbrettert. Erhaltene Spuren: die abgerissene Pappe mit blankem senfgelbem Brett, Fetzen und Nagellöchern, das Loch im Netz mit drei aufgerollten Drähten, der abgeplatzte und der gerissene Ziegel, verschlossene Löcher in Senfgelb, Wasserläufe am Giebel, Rost unter den Schrauben, Trockenrisse."),
        ("Algae on the posts, screws on the front, felt nails, frayed stem ends, wood grain.", "Algen an den Pfosten, Schrauben der Vorderseite, Dachpappennägel, ausgefranste Halmenden, Holzmaserung.")),
        decisions(
        ("The same parts as unlit solids; the cabinet is an open shell of separate boards with a dark lining and the empty compartment is really empty.", "Dieselben Teile als unbeleuchtete Volumen; der Kasten ist eine offene Schale aus einzelnen Brettern mit dunkler Auskleidung, das leere Fach ist wirklich leer."),
        ("Lofted posts, gables and roof layers, extruded boards; marks stand 2 to 8 mm proud of their surface.", "Geloftete Pfosten, Giebel und Dachlagen, extrudierte Bretter; Zeichen stehen 2 bis 8 mm vor ihrer Fläche."),
        ("Holes and slots are dark discs and plates on the face, not openings.", "Löcher und Schlitze sind dunkle Scheiben und Platten auf der Fläche, keine Öffnungen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt.")), NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    for name, s in SIDES:
        post, c = f"post-{name}", s * .405
        column(f, f"pad-{name}", f"footing-{name}", [(0, 0, c, .15, .15, 14), (.022, 0, c, .148, .148, 14)], CR, PAD, role="detail")
        column(f, f"shoe-{name}", post, [(.022, 0, c, .058, .05, 14), (.17, 0, c, .055, .049, 14), (.2, 0, c, .048, .047, 14)], MU, ZINC)
        column(f, post, post, [(.2, 0, c, .045, .045, 14), (1.298, 0, s * .4025, .037, .0425, 14), (1.342, 0, s * .366, .037, .006, 14)], TE, OLD)
        disc(f, f"shoe-{name}-bolt", post, (.05, .061), .12, c, .015, BB, ZINC)
        column(f, f"check-{name}", post, [(.42, .042, c + .008, .005, .002, 14), (.62, .041, c + .006, .005, .009, 14), (.9, .038, c, .005, .002, 14)], BB, OLD)
    column(f, "rust-run", "post-r", [(.022, .058, -.419, .005, .014, 14), (.1, .058, -.41, .005, .006, 14)], OR, ZINC)

    box(f, "bottom", "cabinet", (-.1, .1), (.5, .53), (-.36, .36), CR, NEW, role="detail")
    box(f, "top", "cabinet", (-.066, .095), (1.22, 1.25), (-.335, .335), OR, OLD)
    for name, z in (("l", (.335, .36)), ("r", (-.36, -.335))):
        box(f, f"side-{name}", "cabinet", (-.1, .1), (.53, 1.25), z, OR, OLD)
    for i, (z0, z1) in enumerate([(-.335, -.11), (-.11, .13), (.13, .335)], 1):
        box(f, f"back-{i}", "cabinet", (-.1, -.082), (.53, 1.25), (z0, z1), MU if i % 2 else OR, OLD)
    box(f, "lining", "cabinet", (-.082, -.066), (.53, 1.22), (-.335, .335), BB, OLD)
    box(f, "divider", "cabinet", (-.066, .095), (.53, 1.22), (.061, .091), TE, OLD)
    box(f, "shelf-a", "cabinet", (-.066, .095), (.864, .892), (.091, .335), TE, OLD)
    box(f, "shelf-b", "cabinet", (-.066, .095), (.757, .785), (-.335, .061), TE, OLD)
    box(f, "shelf-c", "cabinet", (-.066, .095), (1.007, 1.035), (-.335, .061), TE, OLD)
    column(f, "gable-rear", "cabinet", [(1.25, -.09, 0, .01, .36, 14), (1.349, -.09, 0, .01, .36, 14), (1.562, -.09, 0, .01, .004, 14)], TE, OLD)
    column(f, "gable-front", "cabinet", [(1.25, .09, 0, .01, .36, 14), (1.349, .09, 0, .01, .36, 14), (1.562, .09, 0, .01, .004, 14)], OR, OLD)
    for id, c, y0, y1 in [("lacewing-slot-1", -.13, 1.285, 1.37), ("lacewing-slot-2", 0, 1.3, 1.435), ("lacewing-slot-3", .13, 1.285, 1.37)]:
        column(f, id, "cabinet", [(y0, .101, c, .004, .01, 14), (y1, .101, c, .004, .016, 14)], BB, OLD)
    for id, c, y0, y1, w in [("water-run-1", -.325, 1.265, 1.35, .016), ("water-run-2", -.255, 1.28, 1.39, .015)]:
        column(f, id, "cabinet", [(y0, .101, c, .003, .004, 14), (y0 + .025, .101, c, .003, w, 6), (y1, .101, c, .003, w * .5, 14)], TE, OLD)

    pitch(f, "roof-board-l", [(.53, -.13, .18), (0, -.13, .18)], 1.565, 1.587, MU, OLD, 0)
    pitch(f, "roof-board-r", [(0, -.13, .18), (-.53, -.13, .18)], 1.565, 1.587, MU, OLD, 0)
    pitch(f, "felt-l", [(.53, -.13, .18), (0, -.13, .18)], 1.587, 1.595, TE, FELT, .01)
    pitch(f, "felt-r", [(0, -.13, .18), (-.205, -.13, .18), (-.222, -.13, .083), (-.32, -.13, .105), (-.43, -.13, .075), (-.53, -.13, .097)], 1.587, 1.595, TE, FELT, .01)
    pitch(f, "ridge-strip-l", [(.06, -.13, .18), (0, -.13, .18)], 1.594, 1.6, BB, FELT, .03)
    pitch(f, "ridge-strip-r", [(0, -.13, .18), (-.06, -.13, .18)], 1.594, 1.6, BB, FELT, .03)
    pitch(f, "felt-lap-l", [(.28, -.13, .18), (.262, -.13, .18)], 1.594, 1.598, BB, FELT, .02)
    pitch(f, "bare-joint", [(-.235, .137, .149), (-.53, .137, .149)], 1.586, 1.59, BB, OLD, .012)
    for id, c, x, a, b in [("moss-1", .465, -.092, .05, .035), ("moss-2", -.45, -.088, .058, .038)]:
        pitch(f, id, [(c + a, x - b * .4, x + b * .4), (c + a * .4, x - b, x + b * .8), (c - a * .4, x - b * .8, x + b), (c - a, x - b * .4, x + b * .5)], 1.594, 1.599, MU, FELT, .025)
    for id, c, x, r in [("lichen-1", .37, .07, .03), ("lichen-2", -.17, -.04, .03)]:
        pitch(f, id, [(c + r, x - r * .4, x + r * .4), (c + r * .4, x - r, x + r), (c - r * .4, x - r, x + r), (c - r, x - r * .4, x + r * .4)], 1.594, 1.598, CR, FELT, .025)

    box(f, "guard-top", "guard", (.1, .12), (1.203, 1.235), (-.34, .34), MU, OLD)
    box(f, "guard-bottom", "guard", (.1, .12), (.527, .559), (-.34, .34), MU, OLD)
    box(f, "guard-stile-l", "guard", (.1, .12), (.559, 1.203), (.308, .34), MU, OLD)
    box(f, "guard-stile-r", "guard", (.1, .12), (.559, 1.203), (-.34, -.308), MU, OLD)
    for i, z in enumerate((-.03, .14, .245), 1):
        wire(f, f"mesh-upright-{i}", (.108, .55, z), (.108, 1.21, z), .005)
    for i, y in enumerate((.69, .83, .97), 1):
        wire(f, f"mesh-cross-{i}", (.112, y, -.315), (.112, y, .315), .005)
    wire(f, "mesh-cross-cut", (.112, 1.11, -.04), (.112, 1.11, .315), .005)
    f.path("mesh-torn", "guard", [(.108, .55, -.17, .005), (.108, 1.05, -.17, .005), (.114, 1.1, -.19, .005), (.12, 1.108, -.235, .005)], BB, ZINC, order(-.24, .125, 1.113), role="texture", slender=True)

    box(f, "case-bottom", "reed-box", (-.066, .08), (.892, .909), (.094, .332), OR, OLD)
    box(f, "case-top", "reed-box", (-.066, .08), (1.194, 1.211), (.094, .332), OR, OLD)
    box(f, "case-l", "reed-box", (-.066, .08), (.909, 1.194), (.315, .332), OR, OLD)
    box(f, "case-r", "reed-box", (-.066, .08), (.909, 1.194), (.094, .111), OR, OLD)
    box(f, "case-back", "reed-box", (-.066, -.05), (.909, 1.194), (.111, .315), BB, OLD)
    box(f, "reed-bundle", "reed-box", (-.05, .072), (.909, 1.07), (.111, .315), MU, REED)
    for j, (y, places) in enumerate([(.937, (.14, .19, .24, .29)), (.989, (.165, .215, .265)), (1.041, (.14, .19, .24, .29))], 1):
        for i, z in enumerate(places, 1):
            disc(f, f"stem-{j}-{i}", "reed-box", (.066, .079), y, z, .014, CR if (j, i) in ((1, 3), (3, 2)) else BB, REED)
    f.path("loose-stem", "reed-box", [(-.045, 1.085, .235, .014), (.078, 1.085, .205, .013)], CR, REED, order(.19, .078, 1.099))

    for k, y0 in enumerate((.53, .642, .754), 1):
        top = [(y0 + .11, .0225, .213, .0575, .119, 14)] if k < 3 else [(y0 + .072, .0225, .213, .0575, .119, 14), (y0 + .11, .0225, .194, .0575, .1, 14)]
        column(f, f"brick-{k}", "fill-bricks", [(y0 + .001, .0225, .213, .0575, .119, 14)] + top, OR, CLAY)
        for i, z in enumerate((.135, .213, .291), 1):
            box(f, f"brick-{k}-slot-{i}", "fill-bricks", (.074, .086), (y0 + .026, y0 + (.07 if (k, i) == (3, 3) else .086)), (z - .019, z + .019), MU if (k, i) == (2, 1) else BB, CLAY)

    for id, y, z, r, bark, rings in [("log-a", .63, -.238, .098, OR, [(.078, MU, .079), (.046, OR, .084)]), ("log-b", .625, -.041, .094, TE, [(.074, CR, .079), (.042, MU, .084)])]:
        disc(f, f"{id}-bark", "fill-logs", (-.066, .072), y, z, r, bark, WOOD)
        for i, (radius, ink, x1) in enumerate(rings, 1):
            disc(f, f"{id}-ring-{i}", "fill-logs", (.066, x1), y, z + .003 * i, radius, ink, WOOD)
    for i, (y, z) in enumerate([(.688, -.255), (.625, -.3), (.582, -.205), (.632, -.232)], 1):
        disc(f, f"log-a-hole-{i}", "fill-logs", (.07, .09), y, z, .013, BB, WOOD)
    for i, (y, z) in enumerate([(.677, -.02), (.572, -.055), (.627, -.035)], 1):
        disc(f, f"log-b-hole-{i}", "fill-logs", (.07, .09), y, z, .013, BB, WOOD)

    box(f, "block", "fill-block", (-.066, .078), (.786, 1.006), (-.33, .056), CR, WOOD, role="detail")
    for j, y in enumerate((.829, .896, .963)):
        for i, (z, r) in enumerate([(-.271, .023), (-.194, .02), (-.122, .017), (-.056, .014), (.005, .011)]):
            disc(f, f"block-hole-{j + 1}-{i + 1}", "fill-block", (.07, .085), y + (.006 if i % 2 else -.004), z, r, MU if (j, i) in ((0, 2), (1, 0), (2, 3)) else BB, WOOD)

    f.orb("cone-1", "fill-cones", (.03, 1.065, -.245), (.036, .03, .032), OR, CONE, order(-.277, .066, 1.095))
    f.orb("cone-2", "fill-cones", (.03, 1.063, -.085), (.032, .028, .042), OR, CONE, order(-.127, .062, 1.091))
    f.path("straw", "fill-cones", [(.04, 1.042, -.19, .008), (.05, 1.075, -.13, .006)], MU, REED, order(-.2, .058, 1.083))

    f.write(decisions(
        ("The same teal portal with five flat fields; the drilled block and the reed bundle read as a pattern of dots, the logs as rings.", "Dasselbe petrolfarbene Portal mit fünf flächigen Feldern; der gebohrte Block und das Schilfbündel lesen sich als Punktmuster, die Stämme als Ringe."),
        ("Envelope 0.33 x 1.11 x 1.60 m. Shelves and divider 28 to 30 mm, battens of the guard 32 mm, holes enlarged to 22 to 46 mm, stem ends to 28 mm, mesh wires to 10 mm; the post shoe is a sleeve 100 mm wide around the post foot instead of two 60 mm straps.", "Hüllmass 0,33 x 1,11 x 1,60 m. Fachböden und Trennwand 28 bis 30 mm, Gitterleisten 32 mm, Löcher auf 22 bis 46 mm vergrössert, Halmenden auf 28 mm, Gitterdrähte auf 10 mm; der Pfostenschuh ist eine 100 mm breite Hülse um den Pfostenfuss statt zweier 60-mm-Laschen."),
        ("Against 1:50: two rings per log instead of three, 15 instead of 28 block holes, 11 instead of 28 stem ends, three slots per brick, four upright and four cross wires with one curled end, three rear boards, two moss lobes and two lichens, two water runs, one check per post, one rust run.", "Gegenüber 1:50: zwei statt drei Ringe je Stamm, 15 statt 28 Löcher im Block, 11 statt 28 Halmenden, drei Schlitze je Ziegel, vier stehende und vier liegende Drähte mit einem aufgerollten Ende, drei Rückwandbretter, zwei Mooslappen und zwei Flechten, zwei Wasserläufe, ein Riss je Pfosten, ein Rostlauf."),
        ("Cobweb, leaves, felt shred, nail holes, screws, hinges, hook, cracks of brick, log and block, the third cone.", "Spinnwebe, Laub, Pappfetzen, Nagellöcher, Schrauben, Scharniere, Haken, Risse in Ziegel, Stamm und Block, der dritte Zapfen.")),
        decisions(
        ("The same parts as unlit solids; the cabinet stays an open shell, the empty compartment stays empty.", "Dieselben Teile als unbeleuchtete Volumen; der Kasten bleibt eine offene Schale, das leere Fach bleibt leer."),
        ("Lofted posts, sleeves, gables and roof layers, extruded boards; marks stand 3 to 12 mm proud.", "Geloftete Pfosten, Hülsen, Giebel und Dachlagen, extrudierte Bretter; Zeichen stehen 3 bis 12 mm vor."),
        ("Holes and slots are dark discs and plates on the face.", "Löcher und Schlitze sind dunkle Scheiben und Platten auf der Fläche."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt.")))


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for name, s in SIDES:
        post, c = f"post-{name}", s * .405
        column(f, f"pad-{name}", f"footing-{name}", [(0, 0, c, .15, .15, 14), (.036, 0, c, .148, .148, 14)], CR, PAD, role="detail")
        column(f, f"shoe-{name}", post, [(.036, 0, c, .06, .05, 14), (.2, 0, c, .055, .048, 14)], MU, ZINC)
        column(f, post, post, [(.2, 0, c, .045, .045, 14), (1.297, 0, s * .4025, .04, .0425, 14), (1.337, 0, s * .37, .04, .01, 14)], TE, OLD)

    box(f, "bottom", "cabinet", (-.1, .1), (.5, .536), (-.36, .36), CR, NEW, role="detail")
    box(f, "top", "cabinet", (-.05, .095), (1.214, 1.25), (-.324, .324), OR, OLD)
    for name, z in (("l", (.324, .36)), ("r", (-.36, -.324))):
        box(f, f"side-{name}", "cabinet", (-.1, .1), (.536, 1.25), z, OR, OLD)
    box(f, "back-mustard", "cabinet", (-.1, -.075), (.536, 1.25), (-.324, 0), MU, OLD)
    box(f, "back-orange", "cabinet", (-.1, -.075), (.536, 1.25), (0, .324), OR, OLD)
    box(f, "lining", "cabinet", (-.075, -.05), (.536, 1.214), (-.324, .324), BB, OLD)
    box(f, "divider", "cabinet", (-.05, .095), (.536, 1.214), (.056, .092), TE, OLD)
    box(f, "shelf-a", "cabinet", (-.05, .095), (.858, .894), (.092, .324), TE, OLD)
    box(f, "shelf-b", "cabinet", (-.05, .095), (.752, .788), (-.324, .056), TE, OLD)
    box(f, "shelf-c", "cabinet", (-.05, .095), (1.002, 1.038), (-.324, .056), TE, OLD)
    column(f, "gable-rear", "cabinet", [(1.25, -.085, 0, .015, .36, 14), (1.347, -.085, 0, .015, .36, 14), (1.56, -.085, 0, .015, .006, 14)], TE, OLD)
    column(f, "gable-front", "cabinet", [(1.25, .085, 0, .015, .36, 14), (1.347, .085, 0, .015, .36, 14), (1.56, .085, 0, .015, .006, 14)], OR, OLD)
    column(f, "lacewing-slot", "cabinet", [(1.295, .1, 0, .008, .018, 14), (1.43, .1, 0, .008, .026, 14)], BB, OLD)
    column(f, "water-run", "cabinet", [(1.268, .1, -.28, .006, .014, 14), (1.3, .1, -.28, .006, .028, 8), (1.372, .1, -.28, .006, .02, 14)], TE, OLD)

    pitch(f, "roof-board-l", [(.53, -.13, .18), (0, -.13, .18)], 1.562, 1.588, MU, OLD, 0)
    pitch(f, "roof-board-r", [(0, -.13, .18), (-.53, -.13, .18)], 1.562, 1.588, MU, OLD, 0)
    pitch(f, "felt-l", [(.53, -.13, .18), (0, -.13, .18)], 1.588, 1.597, TE, FELT, .01)
    pitch(f, "felt-r", [(0, -.13, .18), (-.2, -.13, .18), (-.225, -.13, .08), (-.36, -.13, .1), (-.53, -.13, .075)], 1.588, 1.597, TE, FELT, .01)
    pitch(f, "ridge-strip-l", [(.05, -.13, .18), (0, -.13, .18)], 1.594, 1.6, BB, FELT, .03)
    pitch(f, "ridge-strip-r", [(0, -.13, .18), (-.05, -.13, .18)], 1.594, 1.6, BB, FELT, .03)
    pitch(f, "moss", [(.52, -.11, -.05), (.47, -.128, -.03), (.42, -.125, -.04), (.38, -.115, -.07)], 1.594, 1.6, MU, FELT, .025)

    box(f, "guard-top", "guard", (.1, .13), (1.195, 1.235), (-.33, .33), MU, OLD)
    box(f, "guard-bottom", "guard", (.1, .13), (.532, .572), (-.33, .33), MU, OLD)
    box(f, "guard-stile-l", "guard", (.1, .13), (.572, 1.195), (.29, .33), MU, OLD)
    box(f, "guard-stile-r", "guard", (.1, .13), (.572, 1.195), (-.33, -.29), MU, OLD)
    wire(f, "mesh-upright-1", (.113, .565, -.137), (.113, 1.02, -.137), .009)
    wire(f, "mesh-upright-2", (.113, .565, .206), (.113, 1.2, .206), .009)
    wire(f, "mesh-cross-1", (.113, .69, -.295), (.113, .69, .295), .009)
    wire(f, "mesh-cross-2", (.113, .97, -.295), (.113, .97, .295), .009)

    box(f, "reed-bundle", "reed-box", (-.05, .072), (.894, 1.07), (.1, .316), MU, REED)
    box(f, "case-l", "reed-box", (-.05, .08), (1.07, 1.175), (.28, .316), OR, OLD)
    box(f, "case-r", "reed-box", (-.05, .08), (1.07, 1.175), (.1, .136), OR, OLD)
    box(f, "case-top", "reed-box", (-.05, .08), (1.175, 1.211), (.1, .316), OR, OLD)
    for i, (y, z) in enumerate([(.945, .15), (1.02, .172), (.93, .246), (1.015, .262)], 1):
        disc(f, f"stem-{i}", "reed-box", (.066, .08), y, z, .02, BB, REED)

    for k, (y0, ink) in enumerate([(.536, OR), (.643, MU), (.75, OR)], 1):
        box(f, f"brick-{k}", "fill-bricks", (-.035, .076), (y0, y0 + .107), (.096, .32), ink, CLAY)
        box(f, f"brick-{k}-slot", "fill-bricks", (.07, .086), (y0 + .034, y0 + .074), (.13, .286), BB, CLAY)

    disc(f, "log-a-bark", "fill-logs", (-.05, .072), .635, -.222, .098, OR, WOOD)
    disc(f, "log-a-face", "fill-logs", (.066, .08), .635, -.222, .066, MU, WOOD)
    disc(f, "log-a-hole", "fill-logs", (.074, .088), .635, -.222, .026, BB, WOOD)
    disc(f, "log-b-bark", "fill-logs", (-.05, .072), .63, -.035, .09, OR, WOOD)
    disc(f, "log-b-face", "fill-logs", (.066, .08), .63, -.035, .06, CR, WOOD)
    disc(f, "log-b-hole", "fill-logs", (.074, .088), .63, -.035, .024, BB, WOOD)

    box(f, "block", "fill-block", (-.05, .078), (.788, 1.002), (-.318, .05), CR, WOOD, role="detail")
    for i, (y, z, r) in enumerate([(.9, -.232, .038), (.9, -.075, .03), (.9, .008, .022)], 1):
        disc(f, f"block-hole-{i}", "fill-block", (.07, .088), y, z, r, BB, WOOD)

    f.orb("cone-rest", "fill-cones", (.02, 1.072, -.12), (.045, .036, .08), OR, CONE, order(-.2, .065, 1.108))

    f.write(decisions(
        ("Teal portal, mustard frame and five signs: a pair of eyes for the logs, three dots of falling size, three bricks, a dotted bundle and a dark field with one orange lump.", "Petrolfarbenes Portal, senfgelber Rahmen und fünf Zeichen: ein Augenpaar für die Stämme, drei Punkte fallender Grösse, drei Ziegel, ein gepunktetes Bündel und ein dunkles Feld mit einem orangen Klumpen."),
        ("Envelope 0.33 x 1.11 x 1.60 m. All cabinet boards 36 mm, pads 36 mm, battens of the guard 40 mm, holes 44 to 76 mm, mesh wires 18 mm; the post shoe is a sleeve 100 mm wide.", "Hüllmass 0,33 x 1,11 x 1,60 m. Alle Kastenbretter 36 mm, Fundamentplatten 36 mm, Gitterleisten 40 mm, Löcher 44 bis 76 mm, Gitterdrähte 18 mm; der Pfostenschuh ist eine 100 mm breite Hülse."),
        ("Against 1:100: one ring and one hole per log, three holes in the block, four stem ends, one slot per brick and the middle brick mustard in place of joints, two upright and two cross wires of which one ends at the torn hole, one lacewing slot, one water run, one moss lobe; the torn felt stays at true size.", "Gegenüber 1:100: ein Ring und ein Loch je Stamm, drei Löcher im Block, vier Halmenden, ein Schlitz je Ziegel und der mittlere Ziegel senfgelb statt Fugen, zwei stehende und zwei liegende Drähte, von denen einer am Loch endet, ein Florfliegenschlitz, ein Wasserlauf, ein Mooslappen; die abgerissene Pappe behält ihre wahre Grösse."),
        ("Bolts, rust, checks, felt lap, lichen, sealed holes, the chipped brick corner, loose stems, straw, floor and back of the cassette.", "Schrauben, Rost, Risse, Pappstoss, Flechten, verschlossene Löcher, die abgeplatzte Ziegelecke, lose Halme, Stroh, Boden und Rückwand der Kassette.")),
        decisions(
        ("The signs in the round: an open shell of thick boards with a dark lining behind the fillings.", "Die Zeichen als Körper: eine offene Schale aus dicken Brettern mit dunkler Auskleidung hinter den Füllungen."),
        ("Lofted posts, gables and roof layers, extruded boards; marks stand 6 to 12 mm proud.", "Geloftete Pfosten, Giebel und Dachlagen, extrudierte Bretter; Zeichen stehen 6 bis 12 mm vor."),
        ("The rear wall is two boards, one mustard and one orange.", "Die Rückwand besteht aus zwei Brettern, einem senfgelben und einem orangen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt.")))


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    for name, s in SIDES:
        post, c = f"post-{name}", s * .405
        box(f, f"pad-{name}", f"footing-{name}", (-.15, .15), (0, .1), (c - .15, c + .15), MU, PAD)
        column(f, f"stub-{name}", post, [(.1, 0, c, .07, .065, 14), (.5, 0, s * .4, .055, .055, 14)], TE, OLD)
        column(f, f"cheek-{name}", post, [(.5, 0, s * .395, .1, .055, 14), (1.228, 0, s * .395, .1, .055, 14), (1.285, 0, s * .348, .1, .008, 14)], TE, OLD)
    box(f, "back", "cabinet", (-.1, 0), (.6, 1.15), (-.34, .34), OR, OLD)
    box(f, "bottom", "cabinet", (-.09, .09), (.5, .6), (-.34, .34), CR, NEW, role="detail")
    column(f, "gable", "cabinet", [(1.15, 0, 0, .1, .34, 14), (1.29, 0, 0, .1, .34, 14), (1.49, 0, 0, .1, .006, 14)], OR, OLD)
    box(f, "bricks", "fill-bricks", (0, .1), (.6, .875), (.075, .34), OR, CLAY)
    box(f, "reed", "reed-box", (0, .09), (.875, 1.15), (.075, .34), CR, REED)
    box(f, "logs", "fill-logs", (0, .1), (.6, 1), (-.34, .075), MU, WOOD)
    box(f, "empty", "fill-cones", (0, .1), (1, 1.15), (-.34, .075), BB, CONE)
    disc(f, "log-hole", "fill-logs", (.05, .104), .79, -.133, .075, BB, WOOD)
    pitch(f, "roof-l", [(.53, -.13, .18), (0, -.13, .18)], 1.495, 1.6, TE, FELT, .01)
    pitch(f, "roof-r", [(0, -.13, .18), (-.2, -.13, .18), (-.205, -.13, .075), (-.53, -.13, .075)], 1.495, 1.6, TE, FELT, .01)
    pitch(f, "bare-board", [(-.205, .075, .18), (-.53, .075, .18)], 1.495, 1.59, MU, OLD, .005)
    for view in ("elevation", "plan"):
        next(shape for shape in f.views[view] if shape["id"] == "bottom")["role"] = "body"
    next(shape for shape in f.views["elevation"] if shape["id"] == "reed")["role"] = "detail"
    f.write(decisions(
        ("Pictogram: a little teal house on two legs with a chequered face of mustard, orange, cream and brown-black.", "Piktogramm: ein kleines petrolfarbenes Haus auf zwei Beinen mit gewürfeltem Gesicht aus Senfgelb, Orange, Creme und Braunschwarz."),
        ("Envelope 0.33 x 1.11 x 1.60 m. Widened as the realistic 1:500 states: pads 100 mm high, roof planes 105 mm thick, bottom board 100 mm, posts and cabinet sides one cheek 110 mm wide; the one hole is 150 mm across.", "Hüllmass 0,33 x 1,11 x 1,60 m. Verbreitert wie im realistischen 1:500: Fundamentplatten 100 mm hoch, Dachflächen 105 mm stark, Bodenbrett 100 mm, Pfosten und Kastenseiten eine Wange von 110 mm Breite; das eine Loch misst 150 mm."),
        ("Against 1:200: every filling is one field, logs and drilled block share the mustard one with a single hole; shoe and post are one tapering stub, the pads take the mustard of the shoes; the reed turns cream so that it parts from its neighbour. The torn felt stays as one mustard strip at the front of the right roof plane.", "Gegenüber 1:200: jede Füllung ist ein Feld, Stämme und gebohrter Block teilen sich das senfgelbe mit einem einzigen Loch; Schuh und Pfosten sind ein verjüngter Stummel, die Fundamentplatten übernehmen das Senfgelb der Schuhe; das Schilf wird cremefarben, damit es sich vom Nachbarn löst. Die abgerissene Pappe bleibt als ein senfgelber Streifen vorn auf der rechten Dachfläche."),
        ("The guard with its mesh, shelves, brick slots, stem ends, cones, ridge strip, moss, stains.", "Das Schutzgitter mit Netz, Fachböden, Ziegelschlitze, Halmenden, Zapfen, Firststreifen, Moos, Flecken.")),
        decisions(
        ("The pictogram in the round: closed blocks behind a flat face, open between the legs.", "Das Piktogramm als Körper: geschlossene Blöcke hinter einer flachen Front, offen zwischen den Beinen."),
        ("Fillings 100 mm deep, the reed 90 mm, on a rear block 100 mm deep.", "Füllungen 100 mm tief, das Schilf 90 mm, vor einem 100 mm tiefen hinteren Block."),
        ("The cabinet is no longer hollow; its smallest gap would print below 0.1 mm.", "Der Kasten ist nicht mehr hohl; sein kleinster Spalt würde unter 0,1 mm drucken."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt.")))


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
