"""🔌️ Retro: used stainless e-bike charging pillar with four lockers, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-ebike-charging-pillar.md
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

SLUG, FOLDER = "used-ebike-charging-pillar", "🪑️objects/used-ebike-charging-pillar"
STEEL, GALV, PANE, POLYMER, CONCRETE = "stainless", "steel-galv", "polycarbonate", "polymer", "concrete"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used e-bike charging pillar: a teal cabinet with a raked back under a burnt-orange wedge cap, a rhythm of mustard doors with one burnt-orange replacement, brown-black locks in cream halos of key wear, a television-shaped display in a brown-black bezel and a cream foundation.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten E-Bike-Ladesäule gezeichnet: ein petrolfarbener Schrank mit geneigter Rückwand unter einer gebranntorangen Keilhaube, ein Takt senfgelber Türen mit einer gebranntorangen Ersatztür, braunschwarze Schlösser in cremefarbenen Höfen vom Schlüsselabrieb, eine fernsehförmige Anzeige in braunschwarzer Blende und ein cremefarbenes Fundament."}
X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (10 - near, 10 + ahead, 10 + up)


def badge(f, id, bone, x0, x1, y, z, hy, hz, n, ink, material, role="body", **kw):
    """🏷️ A plate lying on the front between two depths: centre (height, left), half height, half width, squareness of its outline."""
    f._loft(id, bone, [f.section(bone, (x, y, z), hy, hz, n, Y, Z) for x in (x0, x1)], ink, material, order(z - hz, x1, y + hy), role, kit.VIEWS, True, kw)


def patch(f, id, bone, z0, z1, x, y, hx, hy, n, ink, material, role="body", **kw):
    """🩹️ A plate lying on the near side wall between two lateral positions: centre (ahead, height), half width, half height, squareness."""
    f._loft(id, bone, [f.section(bone, (x, y, z), hx, hy, n, X, Y) for z in (z1, z0)], ink, material, order(min(z0, z1), x + hx, y + hy), role, kit.VIEWS, True, kw)


def s50():
    f = Fig(SLUG, FOLDER, 50)
    f.slab("foundation", "footing", [(-.23, -.6), (.23, -.6), (.25, -.58), (.25, 0), (-.25, 0), (-.25, -.58)], -.3, .3, CR, CONCRETE, order(-.3, .25, 0), role="detail")
    f.slab("base-plate", "pillar", [(-.11, 0), (.13, 0), (.13, .01), (-.11, .01)], -.215, .215, BB, STEEL, order(-.215, .13, .01))
    for i, (x, z) in enumerate([(.085, -.197), (.085, .197), (-.075, -.197), (-.075, .197)]):
        f.stack(f"anchor-nut-{i + 1}", "pillar", [(.01, x, .0105, .0105, 2), (.0235, x, .0085, .0085, 2)], MU, STEEL, order(z - .0105, x + .0105, .0235), zc=z)
    for tag, a, b in [("near", -.18, -.17), ("far", .17, .18)]:
        f.slab(f"side-wall-{tag}", "pillar", [(-.1, .01), (.13, .01), (.13, 1.52), (-.13, 1.52)], a, b, TE, STEEL, order(a, .13, 1.52))
    f.slab("back-wall", "pillar", [(-.1, .01), (-.09, .01), (-.12, 1.52), (-.13, 1.52)], -.17, .17, TE, STEEL, order(-.17, -.09, 1.52))
    f.slab("locker-shadow", "pillar", [(-.09, .02), (-.082, .02), (-.112, 1.51), (-.12, 1.51)], -.17, .17, BB, STEEL, order(-.17, -.082, 1.51))
    for tag, a, b in [("near", -.17, -.15), ("far", .15, .17)]:
        f.slab(f"frame-stile-{tag}", "pillar", [(.12, .01), (.13, .01), (.13, 1.52), (.12, 1.52)], a, b, TE, STEEL, order(a, .13, 1.52))
    for i, (y0, y1) in enumerate([(.01, .04), (.32, .36), (.56, .6), (.8, .84), (1.04, 1.08), (1.28, 1.52)]):
        f.slab(f"frame-rail-{i + 1}", "pillar", [(.12, y0), (.13, y0), (.13, y1), (.12, y1)], -.15, .15, TE, STEEL, order(-.15, .13, y1))
    for i, y in enumerate([.335, .575, .815, 1.055, 1.295]):
        f.slab(f"locker-floor-{i + 1}", "pillar", [(-.088 - .02 * y, y), (.12, y), (.12, y + .01), (-.088 - .02 * y, y + .01)], -.17, .17, MU, STEEL, order(-.17, .12, y + .01))
    for i, y in enumerate([.46, .7, .94, 1.18]):
        f.slab(f"socket-{i + 1}", "pillar", [(-.09 - .02 * y, y - .04), (-.05, y - .034), (-.05, y + .034), (-.09 - .02 * y, y + .04)], -.04, .04, CR, POLYMER, order(-.04, -.05, y + .04), role="detail")
    f.slab("distribution-board", "pillar", [(-.084, .07), (-.03, .08), (-.03, .28), (-.088, .29)], -.11, .11, CR, POLYMER, order(-.11, -.03, .29), role="detail")
    f.slab("cap", "pillar", [(-.145, 1.52), (.15, 1.52), (.165, 1.534), (.165, 1.575), (-.145, 1.545)], -.195, .195, OR, STEEL, order(-.195, .165, 1.575))
    badge(f, "display-bezel", "pillar", .13, .142, 1.415, 0, .07, .11, 5, BB, STEEL)
    badge(f, "display-pane", "pillar", .142, .148, 1.415, -.02, .05, .07, 4, CR, PANE, role="detail", slender=True)
    badge(f, "reader-field", "pillar", .142, .15, 1.415, .08, .02, .016, 2, MU, STEEL, slender=True)
    for i, (y, a, b) in enumerate([(1.438, -.078, .007), (1.415, -.078, -.018), (1.392, -.078, .022)]):
        badge(f, f"display-row-{i + 1}", "pillar", .148, .151, y, (a + b) / 2, .005, (b - a) / 2, 2, MU, PANE, role="texture", slender=True)
    for bone, y0, y1, ink, material in [("service-door", .025, .335, MU, STEEL), ("locker-door-1", .345, .575, MU, STEEL), ("locker-door-2", .585, .815, MU, STEEL), ("locker-door-3", .825, 1.055, OR, GALV), ("locker-door-4", 1.065, 1.295, MU, STEEL)]:
        f.slab(bone, bone, [(.13, y0), (.148, y0), (.148, y1), (.13, y1)], -.168, .164, ink, material, order(-.168, .148, y1))
        f.stack(f"{bone}-hinge", bone, [(y0 + .012, .139, .008, .008, 2), (y1 - .012, .139, .008, .008, 2)], BB, material, order(.162, .147, y1), zc=.17)
        mid = (y0 + y1) / 2
        if bone == "locker-door-3":
            badge(f, f"{bone}-hasp", bone, .148, .158, mid + .012, -.138, .012, .019, 14, BB, GALV)
            badge(f, f"{bone}-padlock", bone, .148, .162, mid - .012, -.138, .016, .014, 5, MU, GALV)
        else:
            if bone != "service-door":
                badge(f, f"{bone}-key-wear", bone, .148, .152, mid, -.136, .042, .03, 2, CR, STEEL, role="texture", slender=True)
            badge(f, f"{bone}-lock", bone, .148, .158, mid, -.14, .013, .013, 14, BB, STEEL)
        if bone != "service-door":
            badge(f, f"{bone}-number-plate", bone, .148, .152, y1 - .035, .115, .015, .025, 4, CR, material, role="detail", slender=True)
    f.path("marker-tag", "service-door", [(.151, .125, -.1, .005), (.151, .225, -.045, .006), (.151, .135, .005, .006), (.151, .235, .07, .005)], TE, STEEL, order(-.1, .156, .235), role="texture", slender=True)
    badge(f, "tyre-scuff", "service-door", .148, .152, .267, 0, .011, .15, 2, BB, STEEL, role="texture", slender=True)
    badge(f, "kick-dent", "service-door", .148, .152, .07, 0, .02, .064, 2, OR, STEEL, role="texture", slender=True)
    f.slab("pry-mark", "locker-door-2", [(.148, .722), (.153, .728), (.153, .75), (.148, .756)], -.168, -.144, OR, STEEL, order(-.168, .153, .756), role="texture")
    badge(f, "sticker-residue", "locker-door-1", .148, .152, .413, .051, .033, .035, 14, CR, STEEL, role="detail", slender=True)
    for i, (x, y, hx) in enumerate([(-.02, 1.023, .08), (.03, .987, .07)]):
        patch(f, f"handlebar-scuff-{i + 1}", "pillar", -.184, -.18, x, y, hx, .005, 2, BB, STEEL, role="texture", slender=True)
    patch(f, "pedal-scratch", "pillar", -.184, -.18, -.04, .266, .04, .005, 2, BB, STEEL, role="texture", slender=True)
    patch(f, "side-sticker-residue", "pillar", -.184, -.18, -.053, 1.2, .04, .05, 14, CR, STEEL, role="detail", slender=True)
    for i, (x, y0) in enumerate([(-.108, 1.44), (.05, 1.47)]):
        f.slab(f"dirt-run-{i + 1}", "pillar", [(x - .002, y0), (x + .002, y0), (x + .006, 1.52), (x - .006, 1.52)], -.188, -.18, BB, STEEL, order(-.188, x + .006, 1.52), role="texture")
    for i, (x, z) in enumerate([(.05, -.09), (-.03, .11), (.1, .04)]):
        f.orb(f"bird-dropping-{i + 1}", "pillar", (x, 1.5463 + .0968 * (x + .145), z), (.012, .004, .009), CR, STEEL, order(z - .009, x + .012, 1.59), role="detail")
    f.orb("lichen", "pillar", (-.08, 1.5545, -.12), (.022, .004, .032), MU, STEEL, order(-.152, -.058, 1.59), role="texture")
    drawn = decisions(
        ("A teal cabinet with a raked back under a burnt-orange wedge cap: one tall and four equal mustard doors with the burnt-orange replacement door among them, brown-black locks in cream halos of key wear, a television-shaped cream display in a brown-black bezel, a cream foundation below the ground.", "Ein petrolfarbener Schrank mit geneigter Rückwand unter einer gebranntorangen Keilhaube: eine hohe und vier gleiche senfgelbe Türen, darunter die gebranntorange Ersatztür, braunschwarze Schlösser in cremefarbenen Höfen vom Schlüsselabrieb, eine fernsehförmige cremefarbene Anzeige in braunschwarzer Blende, ein cremefarbenes Fundament unter dem Boden."),
        ("Envelope 0.6 x 0.5 x 2.175 m. The back rakes inwards from 260 mm depth under the cap to 230 mm at the base plate; walls, frame and floors are drawn 10 mm instead of 2 mm; hinge barrels are 16 mm instead of 12 mm; the cap fascia is cut by 15 mm at the front edge; bezel and pane are superellipses.", "Hüllmass 0,6 x 0,5 x 2,175 m. Die Rückwand neigt sich nach innen von 260 mm Tiefe unter der Haube auf 230 mm an der Fussplatte; Wände, Rahmen und Böden sind 10 mm statt 2 mm stark gezeichnet; die Bandrollen messen 16 mm statt 12 mm; die Haubenblende ist an der Vorderkante um 15 mm gebrochen; Blende und Scheibe sind Superellipsen."),
        ("The casing is two side walls, a back wall, two stiles and six rails with a brown-black shadow plate behind mustard floors, cream sockets and the cream enclosure; hasp and padlock are a dark bar over a mustard block. Traces: three cream halos of key wear of 60 x 84 mm, a teal marker zigzag, a dark tyre scuff, an orange kick dent and pry mark, cream sticker residue on door 1 and on the side, two handlebar scuffs and one pedal scratch of 10 mm, two dirt wedges under the cap, three cream bird droppings and a mustard lichen on the cap, three mustard display rows.", "Das Gehäuse besteht aus zwei Seitenwänden, einer Rückwand, zwei Pfosten und sechs Riegeln mit einer braunschwarzen Schattenplatte hinter senfgelben Böden, cremefarbenen Steckdosen und dem cremefarbenen Verteiler; Überfalle und Vorhängeschloss sind ein dunkler Balken über einem senfgelben Block. Spuren: drei cremefarbene Höfe vom Schlüsselabrieb von 60 x 84 mm, ein petrolfarbener Marker-Zickzack, eine dunkle Reifenspur, eine orangefarbene Trittdelle und Hebelspur, cremefarbene Kleberreste an Tür 1 und an der Seite, zwei Lenkerspuren und ein Pedalkratzer von 10 mm, zwei Schmutzkeile unter der Haube, drei cremefarbene Vogelkleckse und eine senfgelbe Flechte auf der Haube, drei senfgelbe Anzeigezeilen."),
        ("Anchor rods in the concrete, the moss at the foot, the second pedal scratch and the loose scratches of the side, the display haze, the dirt on the roof edge, door gaskets, wiring.", "Ankerstangen im Beton, das Moos am Fuss, der zweite Pedalkratzer und die losen Kratzer der Seite, der Schleier der Anzeige, der Schmutz an der Dachkante, Türdichtungen, Verdrahtung."))
    modelled = decisions(
        ("The same cut-out in the round: 73 unlit solids, every door with its hinge, lock and marks on its own bone, the lockers open behind them.", "Derselbe Scherenschnitt als Körper: 73 unbeleuchtete Volumen, jede Tür mit Band, Schloss und Spuren am eigenen Knochen, dahinter die offenen Fächer."),
        ("Walls, frame, floors, doors and cap are side outlines pushed across the pillar; bezel, pane, locks, plates and marks are short lofts lying on the front or the side; nuts and hinge barrels are round stacks.", "Wände, Rahmen, Böden, Türen und Haube sind quer durch die Säule geschobene Seitenumrisse; Blende, Scheibe, Schlösser, Schilder und Spuren sind kurze Lofts auf der Front oder der Seite; Muttern und Bandrollen sind runde Stapel."),
        ("Key wear, plates, scuffs and residue are 4 mm proud of their sheet, the marker tag is a 10 mm round bar, droppings and lichen are 8 mm lenses.", "Schlüsselabrieb, Schilder, Spuren und Reste stehen 4 mm vor ihrem Blech, das Marker-Tag ist ein 10 mm runder Stab, Kleckse und Flechte sind 8-mm-Linsen."),
        ("Everything the drawing of this scale omits; chargers, batteries and the leaning bicycle are loads only.", "Alles, was die Zeichnung dieses Massstabs weglässt; Ladegeräte, Akkus und das angelehnte Velo sind nur Lasten."))
    f.write(drawn, modelled, NOTES)



def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    f.slab("foundation", "footing", [(-.25, -.6), (.25, -.6), (.25, 0), (-.25, 0)], -.3, .3, CR, CONCRETE, order(-.3, .25, 0), role="detail")
    f.slab("base-plate", "pillar", [(-.115, 0), (.13, 0), (.13, .02), (-.115, .02)], -.215, .215, BB, STEEL, order(-.215, .13, .02))
    for tag, a, b in [("near", -.18, -.16), ("far", .16, .18)]:
        f.slab(f"side-wall-{tag}", "pillar", [(-.1, .02), (.13, .02), (.13, 1.52), (-.13, 1.52)], a, b, TE, STEEL, order(a, .13, 1.52))
    f.slab("back-wall", "pillar", [(-.1, .02), (-.08, .02), (-.11, 1.52), (-.13, 1.52)], -.16, .16, TE, STEEL, order(-.16, -.08, 1.52))
    f.slab("locker-shadow", "pillar", [(-.08, .03), (-.065, .03), (-.095, 1.51), (-.11, 1.51)], -.16, .16, BB, STEEL, order(-.16, -.065, 1.51))
    for tag, a, b in [("near", -.16, -.14), ("far", .14, .16)]:
        f.slab(f"frame-stile-{tag}", "pillar", [(.11, .02), (.13, .02), (.13, 1.52), (.11, 1.52)], a, b, TE, STEEL, order(a, .13, 1.52))
    for i, (y0, y1) in enumerate([(.02, .045), (.315, .365), (.555, .605), (.795, .845), (1.035, 1.085), (1.275, 1.52)]):
        f.slab(f"frame-rail-{i + 1}", "pillar", [(.11, y0), (.13, y0), (.13, y1), (.11, y1)], -.14, .14, TE, STEEL, order(-.14, .13, y1))
    for i, y in enumerate([.33, .57, .81, 1.05, 1.29]):
        f.slab(f"locker-floor-{i + 1}", "pillar", [(-.07 - .02 * y, y), (.11, y), (.11, y + .02), (-.07 - .02 * y, y + .02)], -.16, .16, MU, STEEL, order(-.16, .11, y + .02))
    for i, y in enumerate([.46, .7, .94, 1.18]):
        f.slab(f"socket-{i + 1}", "pillar", [(-.072 - .02 * y, y - .045), (-.03, y - .045), (-.03, y + .045), (-.072 - .02 * y, y + .045)], -.045, .045, CR, POLYMER, order(-.045, -.03, y + .045), role="detail")
    f.slab("distribution-board", "pillar", [(-.068, .07), (-.01, .07), (-.01, .29), (-.074, .29)], -.11, .11, CR, POLYMER, order(-.11, -.01, .29), role="detail")
    f.slab("cap", "pillar", [(-.145, 1.52), (.165, 1.52), (.165, 1.575), (-.145, 1.545)], -.195, .195, OR, STEEL, order(-.195, .165, 1.575))
    badge(f, "display-bezel", "pillar", .13, .145, 1.415, 0, .072, .112, 5, BB, STEEL)
    badge(f, "display-pane", "pillar", .145, .153, 1.415, -.02, .05, .072, 4, CR, PANE, role="detail", slender=True)
    badge(f, "reader-field", "pillar", .145, .155, 1.415, .083, .02, .018, 2, MU, STEEL, slender=True)
    for bone, y0, y1, ink, material in [("service-door", .025, .335, MU, STEEL), ("locker-door-1", .345, .575, MU, STEEL), ("locker-door-2", .585, .815, MU, STEEL), ("locker-door-3", .825, 1.055, OR, GALV), ("locker-door-4", 1.065, 1.295, MU, STEEL)]:
        f.slab(bone, bone, [(.13, y0), (.15, y0), (.15, y1), (.13, y1)], -.168, .164, ink, material, order(-.168, .15, y1))
        mid = (y0 + y1) / 2
        if bone == "locker-door-3":
            badge(f, f"{bone}-padlock", bone, .15, .165, mid, -.136, .026, .02, 5, BB, GALV)
        else:
            badge(f, f"{bone}-lock", bone, .15, .162, mid, -.138, .016, .016, 14, BB, STEEL, slender=True)
    f.path("marker-tag", "service-door", [(.156, .12, -.09, .008), (.156, .235, -.01, .009), (.156, .13, .07, .008)], TE, STEEL, order(-.09, .164, .235), role="texture", slender=True)
    badge(f, "tyre-scuff", "service-door", .15, .158, .267, 0, .015, .15, 2, BB, STEEL, role="texture", slender=True)
    badge(f, "kick-dent", "service-door", .15, .158, .07, 0, .022, .07, 2, OR, STEEL, role="texture", slender=True)
    badge(f, "sticker-residue", "locker-door-1", .15, .158, .413, .05, .035, .04, 14, CR, STEEL, role="detail", slender=True)
    patch(f, "handlebar-scuff", "pillar", -.188, -.18, 0, 1.005, .1, .015, 2, BB, STEEL, role="texture", slender=True)
    f.orb("lichen", "pillar", (-.08, 1.556, -.12), (.03, .006, .04), MU, STEEL, order(-.16, -.05, 1.59), role="texture")
    drawn = decisions(
        ("Poster cut: the teal cabinet with the raked back under the burnt-orange wedge cap, five mustard doors with the burnt-orange replacement, one brown-black lock square per door, the television display in its dark bezel with a mustard reader dot, the cream foundation.", "Plakatschnitt: der petrolfarbene Schrank mit geneigter Rückwand unter der gebranntorangen Keilhaube, fünf senfgelbe Türen mit der gebranntorangen Ersatztür, ein braunschwarzes Schlossquadrat je Tür, die Fernsehanzeige in dunkler Blende mit senfgelbem Leserpunkt, das cremefarbene Fundament."),
        ("Envelope 0.6 x 0.5 x 2.175 m. Thickened to the 20 mm minimum: base plate (from 10 mm), walls, stiles, rails and floors (from 2 mm), door trays (from 18 mm); the back rakes from 260 to 230 mm; locks are 32 mm squares instead of 26 mm, the padlock block 40 x 52 mm.", "Hüllmass 0,6 x 0,5 x 2,175 m. Auf das Mindestmass von 20 mm verstärkt: Fussplatte (von 10 mm), Wände, Pfosten, Riegel und Böden (von 2 mm), Türwannen (von 18 mm); die Rückwand neigt sich von 260 auf 230 mm; die Schlösser sind Quadrate von 32 mm statt 26 mm, der Schlossblock misst 40 x 52 mm."),
        ("Against 1:50: anchor nuts, hinge barrels, number plates, key-wear halos, display rows and the cut of the cap fascia are dropped; hasp and padlock are one dark block; the marker tag loses one stroke and is 16 mm wide, tyre scuff and kick dent are 30 and 44 mm high, the two handlebar scuffs are one of 30 mm; the lichen is 60 x 80 mm.", "Gegenüber 1:50: Ankermuttern, Bandrollen, Nummernschilder, Abriebhöfe, Anzeigezeilen und die gebrochene Kante der Haubenblende entfallen; Überfalle und Vorhängeschloss sind ein dunkler Block; das Marker-Tag verliert einen Strich und ist 16 mm breit, Reifenspur und Trittdelle sind 30 und 44 mm hoch, die zwei Lenkerspuren sind eine von 30 mm; die Flechte misst 60 x 80 mm."),
        ("Pedal scratch, pry mark, dirt runs, bird droppings, the sticker residue on the side.", "Pedalkratzer, Hebelspur, Schmutzläufe, Vogelkleckse, der Kleberrest an der Seite."))
    modelled = decisions(
        ("The poster cut in the round: 44 unlit solids, the doors on their hinge bones before open lockers.", "Der Plakatschnitt als Körper: 44 unbeleuchtete Volumen, die Türen an ihren Bandknochen vor offenen Fächern."),
        ("Side outlines pushed across the pillar for foundation, plate, walls, frame, floors, sockets, doors and cap; short lofts for bezel, pane, reader, locks and marks.", "Quer durch die Säule geschobene Seitenumrisse für Fundament, Platte, Wände, Rahmen, Böden, Steckdosen, Türen und Haube; kurze Lofts für Blende, Scheibe, Leser, Schlösser und Spuren."),
        ("Marks stand 8 mm proud of their sheet, the marker tag is a 16 mm round bar, the lichen a 12 mm lens.", "Die Spuren stehen 8 mm vor ihrem Blech, das Marker-Tag ist ein 16 mm runder Stab, die Flechte eine 12-mm-Linse."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    f.slab("foundation", "footing", [(-.25, -.6), (.25, -.6), (.25, 0), (-.25, 0)], -.3, .3, CR, CONCRETE, order(-.3, .25, 0), role="detail")
    f.slab("base-skirt", "pillar", [(-.13, 0), (.13, 0), (.13, .05), (-.1, .05)], -.2, .2, BB, STEEL, order(-.2, .13, .05))
    f.slab("casing", "pillar", [(-.095, .05), (.13, .05), (.13, 1.52), (-.13, 1.52)], -.18, .18, TE, STEEL, order(-.18, .13, 1.52))
    f.slab("cap", "pillar", [(-.145, 1.5), (.165, 1.5), (.165, 1.56), (-.145, 1.54)], -.195, .195, OR, STEEL, order(-.195, .165, 1.56))
    badge(f, "display", "pillar", .13, .16, 1.4, 0, .085, .15, 5, BB, STEEL)
    badge(f, "display-pane", "pillar", .16, .165, 1.4, -.02, .055, .09, 4, CR, PANE, role="detail", slender=True)
    for bone, y0, y1, ink, material in [("service-door", .06, .335, MU, STEEL), ("locker-door-1", .35, .57, MU, STEEL), ("locker-door-2", .59, .81, MU, STEEL), ("locker-door-3", .83, 1.05, OR, GALV), ("locker-door-4", 1.07, 1.29, MU, STEEL)]:
        f.slab(bone, bone, [(.13, y0), (.16, y0), (.16, y1), (.13, y1)], -.168, .164, ink, material, order(-.168, .16, y1))
        badge(f, f"{bone}-lock", bone, .16, .165, (y0 + y1) / 2, -.125, .025, .025, 14, MU if bone == "locker-door-3" else BB, material, slender=True)
    drawn = decisions(
        ("Stencil: a teal raked box on a dark skirt under a burnt-orange wedge cap, five mustard door leaves with the burnt-orange replacement, one lock square each, the dark display head with a cream pane, the cream foundation.", "Schablone: ein petrolfarbener geneigter Kasten auf dunkler Schürze unter einer gebranntorangen Keilhaube, fünf senfgelbe Türblätter mit dem gebranntorangen Ersatzblatt, je ein Schlossquadrat, der dunkle Anzeigekopf mit cremefarbener Scheibe, das cremefarbene Fundament."),
        ("Envelope 0.6 x 0.5 x 2.16 m. Door leaves and the display head are 30 mm thick as in the realistic 1:200; the skirt is 50 mm high (base plate 10 mm), the lock squares 50 mm (26 mm); the cap is a wedge of 40 to 60 mm; the back rakes from 260 to 225 mm.", "Hüllmass 0,6 x 0,5 x 2,16 m. Türblätter und Anzeigekopf sind wie im realistischen 1:200 30 mm stark; die Schürze ist 50 mm hoch (Fussplatte 10 mm), die Schlossquadrate messen 50 mm (26 mm); die Haube ist ein Keil von 40 bis 60 mm; die Rückwand neigt sich von 260 auf 225 mm."),
        ("Against 1:100: walls, frame, floors, shadow plate, sockets and enclosure are one closed casing; the bezel becomes a display head as wide as the doors and the reader dot is dropped; the padlock becomes the one mustard square among dark ones.", "Gegenüber 1:100: Wände, Rahmen, Böden, Schattenplatte, Steckdosen und Verteiler sind ein geschlossenes Gehäuse; die Blende wird zum Anzeigekopf in Türbreite, der Leserpunkt entfällt; das Vorhängeschloss wird zum einen senfgelben Quadrat unter dunklen."),
        ("Marker tag, tyre scuff, kick dent, sticker residue, handlebar scuff, lichen: every trace below 50 mm.", "Marker-Tag, Reifenspur, Trittdelle, Kleberrest, Lenkerspur, Flechte: jede Spur unter 50 mm."))
    modelled = decisions(
        ("The stencil in the round: 16 unlit solids, the door leaves still on their hinge bones.", "Die Schablone als Körper: 16 unbeleuchtete Volumen, die Türblätter weiterhin an ihren Bandknochen."),
        ("Side outlines pushed across the pillar for foundation, skirt, casing, doors and cap; short lofts for display head, pane and lock squares.", "Quer durch die Säule geschobene Seitenumrisse für Fundament, Schürze, Gehäuse, Türen und Haube; kurze Lofts für Anzeigekopf, Scheibe und Schlossquadrate."),
        ("The casing is solid, so an open door shows a teal front instead of a locker; pane and lock squares stand 5 mm proud.", "Das Gehäuse ist voll, eine offene Tür zeigt deshalb eine petrolfarbene Front statt eines Fachs; Scheibe und Schlossquadrate stehen 5 mm vor."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    f.slab("foundation", "footing", [(-.25, -.6), (.25, -.6), (.25, 0), (-.25, 0)], -.3, .3, CR, CONCRETE, order(-.3, .25, 0), role="detail", pen=.1)
    f.slab("casing", "pillar", [(-.09, 0), (.08, 0), (.08, 1.3), (.16, 1.3), (.16, 1.48), (-.13, 1.48)], -.18, .18, TE, STEEL, order(-.18, .16, 1.48))
    for id, y0, y1, ink, material in [("doors-lower", 0, .82, MU, STEEL), ("door-replaced", .82, 1.06, OR, GALV), ("door-upper", 1.06, 1.3, MU, STEEL)]:
        f.slab(id, "pillar", [(.08, y0), (.16, y0), (.16, y1), (.08, y1)], -.18, .18, ink, material, order(-.18, .16, y1))
    f.slab("cap", "pillar", [(-.13, 1.48), (.16, 1.48), (.16, 1.56), (-.13, 1.56)], -.18, .18, OR, STEEL, order(-.18, .16, 1.56))
    drawn = decisions(
        ("Pictogram: a teal needle box with a raked back and a burnt-orange head, its front a mustard band with one burnt-orange field, on the cream foundation.", "Piktogramm: ein petrolfarbener Nadelkasten mit geneigter Rückwand und gebranntorangem Kopf, die Front ein senfgelbes Band mit einem gebranntorangen Feld, auf dem cremefarbenen Fundament."),
        ("Envelope 0.6 x 0.5 x 2.16 m. Widened as the realistic 1:500 states: the block is 0.29 x 0.36 m with the doors taken in, the head 80 mm high; the front band is 80 mm deep; the back rakes from 290 to 250 mm.", "Hüllmass 0,6 x 0,5 x 2,16 m. Verbreitert wie im realistischen 1:500: der Block misst 0,29 x 0,36 m mit eingerechneten Türen, der Kopf ist 80 mm hoch; das Frontband ist 80 mm tief; die Rückwand neigt sich von 290 auf 250 mm."),
        ("Against 1:200: the five leaves are three fields of the front band (service door with lockers 1 and 2, the replacement door of 240 mm, locker 4) on the pillar bone, because the door bones are not drawn at this scale; display head and skirt are merged into the casing, the cap is a flat head.", "Gegenüber 1:200: die fünf Blätter sind drei Felder des Frontbands (Servicetür mit Fächern 1 und 2, die Ersatztür von 240 mm, Fach 4) am Säulenknochen, weil die Türknochen in diesem Massstab nicht gezeichnet werden; Anzeigekopf und Schürze sind im Gehäuse aufgegangen, die Haube ist ein flacher Kopf."),
        ("Lock squares, display pane, the overhang and wedge of the cap; an open door is not shown.", "Schlossquadrate, Anzeigescheibe, Überstand und Keil der Haube; eine offene Tür wird nicht gezeigt."))
    modelled = decisions(
        ("The pictogram in the round: 6 unlit solids.", "Das Piktogramm als Körper: 6 unbeleuchtete Volumen."),
        ("Six side outlines pushed across the pillar; the casing is an L that takes the front band in.", "Sechs quer durch die Säule geschobene Seitenumrisse; das Gehäuse ist ein L, das das Frontband aufnimmt."),
        ("The front band is three blocks of 80 mm depth flush with the casing.", "Das Frontband besteht aus drei 80 mm tiefen Blöcken bündig mit dem Gehäuse."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
