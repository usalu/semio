"""🍂️ Retro: used three-bay timber compost bins with removable front boards, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-compost-bins.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-23"

SLUG, FOLDER = "used-compost-bins", "🪑️objects/used-compost-bins"
OLD, ROT, NEW, ZINC, GREEN, HOT, MATURE = "larch-weathered", "larch-rotten", "larch-new", "galv-rusted", "green-waste", "compost-hot", "compost-mature"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
ROWS = [-1.935, -.645, .645, 1.935]
BAYS = [-1.29, 0, 1.29]
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used compost bins: a comb of slats and boards alternating mustard and burnt orange between teal posts with chamfered heads in mustard sleeves, brown-black rotten feet with a stepped fringe, one cream fresh slat and one cream fresh board, and three heaps, one teal and two burnt orange.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Kompostanlage gezeichnet: ein Kamm aus Latten und Brettern im Wechsel von Senfgelb und Gebranntorange zwischen petrolfarbenen Pfosten mit gefasten Köpfen in senfgelben Hülsen, braunschwarze verrottete Füsse mit gestuftem Saum, eine cremefarbene neue Latte und ein cremefarbenes neues Brett und drei Haufen, einer petrol und zwei gebranntorange."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (10 - near, 10 + ahead, 10 + up)


def box(f, id, bone, x, y, z, ink, material, role="body"):
    """📦️ A slat, board or block in world rest metres."""
    (x0, x1), (y0, y1), (z0, z1) = x, y, z
    f.slab(id, bone, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], z0, z1, ink, material, order(z0, x1, y1), role=role)


def heap(f, id, bone, sections, z, ink, material, fine=1):
    """⛰️ A heap through level sections (height, centre ahead, half depth, half width, squareness) about the lateral position z."""
    reach = max(s[3] for s in sections)
    f.stack(id, bone, sections, ink, material, order(z - reach + .012, max(s[1] + s[2] for s in sections), sections[-1][0]), zc=z, fine=fine)


def s50():
    f = Fig(SLUG, FOLDER, 50)
    for n, z in enumerate(ROWS, 1):
        for row, x in [("r", -.645), ("f", .645)]:
            bone = f"post-{row}{n}"
            f.stack(bone, bone, [(0, x, .045, .045, 14), (.15, x, .045, .045, 14), (1.02, x, .038, .038, 14), (1.1, x, .024, .024, 14)], TE, OLD, order(z - .045, x + .045, 1.1), zc=z)
            f.stack(f"sleeve-{row}{n}", bone, [(0, x, .055, .055, 14), (.11, x, .052, .052, 14), (.15, x, .047, .047, 14)], MU, ZINC, order(z - .055, x + .055, .15), zc=z)
        for side, sign in [("r", -1), ("l", 1)]:
            if (n, side) in ((1, "r"), (4, "l")):
                continue
            z0 = z + sign * .06 - .015
            box(f, f"batten-f{n}-{side}-rear", f"post-f{n}", (.602, .632), (0, 1), (z0, z0 + .03), BB, OLD)
            box(f, f"batten-f{n}-{side}-front", f"post-f{n}", (.658, .688), (0, 1), (z0, z0 + .03), BB, OLD)
    for id, n, y0, y1, w in [("rust-streak-f1", 1, .02, .11, .012), ("rust-streak-f3", 3, .0, .13, .016), ("rust-streak-f4", 4, .04, .12, .01)]:
        box(f, id, f"post-f{n}", (.694, .704), (y0, y1), (ROWS[n - 1] - .02 - w, ROWS[n - 1] - .02 + w), OR, ZINC)
    for id, n, y0, y1, dz in [("drying-check-f2", 2, .52, .9, .012), ("drying-check-f3", 3, .3, .74, -.01), ("drying-check-f4", 4, .6, .95, .004)]:
        box(f, id, f"post-f{n}", (.676, .688), (y0, y1), (ROWS[n - 1] + dz - .005, ROWS[n - 1] + dz + .005), BB, OLD)
    fringes = {1: [(0, .06), (.14, .04), (.33, .078), (.52, .045), (.74, .085), (.95, .05), (1.17, .07), (1.38, .04)], 2: [(0, .04), (.2, .07), (.45, .05), (.7, .08), (.98, .045), (1.292, .065)],
               3: [(0, .07), (.25, .045), (.5, .075), (.8, .04), (1.05, .08), (1.292, .05)], 4: [(0, .045), (.18, .075), (.4, .04), (.66, .07), (.9, .05), (1.12, .085), (1.38, .06)]}
    faces = {1: (-2.004, -1.98), 2: (-.714, -.69), 3: (.69, .714), 4: (1.98, 2.004)}
    for n in range(1, 5):
        z0, z1 = faces[n]
        x1 = .69 if n in (1, 4) else .602
        f.slab(f"wall-{n}-slat-1", f"wall-{n}", [(-.69 + a, b) for a, b in fringes[n]] + [(x1, .145), (-.69, .145)], z0, z1, BB, ROT, order(z0, x1, .145))
        for i, y in enumerate([.265, .43, .595, .76, .925], 2):
            if n == 1 and i == 4:
                f.slab("wall-1-stump-rear", "wall-1", [(-.69, .535), (-.56, .535), (-.585, .57), (-.548, .6), (-.59, .63), (-.566, .655), (-.69, .655)], z0, z1, OR, OLD, order(z0, -.548, .655))
                f.slab("wall-1-stump-front", "wall-1", [(.69, .535), (.69, .655), (.6, .655), (.622, .62), (.588, .59), (.615, .56), (.596, .535)], z0, z1, OR, OLD, order(z0, .69, .655))
            elif n == 1 and i == 5:
                box(f, "wall-1-slat-5", "wall-1", (-.69, x1), (y - .06, y + .06), (z0, z1), CR, NEW, role="detail")
            else:
                box(f, f"wall-{n}-slat-{i}", f"wall-{n}", (-.69, x1), (y - .06, y + .06), (z0, z1), OR if i % 2 else MU, OLD)
    for i, (z0, z1, y0) in enumerate([(-2.004, -1.1, .04), (-1.1, -.2, .068), (-.2, .9, .045), (.9, 2.004, .078)], 1):
        box(f, f"rear-slat-1-{i}", "wall-rear", (-.714, -.69), (y0, .145), (z0, z1), BB, ROT)
    for i, y in enumerate([.265, .43, .595, .76, .925], 2):
        box(f, f"rear-slat-{i}", "wall-rear", (-.714, -.69), (y - .06, y + .06), (-2.004, 2.004), MU if i % 2 else OR, OLD)
    for bay, c, count in [(1, -1.29, 6), (2, 0, 2), (3, 1.29, 3)]:
        for tag, z0, z1, y0 in [("right", c - .595, c - .2, 0), ("centre", c - .2, c + .15, .03), ("left", c + .15, c + .595, .012)]:
            box(f, f"board-{bay}a-{tag}", f"boards-{bay}", (.633, .657), (y0, .16), (z0, z1), BB, ROT)
        for i, tag in list(enumerate("abcdef"))[1:count]:
            if (bay, tag) == (1, "d"):
                box(f, "board-1d", "boards-1", (.633, .657), (.48, .64), (c - .595, c + .595), CR, NEW, role="detail")
            else:
                box(f, f"board-{bay}{tag}", f"boards-{bay}", (.633, .657), (.16 * i, .16 * i + .16), (c - .595, c + .595), MU if (i + bay // 3) % 2 else OR, OLD)
    for i, tag in enumerate("cdef", 2):
        box(f, f"board-2{tag}", f"board-2{tag}", (.633, .657), (.16 * i, .16 * i + .16), (-.595, .595), MU if i % 2 else OR, OLD)
    for id, bone, a, b in [("chalk-mark-1", "boards-1", (.661, .665, -1.5), (.661, .775, -1.478)), ("chalk-mark-2", "boards-1", (.661, .665, -1.43), (.661, .775, -1.408)), ("chalk-mark-3", "boards-3", (.661, .345, 1.08), (.661, .455, 1.2))]:
        f.path(id, bone, [(*a, .006), (*b, .006)], CR, OLD, order(min(a[2], b[2]) - .006, .667, max(a[1], b[1])), role="detail", slender=True)
    heap(f, "heap-1", "heap-1", [(0, -.0285, .66, .632, 12), (.7, -.0285, .66, .632, 12), (.85, -.03, .62, .6, 6), (.98, -.03, .48, .46, 3), (1.06, -.03, .3, .28, 2), (1.1, -.03, .08, .08, 2)], -1.347, "teal", GREEN, fine=2)
    f.orb("heap-1-clippings", "heap-1", (-.38, .95, -1.7), (.2, .13, .18), MU, GREEN, order(-1.88, -.18, 1.08))
    f.orb("heap-1-leaves", "heap-1", (.32, .94, -1.02), (.18, .12, .2), MU, GREEN, order(-1.22, .5, 1.06))
    for id, a, b in [("heap-1-twig-1", (-.3, 1.0, -1.52), (.02, 1.08, -1.36)), ("heap-1-twig-2", (.1, 1.03, -1.6), (.34, .97, -1.3)), ("heap-1-twig-3", (-.2, 1.05, -1.2), (-.02, 1.09, -1.02))]:
        f.path(id, "heap-1", [(*a, .009), (*b, .006)], BB, GREEN, order(min(a[2], b[2]) - .009, max(a[0], b[0]), max(a[1], b[1]) + .009), slender=True)
    heap(f, "heap-2", "heap-2", [(0, -.0285, .66, .69, 12), (.7, -.0285, .66, .69, 12), (.82, -.03, .6, .62, 5), (.9, -.03, .45, .47, 3), (.94, -.03, .2, .2, 2)], 0, OR, HOT, fine=2)
    for id, a, b in [("heap-2-fork-mark-1", (-.16, .925, -.2), (.04, .94, -.16)), ("heap-2-fork-mark-2", (-.14, .93, -.11), (.06, .945, -.07)), ("heap-2-fork-mark-3", (-.12, .93, -.02), (.08, .945, .02))]:
        f.path(id, "heap-2", [(*a, .014), (*b, .01)], BB, HOT, order(min(a[2], b[2]) - .014, max(a[0], b[0]), max(a[1], b[1]) + .014), slender=True)
    f.slab("heap-3", "heap-3", [(-.69, 0), (.633, 0), (.633, .27), (.3, .33), (.02, .36), (0, .55), (-.45, .61), (-.69, .62)], .714, 1.98, OR, MATURE, order(.714, .633, .62))
    box(f, "heap-3-spade-cut", "heap-3", (-.004, .022), (.34, .552), (.716, 1.978), BB, MATURE)
    box(f, "stack-board-1", "stack", (.78, .94), (0, .024), (.695, 1.885), BB, ROT)
    box(f, "stack-board-2", "stack", (.8, .96), (.024, .048), (.725, 1.915), MU, OLD)
    box(f, "stack-board-3", "stack", (.765, .925), (.048, .072), (.675, 1.865), OR, OLD)
    drawn = decisions(
        ("A comb of three bays: slats and loose front boards alternating mustard and burnt orange between eight teal posts with chamfered heads in mustard sleeves, the feet brown-black with a stepped rotten fringe, one cream fresh slat over the gap of the broken one and one cream fresh board; a halftone teal heap of green waste bulging over the top, a burnt-orange hot heap and a burnt-orange wedge of mature compost with a dark spade cut.", "Ein Kamm aus drei Kammern: Latten und lose Frontbretter im Wechsel von Senfgelb und Gebranntorange zwischen acht petrolfarbenen Pfosten mit gefasten Köpfen in senfgelben Hülsen, die Füsse braunschwarz mit gestuftem Fäulnissaum, eine cremefarbene neue Latte über der Lücke der gebrochenen und ein cremefarbenes neues Brett; ein gerasterter petrolfarbener Grüngut-Haufen, der über den Rand quillt, ein gebranntoranger heisser Haufen und ein gebranntoranger Keil reifen Komposts mit dunklem Spatenstich."),
        ("Envelope 1.67 x 4.01 x 1.10 m. Posts taper from 90 mm to 76 mm under a head chamfered to 48 mm, thinned inwards; sleeves are 110 mm instead of 96 mm at the ground; the stumps of the broken slat are 130 and 100 mm long; rust streaks, drying checks and chalk marks are 10 to 32 mm wide.", "Hüllmass 1,67 x 4,01 x 1,10 m. Die Pfosten verjüngen sich von 90 mm auf 76 mm unter einem auf 48 mm gefasten Kopf, nach innen; die Hülsen sind am Boden 110 mm statt 96 mm breit; die Stümpfe der gebrochenen Latte sind 130 und 100 mm lang; Rostfahnen, Trockenrisse und Kreidestriche sind 10 bis 32 mm breit."),
        ("The rotten fringe is a zigzag of 40 mm on the foot slats of the four walls and a step of up to 38 mm on the rear foot slat and the three bottom boards, each cut in three or four pieces; the heaps are one bulged body each; twigs are three dark sticks, fork marks three dark grooves, the spade cut a step of 190 mm in the wedge with a brown-black face; chalk marks are three cream strokes.", "Der Fäulnissaum ist ein Zickzack von 40 mm an den Fusslatten der vier Wände und eine Stufe bis 38 mm an der hinteren Fusslatte und den drei Bodenbrettern, jeweils in drei oder vier Stücke geschnitten; die Haufen sind je ein gewölbter Körper; Zweige sind drei dunkle Stäbe, Gabelspuren drei dunkle Rillen, der Spatenstich eine Stufe von 190 mm im Keil mit braunschwarzer Fläche; Kreidezeichen sind drei cremefarbene Striche."),
        ("Screw heads, grain, the plume of steam, crumbs and leaves as texture, the sloped cut of the post tops.", "Schraubenköpfe, Maserung, die Dampffahne, Krümel und Blätter als Textur, der Schrägschnitt der Pfostenköpfe."))
    modelled = decisions(
        ("The same cut-out in the round: 107 unlit solids, every slat and board its own plate, the four removable boards of bay 2 on their own bones.", "Derselbe Scherenschnitt als Körper: 107 unbeleuchtete Volumen, jede Latte und jedes Brett eine eigene Platte, die vier herausnehmbaren Bretter der Kammer 2 an ihren eigenen Knochen."),
        ("Posts, sleeves and heaps are boxy lofts through hand-set level sections; slats, boards and battens are extruded outlines of 24 and 30 mm.", "Pfosten, Hülsen und Haufen sind kantige Lofts durch von Hand gesetzte Höhenschnitte; Latten, Bretter und Leisten sind extrudierte Umrisse von 24 und 30 mm."),
        ("Lumps are ellipsoids half sunk into the green heap; twigs, fork marks and chalk marks are tapered bars of 12 to 28 mm; streaks and checks are plates of 10 to 12 mm.", "Klumpen sind halb in den Grüngut-Haufen eingelassene Ellipsoide; Zweige, Gabelspuren und Kreidestriche sind verjüngte Stäbe von 12 bis 28 mm; Fahnen und Risse sind Platten von 10 bis 12 mm."),
        ("The halftone of the green heap is a print effect and has no solid; the steam has none.", "Der Raster des Grüngut-Haufens ist ein Druckeffekt ohne Volumen; der Dampf hat keines."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100)
    for n, z in enumerate(ROWS, 1):
        for row, x in [("r", -.645), ("f", .645)]:
            bone = f"post-{row}{n}"
            f.stack(bone, bone, [(0, x, .045, .045, 14), (1.0, x, .038, .038, 14), (1.1, x, .025, .025, 14)], TE, OLD, order(z - .045, x + .045, 1.1), zc=z)
            f.stack(f"sleeve-{row}{n}", bone, [(0, x, .055, .055, 14), (.15, x, .05, .05, 14)], MU, ZINC, order(z - .055, x + .055, .15), zc=z)
        for side, sign in [("r", -1), ("l", 1)]:
            if (n, side) not in ((1, "r"), (4, "l")):
                z0 = z + sign * .06 - .015
                box(f, f"channel-f{n}-{side}", f"post-f{n}", (.602, .688), (0, 1), (z0, z0 + .03), BB, OLD)
    faces = {1: (-2.004, -1.974), 2: (-.714, -.684), 3: (.684, .714), 4: (1.974, 2.004)}
    for n in range(1, 5):
        z0, z1 = faces[n]
        x1 = .69 if n in (1, 4) else .602
        box(f, f"wall-{n}-slat-1", f"wall-{n}", (-.69, x1), (.04, .165), (z0, z1), BB, ROT)
        for i, y in enumerate([.245, .45, .655, .86], 2):
            if n == 1 and i == 3:
                f.slab("wall-1-stump", "wall-1", [(-.69, .45), (-.55, .45), (-.59, .51), (-.54, .575), (-.69, .575)], z0, z1, OR, OLD, order(z0, -.54, .575))
            elif n == 1 and i == 4:
                box(f, "wall-1-slat-4", "wall-1", (-.69, x1), (y, y + .125), (z0, z1), CR, NEW, role="detail")
            else:
                box(f, f"wall-{n}-slat-{i}", f"wall-{n}", (-.69, x1), (y, y + .125), (z0, z1), OR if i % 2 else MU, OLD)
    box(f, "rear-slat-1", "wall-rear", (-.714, -.684), (.04, .165), (-2.004, 2.004), BB, ROT)
    for i, y in enumerate([.245, .45, .655, .86], 2):
        box(f, f"rear-slat-{i}", "wall-rear", (-.714, -.684), (y, y + .125), (-2.004, 2.004), MU if i % 2 else OR, OLD)
    for bay, c in [(1, -1.29), (2, 0), (3, 1.29)]:
        box(f, f"board-{bay}a", f"boards-{bay}", (.627, .657) if bay == 2 else (.63, .66), (.03, .16), (c - .595, c + .595), BB, ROT)
    box(f, "panel-1-lower", "boards-1", (.63, .66), (.16, .48), (-1.885, -.695), MU, OLD)
    box(f, "board-1d", "boards-1", (.63, .66), (.48, .64), (-1.885, -.695), CR, NEW, role="detail")
    box(f, "panel-1-upper", "boards-1", (.63, .66), (.64, .96), (-1.885, -.695), OR, OLD)
    box(f, "board-2b", "boards-2", (.627, .657), (.16, .32), (-.595, .595), MU, OLD)
    for i, tag in enumerate("cdef", 2):
        box(f, f"board-2{tag}", f"board-2{tag}", (.627, .657), (.16 * i, .16 * i + .16), (-.595, .595), MU if i % 2 else OR, OLD)
    box(f, "panel-3", "boards-3", (.63, .66), (.16, .48), (.695, 1.885), MU, OLD)
    f.path("chalk-mark", "boards-1", [(.662, .68, -1.5, .015), (.662, .9, -1.44, .015)], CR, OLD, order(-1.515, .677, .915), role="detail", slender=True)
    heap(f, "heap-1", "heap-1", [(0, -.0285, .66, .632, 12), (.75, -.0285, .66, .632, 12), (.92, -.03, .56, .54, 4), (1.05, -.03, .34, .32, 2), (1.1, -.03, .1, .1, 2)], -1.347, "teal", GREEN)
    f.orb("heap-1-leaves", "heap-1", (.3, .95, -1.04), (.2, .13, .22), MU, GREEN, order(-1.26, .5, 1.08))
    heap(f, "heap-2", "heap-2", [(0, -.0285, .66, .69, 12), (.72, -.0285, .66, .69, 12), (.86, -.03, .52, .55, 4), (.94, -.03, .22, .22, 2)], 0, OR, HOT)
    f.slab("heap-3", "heap-3", [(-.69, 0), (.633, 0), (.633, .27), (.02, .36), (0, .55), (-.69, .62)], .714, 1.98, OR, MATURE, order(.714, .633, .62))
    box(f, "heap-3-spade-cut", "heap-3", (-.01, .03), (.34, .555), (.716, 1.978), BB, MATURE)
    box(f, "stack", "stack", (.77, .95), (0, .072), (.695, 1.885), MU, OLD)
    drawn = decisions(
        ("Poster cut: five broad slats per wall alternating mustard and burnt orange over a brown-black foot, teal posts in mustard sleeves, the fronts as bands with the cream fresh board, the halftone teal heap with one mustard lump, the orange heap and the orange wedge with its dark cut.", "Plakatschnitt: fünf breite Latten je Wand im Wechsel von Senfgelb und Gebranntorange über einem braunschwarzen Fuss, petrolfarbene Pfosten in senfgelben Hülsen, die Fronten als Bänder mit dem cremefarbenen neuen Brett, der gerasterte petrolfarbene Haufen mit einem senfgelben Klumpen, der orange Haufen und der orange Keil mit dunklem Stich."),
        ("Envelope 1.67 x 4.01 x 1.10 m. Walls are typified to five slats of 125 mm with gaps of 80 mm, 30 mm thick instead of 24 mm; each board channel is one dark block of 86 x 30 mm; front boards are 30 mm thick; the rotten bottom boards end 30 mm above the ground; the chalk mark is one stroke of 30 mm.", "Hüllmass 1,67 x 4,01 x 1,10 m. Die Wände sind auf fünf Latten von 125 mm mit 80 mm Lücken typisiert, 30 mm statt 24 mm stark; jede Brettnut ist ein dunkler Block von 86 x 30 mm; die Frontbretter sind 30 mm stark; die verrotteten Bodenbretter enden 30 mm über dem Boden; das Kreidezeichen ist ein Strich von 30 mm."),
        ("Against 1:50: six slats become five and the broken one is the third with one stump of 150 mm instead of two; the two battens of a channel are one block; fixed boards of one bay are merged into bands of two, the fresh board and the rotten bottom boards stay apart, the stepped fringe is a raised edge; lumps counted down from two to one, chalk marks from three to one; the stack is one mustard block of 72 mm.", "Gegenüber 1:50: aus sechs Latten werden fünf, die gebrochene ist die dritte mit einem Stumpf von 150 mm statt zweien; die zwei Leisten einer Nut sind ein Block; die festen Bretter einer Kammer sind zu Bändern aus zweien verschmolzen, das neue Brett und die verrotteten Bodenbretter bleiben getrennt, der gestufte Saum ist eine angehobene Kante; Klumpen von zwei auf einen reduziert, Kreidezeichen von drei auf eines; der Stapel ist ein senfgelber Block von 72 mm."),
        ("Twigs, fork marks, rust streaks, drying checks, the zigzag of the foot slats.", "Zweige, Gabelspuren, Rostfahnen, Trockenrisse, der Zickzack der Fusslatten."))
    modelled = decisions(
        ("The poster cut in the round: 66 unlit solids, the four removable boards still on their own bones.", "Der Plakatschnitt als Körper: 66 unbeleuchtete Volumen, die vier herausnehmbaren Bretter weiterhin an ihren eigenen Knochen."),
        ("Lofted posts, sleeves and heaps, extruded slats, bands and blocks of 30 mm.", "Geloftete Pfosten, Hülsen und Haufen, extrudierte Latten, Bänder und Blöcke von 30 mm."),
        ("The lump is an ellipsoid half sunk into the heap, the chalk mark a bar of 30 mm.", "Der Klumpen ist ein halb in den Haufen eingelassenes Ellipsoid, das Kreidezeichen ein Stab von 30 mm."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200)
    for n, z in enumerate(ROWS, 1):
        for row, x in [("r", -.645), ("f", .645)]:
            bone = f"post-{row}{n}"
            f.stack(bone, bone, [(0, x, .045, .045, 14), (1.1, x, .036, .036, 14)], TE, OLD, order(z - .045, x + .045, 1.1), zc=z)
            f.stack(f"sleeve-{row}{n}", bone, [(0, x, .055, .055, 14), (.15, x, .05, .05, 14)], MU, ZINC, order(z - .055, x + .055, .15), zc=z)
    faces = {1: (-2.004, -1.968), 2: (-.714, -.678), 3: (.678, .714), 4: (1.968, 2.004)}
    for n in range(1, 5):
        z0, z1 = faces[n]
        x1 = .69 if n in (1, 4) else .602
        box(f, f"wall-{n}-slat-1", f"wall-{n}", (-.69, x1), (.04, .19), (z0, z1), BB, ROT)
        for i, y in enumerate([.305, .57, .835], 2):
            if n == 1 and i == 4:
                box(f, "wall-1-slat-4", "wall-1", (-.69, x1), (y, y + .15), (z0, z1), CR, NEW, role="detail")
            elif not (n == 1 and i == 3):
                box(f, f"wall-{n}-slat-{i}", f"wall-{n}", (-.69, x1), (y, y + .15), (z0, z1), OR if i % 2 else MU, OLD)
    box(f, "rear-slat-1", "wall-rear", (-.714, -.678), (.04, .19), (-2.004, 2.004), BB, ROT)
    for i, y in enumerate([.305, .57, .835], 2):
        box(f, f"rear-slat-{i}", "wall-rear", (-.714, -.678), (y, y + .15), (-2.004, 2.004), MU if i % 2 else OR, OLD)
    for bay, c, top in [(1, -1.29, .96), (2, 0, .32), (3, 1.29, .48)]:
        face = (.621, .657) if bay == 2 else (.627, .663)
        box(f, f"board-{bay}a", f"boards-{bay}", face, (0, .16), (c - .6, c + .6), BB, ROT)
        box(f, f"panel-{bay}", f"boards-{bay}", face, (.16, top), (c - .6, c + .6), OR if bay == 1 else MU, OLD)
    for i, tag in enumerate("cdef", 2):
        box(f, f"board-2{tag}", f"board-2{tag}", (.621, .657), (.16 * i, .16 * i + .16), (-.6, .6), MU if i % 2 else OR, OLD)
    heap(f, "heap-1", "heap-1", [(0, -.0285, .66, .632, 12), (.8, -.0285, .66, .632, 12), (.98, -.03, .46, .44, 3), (1.1, -.03, .12, .12, 2)], -1.347, "teal", GREEN)
    heap(f, "heap-2", "heap-2", [(0, -.034, .655, .69, 12), (.76, -.034, .655, .69, 12), (.94, -.03, .3, .3, 3)], 0, OR, HOT)
    f.slab("heap-3", "heap-3", [(-.69, 0), (.633, 0), (.633, .27), (0, .38), (0, .55), (-.69, .62)], .714, 1.98, OR, MATURE, order(.714, .633, .62))
    box(f, "stack", "stack", (.77, .95), (0, .072), (.69, 1.89), MU, OLD)
    drawn = decisions(
        ("Stencil: four slats per wall in mustard and burnt orange over a dark foot, teal posts in mustard foot blocks, three fronts of different height as panels over dark bottom boards, the halftone teal heap, the orange heap and the orange wedge; the cream fresh slat stays above the gap in the right wall.", "Schablone: vier Latten je Wand in Senfgelb und Gebranntorange über einem dunklen Fuss, petrolfarbene Pfosten in senfgelben Fussblöcken, drei Fronten verschiedener Höhe als Tafeln über dunklen Bodenbrettern, der gerasterte petrolfarbene Haufen, der orange Haufen und der orange Keil; die cremefarbene neue Latte bleibt über der Lücke in der rechten Wand."),
        ("Envelope 1.67 x 4.01 x 1.10 m. Walls are typified to four slats of 150 mm with gaps of 115 mm, 36 mm thick instead of 24 mm; fronts are 36 mm panels reaching the post axes; posts taper from 90 to 72 mm; sleeves are foot blocks of 110 mm.", "Hüllmass 1,67 x 4,01 x 1,10 m. Die Wände sind auf vier Latten von 150 mm mit 115 mm Lücken typisiert, 36 mm statt 24 mm stark; die Fronten sind 36-mm-Tafeln bis zu den Pfostenachsen; die Pfosten verjüngen sich von 90 auf 72 mm; die Hülsen sind Fussblöcke von 110 mm."),
        ("Against 1:100: five slats become four and the broken one is a plain gap without stump; the channel blocks are dropped; each front is one panel over its dark bottom board, the cream fresh board is given up (the fresh slat carries the patch); the heaps lose the lump and the dark face of the spade cut, its step stays.", "Gegenüber 1:100: aus fünf Latten werden vier, die gebrochene ist eine blosse Lücke ohne Stumpf; die Nutblöcke entfallen; jede Front ist eine Tafel über ihrem dunklen Bodenbrett, das cremefarbene neue Brett wird aufgegeben (die neue Latte trägt den Flicken); die Haufen verlieren den Klumpen und die dunkle Fläche des Spatenstichs, dessen Stufe bleibt."),
        ("Chalk mark, lump, channel battens, the chamfer of the post heads.", "Kreidezeichen, Klumpen, Nutleisten, die Fase der Pfostenköpfe."))
    modelled = decisions(
        ("The stencil in the round: 49 unlit solids.", "Die Schablone als Körper: 49 unbeleuchtete Volumen."),
        ("Lofted posts, foot blocks and heaps, extruded slats and panels of 36 mm.", "Geloftete Pfosten, Fussblöcke und Haufen, extrudierte Latten und Tafeln von 36 mm."),
        ("The four removable boards are plates of 36 mm in the plane of the panel below them.", "Die vier herausnehmbaren Bretter sind 36-mm-Platten in der Ebene der Tafel unter ihnen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    for n, z in enumerate(ROWS, 1):
        for row, x in [("r", -.645), ("f", .645)]:
            bone = f"post-{row}{n}"
            f.stack(bone, bone, [(0, x, .05, .05, 14), (1.1, x, .04, .04, 14)], TE, OLD, order(z - .05, x + .05, 1.1), zc=z)
    for n, (z0, z1) in enumerate([(-2.004, -1.924), (-.685, -.605), (.605, .685), (1.924, 2.004)], 1):
        box(f, f"wall-{n}", f"wall-{n}", (-.6, .6), (0, 1), (z0, z1), MU, OLD)
    box(f, "rear", "wall-rear", (-.714, -.634), (0, 1), (-2.004, 2.004), MU, OLD)
    for bay, c, top in [(1, -1.29, .96), (2, 0, .32), (3, 1.29, .48)]:
        box(f, f"panel-{bay}", f"boards-{bay}", (.577, .657) if bay == 2 else (.605, .685), (0, top), (c - .6, c + .6), MU, OLD)
    for i, tag in enumerate("cdef", 2):
        box(f, f"board-2{tag}", f"board-2{tag}", (.577, .657), (.16 * i, .16 * i + .16), (-.6, .6), MU, OLD)
    heap(f, "heap-1", "heap-1", [(0, 0, .6, .6, 10), (.85, 0, .6, .6, 10), (1.1, 0, .3, .3, 3)], -1.29, TE, GREEN)
    heap(f, "heap-2", "heap-2", [(0, -.0115, .5885, .6, 10), (.75, -.0115, .5885, .6, 10), (.9, -.0115, .4, .4, 4)], 0, OR, HOT)
    f.slab("heap-3", "heap-3", [(-.6, 0), (.6, 0), (.6, .25), (-.6, .45)], .69, 1.89, OR, MATURE, order(.69, .6, .45))
    box(f, "stack", "stack", (.77, .95), (0, .08), (.69, 1.89), MU, OLD)
    drawn = decisions(
        ("Pictogram: a mustard comb of closed walls and three fronts of different height between eight teal posts, a teal heap with a peak, an orange heap and a low orange wedge.", "Piktogramm: ein senfgelber Kamm aus geschlossenen Wänden und drei Fronten verschiedener Höhe zwischen acht petrolfarbenen Pfosten, ein petrolfarbener Haufen mit Spitze, ein oranger Haufen und ein niedriger oranger Keil."),
        ("Envelope 1.66 x 4.01 x 1.10 m. Widened as the realistic 1:500 states: walls, rear and fronts are closed slabs of 80 mm instead of 24 mm slats, posts 100 mm tapering to 80 mm, the removable boards 80 mm thick, the stack a bar of 80 mm.", "Hüllmass 1,66 x 4,01 x 1,10 m. Verbreitert wie im realistischen 1:500: Wände, Rückwand und Fronten sind geschlossene Scheiben von 80 mm statt 24-mm-Latten, die Pfosten 100 mm, auf 80 mm verjüngt, die herausnehmbaren Bretter 80 mm stark, der Stapel ein Balken von 80 mm."),
        ("Against 1:200: the slats of a wall are one closed slab and the gap of the broken slat is closed; rotten feet, the fresh slat and the sleeves are merged into walls and posts; all timber is mustard, the heaps are teal, orange and orange, so three inks remain and the halftone becomes solid.", "Gegenüber 1:200: die Latten einer Wand sind eine geschlossene Scheibe, die Lücke der gebrochenen Latte ist geschlossen; verrottete Füsse, die neue Latte und die Hülsen sind in Wänden und Pfosten aufgegangen; alles Holz ist senfgelb, die Haufen sind petrol, orange und orange, es bleiben drei Farben und der Raster wird zum Vollton."),
        ("Air gaps, the alternation of the boards, brown-black and cream altogether.", "Luftspalte, der Wechsel der Bretter, Braunschwarz und Creme insgesamt."))
    modelled = decisions(
        ("The pictogram in the round: 24 unlit solids; the four removable boards remain because the rig moves each of them.", "Das Piktogramm als Körper: 24 unbeleuchtete Volumen; die vier herausnehmbaren Bretter bleiben, weil das Rig jedes einzeln bewegt."),
        ("Slabs of 80 mm, lofted posts and heaps.", "Scheiben von 80 mm, geloftete Pfosten und Haufen."),
        ("The wedge of mature compost is a plain ramp from 450 to 250 mm.", "Der Keil reifen Komposts ist eine einfache Rampe von 450 auf 250 mm."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
