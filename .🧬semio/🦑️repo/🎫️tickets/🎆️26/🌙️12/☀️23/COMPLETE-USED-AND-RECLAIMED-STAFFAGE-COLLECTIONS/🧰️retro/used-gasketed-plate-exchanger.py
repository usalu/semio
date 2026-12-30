"""♨️ Retro: used gasketed plate heat exchanger on two bearers, short bright pack in a long empty frame, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-gasketed-plate-exchanger.md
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

SLUG, FOLDER = "used-gasketed-plate-exchanger", "🧱️components/used-gasketed-plate-exchanger"
FR, PP = "frame", "pressure-plate"
PAINT, STEEL, GASKET, ZINC, PRIMED, SPRUCE = "painted-steel", "stainless-plates", "nbr-gasket", "zinc-plated-steel", "primed-steel", "spruce-weathered"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
PORTS = [("primary-in", .135, .96), ("primary-out", .135, .24), ("secondary-in", -.135, .24), ("secondary-out", -.135, .96)]
TIES = [("l1", .22, .3), ("l2", .22, .6), ("l3", .22, .9), ("r1", -.22, .3), ("r2", -.22, .6), ("r3", -.22, .9)]
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used plate heat exchanger: teal frame and pressure plate, four burnt-orange blanks, a cream pack with dark gasket stripes, mustard tie bolts through the empty frame, a brown-black bar and tapered column.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Plattenwärmeübertragers gezeichnet: petrolfarbene Gestell- und Druckplatte, vier gebranntorange Blindflansche, ein cremefarbenes Paket mit dunklen Dichtungsstreifen, senfgelbe Spannschrauben durch das leere Gestell, braunschwarzer Tragholm und verjüngte Stütze."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (2 - near, ahead, up)


def s50():
    f = Fig(SLUG, FOLDER, 50)

    def slab(id, bone, a, b, y, hh, hw, n, ink, material, zc=0.0, **kw):
        f.run(id, bone, [(a, y, hh, hw, n), (b, y, hh, hw, n)], ink, material, order(zc - hw, b, y + hh), zc=zc, **kw)

    f.slab("bearer-rear-timber", "bearer-rear", [(.008, 0), (.092, 0), (.1, .008), (.1, .092), (.092, .1), (.008, .1), (0, .092), (0, .008)], -.24, .24, MU, SPRUCE, order(-.24, .1, .1))
    f.slab("bearer-front-timber", "bearer-front", [(.808, 0), (.892, 0), (.9, .008), (.9, .092), (.892, .1), (.808, .1), (.8, .092), (.8, .008)], -.24, .24, OR, SPRUCE, order(-.24, .9, .1))
    f.stack("column", FR, [(.112, .02, .013, .03, 10), (1.04, .02, .02, .03, 10), (1.1, .02, .02, .03, 10)], BB, PAINT, order(-.03, .04, 1.1))
    f.slab("column-foot", FR, [(0, .1), (.1, .1), (.094, .112), (.006, .112)], -.08, .08, BB, PAINT, order(-.08, .1, .112))
    slab("carrying-bar", FR, .04, .842, 1.07, .03, .02, 10, BB, PAINT)
    slab("guide-bar", FR, .04, .842, .15, .02, .015, 10, BB, PAINT)
    f.slab("frame-foot-l", FR, [(.792, .1), (.842, .1), (.842, .112), (.798, .112)], .16, .24, BB, PAINT, order(.16, .842, .112))
    f.slab("frame-foot-r", FR, [(.792, .1), (.842, .1), (.842, .112), (.798, .112)], -.24, -.16, BB, PAINT, order(-.24, .842, .112))
    for tag, z, y in TIES:
        f.path(f"tie-bolt-{tag}", FR, [(.09, y, z, .012), (.842, y, z, .012)], MU, ZINC, order(z - .012, .842, y + .012))
        slab(f"tie-head-{tag}", FR, .872, .887, y, .02, .02, 4, MU, ZINC, zc=z)
        slab(f"tie-nut-{tag}", PP, .675, .697, y, .02, .02, 4, MU, ZINC, zc=z)
    slab("pressure-plate", PP, .697, .722, .605, .435, .24, 12, TE, PAINT)
    for bone, a, b in [("pack-rear", .722, .761), ("pack-mid", .761, .8), ("pack-front", .8, .842)]:
        slab(bone, bone, a, b, .605, .435, .2, 10, CR, STEEL, role="detail")
        slab(f"{bone}-gasket", bone, (a + b) / 2 - .005, (a + b) / 2 + .005, .605, .438, .203, 10, BB, GASKET)
        f.slab(f"{bone}-hanger-l", bone, [(a + .006, 1.04), (b - .006, 1.04), (b - .006, 1.075), (a + .006, 1.075)], .02, .045, MU, STEEL, order(.02, b, 1.075))
        f.slab(f"{bone}-hanger-r", bone, [(a + .006, 1.04), (b - .006, 1.04), (b - .006, 1.075), (a + .006, 1.075)], -.045, -.02, MU, STEEL, order(-.045, b, 1.075))
    slab("frame-plate", FR, .842, .872, .6, .5, .24, 12, TE, PAINT)
    for name, z, y in PORTS:
        slab(f"blank-{name}", FR, .872, .89, y, .0925, .0925, 2, OR, PRIMED, zc=z)
        for i, (dz, dy) in enumerate([(.0513, .0513), (-.0513, .0513), (-.0513, -.0513), (.0513, -.0513)], 1):
            slab(f"blank-{name}-bolt-{i}", FR, .89, .9, y + dy, .013, .013, 2, MU, ZINC, zc=z + dz)
    slab("type-plate", FR, .872, .877, .6, .04, .06, 12, MU, PAINT, role="detail")
    f.path("chalk-number-1", FR, [(.875, .43, -.045, .004), (.875, .495, -.02, .004)], CR, PAINT, order(-.049, .879, .499), slender=True)
    f.path("chalk-number-2", FR, [(.875, .495, 0, .004), (.875, .43, .02, .004), (.875, .47, .05, .004)], CR, PAINT, order(-.004, .879, .499), slender=True)
    f.path("rust-run-primary-in", FR, [(.875, .866, .147, .005), (.875, .72, .15, .004)], OR, PAINT, order(.142, .88, .866), slender=True)
    f.path("rust-run-secondary-out", FR, [(.875, .866, -.123, .005), (.875, .72, -.12, .004)], OR, PAINT, order(-.128, .88, .866), slender=True)
    f.path("lime-run-primary-out", FR, [(.875, .146, .121, .008), (.875, .102, .121, .005)], CR, PAINT, order(.113, .883, .146), slender=True)
    f.path("lime-run-secondary-in", FR, [(.875, .146, -.149, .008), (.875, .102, -.149, .005)], CR, PAINT, order(-.157, .883, .146), slender=True)
    f.orb("paint-chip-edge", FR, (.873, .175, .226), (.004, .06, .012), OR, PAINT, order(.214, .877, .235), role="detail")
    f.slab("bar-paint-chip-1", FR, [(.21, 1.075), (.36, 1.075), (.35, 1.086), (.22, 1.086)], -.023, -.02, OR, PAINT, order(-.023, .36, 1.086), role="detail")
    f.slab("bar-paint-chip-2", FR, [(.48, 1.049), (.6, 1.049), (.59, 1.058), (.49, 1.058)], -.023, -.02, OR, PAINT, order(-.023, .6, 1.058), role="detail")
    f.slab("column-rust", FR, [(.008, .13), (.02, .13), (.023, .37), (.006, .37)], -.033, -.03, OR, PAINT, order(-.033, .023, .37), role="detail")
    drawn = decisions(
        ("A tall teal frame plate with four burnt-orange blanks, a short cream pack with three dark gasket stripes, the teal pressure plate and six mustard tie bolts running back through the empty frame to a brown-black tapered column under the carrying bar.", "Eine hohe petrolfarbene Gestellplatte mit vier gebranntorange Blindflanschen, ein kurzes cremefarbenes Paket mit drei dunklen Dichtungsstreifen, die petrolfarbene Druckplatte und sechs senfgelbe Spannschrauben, die durch das leere Gestell zu einer braunschwarzen, verjüngten Stütze unter dem Tragholm zurücklaufen."),
        ("Envelope 0.9 x 0.48 x 1.1 m. The column tapers from 40 mm under the bar to 26 mm at its foot, thinned inwards; plates are rounded boxes of exponent 12; bearers have 8 mm cut corners; feet are trapezoids.", "Hüllmass 0,9 x 0,48 x 1,1 m. Die Stütze verjüngt sich von 40 mm unter dem Holm auf 26 mm am Fuss, nach innen; die Platten sind gerundete Kästen mit Exponent 12; die Lagerhölzer haben 8 mm gebrochene Ecken; die Füsse sind Trapeze."),
        ("Each bundle of 13 or 14 plates is one cream block with one 10 mm gasket stripe; bolt heads and nuts are 40 mm squared blocks; the type plate is a mustard plate; the chalk number is two cream strokes of 8 mm, rust runs two orange strokes of 10 mm below the upper blanks, lime runs two cream wedges of 16 mm below the lower ones, paint chips orange patches on the bar, the column and the plate edge.", "Jedes Bündel aus 13 oder 14 Platten ist ein cremefarbener Block mit einem 10 mm breiten Dichtungsstreifen; Schraubenköpfe und Muttern sind 40 mm grosse Vierkantblöcke; das Typenschild ist ein senfgelbes Schild; die Kreidenummer besteht aus zwei cremefarbenen Strichen von 8 mm, Rostläufe sind zwei orangefarbene Striche von 10 mm unter den oberen Blindflanschen, Kalkläufe zwei cremefarbene Keile von 16 mm unter den unteren, Lackabplatzer orangefarbene Flecken an Holm, Stütze und Plattenkante."),
        ("Single plates and the herringbone pressing, rivets of the type plate, the roller track, threads, grain and growth rings of the bearers.", "Einzelne Platten und die Fischgrätprägung, Nieten des Typenschilds, die Rollenbahn, Gewinde, Maserung und Jahrringe der Lagerhölzer."))
    modelled = decisions(
        ("The same cut-out in the round: 71 unlit solids on bearers, frame, pressure plate and the three bundles, so the pack opens.", "Derselbe Scherenschnitt als Körper: 71 unbeleuchtete Volumen an Lagerhölzern, Gestell, Druckplatte und den drei Bündeln, sodass sich das Paket öffnet."),
        ("Boxy lofts across the axis for plates, bundles and bars, round lofts for blanks and their bolts, tapered rods for the tie bolts, a tapered loft for the column.", "Kantige Lofts quer zur Achse für Platten, Bündel und Holme, runde Lofts für Blindflansche und ihre Schrauben, Stäbe für die Spannschrauben, ein verjüngter Loft für die Stütze."),
        ("Gasket stripes are 10 mm bands 3 mm proud of their bundle; traces of use are 3 to 8 mm parts on the surface they mark.", "Die Dichtungsstreifen sind 10 mm breite Bänder, 3 mm vor ihrem Bündel; Gebrauchsspuren sind 3 bis 8 mm starke Teile auf der Fläche, die sie zeichnen."),
        ("Single plates, pressing, rivets, roller track and threads have no solid.", "Einzelne Platten, Prägung, Nieten, Rollenbahn und Gewinde haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100)

    def slab(id, bone, a, b, y, hh, hw, n, ink, material, zc=0.0, **kw):
        f.run(id, bone, [(a, y, hh, hw, n), (b, y, hh, hw, n)], ink, material, order(zc - hw, b, y + hh), zc=zc, **kw)

    f.slab("bearer-rear-timber", "bearer-rear", [(0, 0), (.1, 0), (.1, .1), (0, .1)], -.24, .24, MU, SPRUCE, order(-.24, .1, .1))
    f.slab("bearer-front-timber", "bearer-front", [(.8, 0), (.9, 0), (.9, .1), (.8, .1)], -.24, .24, OR, SPRUCE, order(-.24, .9, .1))
    f.stack("column", FR, [(.1, .02, .014, .03, 10), (1.1, .02, .02, .03, 10)], BB, PAINT, order(-.03, .04, 1.1))
    slab("carrying-bar", FR, .04, .842, 1.07, .03, .02, 10, BB, PAINT)
    slab("guide-bar", FR, .04, .842, .15, .02, .015, 10, BB, PAINT)
    for tag, z, y in TIES:
        f.path(f"tie-bolt-{tag}", FR, [(.09, y, z, .012), (.842, y, z, .012)], MU, ZINC, order(z - .012, .842, y + .012))
        slab(f"tie-head-{tag}", FR, .872, .892, y, .02, .02, 4, MU, ZINC, zc=z)
        slab(f"tie-nut-{tag}", PP, .675, .697, y, .02, .02, 4, MU, ZINC, zc=z)
    slab("pressure-plate", PP, .697, .722, .605, .435, .24, 12, TE, PAINT)
    for bone, a, b in [("pack-rear", .722, .761), ("pack-mid", .761, .8), ("pack-front", .8, .842)]:
        slab(bone, bone, a, b, .605, .435, .2, 10, CR, STEEL, role="detail")
    slab("frame-plate", FR, .842, .872, .6, .5, .24, 12, TE, PAINT)
    for name, z, y in PORTS:
        slab(f"blank-{name}", FR, .872, .892, y, .0925, .0925, 2, OR, PRIMED, zc=z)
        slab(f"blank-{name}-hub", FR, .892, .9, y, .025, .025, 2, MU, ZINC, zc=z, role="detail")
    slab("type-plate", FR, .872, .88, .6, .04, .06, 12, MU, PAINT, role="detail")
    f.path("chalk-number", FR, [(.877, .43, -.04, .006), (.877, .5, .03, .006)], CR, PAINT, order(-.046, .883, .506), slender=True)
    f.path("rust-run-primary-in", FR, [(.877, .866, .147, .01), (.877, .7, .15, .007)], OR, PAINT, order(.137, .887, .866), slender=True)
    f.path("lime-run-secondary-in", FR, [(.877, .146, -.149, .012), (.877, .104, -.149, .008)], CR, PAINT, order(-.161, .889, .146), slender=True)
    f.orb("paint-chip-edge", FR, (.873, .18, .224), (.005, .07, .016), OR, PAINT, order(.208, .878, .25), role="detail")
    f.slab("bar-paint-chip", FR, [(.21, 1.07), (.37, 1.07), (.355, 1.09), (.225, 1.09)], -.025, -.02, OR, PAINT, order(-.025, .37, 1.09), role="detail")
    drawn = decisions(
        ("Poster cut: teal frame plate with four orange blanks and mustard hubs, three cream bundles, teal pressure plate, six mustard tie bolts and the dark bar on its tapered column.", "Plakatschnitt: petrolfarbene Gestellplatte mit vier orangefarbenen Blindflanschen und senfgelben Naben, drei cremefarbene Bündel, petrolfarbene Druckplatte, sechs senfgelbe Spannschrauben und der dunkle Holm auf seiner verjüngten Stütze."),
        ("Envelope 0.9 x 0.48 x 1.1 m. Column 40 mm tapering to 28 mm; tie-bolt heads are drawn 20 mm instead of 15 mm long; blanks 20 mm with an 8 mm hub of 50 mm.", "Hüllmass 0,9 x 0,48 x 1,1 m. Stütze 40 mm, auf 28 mm verjüngt; die Köpfe der Spannschrauben sind 20 mm statt 15 mm lang; Blindflansche 20 mm mit einer 8 mm starken Nabe von 50 mm."),
        ("Against 1:50: the four bolts of each blank are one mustard hub; the column foot is merged into the column; rust runs counted down from two to one of 20 mm, lime runs from two to one of 24 mm, chalk strokes from two to one of 12 mm, bar chips from two to one of 150 x 20 mm; bearers are plain squares.", "Gegenüber 1:50: die vier Schrauben jedes Blindflansches sind eine senfgelbe Nabe; der Stützenfuss ist in der Stütze aufgegangen; Rostläufe von zwei auf einen mit 20 mm reduziert, Kalkläufe von zwei auf einen mit 24 mm, Kreidestriche von zwei auf einen mit 12 mm, Holmabplatzer von zwei auf einen mit 150 x 20 mm; die Lagerhölzer sind einfache Quadrate."),
        ("Gasket stripes, hanger lugs, the two frame feet, the rust on the column.", "Dichtungsstreifen, Aufhängelaschen, die zwei Gestellfüsse, der Rost an der Stütze."))
    modelled = decisions(
        ("The poster cut in the round: 42 unlit solids, the bundles on their own bones.", "Der Plakatschnitt als Körper: 42 unbeleuchtete Volumen, die Bündel an ihren eigenen Knochen."),
        ("Boxy lofts for plates, bundles and bars, round lofts for blanks and hubs, rods for the tie bolts.", "Kantige Lofts für Platten, Bündel und Holme, runde Lofts für Blindflansche und Naben, Stäbe für die Spannschrauben."),
        ("Hubs, type plate and traces are 5 to 8 mm parts on the frame plate.", "Naben, Typenschild und Spuren sind 5 bis 8 mm starke Teile auf der Gestellplatte."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)

    def slab(id, bone, a, b, y, hh, hw, n, ink, material, zc=0.0, **kw):
        f.run(id, bone, [(a, y, hh, hw, n), (b, y, hh, hw, n)], ink, material, order(zc - hw, b, y + hh), zc=zc, **kw)

    f.slab("bearer-rear-timber", "bearer-rear", [(0, 0), (.1, 0), (.1, .1), (0, .1)], -.24, .24, MU, SPRUCE, order(-.24, .1, .1))
    f.slab("bearer-front-timber", "bearer-front", [(.8, 0), (.9, 0), (.9, .1), (.8, .1)], -.24, .24, OR, SPRUCE, order(-.24, .9, .1))
    f.stack("column", FR, [(.1, .02, .018, .03, 10), (1.1, .02, .02, .03, 10)], BB, PAINT, order(-.03, .04, 1.1))
    slab("carrying-bar", FR, .04, .836, 1.07, .03, .02, 10, BB, PAINT)
    slab("guide-bar", FR, .04, .836, .15, .02, .018, 10, BB, PAINT)
    for tag, z, y in TIES:
        f.path(f"tie-bolt-{tag}", FR, [(.09, y, z, .018), (.836, y, z, .018)], MU, ZINC, order(z - .018, .836, y + .018))
    slab("pressure-plate", PP, .686, .722, .605, .435, .24, 12, TE, PAINT)
    for bone, a, b in [("pack-rear", .722, .76), ("pack-mid", .76, .798), ("pack-front", .798, .836)]:
        slab(bone, bone, a, b, .605, .435, .2, 10, CR, STEEL, role="detail")
    slab("frame-plate", FR, .836, .872, .6, .5, .24, 12, TE, PAINT)
    for name, z, y in PORTS:
        slab(f"blank-{name}", FR, .872, .9, y, .0925, .0925, 2, OR, PRIMED, zc=z, slender=True)
    slab("type-plate", FR, .872, .88, .6, .045, .06, 12, MU, PAINT, role="detail")
    drawn = decisions(
        ("Stencil: teal frame plate with four orange discs and a mustard type plate, three cream bundles, teal pressure plate, six mustard rods and the dark bar on its column.", "Schablone: petrolfarbene Gestellplatte mit vier orangefarbenen Scheiben und senfgelbem Typenschild, drei cremefarbene Bündel, petrolfarbene Druckplatte, sechs senfgelbe Stäbe und der dunkle Holm auf seiner Stütze."),
        ("Envelope 0.9 x 0.48 x 1.1 m. Tie bolts are thickened from 24 to 36 mm, the pressure plate from 25 to 36 mm towards the rear, the frame plate from 30 to 36 mm towards the pack, the guide bar from 30 to 36 mm; the bundles are 38 mm each; the column tapers from 40 to 36 mm.", "Hüllmass 0,9 x 0,48 x 1,1 m. Die Spannschrauben sind von 24 auf 36 mm verstärkt, die Druckplatte von 25 auf 36 mm nach hinten, die Gestellplatte von 30 auf 36 mm zum Paket hin, der Führungsholm von 30 auf 36 mm; die Bündel sind je 38 mm stark; die Stütze verjüngt sich von 40 auf 36 mm."),
        ("Against 1:100: heads and nuts are merged into the rods, hubs into the blank discs of 28 mm; the type plate stays as the one mustard accent of 120 x 90 mm.", "Gegenüber 1:100: Köpfe und Muttern sind in den Stäben aufgegangen, die Naben in den 28 mm starken Blindscheiben; das Typenschild bleibt als der eine senfgelbe Akzent von 120 x 90 mm."),
        ("Chalk number, rust and lime runs, paint chips.", "Kreidenummer, Rost- und Kalkläufe, Lackabplatzer."))
    modelled = decisions(
        ("The stencil in the round: 21 unlit solids, the three bundles still open on their bones.", "Die Schablone als Körper: 21 unbeleuchtete Volumen, die drei Bündel öffnen sich weiterhin an ihren Knochen."),
        ("Boxy lofts of 36 to 38 mm for plates and bundles, 36 mm rods, round 28 mm blank discs.", "Kantige Lofts von 36 bis 38 mm für Platten und Bündel, 36-mm-Stäbe, runde Blindscheiben von 28 mm."),
        ("The blank discs keep 28 mm as declared sheets; the type plate is an 8 mm plate.", "Die Blindscheiben behalten 28 mm als ausgewiesene Bleche; das Typenschild ist eine 8-mm-Platte."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)

    def slab(id, bone, a, b, y, hh, hw, n, ink, material, zc=0.0, **kw):
        f.run(id, bone, [(a, y, hh, hw, n), (b, y, hh, hw, n)], ink, material, order(zc - hw, b, y + hh), zc=zc, **kw)

    f.slab("bearer-rear-timber", "bearer-rear", [(0, 0), (.1, 0), (.1, .1), (0, .1)], -.24, .24, MU, SPRUCE, order(-.24, .1, .1))
    f.slab("bearer-front-timber", "bearer-front", [(.8, 0), (.9, 0), (.9, .1), (.8, .1)], -.24, .24, MU, SPRUCE, order(-.24, .9, .1))
    f.stack("column", FR, [(.1, .04, .04, .04, 10), (1.1, .04, .04, .04, 10)], TE, PAINT, order(-.04, .08, 1.1))
    slab("carrying-bar", FR, .08, .797, 1.06, .04, .04, 10, TE, PAINT)
    slab("pressure-plate", PP, .607, .687, .6, .43, .24, 10, TE, PAINT)
    slab("pack-rear", "pack-rear", .687, .797, .6, .42, .2, 10, CR, STEEL, role="detail", pen=.1)
    slab("frame-plate", FR, .797, .872, .6, .5, .24, 10, TE, PAINT)
    slab("blanks-upper", FR, .872, .9, .96, .0625, .2, 6, OR, PRIMED, slender=True)
    slab("blanks-lower", FR, .872, .9, .24, .0625, .2, 6, OR, PRIMED, slender=True)
    drawn = decisions(
        ("Pictogram: a tall teal plate with two orange bands, a cream pack and a second teal plate, a teal bar back to a teal column, on two mustard bearers.", "Piktogramm: eine hohe petrolfarbene Platte mit zwei orangefarbenen Bändern, ein cremefarbenes Paket und eine zweite petrolfarbene Platte, ein petrolfarbener Holm zurück zu einer petrolfarbenen Stütze, auf zwei senfgelben Lagerhölzern."),
        ("Envelope 0.9 x 0.48 x 1.1 m. Widened as the realistic 1:500 states: frame plate from 30 to 75 mm towards the pack, pack 110 mm (true 120 mm; the realistic 1:500 narrows it to 75 mm), so that cream stays open between its 0.1 mm key lines, pressure plate from 25 to 80 mm and set 35 mm further to the rear, bar and column to 80 x 80 mm.", "Hüllmass 0,9 x 0,48 x 1,1 m. Verbreitert wie im realistischen 1:500: Gestellplatte von 30 auf 75 mm zum Paket hin, Paket 110 mm (wahr 120 mm; das realistische 1:500 verschmälert es auf 75 mm), damit zwischen seinen Konturlinien von 0,1 mm Creme offen bleibt, Druckplatte von 25 auf 80 mm und 35 mm weiter nach hinten gesetzt, Holm und Stütze auf 80 x 80 mm."),
        ("Against 1:200: the three bundles are one slab on the rear bundle; the two blanks of a row are one orange band 400 x 125 mm standing 28 mm out of the plate; bar and column take the teal of the plates and both bearers are mustard, so three inks and cream remain.", "Gegenüber 1:200: die drei Bündel sind eine Scheibe am hinteren Bündel; die zwei Blindflansche einer Reihe sind ein orangefarbenes Band von 400 x 125 mm, das 28 mm vor der Platte steht; Holm und Stütze übernehmen das Petrol der Platten, beide Lagerhölzer sind senfgelb, es bleiben drei Farben und Creme."),
        ("Tie bolts, guide bar, type plate.", "Spannschrauben, Führungsholm, Typenschild."))
    modelled = decisions(
        ("The pictogram in the round: 9 unlit solids.", "Das Piktogramm als Körper: 9 unbeleuchtete Volumen."),
        ("Boxy lofts of 75 to 110 mm; the pressure plate and the pack still slide back.", "Kantige Lofts von 75 bis 110 mm; Druckplatte und Paket schieben sich weiterhin zurück."),
        ("The two orange bands are 28 mm declared sheets on the frame plate.", "Die zwei orangefarbenen Bänder sind 28 mm starke ausgewiesene Bleche auf der Gestellplatte."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
