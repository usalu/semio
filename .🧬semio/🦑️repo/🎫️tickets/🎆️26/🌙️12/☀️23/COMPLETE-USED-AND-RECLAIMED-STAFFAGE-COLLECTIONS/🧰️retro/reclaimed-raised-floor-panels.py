"""🟫️ Retro: reclaimed raised floor panels stacked on a pallet beside a crate of pedestals, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/reclaimed-raised-floor-panels.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, arc, blob
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-23"

SLUG, FOLDER = "reclaimed-raised-floor-panels", "🧱️components/reclaimed-raised-floor-panels"
TRAY, CARPET, TIMBER, STEEL, STRAP = "tray-steel", "carpet-worn", "pallet-timber", "pedestal-steel", "pet-strap"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
ROW_X = [(0, .145), (.5275, .6725), (1.055, 1.2)]
ROW_Z = [(-.4, -.3), (-.0725, .0725), (.3, .4)]
DECK_Z = [(-.4, -.255), (-.21375, -.11375), (-.0725, .0725), (.11375, .21375), (.255, .4)]
PED_X, PED_Z = [.825, .95, 1.075], [-.21, -.07, .07, .21]
FIELD_X = [.052, .05, .054, .048, .053, .05]
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the reclaimed raised floor panels: a striped pile of teal steel trays under carpet tiles alternating burnt orange and mustard, brown-black straps and battens, a pallet of mustard and orange boards, and an orange and mustard crate from which twelve teal pedestals lift their mustard heads.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Doppelbodenplatten gezeichnet: ein gestreifter Stapel petrolfarbener Stahlwannen unter Teppichfliesen im Wechsel von Gebranntorange und Senfgelb, braunschwarze Bänder und Kanthölzer, eine Palette aus senfgelben und orangen Brettern und eine orange-senfgelbe Kiste, aus der zwölf petrolfarbene Stützen ihre senfgelben Köpfe heben."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (10 - near, 10 + ahead, 10 + up)


def box(f, id, bone, x, y, z, ink, material, role="body", cut=0.0):
    """📦️ A board or block in world rest metres, its upper outer corners cut by `cut`."""
    (x0, x1), (y0, y1), (z0, z1) = x, y, z
    outline = [(x0, y0), (x1, y0), (x1, y1 - cut), (x1 - cut, y1), (x0 + cut, y1), (x0, y1 - cut)] if cut else [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    f.slab(id, bone, outline, z0, z1, ink, material, order(z0, x1, y1), role=role)


def tile(f, id, k, outline, v0, v1, ink, material, role="body"):
    """🧩️ A plan outline (ahead, left) of field panel k in its own frame, pushed up from v0 to v1."""
    o = f.rest[f"panel-{k}"]["o"]
    f.board(id, f"panel-{k}", outline, v0, v1, ink, material, order(min(p[1] for p in outline), o[0] + max(p[0] for p in outline), o[1] + v1), role=role)


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    for tag, (z0, z1) in zip(("right", "centre", "left"), ROW_Z):
        f.slab(f"bottom-board-{tag}", "pallet", [(.012, 0), (1.188, 0), (1.2, .012), (1.2, .022), (0, .022), (0, .012)], z0, z1, OR, TIMBER, order(z0, 1.2, .022))
        for row, (x0, x1) in zip(("rear", "middle", "front"), ROW_X):
            box(f, f"block-{row}-{tag}", "pallet", (x0, x1), (.022, .1), (z0, z1), MU, TIMBER)
    for row, (x0, x1) in zip(("rear", "middle", "front"), ROW_X):
        box(f, f"cross-board-{row}", "pallet", (x0, x1), (.1, .122), (-.4, .4), BB, TIMBER)
    for i, (z0, z1) in enumerate(DECK_Z):
        box(f, f"deck-board-{i + 1}", "pallet", (0, 1.2), (.122, .144), (z0, z1), OR if i % 2 else MU, TIMBER)
    for i, x0 in enumerate([.05, .32, .59]):
        box(f, f"batten-{i + 1}", "pallet", (x0, x0 + .06), (.144, .184), (-.3, .3), BB, TIMBER, cut=.008)
    for i, off in enumerate([0, .008, -.006, .01, -.002, -.01, .005, .012, -.004, 0, .008, -.008, .003, -.012]):
        x0, x1, y = .05 + off, .65 + off, .184 + .044 * i
        f.slab(f"stock-{i + 1:02d}-tray", "stack", [(x0 + .004, y), (x1 - .004, y), (x1, y + .006), (x1, y + .032), (x0, y + .032), (x0, y + .006)], -.3, .3, TE, TRAY, order(-.3, x1, y + .032))
        box(f, f"stock-{i + 1:02d}-carpet", "stack", (x0, x1), (y + .032, y + .044), (-.3, .3), OR if i % 2 else MU, CARPET)
    square = [(0, -.3), (.6, -.3), (.6, .3), (0, .3)]
    carpets = {1: square, 2: [(0, -.3), (.6, -.3), (.6, .16), (.51, .3), (0, .3)], 3: square, 4: square, 5: [(0, -.3), (.6, -.3), (.6, .2), (.48, .3), (0, .3)], 6: square}
    worn = {1: [(.2, -.1), (.35, -.14), (.45, -.05), (.38, .06), (.24, .04)], 2: [(.15, 0), (.3, -.06), (.42, .02), (.36, .14), (.2, .12)], 3: [(.3, .05), (.44, .02), (.5, .12), (.4, .2), (.28, .16)],
            4: [(.12, -.2), (.26, -.22), (.32, -.12), (.22, -.04), (.1, -.1)], 5: [(.22, -.08), (.4, -.1), (.46, .02), (.34, .1), (.2, .04)], 6: [(.14, -.16), (.3, -.2), (.36, -.08), (.26, 0), (.12, -.06)]}
    for k in range(1, 7):
        x, y = FIELD_X[k - 1], .8 + .044 * (k - 1)
        f.slab(f"panel-{k}-tray", f"panel-{k}", [(.004, 0), (.596, 0), (.6, .006), (.6, .032), (0, .032), (0, .006)], -.3, .3, TE, TRAY, order(-.3, x + .6, y + .032), world=False)
        tile(f, f"panel-{k}-carpet", k, carpets[k], .032, .044, MU if k % 2 else OR, CARPET)
        tile(f, f"panel-{k}-worn", k, blob(worn[k], n=5), .034, .0455, CR, CARPET, role="detail")
    tile(f, "panel-3-grommet", 3, arc(.15, -.1, .04, .04, n=16), .02, .046, BB, TRAY)
    tile(f, "panel-6-grommet", 6, arc(.42, .12, .04, .04, n=16), .02, .046, BB, TRAY)
    for tag, x in [("rear", .215), ("front", .485)]:
        top = f"strap-{tag}-top"
        box(f, f"strap-{tag}-lower-right", "pallet", (x - .012, x + .012), (.184, .624), (-.308, -.3), BB, STRAP)
        box(f, f"strap-{tag}-lower-left", "pallet", (x - .012, x + .012), (.184, .624), (.3, .308), BB, STRAP)
        box(f, f"strap-{tag}-upper-right", top, (x - .012, x + .012), (.624, 1.064), (-.308, -.3), BB, STRAP)
        box(f, f"strap-{tag}-upper-left", top, (x - .012, x + .012), (.624, 1.064), (.3, .308), BB, STRAP)
        box(f, f"strap-{tag}-over", top, (x - .012, x + .012), (1.064, 1.07), (-.308, .308), BB, STRAP)
    box(f, "crate-bottom", "crate", (.75, 1.15), (.144, .162), (-.3, .3), BB, TIMBER)
    f.slab("crate-wall-rear", "crate", [(.75, .162), (.774, .162), (.774, .324), (.76, .324), (.75, .314)], -.3, .3, MU, TIMBER, order(-.3, .774, .324))
    f.slab("crate-wall-front", "crate", [(1.126, .162), (1.15, .162), (1.15, .314), (1.14, .324), (1.126, .324)], -.3, .3, MU, TIMBER, order(-.3, 1.15, .324))
    box(f, "crate-end-right", "crate", (.774, 1.126), (.162, .324), (-.3, -.276), OR, TIMBER)
    box(f, "crate-end-left", "crate", (.774, 1.126), (.162, .324), (.276, .3), OR, TIMBER)
    for tag, z0, z1 in [("right", -.318, -.3), ("left", .3, .318)]:
        f.slab(f"crate-cleat-{tag}", "crate", [(.85, .27), (.86, .26), (1.04, .26), (1.05, .27), (1.05, .29), (1.04, .3), (.86, .3), (.85, .29)], z0, z1, BB, TIMBER, order(z0, 1.05, .3))
    for r, x in enumerate(PED_X):
        for c, z in enumerate(PED_Z):
            n = r * 4 + c + 1
            bone = f"pedestal-{n:02d}"
            f.turned(f"{bone}-stem", bone, [(0, 0), (0, .05), (.008, .05), (.016, .02), (.11, .0125), (.11, .008), (.19, .008), (.19, 0)], TE, STEEL, order(z - .05, x + .05, .352))
            f.turned(f"{bone}-nut", bone, [(.108, .0125), (.108, .019), (.126, .019), (.126, .0125)], MU, STEEL, order(z - .019, x + .019, .288))
            f.slab(f"{bone}-head", bone, [(.19, -.045), (.2, -.045), (.2, .045), (.19, .045)], z - .045, z + .045, OR if n in (3, 8, 10) else MU, STEEL, order(z - .045, x + .045, .362), world=False)
    drawn = decisions(
        ("A striped pile: twenty teal steel trays, each under its carpet tile in burnt orange or mustard, pushed up to 12 mm out of line and bound by two brown-black straps, on dark battens on a pallet of mustard and orange boards; beside it the crate with mustard walls and orange ends and twelve teal pedestals with mustard heads, three of them rusty orange.", "Ein gestreifter Stapel: zwanzig petrolfarbene Stahlwannen, jede unter ihrer Teppichfliese in Gebranntorange oder Senfgelb, bis 12 mm gegeneinander verschoben und von zwei braunschwarzen Bändern gehalten, auf dunklen Kanthölzern auf einer Palette aus senfgelben und orangen Brettern; daneben die Kiste mit senfgelben Wänden und orangen Stirnen und zwölf petrolfarbenen Stützen mit senfgelben Köpfen, drei davon rostorange."),
        ("Envelope 1.20 x 0.80 x 1.07 m. The carpet tile is drawn 12 mm instead of 6 mm and the tray 32 mm instead of 38 mm, so a panel keeps its 44 mm; stacking offsets of the stock are up to 12 mm instead of 5 mm; straps are 24 x 8 mm instead of 16 x 0.9 mm; crate walls are 24 mm instead of 18 mm, thickened inwards; the pedestal stem flares from 25 mm to 40 mm at the base plate, which is 8 mm instead of 4 mm, and the head plate is 10 mm.", "Hüllmass 1,20 x 0,80 x 1,07 m. Die Teppichfliese ist 12 mm statt 6 mm und die Wanne 32 mm statt 38 mm stark, die Platte behält ihre 44 mm; der Stapelversatz des Lagers beträgt bis 12 mm statt 5 mm; die Bänder sind 24 x 8 mm statt 16 x 0,9 mm; die Kistenwände sind 24 mm statt 18 mm stark, nach innen verdickt; der Stützenschaft weitet sich an der Fussplatte von 25 mm auf 40 mm, die Fussplatte ist 8 mm statt 4 mm, die Kopfplatte 10 mm stark."),
        ("The cable grommet holes of panels 3 and 6 are brown-black discs of 80 mm set into the tile; the cut carpet corners of panels 2 and 5 are enlarged to 90 x 140 mm and 120 x 100 mm and show the teal tray; the worn patch of each field tile is a cream kidney; trays have folded lower edges of 6 mm, battens, cleats and crate walls cut corners.", "Die Kabelauslässe der Platten 3 und 6 sind braunschwarze, in die Fliese eingelassene Scheiben von 80 mm; die abgeschnittenen Teppichecken der Platten 2 und 5 sind auf 90 x 140 mm und 120 x 100 mm vergrössert und zeigen die petrolfarbene Wanne; die Laufspur jeder Feldfliese ist eine cremefarbene Niere; die Wannen haben 6 mm abgekantete Unterkanten, Kanthölzer, Griffleisten und Kistenwände gebrochene Ecken."),
        ("The strap runs under the stack, the board joint of the crate, the stud thread, gasket crosses, nails and brand marks, carpet stipple.", "Die Bandläufe unter dem Stapel, die Brettfuge der Kiste, das Stabgewinde, Dichtungskreuze, Nägel und Brandzeichen, Teppichpunktierung."))
    modelled = decisions(
        ("The same cut-out in the round: 124 unlit solids, every panel that can leave the stack on its own bone with tray, tile and worn patch, every pedestal with stem, nut and head.", "Derselbe Scherenschnitt als Körper: 124 unbeleuchtete Volumen, jede Platte, die den Stapel verlassen kann, mit Wanne, Fliese und Laufspur am eigenen Knochen, jede Stütze mit Schaft, Mutter und Kopf."),
        ("Boards, blocks, trays and straps are extruded elevation outlines; field tiles, worn patches and grommets are plan outlines pushed upwards; pedestal stems and nuts are turned.", "Bretter, Klötze, Wannen und Bänder sind extrudierte Ansichtsumrisse; Feldfliesen, Laufspuren und Kabelauslässe sind nach oben geschobene Grundrissumrisse; Stützenschäfte und Muttern sind gedreht."),
        ("Worn patches stand 1.5 mm and grommet discs 2 mm above their tile; the strap tops lie 6 mm thick on the stack.", "Die Laufspuren stehen 1,5 mm, die Auslassscheiben 2 mm über ihrer Fliese; die Bandoberseiten liegen 6 mm stark auf dem Stapel."),
        ("The grommets are not bored through; trays are solid.", "Die Auslässe sind nicht durchbohrt; die Wannen sind massiv."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    for tag, (z0, z1) in zip(("right", "centre", "left"), ROW_Z):
        box(f, f"bottom-board-{tag}", "pallet", (0, 1.2), (0, .03), (z0, z1), BB, TIMBER)
        for row, (x0, x1) in zip(("rear", "middle", "front"), ROW_X):
            box(f, f"block-{row}-{tag}", "pallet", (x0, x1), (.03, .114), (z0, z1), OR, TIMBER)
    box(f, "deck", "pallet", (0, 1.2), (.114, .144), (-.4, .4), MU, TIMBER)
    for i, x0 in enumerate([.05, .32, .59]):
        box(f, f"batten-{i + 1}", "pallet", (x0, x0 + .06), (.144, .184), (-.3, .3), BB, TIMBER)
    for i in range(7):
        y = .184 + .088 * i
        box(f, f"stock-{i + 1}-trays", "stack", (.05, .65), (y, y + .058), (-.3, .3), TE, TRAY)
        box(f, f"stock-{i + 1}-carpet", "stack", (.05, .65), (y + .058, y + .088), (-.3, .3), OR if i % 2 else MU, CARPET)
    for k in range(1, 7):
        x, y = FIELD_X[k - 1], .8 + .044 * (k - 1)
        f.slab(f"panel-{k}-tray", f"panel-{k}", [(0, 0), (.6, 0), (.6, .024), (0, .024)], -.3, .3, TE, TRAY, order(-.3, x + .6, y + .024), world=False)
        tile(f, f"panel-{k}-carpet", k, [(0, -.3), (.6, -.3), (.6, .3), (0, .3)], .024, .044, MU if k % 2 else OR, CARPET)
    tile(f, "panel-3-grommet", 3, arc(.15, -.1, .04, .04, n=10), .014, .046, BB, TRAY)
    tile(f, "panel-6-grommet", 6, arc(.42, .12, .04, .04, n=10), .014, .046, BB, TRAY)
    for tag, x in [("rear", .215), ("front", .485)]:
        box(f, f"strap-{tag}-lower", "pallet", (x - .015, x + .015), (.184, .624), (-.312, .312), BB, STRAP)
        box(f, f"strap-{tag}-upper", f"strap-{tag}-top", (x - .015, x + .015), (.624, 1.07), (-.312, .312), BB, STRAP)
    box(f, "crate-bottom", "crate", (.75, 1.15), (.144, .174), (-.3, .3), BB, TIMBER)
    box(f, "crate-wall-rear", "crate", (.75, .78), (.174, .324), (-.3, .3), MU, TIMBER)
    box(f, "crate-wall-front", "crate", (1.12, 1.15), (.174, .324), (-.3, .3), MU, TIMBER)
    box(f, "crate-end-right", "crate", (.78, 1.12), (.174, .324), (-.3, -.27), OR, TIMBER)
    box(f, "crate-end-left", "crate", (.78, 1.12), (.174, .324), (.27, .3), OR, TIMBER)
    for r, x in enumerate(PED_X):
        for c, z in enumerate(PED_Z):
            n = r * 4 + c + 1
            bone = f"pedestal-{n:02d}"
            f.turned(f"{bone}-stem", bone, [(0, 0), (0, .045), (.03, .045), (.03, .015), (.17, .01), (.17, 0)], TE, STEEL, order(z - .045, x + .045, .332))
            f.turned(f"{bone}-head", bone, [(.17, 0), (.17, .045), (.2, .045), (.2, 0)], OR if n in (3, 10) else MU, STEEL, order(z - .045, x + .045, .362))
    drawn = decisions(
        ("Poster cut: the pile in seven broad teal bands under carpet bands in mustard and orange and six thin panels on top, two dark strap bands, battens and bottom boards, orange blocks under one mustard deck; the crate in mustard and orange with twelve teal pedestals under round mustard heads.", "Plakatschnitt: der Stapel in sieben breiten petrolfarbenen Bändern unter Teppichbändern in Senfgelb und Orange und sechs dünnen Platten obenauf, zwei dunkle Bandstreifen, Kanthölzer und Bodenbretter, orange Klötze unter einem senfgelben Deck; die Kiste in Senfgelb und Orange mit zwölf petrolfarbenen Stützen unter runden senfgelben Köpfen."),
        ("Envelope 1.20 x 0.80 x 1.07 m. A pair of stock panels is a tray band of 58 mm under a carpet band of 30 mm; a field panel is a tray of 24 mm under a tile of 20 mm; straps are 30 x 12 mm; bottom boards and deck are 30 mm instead of 22 mm, the blocks 84 mm high; crate walls and bottom 30 mm; pedestal stems taper from 30 to 20 mm, base and head are 30 mm thick.", "Hüllmass 1,20 x 0,80 x 1,07 m. Ein Paar Lagerplatten ist ein Wannenband von 58 mm unter einem Teppichband von 30 mm; eine Feldplatte ist eine Wanne von 24 mm unter einer Fliese von 20 mm; die Bänder sind 30 x 12 mm; Bodenbretter und Deck sind 30 mm statt 22 mm stark, die Klötze 84 mm hoch; Kistenwände und -boden 30 mm; die Stützenschäfte verjüngen sich von 30 auf 20 mm, Fuss und Kopf sind 30 mm stark."),
        ("Against 1:50: the fourteen stock panels are seven pairs and stand flush; the five deck boards are one plate and the cross boards are merged into the blocks; each strap is one lower and one upper band through the pile instead of five strips; nut and stud are merged into stem and round head; rusty heads counted down from three to two; the grommet holes stay as discs of 80 mm.", "Gegenüber 1:50: die vierzehn Lagerplatten sind sieben Paare und stehen bündig; die fünf Deckbretter sind eine Platte, die Querbretter sind in den Klötzen aufgegangen; jedes Band ist ein unteres und ein oberes Band durch den Stapel statt fünf Streifen; Mutter und Stab sind in Schaft und rundem Kopf aufgegangen; rostige Köpfe von drei auf zwei reduziert; die Kabelauslässe bleiben als Scheiben von 80 mm."),
        ("Stacking offsets, cut carpet corners, worn patches, grip cleats, folded tray edges, cut corners of boards.", "Stapelversatz, abgeschnittene Teppichecken, Laufspuren, Griffleisten, Abkantungen der Wannen, gebrochene Brettecken."))
    modelled = decisions(
        ("The poster cut in the round: 77 unlit solids, the six field panels and twelve pedestals still on their own bones.", "Der Plakatschnitt als Körper: 77 unbeleuchtete Volumen, die sechs Feldplatten und zwölf Stützen weiterhin an ihren eigenen Knochen."),
        ("Extruded outlines as in the drawing; pedestals are two turned solids each.", "Extrudierte Umrisse wie in der Zeichnung; die Stützen sind je zwei Drehkörper."),
        ("The strap bands are plates of 30 mm through the pile that stand 12 mm proud on both sides and 6 mm on top.", "Die Bandstreifen sind 30-mm-Platten durch den Stapel, die beidseits 12 mm und oben 6 mm vorstehen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for tag, (z0, z1) in zip(("right", "centre", "left"), ROW_Z):
        for row, (x0, x1) in zip(("rear", "middle", "front"), ROW_X):
            box(f, f"foot-{row}-{tag}", "pallet", (x0, x1), (0, .1), (z0, z1), OR, TIMBER)
    box(f, "deck", "pallet", (0, 1.2), (.1, .144), (-.4, .4), MU, TIMBER)
    box(f, "battens", "pallet", (.05, .65), (.144, .184), (-.3, .3), BB, TIMBER)
    box(f, "stock", "stack", (.05, .65), (.184, .8), (-.3, .3), TE, TRAY)
    for k in range(1, 7):
        x, y = FIELD_X[k - 1], .8 + .044 * (k - 1)
        f.slab(f"panel-{k}", f"panel-{k}", [(0, 0), (.6, 0), (.6, .044), (0, .044)], -.3, .3, MU if k % 2 else OR, CARPET, order(-.3, x + .6, y + .044), world=False)
    for tag, x in [("rear", .215), ("front", .485)]:
        box(f, f"strap-{tag}-lower", "pallet", (x - .018, x + .018), (.184, .624), (-.336, .336), BB, STRAP)
        box(f, f"strap-{tag}-upper", f"strap-{tag}-top", (x - .018, x + .018), (.624, 1.07), (-.336, .336), BB, STRAP)
    box(f, "crate", "crate", (.75, 1.15), (.144, .324), (-.3, .3), OR, TIMBER)
    for r, x in enumerate(PED_X):
        for c, z in enumerate(PED_Z):
            bone = f"pedestal-{r * 4 + c + 1:02d}"
            f.turned(bone, bone, [(0, 0), (0, .05), (.04, .05), (.04, .018), (.16, .018), (.16, .045), (.2, .045), (.2, 0)], TE, STEEL, order(z - .05, x + .05, .362))
    drawn = decisions(
        ("Stencil: one teal block of stock under six thin plates in orange and mustard, two dark strap bands and a dark batten line, a mustard deck on nine orange feet, the crate as an orange mass with twelve teal pedestal heads above its rim.", "Schablone: ein petrolfarbener Lagerblock unter sechs dünnen Platten in Orange und Senfgelb, zwei dunkle Bandstreifen und eine dunkle Kantholzlinie, ein senfgelbes Deck auf neun orangen Füssen, die Kiste als orange Masse mit zwölf petrolfarbenen Stützenköpfen über ihrem Rand."),
        ("Envelope 1.20 x 0.80 x 1.07 m. Strap bands are 36 mm wide and stand 36 mm proud; the deck is 44 mm, the feet 100 mm high; a pedestal is a spool with a 36 mm shaft between a base and a head of 40 mm.", "Hüllmass 1,20 x 0,80 x 1,07 m. Die Bandstreifen sind 36 mm breit und stehen 36 mm vor; das Deck ist 44 mm stark, die Füsse 100 mm hoch; eine Stütze ist eine Spule mit 36-mm-Schaft zwischen Fuss und Kopf von 40 mm."),
        ("Against 1:100: the seven pairs of stock panels are one teal block; a field panel is one plate in the ink of its tile; the three battens are one dark plate of 40 mm under the pile; bottom boards and blocks are nine feet; the crate is a filled mass; stem and head of a pedestal are one teal turning.", "Gegenüber 1:100: die sieben Lagerplattenpaare sind ein petrolfarbener Block; eine Feldplatte ist eine Scheibe in der Farbe ihrer Fliese; die drei Kanthölzer sind eine dunkle Platte von 40 mm unter dem Stapel; Bodenbretter und Klötze sind neun Füsse; die Kiste ist eine gefüllte Masse; Schaft und Kopf einer Stütze sind ein petrolfarbenes Drehteil."),
        ("Grommet holes, carpet bands of the stock, rusty heads, the open crate.", "Kabelauslässe, Teppichbänder des Lagers, rostige Köpfe, die offene Kiste."))
    modelled = decisions(
        ("The stencil in the round: 35 unlit solids.", "Die Schablone als Körper: 35 unbeleuchtete Volumen."),
        ("Blocks and plates as extruded outlines, pedestals as turned spools standing in the crate mass.", "Blöcke und Scheiben als extrudierte Umrisse, Stützen als gedrehte Spulen, die in der Kistenmasse stehen."),
        ("The strap bands are 36 mm plates through the pile.", "Die Bandstreifen sind 36-mm-Platten durch den Stapel."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    for tag, (z0, z1) in zip(("right", "centre", "left"), ROW_Z):
        box(f, f"runner-{tag}", "pallet", (0, 1.2), (0, .064), (z0, z1), OR, TIMBER)
    box(f, "deck", "pallet", (0, 1.2), (.064, .144), (-.4, .4), MU, TIMBER)
    box(f, "stock", "stack", (.05, .65), (.144, .8), (-.3, .3), TE, TRAY)
    for k in range(1, 7):
        x, y = FIELD_X[k - 1], .8 + .044 * (k - 1)
        f.slab(f"panel-{k}", f"panel-{k}", [(0, -.036), (.6, -.036), (.6, .044), (0, .044)], -.3, .3, OR, CARPET, order(-.3, x + .6, y + .044), world=False)
    box(f, "crate", "crate", (.75, 1.15), (.144, .324), (-.3, .3), OR, TIMBER)
    for r, x in enumerate(PED_X):
        for c, z in enumerate(PED_Z):
            bone = f"pedestal-{r * 4 + c + 1:02d}"
            f.turned(bone, bone, [(0, 0), (0, .045), (.2, .04), (.2, 0)], TE, STEEL, order(z - .045, x + .045, .362))
    drawn = decisions(
        ("Pictogram: a teal block with an orange cap on a mustard deck over three orange runners, beside it the low orange crate with teal pegs.", "Piktogramm: ein petrolfarbener Block mit oranger Kappe auf einem senfgelben Deck über drei orangen Kufen, daneben die niedrige orange Kiste mit petrolfarbenen Zapfen."),
        ("Envelope 1.20 x 0.80 x 1.06 m. Widened as the realistic 1:500 states: each field panel is 80 mm thick instead of 44 mm and reaches 36 mm down into the one below, a pedestal is a peg of 90 mm tapering to 80 mm; the deck is 80 mm on runners of 64 mm.", "Hüllmass 1,20 x 0,80 x 1,06 m. Verbreitert wie im realistischen 1:500: jede Feldplatte ist 80 mm statt 44 mm stark und reicht 36 mm in die darunterliegende, eine Stütze ist ein Zapfen von 90 mm, auf 80 mm verjüngt; das Deck ist 80 mm stark auf Kufen von 64 mm."),
        ("Against 1:200: battens are merged into the stock block, the nine feet into three runners, the six field panels take one ink and read as a cap of 264 mm; the pedestal spool is a peg.", "Gegenüber 1:200: die Kanthölzer sind im Lagerblock aufgegangen, die neun Füsse in drei Kufen, die sechs Feldplatten haben eine Farbe und lesen sich als Kappe von 264 mm; die Stützenspule ist ein Zapfen."),
        ("Straps, the alternation of the tiles, brown-black altogether.", "Bänder, der Wechsel der Fliesen, Braunschwarz insgesamt."))
    modelled = decisions(
        ("The pictogram in the round: 24 unlit solids; six plates and twelve pegs remain because the rig moves each of them.", "Das Piktogramm als Körper: 24 unbeleuchtete Volumen; sechs Scheiben und zwölf Zapfen bleiben, weil das Rig jede einzeln bewegt."),
        ("Blocks as extruded outlines, pegs turned.", "Blöcke als extrudierte Umrisse, Zapfen gedreht."),
        ("The field plates overlap each other by 36 mm.", "Die Feldscheiben überlappen einander um 36 mm."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
