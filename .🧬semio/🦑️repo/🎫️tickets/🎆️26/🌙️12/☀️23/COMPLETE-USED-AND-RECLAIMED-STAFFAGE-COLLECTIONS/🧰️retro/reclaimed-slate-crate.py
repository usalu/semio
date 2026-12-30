"""🪨️ Retro: reclaimed roof slates on edge in a slatted crate on a EUR pallet, fifteen of them nailed again as a double-lap patch on five sarking boards, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/reclaimed-slate-crate.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, arc, decisions, pts, r4, r5
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "reclaimed-slate-crate", "🧱️components/reclaimed-slate-crate"
CLEAN, WORN, PALLET, CRATE, LATH, SARK = "slate-clean", "slate-weathered", "pallet-timber", "crate-timber", "lath-timber", "sarking-timber"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the reclaimed slate crate: teal slates with brown-black lapped heads and mustard lichen, packed in a crate of mustard and burnt-orange slats between tapered brown-black cleats on a burnt-orange pallet, and laid again as teal tiles with dark joints on alternating orange and mustard boards.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der Kiste mit gebrauchtem Dachschiefer gezeichnet: petrolfarbene Schiefer mit braunschwarzen überdeckten Köpfen und senfgelben Flechten, gepackt in einer Kiste aus senfgelben und orangefarbenen Latten zwischen konischen braunschwarzen Leisten auf einer orangefarbenen Palette und wieder verlegt als petrolfarbene Platten mit dunklen Fugen auf abwechselnd orangefarbenen und senfgelben Brettern."}


def side(f, id, bone, outline, z0, z1, ink, material, **kw):
    """🧱️ A part with a side-elevation outline (ahead, up) between two lateral positions, painted by its nearest faces."""
    f.slab(id, bone, outline, z0, z1, ink, material, (2 - z0, max(x for x, _ in outline), max(y for _, y in outline)), **kw)


def box(f, id, bone, x, y, z, ink, material, **kw):
    """📦️ A squared timber or pack by its ranges ahead, up and across."""
    side(f, id, bone, [(x[0], y[0]), (x[1], y[0]), (x[1], y[1]), (x[0], y[1])], z[0], z[1], ink, material, **kw)


def face(f, id, bone, outline, x0, x1, ink, material):
    """🪟️ A part with a front outline (left, up) between two positions ahead, on an upright bone."""
    o = f.rest[bone]["o"]
    local = [(y - o[1], z - o[2]) for z, y in outline]
    f.shape(kit.VIEWS, {**f.base(id, bone, ink, (2 - min(z for z, _ in outline), x1, max(y for _, y in outline))), "kind": "poly", "points": pts(local, r4), "closed": True, "solid": {"kind": "extruded", "sweep": "u", "z0": r5(x0 - o[0]), "z1": r5(x1 - o[0])}})
    f.solid(id, "extrude", bone, ink, material, "body", {"profile": pts(local), "plane": "yz", "from": r5(x0 - o[0]), "to": r5(x1 - o[0])})


def plank(a, b, y0, y1, c):
    """🪚️ The outline of a slat from a to b with cut corners of c."""
    return [(a + c, y0), (b - c, y0), (b, y0 + c), (b, y1 - c), (b - c, y1), (a + c, y1), (a, y1 - c), (a, y0 + c)]


def layer(f, id, bone, outline, w0, w1, ink, material, lift, views=kit.VIEWS, d3=True):
    """🪨️ A sheet of a patch slate: outline (down the slate, across it) between two depths under its back face; `lift` orders the sheets of one slate."""
    x, y, z = f.rest[bone]["o"]
    f.slab(id, bone, outline, z - w1, z - w0, ink, material, (2 - z + w1, x + .3 + lift, y + .2 + lift), world=False, views=views, d3=d3)


def under(f, id, bone, outline, cuts, w0, w1, ink, material):
    """🪜️ The full slate, in front drawn as the pieces that lie under one course each, so the courses above cover it."""
    layer(f, id, bone, outline, w0, w1, ink, material, 0, views=("elevation", "plan"))
    for name, piece in cuts:
        layer(f, f"{id}-{name}", bone, piece, w0, w1, ink, material, 0, views=("front",), d3=False)


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    for i, (a, b) in enumerate([(0, .1), (.3275, .4725), (.7, .8)]):
        box(f, f"bottom-board-{i}", "pallet", (a, b), (0, .022), (-.6, .6), OR, PALLET)
        for j, (c, d) in enumerate([(-.6, -.455), (-.0725, .0725), (.455, .6)]):
            foot = [(a + (.012 if i else 0), .022), (b - (.012 if i < 2 else 0), .022), (b, .1), (a, .1)]
            side(f, f"block-{i}{j}", "pallet", foot, c, d, BB, PALLET)
    for j, (c, d) in enumerate([(-.6, -.455), (-.0725, .0725), (.455, .6)]):
        box(f, f"cross-board-{j}", "pallet", (0, .8), (.1, .122), (c, d), MU, PALLET)
    for i, (a, b) in enumerate([(0, .145), (.186, .286), (.3275, .4725), (.514, .614), (.655, .8)]):
        box(f, f"deck-board-{i}", "pallet", (a, b), (.122, .144), (-.6, .6), OR, PALLET)
    for i, scuff in enumerate([[(-.34, .127), (-.21, .131), (-.23, .14), (-.33, .137)], [(.19, .13), (.33, .126), (.31, .138), (.22, .14)]]):
        face(f, f"fork-scuff-{i}", "pallet", scuff, .788, .802, CR, PALLET)

    for wall, x0, x1 in (("rear", .03, .055), ("front", .745, .77)):
        face(f, f"cleat-{wall}-right", "crate", [(-.57, .144), (-.5, .144), (-.514, .589), (-.57, .589)], x0, x1, BB, CRATE)
        face(f, f"cleat-{wall}-centre", "crate", [(-.036, .144), (.036, .144), (.027, .589), (-.027, .589)], x0, x1, BB, CRATE)
        face(f, f"cleat-{wall}-left", "crate", [(.5, .144), (.57, .144), (.57, .589), (.514, .589)], x0, x1, BB, CRATE)
    for wall, z0, z1 in (("right", -.57, -.545), ("left", .545, .57)):
        side(f, f"cleat-{wall}-rear", "crate", [(.055, .144), (.125, .144), (.111, .589), (.055, .589)], z0, z1, BB, CRATE)
        side(f, f"cleat-{wall}-front", "crate", [(.675, .144), (.745, .144), (.745, .589), (.689, .589)], z0, z1, BB, CRATE)
    for wall, x0, x1 in (("rear", .055, .075), ("front", .725, .745)):
        face(f, f"slat-{wall}-low", "crate", plank(-.525, .525, .144, .239, .006), x0, x1, MU, CRATE)
        face(f, f"slat-{wall}-high", "crate", plank(-.525, .525, .494, .589, .006), x0, x1, MU, CRATE)
    face(f, "slat-rear-middle", "crate", plank(-.525, .525, .337, .432, .006), .055, .075, OR, CRATE)
    face(f, "slat-front-middle", "crate", [(-.525, .343), (-.519, .337), (.525, .337), (.525, .374), (.44, .377), (.33, .387), (.45, .4), (.525, .403), (.525, .432), (-.519, .432), (-.525, .426)], .725, .745, OR, CRATE)
    face(f, "split-raw-wood", "crate", [(.33, .387), (.45, .4), (.5, .402), (.5, .415), (.43, .411)], .738, .748, CR, CRATE)
    for wall, z0, z1 in (("right", -.545, -.525), ("left", .525, .545)):
        side(f, f"slat-{wall}-low", "crate", plank(.055, .745, .144, .239, .006), z0, z1, MU, CRATE)
        side(f, f"slat-{wall}-middle", "crate", plank(.055, .745, .337, .432, .006), z0, z1, OR, CRATE)
        side(f, f"slat-{wall}-high", "crate", plank(.055, .745, .494, .589, .006), z0, z1, MU, CRATE)

    for i, x in enumerate([.128, .283, .472, .627]):
        box(f, f"tier-lath-{i}", "laths", (x, x + .045), (.344, .359), (-.518, .518), MU, LATH)

    packs = {
        "row-t2-a": (.078, .359, [(-.5195, -.3695), (-.3515, -.2705), (-.2525, -.166), (-.148, -.067), (-.049, .0375), (.0555, .1365), (.1545, .5195)], [-.44, -.3522, -.2532, -.1487, -.0497, .0548, .1538, .245, .335, .43]),
        "row-t2-b": (.422, .359, [(-.5195, -.3695), (-.3515, -.2705), (-.2525, -.166), (-.148, -.067), (-.049, .0375), (.0555, .1365), (.1545, .5195)], [-.448, -.3522, -.2532, -.1487, -.0497, .0548, .1538, .238, .342, .422]),
        "row-t1-a": (.078, .144, [(-.5195, -.3695), (-.3515, -.166), (-.148, .0375), (.0555, .5195)], [-.445, -.3522, -.255, -.1487, -.05, .0548, .15, .25, .352, .438]),
        "row-t1-b": (.422, .144, [(-.5195, .5195)], [-.45, -.362, -.258, -.166, -.07, .045, .142, .24, .345, .43]),
    }
    for bone, (x, y, blocks, combs) in packs.items():
        for i, (a, b) in enumerate(blocks):
            box(f, f"{bone}-pack-{i}", bone, (x + .002, x + .298), (y, y + .195), (a, b), TE, CLEAN)
        for i, z in enumerate(combs):
            top = [(x + .3, y), (x + .3, y + .176), (x + .274, y + .2)] if i % 3 == 1 else [(x + .3, y), (x + .3, y + .2)]
            side(f, f"{bone}-dark-slate-{i}", bone, [(x, y), *top, (x, y + .2)], z, z + .011, BB, CLEAN)
        for name, a, b in (("right", -.5225, -.51), ("left", .51, .5225)):
            side(f, f"{bone}-lap-{name}", bone, [(x + .184, y), (x + .202, y), (x + .197, y + .1), (x + .2, y + .197), (x + .186, y + .197), (x + .181, y + .1)], a, b, BB, CLEAN)
            if bone in ("row-t1-a", "row-t1-b"):
                side(f, f"{bone}-nail-hole-{name}", bone, arc(x + .09, y + .172, .009, .009, n=10), a, b, CR, CLEAN)

    for i, ink in enumerate([OR, MU, OR, MU, OR]):
        x, y = [(.378, .144), (.378, .284), (.378, .424), (.4, .144), (.4, .284)][i]
        box(f, f"board-{i}", f"board-{i}", (x, x + .022), (y, y + .14), (-.52, .52), ink, SARK)
    box(f, "fillet", "fillet", (.4, .412), (.424, .469), (-.52, .52), MU, SARK)

    square = [(0, 0), (.3, 0), (.3, .2), (0, .2)]
    shoulder = [(.016, 0), (.278, 0), (.3, .019), (.3, .2), (0, .2), (0, .02)]
    corner = [(0, 0), (.3, 0), (.3, .178), (.272, .2), (0, .2)]
    tile = {"square": [(.207, .008), (.291, .008), (.291, .192), (.207, .192)], "shoulder": [(.207, .008), (.274, .008), (.291, .023), (.291, .192), (.207, .192)], "corner": [(.207, .008), (.291, .008), (.291, .174), (.268, .192), (.207, .192)]}
    pebble = [(-.017, -.004), (-.006, -.014), (.009, -.012), (.017, -.001), (.011, .012), (-.005, .015), (-.016, .009)]
    bean = [(-.02, .002), (-.012, -.011), (.004, -.007), (.018, -.013), (.022, .001), (.01, .011), (-.01, .012)]
    lichen = {(0, 0): [(.25, .058, pebble), (.262, .148, bean)], (0, 1): [(.24, .13, bean)], (0, 2): [(.266, .05, bean), (.236, .152, pebble)],
              (1, 0): [(.244, .104, bean)], (1, 1): [(.258, .046, pebble)], (1, 2): [(.262, .13, pebble)],
              (2, 0): [(.262, .15, pebble)], (2, 1): [(.238, .068, pebble), (.264, .158, bean)], (2, 2): [(.25, .1, bean)],
              (3, 0): [(.262, .06, bean)], (3, 1): [], (3, 2): [(.24, .056, pebble), (.258, .146, bean)],
              (4, 0): [(.254, .12, pebble)], (4, 1): [(.24, .07, bean)], (4, 2): [(.258, .144, bean)]}
    for (c, j), spots in lichen.items():
        b, kind = f"slate-c{c}-{j}", ("shoulder" if c % 2 == 0 else "corner") if j == 1 else "square"
        whole = {"square": square, "shoulder": shoulder, "corner": corner}[kind]
        head = [(.016, 0), (.1, 0), (.1, .2), (0, .2), (0, .02)] if kind == "shoulder" else [(0, 0), (.1, 0), (.1, .2), (0, .2)]
        tail = {"square": [(.2, 0), (.3, 0), (.3, .2), (.2, .2)], "shoulder": [(.2, 0), (.278, 0), (.3, .019), (.3, .2), (.2, .2)], "corner": [(.2, 0), (.3, 0), (.3, .178), (.272, .2), (.2, .2)]}[kind]
        under(f, f"{b}-slate", b, whole, [("head", head), ("lap", [(.1, 0), (.2, 0), (.2, .2), (.1, .2)]), ("edge", tail)], 0, .008, BB, CLEAN)
        layer(f, f"{b}-tail", b, tile[kind], .007, .012, TE, WORN, .001)
        for n, (u, v, lobe) in enumerate(spots):
            layer(f, f"{b}-lichen-{n}", b, [(u + a, v + d) for a, d in lobe], .011, .0135, MU, WORN, .002)
        if c == 4:
            for n, v in enumerate([.028, .172]):
                layer(f, f"{b}-nail-hole-{n}", b, arc(.09, v, .009, .009, n=10), .007, .012, CR, WORN, .001)

    drawn = decisions(
        ("A crate of mustard and orange slats between tapering black cleats, its gaps filled with teal slates combed by dark ones; reinstalled, teal tiles with black joints in broken bond float at 30 degrees on orange and mustard boards beside it.", "Eine Kiste aus senfgelben und orangefarbenen Latten zwischen konischen schwarzen Leisten, in ihren Lücken petrolfarbener Schiefer mit dunklen Kämmen; wieder verlegt schweben petrolfarbene Platten mit schwarzen Fugen im Verband unter 30 Grad auf orangefarbenen und senfgelben Brettern daneben."),
        ("Envelope 0.8 x 0.589 x 1.2 m. Cleats taper from 70 to 56 mm (centre 72 to 54 mm), blocks lose 12 mm per free side towards the ground; patch slates are 12 mm thick (true 5 mm), grown upwards only, so every course still tops the one below; the black rim of a tail is 8 mm at the sides and 9 mm at the lower edge; lichen lobes are 28 to 42 mm (true about 20 mm), nail holes 18 mm (true 4 mm), chips about a third larger than true.", "Hüllmass 0,8 x 0,589 x 1,2 m. Die Leisten verjüngen sich von 70 auf 56 mm (Mitte 72 auf 54 mm), die Klötze verlieren zum Boden hin 12 mm je freie Seite; die Schiefer der Deckfläche sind 12 mm dick (wahr 5 mm), nur nach oben verdickt, damit jede Reihe über der unteren liegt; der schwarze Rand eines Fusses misst seitlich 8 mm und an der Unterkante 9 mm; Flechten sind 28 bis 42 mm gross (wahr rund 20 mm), Nagellöcher 18 mm (wahr 4 mm), Abplatzungen rund ein Drittel grösser als wahr."),
        ("Each row is teal packs with an 11 mm dark slate about every 100 mm instead of 190 slates; the upper rows and the lower rear row are parted at the slots of the patch slates, which stay empty when these leave; a dark slate of the row itself stands beside every slot, so the comb stays. The old lap line is a colour change: black head, teal tail on the patch slates, and a black line 16 mm wide across the outermost slate of every row, on the lower rows with one cream nail hole. One slat of the front wall is split with a cream lip; two cream fork scuffs mark the deck edge.", "Jede Reihe besteht aus petrolfarbenen Paketen mit einem dunklen Schiefer von 11 mm etwa alle 100 mm statt aus 190 Schiefern; die oberen Reihen und die untere hintere Reihe sind an den Fächern der Schiefer der Deckfläche geteilt, die leer bleiben, wenn diese gehen; neben jedem Fach steht ein dunkler Schiefer der Reihe selbst, der Kamm bleibt also stehen. Die alte Überdeckungslinie ist ein Farbwechsel: schwarzer Kopf und petrolfarbener Fuss an den Schiefern der Deckfläche, dazu eine 16 mm breite schwarze Linie quer über den äussersten Schiefer jeder Reihe, an den unteren Reihen mit einem cremefarbenen Nagelloch. Eine Latte der Vorderwand ist gespalten und hat eine cremefarbene Lippe; zwei cremefarbene Schrammen der Gabelzinken zeichnen die Deckkante."),
        ("Single slate edges, spalled rims of the nail holes, nails of the slats, growth rings and grain.", "Einzelne Schieferkanten, ausgebrochene Ränder der Nagellöcher, Nägel der Latten, Jahrringe und Maserung."))
    modelled = decisions(
        (f"The same cut-out in the round: {len(f.body)} unlit solids, the crate open at the top and between its slats.", f"Derselbe Scherenschnitt als Körper: {len(f.body)} unbeleuchtete Volumen, die Kiste oben und zwischen den Latten offen."),
        ("Extruded plates throughout; dark slates stand 5 mm above and 2 mm before the teal packs, so the comb is real relief.", "Durchgehend extrudierte Platten; dunkle Schiefer stehen 5 mm über und 2 mm vor den petrolfarbenen Paketen, der Kamm ist also echtes Relief."),
        ("Every patch slate is a black sheet of 8 mm with a teal tail of 4 mm and lichen of 1.5 mm on its own bone.", "Jeder Schiefer der Deckfläche ist eine schwarze Platte von 8 mm mit petrolfarbenem Fuss von 4 mm und Flechten von 1,5 mm am eigenen Knochen."),
        ("Nails, grain and the slates inside the packs have no solid.", "Nägel, Maserung und die Schiefer im Inneren der Pakete haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    for i, (a, b) in enumerate([(0, .1), (.3275, .4725), (.7, .8)]):
        box(f, f"bottom-board-{i}", "pallet", (a, b), (0, .025), (-.6, .6), OR, PALLET)
        for j, (c, d) in enumerate([(-.6, -.455), (-.0725, .0725), (.455, .6)]):
            box(f, f"block-{i}{j}", "pallet", (a, b), (.025, .1), (c, d), BB, PALLET)
    for j, (c, d) in enumerate([(-.6, -.455), (-.0725, .0725), (.455, .6)]):
        box(f, f"cross-board-{j}", "pallet", (0, .8), (.1, .12), (c, d), MU, PALLET)
    box(f, "deck", "pallet", (0, .8), (.12, .144), (-.6, .6), OR, PALLET)

    for wall, x0, x1 in (("rear", .03, .055), ("front", .745, .77)):
        face(f, f"cleat-{wall}-right", "crate", [(-.57, .144), (-.495, .144), (-.515, .589), (-.57, .589)], x0, x1, BB, CRATE)
        face(f, f"cleat-{wall}-centre", "crate", [(-.04, .144), (.04, .144), (.027, .589), (-.027, .589)], x0, x1, BB, CRATE)
        face(f, f"cleat-{wall}-left", "crate", [(.495, .144), (.57, .144), (.57, .589), (.515, .589)], x0, x1, BB, CRATE)
        for name, y0, y1, ink in (("low", .144, .239, MU), ("middle", .337, .432, OR), ("high", .494, .589, MU)):
            box(f, f"slat-{wall}-{name}", "crate", (x1, x1 + .02) if wall == "rear" else (x0 - .02, x0), (y0, y1), (-.525, .525), ink, CRATE)
    for wall, z0, z1, a, b in (("right", -.57, -.545, -.545, -.525), ("left", .545, .57, .525, .545)):
        side(f, f"cleat-{wall}-rear", "crate", [(.055, .144), (.13, .144), (.11, .589), (.055, .589)], z0, z1, BB, CRATE)
        side(f, f"cleat-{wall}-front", "crate", [(.67, .144), (.745, .144), (.745, .589), (.69, .589)], z0, z1, BB, CRATE)
        for name, y0, y1, ink in (("low", .144, .239, MU), ("middle", .337, .432, OR), ("high", .494, .589, MU)):
            box(f, f"slat-{wall}-{name}", "crate", (.055, .745), (y0, y1), (a, b), ink, CRATE)

    for bone, x, y0, y1, combs in (("row-t2-a", .078, .344, .553, [-.462, -.373, -.274, -.1695, -.0705, .034, .133, .243, .348, .44]), ("row-t2-b", .422, .344, .553, [-.455, -.373, -.274, -.1695, -.0705, .034, .133, .236, .33, .437]), ("row-t1-a", .078, .144, .344, [-.373, -.25, -.1695, -.05, .034, .2, .4]), ("row-t1-b", .422, .144, .344, [-.42, -.22, -.12, .1, .2, .42])):
        box(f, f"{bone}-pack", bone, (x + .003, x + .297), (y0, y1), (-.518, .518), TE, CLEAN)
        for i, z in enumerate(combs):
            box(f, f"{bone}-dark-slate-{i}", bone, (x, x + .3025), (y0, y1 + .0095 if y1 > .5 else y1), (z, z + .021), BB, CLEAN)
        for name, a, b in (("right", -.5225, -.5), ("left", .5, .5225)):
            box(f, f"{bone}-lap-{name}", bone, (x + .176, x + .2), (y0, y1 - .004), (a, b), BB, CLEAN)

    for i, ink in enumerate([OR, MU, OR, MU, OR]):
        x, y = [(.378, .144), (.378, .284), (.378, .424), (.4, .144), (.4, .284)][i]
        box(f, f"board-{i}", f"board-{i}", (x, x + .022), (y, y + .14), (-.52, .52), ink, SARK)
    box(f, "fillet", "fillet", (.4, .412), (.424, .469), (-.52, .52), MU, SARK)

    lobe = [(-.024, -.004), (-.006, -.02), (.018, -.015), (.024, .006), (.006, .02), (-.017, .016)]
    lichen = {(0, 0): (.248, .06), (0, 2): (.25, .14), (1, 0): (.248, .12), (1, 2): (.25, .07), (2, 1): (.248, .13), (3, 0): (.25, .06), (3, 2): (.248, .13), (4, 1): (.25, .08)}
    for c in range(5):
        for j in range(3):
            b = f"slate-c{c}-{j}"
            chipped = j == 1 and c in (1, 2)
            tail = [(.2, 0), (.3, 0), (.3, .165), (.26, .2), (.2, .2)] if chipped else [(.2, 0), (.3, 0), (.3, .2), (.2, .2)]
            under(f, f"{b}-slate", b, [(0, 0), *tail[1:-1], (0, .2)], [("head", [(0, 0), (.1, 0), (.1, .2), (0, .2)]), ("lap", [(.1, 0), (.2, 0), (.2, .2), (.1, .2)]), ("edge", tail)], 0, .013, BB, CLEAN)
            layer(f, f"{b}-tail", b, [(.21, .012), (.286, .012), (.286, .157), (.252, .188), (.21, .188)] if chipped else [(.21, .012), (.286, .012), (.286, .188), (.21, .188)], .012, .018, TE, WORN, .001)
            if (c, j) in lichen:
                u, v = lichen[c, j]
                layer(f, f"{b}-lichen", b, [(u + p, v + q) for p, q in lobe], .017, .0195, MU, WORN, .002)

    drawn = decisions(
        ("Poster cut: striped crate with black cleats and teal slates combed by broad dark ones; the patch is a bond of teal tiles with black joints and eight mustard lichen spots.", "Plakatschnitt: gestreifte Kiste mit schwarzen Leisten und petrolfarbenem Schiefer mit breiten dunklen Kämmen; die Deckfläche ist ein Verband petrolfarbener Platten mit schwarzen Fugen und acht senfgelben Flechten."),
        ("Envelope 0.8 x 0.589 x 1.2 m. Cleats taper from 75 to 55 mm, the centre ones from 80 to 54 mm (true 70 mm); dark slates in the rows are 21 mm; patch slates are 18 mm thick (true 5 mm), grown upwards; the black rim is 12 mm at the sides and 14 mm at the lower edge; the lap line on the row ends is 24 mm; lichen is 48 x 40 mm; the chip of two slates is 40 x 35 mm (true 20 x 14 mm); boards stay 22 mm, the fillet 12 mm.", "Hüllmass 0,8 x 0,589 x 1,2 m. Die Leisten verjüngen sich von 75 auf 55 mm, die mittleren von 80 auf 54 mm (wahr 70 mm); dunkle Schiefer in den Reihen sind 21 mm breit; die Schiefer der Deckfläche sind 18 mm dick (wahr 5 mm), nach oben verdickt; der schwarze Rand misst seitlich 12 mm und an der Unterkante 14 mm; die Überdeckungslinie an den Reihenenden 24 mm; Flechten sind 48 x 40 mm gross; die Abplatzung an zwei Schiefern misst 40 x 35 mm (wahr 20 x 14 mm); die Bretter bleiben 22 mm, der Aufschiebling 12 mm."),
        ("Against 1:50: one pack per row without open slots, the deck as one plate, straight blocks, slats without cut corners, dark slates counted down from 40 to 33; where a patch slate is stored, the dark slate of the row takes it in and stays when it leaves, lichen from 18 lobes to 8, chips from five slates to two; the upper packs take in the lath layer.", "Gegenüber 1:50: ein Paket je Reihe ohne offene Fächer, die Deckfläche der Palette als eine Platte, gerade Klötze, Latten ohne geschnittene Ecken, dunkle Schiefer von 40 auf 33 verringert, wobei der dunkle Schiefer der Reihe den dort gelagerten Schiefer der Deckfläche aufnimmt und stehen bleibt, wenn dieser geht, Flechten von 18 auf 8, Abplatzungen von fünf Schiefern auf zwei verringert; die oberen Pakete nehmen die Lattenlage auf."),
        ("Tier laths, nail holes, the split slat and the fork scuffs.", "Lagenlatten, Nagellöcher, die gespaltene Latte und die Schrammen der Gabel."))
    modelled = decisions(
        (f"The poster cut in the round: {len(f.body)} unlit solids.", f"Der Plakatschnitt als Körper: {len(f.body)} unbeleuchtete Volumen."),
        ("Extruded plates; the crate stays open between its slats, dark slates stand 9.5 mm above the upper packs.", "Extrudierte Platten; die Kiste bleibt zwischen ihren Latten offen, dunkle Schiefer stehen 9,5 mm über den oberen Paketen."),
        ("Every patch slate is a black sheet of 13 mm with a teal tail of 5 mm on its own bone; stored it stands inside a dark slate of its row.", "Jeder Schiefer der Deckfläche ist eine schwarze Platte von 13 mm mit petrolfarbenem Fuss von 5 mm am eigenen Knochen; gelagert steht er in einem dunklen Schiefer seiner Reihe."),
        ("Laths, holes, split and scuffs have no solid.", "Latten der Lagen, Löcher, Spalt und Schrammen haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    box(f, "deck", "pallet", (0, .8), (.1, .144), (-.6, .6), OR, PALLET)
    for i, (a, b) in enumerate([(0, .1), (.3275, .4725), (.7, .8)]):
        for j, (c, d) in enumerate([(-.6, -.455), (-.0725, .0725), (.455, .6)]):
            box(f, f"foot-{i}{j}", "pallet", (a, b), (0, .1), (c, d), BB, PALLET)
    for i, (a, b) in enumerate([(.03, .1), (.7, .77)]):
        box(f, f"post-{i}-right", "crate", (a, b), (.144, .589), (-.57, -.5), BB, CRATE)
        box(f, f"post-{i}-left", "crate", (a, b), (.144, .589), (.5, .57), BB, CRATE)
    box(f, "post-rear", "crate", (.03, .07), (.144, .589), (-.04, .04), BB, CRATE)
    box(f, "post-front", "crate", (.73, .77), (.144, .589), (-.04, .04), BB, CRATE)
    for name, y0, y1, ink in (("low", .144, .239, MU), ("middle", .337, .432, OR), ("high", .494, .584, MU)):
        box(f, f"rail-rear-{name}", "crate", (.036, .074), (y0, y1), (-.5, .5), ink, CRATE)
        box(f, f"rail-front-{name}", "crate", (.726, .764), (y0, y1), (-.5, .5), ink, CRATE)
        box(f, f"rail-right-{name}", "crate", (.1, .7), (y0, y1), (-.564, -.526), ink, CRATE)
        box(f, f"rail-left-{name}", "crate", (.1, .7), (y0, y1), (.526, .564), ink, CRATE)
    box(f, "row-t1-a-pack", "row-t1-a", (.081, .378), (.144, .344), (-.5225, .5225), TE, CLEAN)
    box(f, "row-t2-a-pack", "row-t2-a", (.081, .378), (.344, .551), (-.5225, .5225), TE, CLEAN)
    box(f, "row-t1-b-pack", "row-t1-b", (.436, .719), (.144, .344), (-.5225, .5225), TE, CLEAN)
    box(f, "row-t2-b-pack", "row-t2-b", (.436, .719), (.344, .551), (-.5225, .5225), TE, CLEAN)
    for bone, a, b, y0, y1, combs in (("row-t2-a", .078, .3805, .344, .563, [-.465, -.3795, -.2805, -.176, -.077, .0275, .1265, .237, .34, .438]), ("row-t2-b", .4335, .7235, .344, .563, [-.462, -.3795, -.2805, -.176, -.077, .0275, .1265, .23, .332, .435]), ("row-t1-a", .078, .3805, .144, .344, [-.3795, -.176, .0275, .27]), ("row-t1-b", .4335, .7235, .144, .344, [-.33, -.14, .11, .3])):
        for i, z in enumerate(combs):
            box(f, f"{bone}-dark-slate-{i}", bone, (a, b), (y0, y1), (z, z + .028), BB, CLEAN)
    box(f, "board-0", "board-0", (.378, .414), (.144, .284), (-.52, .52), OR, SARK)
    box(f, "board-1", "board-1", (.378, .414), (.284, .424), (-.52, .52), MU, SARK)
    box(f, "board-2", "board-2", (.378, .414), (.424, .564), (-.52, .52), OR, SARK)
    box(f, "board-3", "board-3", (.4, .436), (.144, .284), (-.516, .516), MU, SARK)
    box(f, "board-4", "board-4", (.4, .436), (.284, .424), (-.516, .516), OR, SARK)
    for c in range(5):
        for j in range(3):
            b = f"slate-c{c}-{j}"
            chipped = j == 1 and c in (1, 2)
            tail = [(.2, 0), (.3, 0), (.3, .144), (.244, .2), (.2, .2)] if chipped else [(.2, 0), (.3, 0), (.3, .2), (.2, .2)]
            under(f, f"{b}-slate", b, [(0, 0), *tail[1:-1], (0, .2)], [("head", [(0, 0), (.1, 0), (.1, .2), (0, .2)]), ("lap", [(.1, 0), (.2, 0), (.2, .2), (.1, .2)]), ("edge", tail)], 0, .018, BB, CLEAN)
            layer(f, f"{b}-tail", b, [(.212, .02), (.28, .02), (.28, .134), (.234, .18), (.212, .18)] if chipped else [(.212, .02), (.28, .02), (.28, .18), (.212, .18)], .016, .026, TE, WORN, .001)
    drawn = decisions(
        ("Stencil: three coloured rails between black posts with teal slates behind, combed by dark ones; the patch is a bond of fifteen plain teal tiles in a black field.", "Schablone: drei farbige Riegel zwischen schwarzen Pfosten, dahinter petrolfarbener Schiefer mit dunklen Schiefern als Kamm; die Deckfläche ist ein Verband aus fünfzehn schlichten petrolfarbenen Platten in einem schwarzen Feld."),
        ("Envelope 0.8 x 0.589 x 1.2 m. Rails are 38 mm thick (true 20 mm), centre posts 80 x 40 mm, boards 36 mm (true 22 mm), grown to their lower face; patch slates are 26 mm thick (true 5 mm), grown upwards; the black joints between two tiles are 44 mm (true 3.5 mm) and 32 mm between two courses; the chip of two slates is 56 x 56 mm (true 20 x 14 mm).", "Hüllmass 0,8 x 0,589 x 1,2 m. Die Riegel sind 38 mm dick (wahr 20 mm), die mittleren Pfosten 80 x 40 mm, die Bretter 36 mm (wahr 22 mm), zur Unterseite verdickt; die Schiefer der Deckfläche sind 26 mm dick (wahr 5 mm), nach oben verdickt; die schwarzen Fugen zwischen zwei Platten messen 44 mm (wahr 3,5 mm), zwischen zwei Reihen 32 mm; die Abplatzung an zwei Schiefern misst 56 x 56 mm (wahr 20 x 14 mm)."),
        ("Against 1:100: cleats meeting at a corner are one post without taper; the pallet is a plate on nine feet; 28 dark slates of 28 mm comb the rows, ten in each upper and four in each lower one; they belong to the rows, take in the stored patch slates and stay when these leave.", "Gegenüber 1:100: die Leisten einer Ecke sind ein Pfosten ohne Verjüngung; die Palette ist eine Platte auf neun Füssen; 28 dunkle Schiefer von 28 mm bilden den Kamm, zehn in jeder oberen und vier in jeder unteren Reihe; sie gehören zu den Reihen, nehmen die gelagerten Schiefer der Deckfläche auf und bleiben stehen, wenn diese gehen."),
        ("Lichen, lap line on the row ends, tilting fillet, bottom and cross boards.", "Flechten, Überdeckungslinie an den Reihenenden, Aufschiebling, Boden- und Querbretter."))
    modelled = decisions(
        (f"The stencil in the round: {len(f.body)} unlit solids in burnt orange, mustard, teal and brown-black.", f"Die Schablone als Körper: {len(f.body)} unbeleuchtete Volumen in Orange, Senfgelb, Petrol und Braunschwarz."),
        ("Six posts, twelve rails, a plate on nine feet, four packs with 28 dark slates, five boards and fifteen slates of a black sheet and a teal tail each.", "Sechs Pfosten, zwölf Riegel, eine Platte auf neun Füssen, vier Pakete mit 28 dunklen Schiefern, fünf Bretter und fünfzehn Schiefer aus je einer schwarzen Platte und einem petrolfarbenen Fuss."),
        ("Both gaps of every wall stay open; every slate and board keeps its own bone.", "Beide Lücken jeder Wand bleiben offen; jeder Schiefer und jedes Brett behält seinen eigenen Knochen."),
        ("Lichen, lap line and fillet have no solid.", "Flechten, Überdeckungslinie und Aufschiebling haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    box(f, "pallet-slab", "pallet", (0, .8), (0, .144), (-.6, .6), BB, PALLET)
    box(f, "wall-rear", "crate", (.036, .12), (.144, .589), (-.564, .564), MU, CRATE)
    box(f, "wall-front", "crate", (.68, .764), (.144, .589), (-.564, .564), MU, CRATE)
    box(f, "wall-right", "crate", (.12, .68), (.144, .589), (-.564, -.48), MU, CRATE)
    box(f, "wall-left", "crate", (.12, .68), (.144, .589), (.48, .564), MU, CRATE)
    box(f, "gap-rear", "crate", (.03, .11), (.31, .43), (-.46, .46), TE, CRATE)
    box(f, "gap-front", "crate", (.69, .77), (.31, .43), (-.46, .46), TE, CRATE)
    box(f, "gap-right", "crate", (.14, .66), (.31, .43), (-.57, -.49), TE, CRATE)
    box(f, "gap-left", "crate", (.14, .66), (.31, .43), (.49, .57), TE, CRATE)
    box(f, "rows-rear", "row-t2-a", (.12, .37), (.144, .559), (-.48, .48), TE, CLEAN)
    box(f, "rows-front", "row-t2-b", (.43, .68), (.144, .559), (-.48, .48), TE, CLEAN)
    for i, ink in enumerate([TE, BB, TE, BB, TE]):
        x, y = [(.37, .144), (.37, .284), (.37, .424), (.392, .144), (.392, .284)][i]
        box(f, f"board-{i}", f"board-{i}", (x, x + .06), (y, y + .14), (-.52, .52), MU, SARK)
        box(f, f"cover-{i}", f"board-{i}", (x - .06, x), (y, y + .14), (-.353, .353), ink, WORN)
    drawn = decisions(
        ("Pictogram: a mustard box with a teal slot on a black slab, teal slates with a mustard spine in plan; the patch is a field of teal and black stripes on mustard boards.", "Piktogramm: eine senfgelbe Kiste mit petrolfarbenem Schlitz auf einer schwarzen Platte, in der Aufsicht petrolfarbener Schiefer mit senfgelbem Rücken; die Deckfläche ist ein Feld aus petrolfarbenen und schwarzen Streifen auf senfgelben Brettern."),
        ("Envelope 0.8 x 0.589 x 1.2 m. Walls are 84 mm thick (true 45 mm); the two gaps of 98 and 62 mm are one slot of 120 mm; boards are 60 mm thick (true 22 mm) and the slate cover on them 60 mm (true about 20 mm), 706 mm wide, together 0.24 mm on paper.", "Hüllmass 0,8 x 0,589 x 1,2 m. Die Wände sind 84 mm dick (wahr 45 mm); die zwei Lücken von 98 und 62 mm sind ein Schlitz von 120 mm; die Bretter sind 60 mm dick (wahr 22 mm) und die Schieferlage darauf 60 mm (wahr rund 20 mm) bei 706 mm Breite, zusammen 0,24 mm auf dem Papier."),
        ("Against 1:200: closed walls with a painted slot, both tiers of a row are one block, the fifteen slates are one cover strip per board, the pallet is one slab; the covers alternate teal and black, so the courses still read.", "Gegenüber 1:200: geschlossene Wände mit gemaltem Schlitz, beide Lagen einer Reihe sind ein Block, die fünfzehn Schiefer sind ein Deckstreifen je Brett, die Palette ist eine Platte; die Deckstreifen wechseln zwischen Petrol und Schwarz, damit die Reihen lesbar bleiben."),
        ("Posts, single slates, joints, fork openings of the pallet.", "Pfosten, einzelne Schiefer, Fugen, Gabelöffnungen der Palette."))
    modelled = decisions(
        (f"The pictogram in the round: {len(f.body)} unlit solids in mustard, teal and brown-black.", f"Das Piktogramm als Körper: {len(f.body)} unbeleuchtete Volumen in Senfgelb, Petrol und Braunschwarz."),
        ("Four walls around two blocks, a slab, four slot plates, five boards with their covers.", "Vier Wände um zwei Blöcke, eine Platte, vier Schlitzplatten, fünf Bretter mit ihren Deckstreifen."),
        ("The crate stays open at the top, 30 mm deep; every board carries its cover to the roof. Stored, the covers stand inside the row blocks.", "Die Kiste bleibt oben 30 mm tief offen; jedes Brett trägt seinen Deckstreifen aufs Dach. Gelagert stehen die Deckstreifen in den Reihenblöcken."),
        ("The gaps between the slats are no openings.", "Die Lücken zwischen den Latten sind keine Öffnungen."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
