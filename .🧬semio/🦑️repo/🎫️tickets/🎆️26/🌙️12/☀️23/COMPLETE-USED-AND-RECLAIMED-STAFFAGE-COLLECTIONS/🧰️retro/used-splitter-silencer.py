"""🔇️ Retro: used splitter silencer on two bearers, a teal duct box with mustard flange frames and four dark splitters with slits of daylight between them, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-splitter-silencer.md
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

SLUG, FOLDER = "used-splitter-silencer", "🧱️components/used-splitter-silencer"
BE, CA = "bearers", "casing"
ZINC, PERF, WOOL, WOOD, ALU, TAPE = "galvanised-steel", "perforated-steel", "mineral-wool", "softwood", "aluminium", "sealing-tape"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used splitter silencer: a teal duct box of four panels, mustard flange frames with dark corner pieces, four brown-black splitter frames with mustard perforated faces set back behind them, open slits between the splitters, burnt-orange lugs and flow arrow, on two old bearers.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Kulissenschalldämpfers gezeichnet: ein petrolfarbener Kanalkasten aus vier Tafeln, senfgelbe Flanschrahmen mit dunklen Eckstücken, vier braunschwarze Kulissenrahmen mit zurückgesetzten senfgelben Lochblechflächen, offene Spalte zwischen den Kulissen, gebranntorange Hebeösen und Strömungspfeil, auf zwei alten Lagerhölzern."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (2 - near, ahead, up)


def s50():
    f = Fig(SLUG, FOLDER, 50)

    def box(id, bone, x0, x1, y0, y1, z0, z1, ink, material, **kw):
        f.slab(id, bone, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], z0, z1, ink, material, order(z0, x1, y1), **kw)

    def run(id, bone, sections, ink, material, zc, **kw):
        f.run(id, bone, sections, ink, material, order(zc - max(s[3] for s in sections), max(s[0] for s in sections), max(s[1] + s[2] for s in sections)), zc=zc, **kw)

    f.slab("bearer-rear", BE, [(.258, 0), (.342, 0), (.35, .008), (.35, .092), (.342, .1), (.258, .1), (.25, .092), (.25, .008)], -.6, .6, MU, WOOD, order(-.6, .35, .1))
    f.slab("bearer-front", BE, [(.908, 0), (.992, 0), (1.0, .008), (1.0, .092), (.992, .1), (.908, .1), (.9, .092), (.9, .008)], -.6, .6, OR, WOOD, order(-.6, 1.0, .1))
    box("casing-bottom", CA, 0, 1.25, .1, .11, -.49, .49, TE, ZINC)
    box("casing-top", CA, 0, 1.25, .89, .9, -.49, .49, TE, ZINC)
    box("casing-side-right", CA, 0, 1.25, .1, .9, -.5, -.49, TE, ZINC)
    box("casing-side-left", CA, 0, 1.25, .1, .9, .49, .5, TE, ZINC)
    for end, a, b in [("rear", 0, .012), ("front", 1.238, 1.25)]:
        box(f"flange-{end}-top", CA, a, b, .9, .93, -.5, .5, MU, ZINC)
        box(f"flange-{end}-bottom", CA, a, b, .07, .1, -.5, .5, MU, ZINC)
        box(f"flange-{end}-right", CA, a, b, .1, .9, -.53, -.5, MU, ZINC)
        box(f"flange-{end}-left", CA, a, b, .1, .9, .5, .53, MU, ZINC)
        for tag, y0, y1, z0, z1 in [("top-right", .9, .93, -.53, -.5), ("top-left", .9, .93, .5, .53), ("bottom-right", .07, .1, -.53, -.5), ("bottom-left", .07, .1, .5, .53)]:
            box(f"flange-{end}-corner-{tag}", CA, a, b, y0, y1, z0, z1, BB, ZINC)
    for tag, x, z0, z1 in [("rear-right", .2, -.405, -.395), ("rear-left", .2, .395, .405), ("front-right", 1.05, -.405, -.395), ("front-left", 1.05, .395, .405)]:
        f.slab(f"lug-{tag}", CA, [(x - .03, .9), (x + .03, .9), (x + .03, .922), (x + .021, .941), (x, .95), (x - .021, .941), (x - .03, .922)], z0, z1, OR, ZINC, order(z0, x + .03, .95))
    for i, zc in [(1, -.375), (2, -.125), (3, .125), (4, .375)]:
        bone = f"splitter-{i}"
        run(f"splitter-{i}-nose-rear", bone, [(0, .5, .388, .084, 12), (.016, .5, .388, .1, 12), (.03, .5, .388, .1, 12)], BB, ZINC, zc)
        run(f"splitter-{i}-nose-front", bone, [(1.22, .5, .388, .1, 12), (1.234, .5, .388, .1, 12), (1.25, .5, .388, .084, 12)], BB, ZINC, zc)
        run(f"splitter-{i}-rail-bottom", bone, [(.03, .122, .01, .1, 12), (1.22, .122, .01, .1, 12)], BB, ZINC, zc)
        run(f"splitter-{i}-rail-top", bone, [(.03, .878, .01, .1, 12), (1.22, .878, .01, .1, 12)], BB, ZINC, zc)
        run(f"splitter-{i}-perforated-face", bone, [(.03, .5, .368, .094, 12), (1.22, .5, .368, .094, 12)], MU, PERF, zc)
    f.slab("fleece-tear", "splitter-1", [(.86, .41), (.93, .37), (1.02, .39), (1.13, .34), (1.1, .52), (1.12, .63), (.99, .6), (.9, .66)], -.473, -.469, CR, WOOL, order(-.473, 1.13, .66), role="detail")
    box("sealing-tape-top-right", CA, 1.25, 1.253, .908, .92, -.42, -.1, BB, TAPE, role="detail")
    box("sealing-tape-top-left", CA, 1.25, 1.253, .905, .917, .18, .47, BB, TAPE, role="detail")
    box("sealing-tape-bottom", CA, 1.25, 1.253, .078, .09, -.3, .05, BB, TAPE, role="detail")
    f.slab("flow-arrow", CA, [(.46, .47), (.78, .47), (.78, .41), (.91, .5), (.78, .59), (.78, .53), (.46, .53)], -.503, -.5, OR, ZINC, order(-.503, .91, .59), role="detail")
    box("type-plate", CA, .2, .3, .7, .76, -.503, -.5, CR, ALU, role="detail")
    f.path("dust-streak-side-1", CA, [(.08, .15, -.503, .004), (.52, .158, -.503, .004), (1.02, .152, -.503, .003)], CR, ZINC, order(-.507, 1.02, .162), slender=True)
    f.path("dust-streak-side-2", CA, [(.34, .205, -.503, .003), (.71, .212, -.503, .004), (1.16, .206, -.503, .003)], CR, ZINC, order(-.506, 1.16, .216), slender=True)
    f.path("dust-streak-top", CA, [(.3, .903, -.27, .004), (.62, .903, -.2, .004), (.94, .903, -.24, .003)], CR, ZINC, order(-.274, .94, .907), slender=True)
    drawn = decisions(
        ("A teal duct box between two mustard flange frames with dark corner pieces; in the opening four brown-black splitter noses with five slits of daylight; burnt-orange lugs on top and a burnt-orange flow arrow on the side; one mustard and one burnt-orange bearer below.", "Ein petrolfarbener Kanalkasten zwischen zwei senfgelben Flanschrahmen mit dunklen Eckstücken; in der Öffnung vier braunschwarze Kulissennasen mit fünf Lichtspalten; gebranntorange Hebeösen oben und ein gebranntoranger Strömungspfeil auf der Seite; darunter ein senfgelbes und ein gebranntoranges Lagerholz."),
        ("Envelope 1.25 x 1.2 x 0.95 m. The sheet wall is drawn 10 mm thick, inwards; the splitters are 200 mm wide and 776 mm high, their noses narrow from 200 to 168 mm over 16 mm; gaps 50 mm, 15 mm at the walls; flanges 30 x 12 mm; bearers with 8 mm cut corners.", "Hüllmass 1,25 x 1,2 x 0,95 m. Die Blechwand ist 10 mm stark gezeichnet, nach innen; die Kulissen sind 200 mm breit und 776 mm hoch, ihre Nasen verjüngen sich auf 16 mm von 200 auf 168 mm; Spalte 50 mm, an den Wänden 15 mm; Flansche 30 x 12 mm; Lagerhölzer mit 8 mm gebrochenen Ecken."),
        ("Each splitter is a dark frame of two noses and two rails around one mustard pack whose perforated faces sit 6 mm behind the frame on both sides; the lugs are 10 mm plates with a five-sided head and no hole; the fleece tear is one cream patch of 270 x 320 mm on the right face of splitter 1; three tape remnants of 12 mm on the outflow flange, three dust streaks of 8 mm, the type plate a cream plate of 100 x 60 mm.", "Jede Kulisse ist ein dunkler Rahmen aus zwei Nasen und zwei Holmen um ein senfgelbes Paket, dessen Lochblechflächen beidseits 6 mm hinter dem Rahmen liegen; die Hebeösen sind 10 mm starke Platten mit fünfeckigem Kopf ohne Loch; der Vliesriss ist ein cremefarbener Fleck von 270 x 320 mm auf der rechten Fläche der Kulisse 1; drei Dichtbandreste von 12 mm am Ausströmflansch, drei Staubstreifen von 8 mm, das Typenschild ein cremefarbenes Schild von 100 x 60 mm."),
        ("The perforation, the fleece as a layer, lock seams, rivets and corner bolts, the lug holes, grain of the bearers.", "Die Lochung, das Vlies als Schicht, Falze, Nieten und Eckschrauben, die Ösenlöcher, Maserung der Lagerhölzer."))
    modelled = decisions(
        ("The same cut-out in the round: 55 unlit solids on the bearers, the casing and the four splitter bones, so each splitter slides out of the open box.", "Derselbe Scherenschnitt als Körper: 55 unbeleuchtete Volumen an Lagerhölzern, Gehäuse und den vier Kulissenknochen, sodass jede Kulisse aus dem offenen Kasten gleitet."),
        ("Four extruded panels form the hollow box; flange bars and corner blocks are extruded plates; noses, rails and packs are boxy lofts along the duct axis, the noses chamfered by a narrower end section.", "Vier extrudierte Tafeln bilden den hohlen Kasten; Flanschstäbe und Eckklötze sind extrudierte Platten; Nasen, Holme und Pakete sind kantige Lofts längs der Kanalachse, die Nasen durch einen schmaleren Endquerschnitt gefast."),
        ("The pack is one solid for both perforated faces and the wool between; tear, tape, arrow and type plate are 3 to 4 mm parts on the surface they mark.", "Das Paket ist ein Volumen für beide Lochblechflächen und die Wolle dazwischen; Riss, Dichtband, Pfeil und Typenschild sind 3 bis 4 mm starke Teile auf der Fläche, die sie zeichnen."),
        ("Perforation, fleece layers, seams, rivets and lug holes have no solid.", "Lochung, Vlieslagen, Falze, Nieten und Ösenlöcher haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100)

    def box(id, bone, x0, x1, y0, y1, z0, z1, ink, material, **kw):
        f.slab(id, bone, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], z0, z1, ink, material, order(z0, x1, y1), **kw)

    box("bearer-rear", BE, .25, .35, 0, .1, -.6, .6, MU, WOOD)
    box("bearer-front", BE, .9, 1.0, 0, .1, -.6, .6, OR, WOOD)
    box("casing-bottom", CA, 0, 1.25, .1, .12, -.48, .48, TE, ZINC)
    box("casing-top", CA, 0, 1.25, .88, .9, -.48, .48, TE, ZINC)
    box("casing-side-right", CA, 0, 1.25, .1, .9, -.5, -.48, TE, ZINC)
    box("casing-side-left", CA, 0, 1.25, .1, .9, .48, .5, TE, ZINC)
    for end, a, b in [("rear", 0, .024), ("front", 1.226, 1.25)]:
        box(f"flange-{end}-top", CA, a, b, .9, .93, -.53, .53, MU, ZINC)
        box(f"flange-{end}-bottom", CA, a, b, .07, .1, -.53, .53, MU, ZINC)
        box(f"flange-{end}-right", CA, a, b, .1, .9, -.53, -.5, MU, ZINC)
        box(f"flange-{end}-left", CA, a, b, .1, .9, .5, .53, MU, ZINC)
    for tag, x, z0, z1 in [("rear-right", .2, -.412, -.388), ("rear-left", .2, .388, .412), ("front-right", 1.05, -.412, -.388), ("front-left", 1.05, .388, .412)]:
        f.slab(f"lug-{tag}", CA, [(x - .035, .9), (x + .035, .9), (x + .022, .95), (x - .022, .95)], z0, z1, OR, ZINC, order(z0, x + .035, .95))
    for i, zc in [(1, -.37), (2, -.125), (3, .125), (4, .37)]:
        bone = f"splitter-{i}"
        f.run(f"splitter-{i}-nose-rear", bone, [(0, .5, .378, .07, 12), (.02, .5, .378, .095, 12), (.04, .5, .378, .095, 12)], BB, ZINC, order(zc - .095, .04, .878), zc=zc)
        f.run(f"splitter-{i}-nose-front", bone, [(1.21, .5, .378, .095, 12), (1.23, .5, .378, .095, 12), (1.25, .5, .378, .07, 12)], BB, ZINC, order(zc - .095, 1.25, .878), zc=zc)
        f.run(f"splitter-{i}-pack", bone, [(.04, .5, .378, .089, 12), (1.21, .5, .378, .089, 12)], MU, PERF, order(zc - .089, 1.21, .878), zc=zc)
    f.slab("fleece-tear", "splitter-1", [(.8, .4), (.92, .34), (1.14, .37), (1.11, .64), (.95, .6), (.84, .66)], -.463, -.459, CR, WOOL, order(-.463, 1.14, .66), role="detail")
    box("sealing-tape-top", CA, 1.25, 1.254, .903, .927, -.43, -.09, BB, TAPE, role="detail")
    box("sealing-tape-bottom", CA, 1.25, 1.254, .073, .097, -.3, .08, BB, TAPE, role="detail")
    f.slab("flow-arrow", CA, [(.42, .46), (.76, .46), (.76, .38), (.93, .5), (.76, .62), (.76, .54), (.42, .54)], -.504, -.5, OR, ZINC, order(-.504, .93, .62), role="detail")
    box("type-plate", CA, .17, .29, .69, .77, -.504, -.5, CR, ALU, role="detail")
    f.path("dust-streak-side", CA, [(.1, .17, -.504, .008), (.6, .182, -.504, .008), (1.12, .172, -.504, .006)], CR, ZINC, order(-.512, 1.12, .19), slender=True)
    drawn = decisions(
        ("Poster cut: teal box, two mustard flange frames, four dark noses with open slits, mustard packs behind them, burnt-orange lugs and arrow, two bearers in mustard and burnt orange.", "Plakatschnitt: petrolfarbener Kasten, zwei senfgelbe Flanschrahmen, vier dunkle Nasen mit offenen Spalten, senfgelbe Pakete dahinter, gebranntorange Hebeösen und Pfeil, zwei Lagerhölzer in Senfgelb und Gebranntorange."),
        ("Envelope 1.25 x 1.2 x 0.95 m. The wall is thickened to 20 mm, inwards; flanges 30 x 24 mm; the splitters are narrowed to 190 mm and 756 mm high, the outer two moved 5 mm inwards, so the gaps are 60, 55 and 55 mm and 15 mm at the walls; noses 40 mm long, narrowing to 140 mm; lugs 24 mm thick.", "Hüllmass 1,25 x 1,2 x 0,95 m. Die Wand ist auf 20 mm verstärkt, nach innen; Flansche 30 x 24 mm; die Kulissen sind auf 190 mm verschmälert und 756 mm hoch, die äusseren zwei 5 mm nach innen gerückt, sodass die Spalte 60, 55 und 55 mm und an den Wänden 15 mm messen; Nasen 40 mm lang, auf 140 mm verjüngt; Hebeösen 24 mm stark."),
        ("Against 1:50: the corner pieces are merged into the top and bottom flange bars; the rails are merged into the pack, which stays 6 mm behind the noses on both faces; lugs are trapezoids; tape remnants counted down from three to two of 24 mm, dust streaks from three to one of 16 mm; the tear is enlarged to 340 x 320 mm, the arrow to 510 x 240 mm, the type plate to 120 x 80 mm; bearers are plain squares.", "Gegenüber 1:50: die Eckstücke sind in den oberen und unteren Flanschstäben aufgegangen; die Holme sind im Paket aufgegangen, das beidseits 6 mm hinter den Nasen bleibt; die Hebeösen sind Trapeze; Dichtbandreste von drei auf zwei mit 24 mm reduziert, Staubstreifen von drei auf einen mit 16 mm; der Riss ist auf 340 x 320 mm vergrössert, der Pfeil auf 510 x 240 mm, das Typenschild auf 120 x 80 mm; die Lagerhölzer sind einfache Quadrate."),
        ("Flange corner pieces, splitter rails, the dust on the top, cut corners of the bearers.", "Flanscheckstücke, Kulissenholme, der Staub auf der Oberseite, gebrochene Ecken der Lagerhölzer."))
    modelled = decisions(
        ("The poster cut in the round: 36 unlit solids, every splitter on its own bone in the open box.", "Der Plakatschnitt als Körper: 36 unbeleuchtete Volumen, jede Kulisse an ihrem eigenen Knochen im offenen Kasten."),
        ("Four 20 mm panels, eight 24 mm flange bars, trapezoid lug plates, per splitter two chamfered nose lofts and one pack loft.", "Vier 20-mm-Tafeln, acht 24 mm starke Flanschstäbe, trapezförmige Ösenplatten, je Kulisse zwei gefaste Nasen-Lofts und ein Paket-Loft."),
        ("Tear, tape, arrow and type plate are 4 mm parts on their surface; the dust streak is a 16 mm bar.", "Riss, Dichtband, Pfeil und Typenschild sind 4 mm starke Teile auf ihrer Fläche; der Staubstreifen ist ein 16-mm-Stab."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)

    def box(id, bone, x0, x1, y0, y1, z0, z1, ink, material, **kw):
        f.slab(id, bone, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], z0, z1, ink, material, order(z0, x1, y1), **kw)

    box("bearer-rear", BE, .25, .35, 0, .1, -.6, .6, MU, WOOD)
    box("bearer-front", BE, .9, 1.0, 0, .1, -.6, .6, MU, WOOD)
    box("casing-bottom", CA, .036, 1.214, .1, .136, -.464, .464, TE, ZINC)
    box("casing-top", CA, .036, 1.214, .864, .9, -.464, .464, TE, ZINC)
    box("casing-side-right", CA, .036, 1.214, .1, .9, -.5, -.464, TE, ZINC)
    box("casing-side-left", CA, .036, 1.214, .1, .9, .464, .5, TE, ZINC)
    for end, a, b in [("rear", 0, .036), ("front", 1.214, 1.25)]:
        box(f"flange-{end}-top", CA, a, b, .864, .93, -.53, .53, MU, ZINC)
        box(f"flange-{end}-bottom", CA, a, b, .07, .136, -.53, .53, MU, ZINC)
        box(f"flange-{end}-right", CA, a, b, .136, .864, -.53, -.464, MU, ZINC)
        box(f"flange-{end}-left", CA, a, b, .136, .864, .464, .53, MU, ZINC)
    for tag, x, z0, z1 in [("rear-right", .2, -.43, -.37), ("rear-left", .2, .37, .43), ("front-right", 1.05, -.43, -.37), ("front-left", 1.05, .37, .43)]:
        box(f"lug-{tag}", CA, x - .03, x + .03, .9, .95, z0, z1, BB, ZINC)
    for i, z0, z1 in [(1, -.464, -.279), (2, -.21, -.035), (3, .035, .21), (4, .279, .464)]:
        box(f"splitter-{i}-slab", f"splitter-{i}", .01, 1.24, .14, .86, z0 + .004, z1 - .004, BB, ZINC)
        box(f"splitter-{i}-pack", f"splitter-{i}", .06, 1.19, .136, .864, z0, z1, MU, PERF)
    drawn = decisions(
        ("Stencil: a teal box between two broad mustard flange frames, four dark slabs with three open slits in the opening, four dark lug blocks on top, two mustard bearers.", "Schablone: ein petrolfarbener Kasten zwischen zwei breiten senfgelben Flanschrahmen, vier dunkle Scheiben mit drei offenen Spalten in der Öffnung, vier dunkle Ösenklötze oben, zwei senfgelbe Lagerhölzer."),
        ("Envelope 1.25 x 1.2 x 0.95 m. The wall is thickened to 36 mm, inwards; each flange frame is a 36 mm deep ring of 66 mm bars that takes over the wall at the duct end, so the box panels are 1.178 m long; the slabs are 175 mm (inner) and 185 mm (outer, against the walls) wide and 728 mm high, the three slits are widened from 50 to 69 and 70 mm and the two wall slits are closed; the slabs end 10 mm inside both end faces; lugs are 60 x 50 x 60 mm blocks.", "Hüllmass 1,25 x 1,2 x 0,95 m. Die Wand ist auf 36 mm verstärkt, nach innen; jeder Flanschrahmen ist ein 36 mm tiefer Ring aus 66 mm breiten Stäben, der am Kanalende die Wand übernimmt, die Kastentafeln sind daher 1,178 m lang; die Scheiben sind 175 mm (innen) und 185 mm (aussen, an den Wänden) breit und 728 mm hoch, die drei Spalte sind von 50 auf 69 und 70 mm verbreitert und die zwei Wandspalte geschlossen; die Scheiben enden 10 mm innerhalb beider Stirnflächen; die Hebeösen sind Klötze von 60 x 50 x 60 mm."),
        ("Against 1:100: both noses and the frame of each splitter are one brown-black slab, the pack is a plain mustard block around it that ends 50 mm before the noses; the lugs are blocks; both bearers are mustard, so three inks remain: teal, mustard and brown-black.", "Gegenüber 1:100: beide Nasen und der Rahmen jeder Kulisse sind eine braunschwarze Scheibe, das Paket ist ein schlichter senfgelber Block darum, der 50 mm vor den Nasen endet; die Hebeösen sind Klötze; beide Lagerhölzer sind senfgelb, es bleiben drei Farben: Petrol, Senfgelb und Braunschwarz."),
        ("Fleece tear, sealing tape, flow arrow, type plate, dust streak, nose chamfers.", "Vliesriss, Dichtband, Strömungspfeil, Typenschild, Staubstreifen, Nasenfasen."))
    modelled = decisions(
        ("The stencil in the round: 26 unlit solids, the box still hollow and the four slabs still sliding out on their bones.", "Die Schablone als Körper: 26 unbeleuchtete Volumen, der Kasten weiterhin hohl und die vier Scheiben weiterhin an ihren Knochen ausziehbar."),
        ("Extruded plates only: four 36 mm panels, eight flange bars, four lug blocks, four slabs, four pack blocks.", "Nur extrudierte Platten: vier 36-mm-Tafeln, acht Flanschstäbe, vier Ösenklötze, vier Scheiben, vier Paketblöcke."),
        ("Nothing is thinner than 36 mm; the slabs touch floor, roof and, the outer two, the side walls of the box.", "Nichts ist dünner als 36 mm; die Scheiben berühren Boden, Decke und, die äusseren zwei, die Seitenwände des Kastens."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)

    def box(id, bone, x0, x1, y0, y1, z0, z1, ink, material, **kw):
        f.slab(id, bone, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], z0, z1, ink, material, order(z0, x1, y1), **kw)

    box("bearer-rear", BE, .225, .375, 0, .1, -.6, .6, MU, WOOD)
    box("bearer-front", BE, .875, 1.025, 0, .1, -.6, .6, MU, WOOD)
    box("casing-bottom", CA, 0, 1.25, .1, .2, -.53, .53, TE, ZINC)
    box("casing-top", CA, 0, 1.25, .84, .94, -.53, .53, TE, ZINC)
    box("casing-side-right", CA, 0, 1.25, .2, .84, -.53, -.43, TE, ZINC)
    box("casing-side-left", CA, 0, 1.25, .2, .84, .43, .53, TE, ZINC)
    for i, z0, z1 in [(1, -.43, -.29), (2, -.19, -.05), (3, .05, .19), (4, .29, .43)]:
        box(f"splitter-{i}-slab", f"splitter-{i}", .01, 1.24, .206, .834, z0 + .006, z1 - .006, BB, ZINC)
        box(f"splitter-{i}-pack", f"splitter-{i}", .11, 1.14, .2, .84, z0, z1, MU, PERF)
    drawn = decisions(
        ("Pictogram: a thick teal frame with four dark bars and three slits of paper, a plain teal rectangle from the side, on two mustard bearers.", "Piktogramm: ein dicker petrolfarbener Rahmen mit vier dunklen Balken und drei Papierspalten, von der Seite ein schlichtes petrolfarbenes Rechteck, auf zwei senfgelben Lagerhölzern."),
        ("Envelope 1.25 x 1.2 x 0.94 m, as the realistic 1:500 block: the casing is widened to its flange outline of 1.06 m and to the lug level of 0.94 m; its wall is 100 mm, inwards; the four bars are 140 mm wide and 640 mm high with three slits widened from 50 to 100 mm, the outer bars stand against the walls; the bars end 10 mm inside both end faces; bearers are widened from 100 to 150 mm.", "Hüllmass 1,25 x 1,2 x 0,94 m, wie der realistische Block in 1:500: das Gehäuse ist auf seinen Flanschumriss von 1,06 m und auf die Ösenhöhe von 0,94 m verbreitert; seine Wand misst 100 mm, nach innen; die vier Balken sind 140 mm breit und 640 mm hoch mit drei von 50 auf 100 mm verbreiterten Spalten, die äusseren Balken stehen an den Wänden; die Balken enden 10 mm innerhalb beider Stirnflächen; die Lagerhölzer sind von 100 auf 150 mm verbreitert."),
        ("Against 1:200: flange frames and lugs are merged into the four box panels, so mustard stays on the bearers and on the packs, which end 100 mm before the noses and part the dark bars in 3D; three inks remain.", "Gegenüber 1:200: Flanschrahmen und Hebeösen sind in den vier Kastentafeln aufgegangen, Senfgelb bleibt auf den Lagerhölzern und den Paketen, die 100 mm vor den Nasen enden und die dunklen Balken im 3D trennen; es bleiben drei Farben."),
        ("Flange frames and lugs as separate parts, every trace of use.", "Flanschrahmen und Hebeösen als eigene Teile, jede Gebrauchsspur."))
    modelled = decisions(
        ("The pictogram in the round: 14 unlit solids, a hollow teal box with four dark bars that still slide out.", "Das Piktogramm als Körper: 14 unbeleuchtete Volumen, ein hohler petrolfarbener Kasten mit vier dunklen Balken, die weiterhin herausgleiten."),
        ("Extruded plates only: four 100 mm panels, four bars and four packs of 140 mm, two bearers of 150 x 100 mm.", "Nur extrudierte Platten: vier 100-mm-Tafeln, vier Balken und vier Pakete von 140 mm, zwei Lagerhölzer von 150 x 100 mm."),
        ("Unlike the realistic block the box stays open, so the slits read from both ends.", "Anders als der realistische Block bleibt der Kasten offen, sodass die Spalte von beiden Enden lesbar sind."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
