"""☀️ Retro: used solar collector pallet, teal panes in mustard frames racked in a burnt-orange timber cage, one pane fogged, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-solar-collector-pallet.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, blob, decisions
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-solar-collector-pallet", "🧱️components/used-solar-collector-pallet"
FR, ST, CA, CB = "frame", "stack", "collector-a", "collector-b"
WOOD, ALU, SHEET, ABSORBER, GLASS, COPPER, PLASTIC = "softwood", "anodised-aluminium", "aluminium-sheet", "selective-absorber", "solar-glass", "copper", "polyamide"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used solar collector pallet: teal panes in mustard frames stand on edge in a burnt-orange timber cage with a pale brace board on each end; the fogged pane is a cream kidney on collector A only.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der Palette gebrauchter Solarkollektoren gezeichnet: petrolfarbene Scheiben in senfgelben Rahmen stehen hochkant in einem gebranntorangen Holzgestell mit einem hellen Strebenbrett an jedem Ende; die beschlagene Scheibe ist eine cremefarbene Niere nur auf Kollektor A."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (2 - near, ahead, up)


def box(f, id, bone, x0, x1, y0, y1, z0, z1, ink, material, up=None, **kw):
    """📦️ A squared part between hand-set world bounds; `up` states its place in the plan where the tilted collector turns its face upwards."""
    f.slab(id, bone, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], z0, z1, ink, material, order(z0, x1, y1 if up is None else up), **kw)


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.18)
    for tag, z in (("near", -.85), ("mid", 0), ("far", .85)):
        f.slab(f"bearer-{tag}", FR, [(0, .035), (.035, 0), (.825, 0), (.86, .035), (.86, .1), (0, .1)], z - .05, z + .05, OR, WOOD, order(z - .05, .86, .1))
    box(f, "sole-back", FR, .02, .08, .1, .14, -1.13, 1.13, MU, WOOD)
    box(f, "sole-front", FR, .78, .84, .1, .14, -1.13, 1.13, MU, WOOD)
    for tag, x in (("back", .05), ("front", .81)):
        for end, z in (("near", -1.1), ("far", 1.1)):
            f.stack(f"post-{tag}-{end}", FR, [(.14, x, .022, .022, 14), (.7, x, .026, .026, 14), (1.04, x, .03, .03, 14)], OR, WOOD, order(z - .03, x + .03, 1.04), zc=z)
    for end, a, b in (("near", -1.13, -1.07), ("far", 1.07, 1.13)):
        f.slab(f"top-rail-{end}", FR, [(.02, 1.056), (.036, 1.04), (.824, 1.04), (.84, 1.056), (.84, 1.1), (.02, 1.1)], a, b, OR, WOOD, order(a, .84, 1.1))
    f.slab("fence-back", FR, [(.08, .786), (.086, .78), (.12, .78), (.12, .86), (.086, .86), (.08, .854)], -1.13, 1.13, OR, WOOD, order(-1.13, .12, .86))
    f.slab("fence-front", FR, [(.74, .78), (.772, .78), (.777, .785), (.777, .855), (.772, .86), (.74, .86)], -1.13, 1.13, OR, WOOD, order(-1.13, .777, .86))
    box(f, "fence-grain-1", FR, .776, .78, .832, .842, -.92, -.18, BB, WOOD)
    box(f, "fence-grain-2", FR, .776, .78, .8, .81, .1, .78, BB, WOOD)
    f.slab("brace-near", FR, [(.02, .14), (.84, .94), (.84, 1.04), (.02, .24)], -1.147, -1.13, CR, WOOD, order(-1.147, .84, 1.04), role="detail")
    f.slab("brace-far", FR, [(.02, .14), (.84, .94), (.84, 1.04), (.02, .24)], 1.13, 1.147, CR, WOOD, order(1.13, .84, 1.04), role="detail")
    f.slab("brace-grain", FR, [(.2, .355), (.62, .765), (.62, .779), (.2, .369)], -1.15, -1.146, MU, WOOD, order(-1.15, .62, .779))
    for end, a, b in (("near", -1.15, -1.146), ("far", 1.146, 1.15)):
        for tag, x, y in (("low", .05, .219), ("high", .81, .961)):
            f.path(f"nail-{tag}-{end}", FR, [(x, y, a, .011), (x, y, b, .011)], BB, WOOD, order(a, x + .011, y + .011))

    def ring(tag, bone, x, ink):
        box(f, f"{tag}-frame-low", bone, x, x + .09, .1, .127, -1.0, 1.0, ink, ALU, up=1.23)
        box(f, f"{tag}-frame-high", bone, x, x + .09, 1.223, 1.25, -1.0, 1.0, ink, ALU, up=1.25)
        box(f, f"{tag}-frame-near", bone, x, x + .09, .1, 1.25, -1.025, -.998, ink, ALU, up=1.251)
        box(f, f"{tag}-frame-far", bone, x, x + .09, .1, 1.25, .998, 1.025, ink, ALU, up=1.251)

    def stubs(tag, bone, x):
        for end, s in (("near", -1), ("far", 1)):
            for level, y in (("low", .152), ("high", 1.198)):
                f.path(f"{tag}-stub-{level}-{end}", bone, [(x + .045, y, s * 1.02, .012), (x + .045, y, s * 1.039, .012), (x + .045, y, s * 1.043, .021), (x + .045, y, s * 1.06, .019)], OR, COPPER, order(min(s * 1.02, s * 1.06), x + .066, 1.2))

    def pane(tag, bone, x):
        box(f, f"{tag}-pane", bone, x + .05, x + .07, .125, 1.225, -1.0, 1.0, TE, ABSORBER, up=1.2)
        for i, z in enumerate((-.88, -.66, -.44, -.22, 0, .22, .44, .66, .88), 1):
            box(f, f"{tag}-riser-{i}", bone, x + .068, x + .077, .175, 1.175, z - .007, z + .007, MU, COPPER, up=1.21)

    for i, (x, ink) in enumerate(((.12, TE), (.21, MU), (.3, TE), (.39, MU)), 1):
        ring(f"pack-{i}", ST, x, ink)
        stubs(f"pack-{i}", ST, x)
    box(f, "pack-back", ST, .126, .136, .125, 1.225, -1.0, 1.0, CR, SHEET, up=1.19)
    pane("pack-4", ST, .39)
    for tag, bone, x in (("b", CB, .52), ("a", CA, .65)):
        ring(tag, bone, x, MU)
        stubs(tag, bone, x)
        box(f, f"{tag}-back", bone, x + .006, x + .016, .125, 1.225, -1.0, 1.0, CR, SHEET, up=1.19)
        pane(tag, bone, x)
        for side, z in (("near", -.6), ("far", .6)):
            box(f, f"{tag}-rail-{side}", bone, x - .04, x, .112, 1.238, z - .02, z + .02, TE, ALU, up=1.1)
            box(f, f"{tag}-rail-{side}-cap-low", bone, x - .04, x, .1, .113, z - .02, z + .02, BB, PLASTIC, up=1.09)
            box(f, f"{tag}-rail-{side}-cap-high", bone, x - .04, x, 1.237, 1.25, z - .02, z + .02, BB, PLASTIC, up=1.11)
        box(f, f"{tag}-type-plate", bone, x + .02, x + .07, .6, .7, -1.029, -1.024, CR, ALU, role="detail", up=1.252)
    f.board("a-fog", CA, blob([(.05, -.95), (.045, -.4), (.055, .16), (.13, .34), (.235, .21), (.29, -.1), (.42, -.36), (.43, -.72), (.29, -.95)], 7), -.084, -.076, CR, GLASS, (1.5, .734, 1.222))
    f.board("a-fog-drop", CA, blob([(.36, -.2), (.35, -.12), (.4, -.07), (.455, -.12), (.44, -.2)], 6), -.084, -.076, CR, GLASS, (1.5, .734, 1.222))
    f.board("a-dirt", CA, [(.024, -1.0), (.066, -1.0), (.058, -.55), (.074, -.1), (.056, .45), (.078, 1.0), (.024, 1.0)], -.087, -.0835, BB, GLASS, (1.49, .737, 1.224))
    f.board("b-dirt", CB, [(.024, -1.0), (.078, -1.0), (.058, -.4), (.07, .2), (.054, .7), (.066, 1.0), (.024, 1.0)], -.087, -.0835, BB, GLASS, (1.49, .607, 1.224))
    f.board("b-glint-wide", CB, [(.12, .18), (.12, .36), (1.09, .82), (1.09, .64)], -.082, -.076, CR, GLASS, (1.5, .602, 1.222))
    f.board("b-glint-slim", CB, [(.12, .45), (.12, .51), (1.09, .97), (1.09, .91)], -.082, -.076, CR, GLASS, (1.5, .602, 1.222))
    count = len(f.body)
    drawn = decisions(
        ("Six teal panes in thin frames stand on edge like records in a crate: a burnt-orange timber cage with cream brace boards, mustard and teal frame edges in turn, mustard risers behind the glass and the fogged pane of collector A as a cream kidney.", "Sechs petrolfarbene Scheiben in schmalen Rahmen stehen hochkant wie Schallplatten in einer Kiste: ein gebranntoranges Holzgestell mit cremefarbenen Strebenbrettern, senfgelbe und petrolfarbene Rahmenkanten im Wechsel, senfgelbe Steigrohre hinter dem Glas und die beschlagene Scheibe von Kollektor A als cremefarbene Niere."),
        ("Envelope 0.86 x 2.30 x 1.25 m as built. Posts taper from 60 mm under the top rail to 44 mm on the sole, thinned inwards; the bearers are skids with 35 mm raked ends; frame lips 27 mm; the solder caps are knobs of 42 mm instead of 28 mm.", "Hüllmass 0,86 x 2,30 x 1,25 m wie gebaut. Die Pfosten verjüngen sich von 60 mm unter dem Riegel auf 44 mm auf der Schwelle, nach innen; die Lagerhölzer sind Kufen mit 35 mm schrägen Enden; Rahmenlippen 27 mm; die Lötkappen sind Knöpfe von 42 mm statt 28 mm."),
        ("Nine risers of 14 mm stand for nineteen; stub and cap are one waisted knob; glass and absorber are one teal pane 20 mm behind the lip. Traces: the fog with one drop, a wavy dirt band of 40 mm along the lower glass edge of A and B, two grain strokes on the front rail, one on the near brace, four nail heads of 22 mm, blank cream type plates. Collector B carries two diagonal glints, so it stays distinct from A.", "Neun Steigrohre von 14 mm stehen für neunzehn; Stutzen und Kappe sind ein taillierter Knopf; Glas und Absorber sind eine petrolfarbene Scheibe 20 mm hinter der Lippe. Spuren: der Beschlag mit einem Tropfen, ein welliger Schmutzstreifen von 40 mm an der unteren Glaskante von A und B, zwei Maserungsstriche auf dem vorderen Holm, einer auf der vorderen Strebe, vier Nagelköpfe von 22 mm, leere cremefarbene Typenschilder. Kollektor B trägt zwei schräge Glanzstreifen und bleibt so von A unterscheidbar."),
        ("Panes and back sheets inside the pack, which no pose opens; the header pipes, the hollow of the rails, end grain and the wood grain of the other timbers.", "Scheiben und Rückbleche im Inneren des Pakets, das keine Stellung öffnet; die Sammelrohre, der Hohlraum der Schienen, Hirnholz und die Maserung der übrigen Hölzer."))
    modelled = decisions(
        (f"The same cut-out in the round: {count} unlit solids on frame, pack and the two loose collectors, which leave the cage with their rails, stubs and marks.", f"Derselbe Scherenschnitt als Körper: {count} unbeleuchtete Volumen an Gestell, Paket und den zwei losen Kollektoren, die das Gestell mit Schienen, Stutzen und Spuren verlassen."),
        ("Extruded boards and frame members with cut corners, tapered boxy lofts for the posts, waisted round lofts for the capped stubs.", "Extrudierte Bretter und Rahmenprofile mit gebrochenen Ecken, verjüngte kantige Lofts für die Pfosten, taillierte runde Lofts für die verschlossenen Stutzen."),
        ("Each frame is a true ring of four members; the pane lies 20 mm behind its lip, the back sheet 6 mm in. Risers, fog, dirt and glints are plates of 4 to 9 mm that stay below the lip.", "Jeder Rahmen ist ein echter Ring aus vier Profilen; die Scheibe liegt 20 mm hinter der Lippe, das Rückblech 6 mm innen. Steigrohre, Beschlag, Schmutz und Glanz sind Platten von 4 bis 9 mm unterhalb der Lippe."),
        ("No solid for the glass in front of the absorber, the insulation, the panes inside the pack and the hollow of the rails.", "Kein Volumen für das Glas vor dem Absorber, die Dämmung, die Scheiben im Paket und den Hohlraum der Schienen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    for tag, z in (("near", -.85), ("mid", 0), ("far", .85)):
        f.slab(f"bearer-{tag}", FR, [(0, .04), (.05, 0), (.81, 0), (.86, .04), (.86, .1), (0, .1)], z - .05, z + .05, OR, WOOD, order(z - .05, .86, .1))
    box(f, "sole-back", FR, .02, .08, .1, .14, -1.13, 1.13, MU, WOOD)
    box(f, "sole-front", FR, .78, .84, .1, .14, -1.13, 1.13, MU, WOOD)
    for tag, x in (("back", .05), ("front", .81)):
        for end, z in (("near", -1.1), ("far", 1.1)):
            f.stack(f"post-{tag}-{end}", FR, [(.14, x, .023, .023, 14), (1.04, x, .03, .03, 14)], OR, WOOD, order(z - .03, x + .03, 1.04), zc=z)
    box(f, "top-rail-near", FR, .02, .84, 1.04, 1.1, -1.13, -1.07, OR, WOOD)
    box(f, "top-rail-far", FR, .02, .84, 1.04, 1.1, 1.07, 1.13, OR, WOOD)
    box(f, "fence-back", FR, .08, .12, .78, .86, -1.13, 1.13, OR, WOOD)
    box(f, "fence-front", FR, .74, .78, .78, .86, -1.13, 1.13, OR, WOOD)
    f.slab("brace-near", FR, [(.02, .14), (.84, .94), (.84, 1.04), (.02, .24)], -1.15, -1.13, CR, WOOD, order(-1.15, .84, 1.04), role="detail")
    f.slab("brace-far", FR, [(.02, .14), (.84, .94), (.84, 1.04), (.02, .24)], 1.13, 1.15, CR, WOOD, order(1.13, .84, 1.04), role="detail")

    def ring(tag, bone, x):
        box(f, f"{tag}-frame-low", bone, x, x + .09, .1, .135, -.995, .995, MU, ALU, up=1.23)
        box(f, f"{tag}-frame-high", bone, x, x + .09, 1.215, 1.25, -.995, .995, MU, ALU, up=1.25)
        box(f, f"{tag}-frame-near", bone, x, x + .09, .1, 1.25, -1.025, -.99, MU, ALU, up=1.251)
        box(f, f"{tag}-frame-far", bone, x, x + .09, .1, 1.25, .99, 1.025, MU, ALU, up=1.251)
        box(f, f"{tag}-pane", bone, x + .045, x + .065, .13, 1.22, -.995, .995, TE, ABSORBER, up=1.2)
        for i, z in enumerate((-.72, -.36, 0, .36, .72), 1):
            box(f, f"{tag}-riser-{i}", bone, x + .063, x + .073, .2, 1.15, z - .012, z + .012, MU, COPPER, up=1.21)

    def stubs(tag, bone, x):
        for end, a, b in (("near", -1.06, -1.02), ("far", 1.02, 1.06)):
            for level, y in (("low", .16), ("high", 1.19)):
                f.path(f"{tag}-stub-{level}-{end}", bone, [(x + .045, y, a, .023), (x + .045, y, b, .023)], OR, COPPER, order(a, x + .068, 1.2))

    box(f, "pack-back", ST, .12, .13, .135, 1.215, -.99, .99, CR, SHEET)
    box(f, "pack-1", ST, .126, .21, .1, 1.25, -1.025, 1.025, TE, ALU)
    box(f, "pack-2", ST, .21, .3, .1, 1.25, -1.025, 1.025, MU, ALU)
    box(f, "pack-3", ST, .3, .39, .1, 1.25, -1.025, 1.025, TE, ALU)
    ring("pack-4", ST, .39)
    for i, x in enumerate((.12, .21, .3, .39), 1):
        stubs(f"pack-{i}", ST, x)
    for tag, bone, x in (("b", CB, .52), ("a", CA, .65)):
        ring(tag, bone, x)
        stubs(tag, bone, x)
        box(f, f"{tag}-back", bone, x + .008, x + .02, .13, 1.22, -.995, .995, CR, SHEET, up=1.19)
        box(f, f"{tag}-rail-near", bone, x - .04, x, .1, 1.25, -.62, -.58, TE, ALU, up=1.1)
        box(f, f"{tag}-rail-far", bone, x - .04, x, .1, 1.25, .58, .62, TE, ALU, up=1.1)
    f.board("a-fog", CA, blob([(.06, -.94), (.055, -.3), (.07, .24), (.17, .36), (.27, .12), (.42, -.3), (.43, -.74), (.28, -.94)], 5), -.084, -.072, CR, GLASS, (1.5, .734, 1.222))
    f.board("a-dirt", CA, [(.034, .2), (.05, .42), (.085, .7), (.095, .991), (.034, .991)], -.082, -.071, BB, GLASS, (1.49, .732, 1.221))
    f.board("b-glint", CB, [(.12, .24), (.12, .48), (1.08, .9), (1.08, .66)], -.084, -.072, CR, GLASS, (1.5, .604, 1.222))
    count = len(f.body)
    drawn = decisions(
        ("Poster cut: orange cage with one cream brace board per end, a row of teal and mustard edges, teal panes with five mustard risers, one of them with the cream kidney of fog.", "Plakatschnitt: oranges Gestell mit je einem cremefarbenen Strebenbrett pro Ende, eine Reihe petrolfarbener und senfgelber Kanten, petrolfarbene Scheiben mit fünf senfgelben Steigrohren, eine davon mit der cremefarbenen Niere des Beschlags."),
        ("Envelope 0.86 x 2.30 x 1.25 m. Posts taper from 60 to 46 mm; bearer ends are raked over 50 mm; frame lips are 35 mm instead of 25 mm and the capped stubs 46 mm instead of 28 mm, both widened inside the envelope.", "Hüllmass 0,86 x 2,30 x 1,25 m. Die Pfosten verjüngen sich von 60 auf 46 mm; die Enden der Lagerhölzer sind über 50 mm abgeschrägt; Rahmenlippen 35 mm statt 25 mm, verschlossene Stutzen 46 mm statt 28 mm, beides innerhalb der Hülle verbreitert."),
        ("Against 1:50: the three rear collectors of the pack are plain slabs; nine risers became five of 24 mm; a stub is one straight dowel; the fog lost its drop; the two dirt bands are one wedge in the lower right corner of A; the two glints on B are one of 240 mm; timbers have plain edges.", "Gegenüber 1:50: die drei hinteren Kollektoren des Pakets sind einfache Platten; aus neun Steigrohren wurden fünf von 24 mm; ein Stutzen ist ein gerader Dübel; der Beschlag hat keinen Tropfen mehr; die zwei Schmutzstreifen sind ein Keil in der unteren rechten Ecke von A; die zwei Glanzstreifen auf B sind einer von 240 mm; die Hölzer haben glatte Kanten."),
        ("Nail heads, grain strokes, type plates and the end caps of the rails.", "Nagelköpfe, Maserungsstriche, Typenschilder und die Endkappen der Schienen."))
    modelled = decisions(
        (f"The poster cut in the round: {count} unlit solids, both loose collectors on their own bones.", f"Der Plakatschnitt als Körper: {count} unbeleuchtete Volumen, beide losen Kollektoren an ihren eigenen Knochen."),
        ("Extruded timbers and members, tapered lofts for the posts, round dowels for the stubs.", "Extrudierte Hölzer und Profile, verjüngte Lofts für die Pfosten, runde Dübel für die Stutzen."),
        ("Three collectors keep a true ring with the pane 25 mm behind the lip: the front one of the pack and the two loose ones. The marks on the glass are 10 to 12 mm plates below the lip.", "Drei Kollektoren behalten einen echten Ring mit der Scheibe 25 mm hinter der Lippe: der vorderste des Pakets und die zwei losen. Die Spuren auf dem Glas sind 10 bis 12 mm starke Platten unterhalb der Lippe."),
        ("Nails, grain, type plates and rail caps have no solid; the rails are solid bars.", "Nägel, Maserung, Typenschilder und Schienenkappen haben kein Volumen; die Schienen sind volle Stäbe."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for tag, z in (("near", -.85), ("mid", 0), ("far", .85)):
        f.slab(f"bearer-{tag}", FR, [(0, .05), (.06, 0), (.8, 0), (.86, .05), (.86, .1), (0, .1)], z - .06, z + .06, OR, WOOD, order(z - .06, .86, .1))
    box(f, "sole-back", FR, .02, .08, .1, .15, -1.15, 1.15, MU, WOOD)
    box(f, "sole-front", FR, .78, .84, .1, .15, -1.15, 1.15, MU, WOOD)
    for end, z in (("near", -1.11), ("far", 1.11)):
        f.stack(f"post-back-{end}", FR, [(.15, .05, .026, .03, 14), (1.03, .052, .032, .04, 14)], OR, WOOD, order(z - .04, .084, 1.03), zc=z)
        f.stack(f"post-front-{end}", FR, [(.15, .81, .026, .03, 14), (1.03, .808, .032, .04, 14)], OR, WOOD, order(z - .04, .84, 1.03), zc=z)
    box(f, "top-rail-near", FR, .02, .84, 1.03, 1.1, -1.15, -1.07, OR, WOOD)
    box(f, "top-rail-far", FR, .02, .84, 1.03, 1.1, 1.07, 1.15, OR, WOOD)
    box(f, "fence-back", FR, .08, .12, .775, .865, -1.15, 1.15, OR, WOOD)
    box(f, "fence-front", FR, .742, .782, .775, .865, -1.15, 1.15, OR, WOOD)
    f.slab("brace-near", FR, [(.07, .17), (.79, .89), (.79, 1.02), (.07, .3)], -1.13, -1.09, CR, WOOD, order(-1.13, .77, 1.02))
    f.slab("brace-far", FR, [(.07, .17), (.79, .89), (.79, 1.02), (.07, .3)], 1.09, 1.13, CR, WOOD, order(1.09, .77, 1.02))
    box(f, "pack-back", ST, .12, .13, .15, 1.2, -.975, .975, CR, SHEET)
    box(f, "pack-rear", ST, .126, .3, .1, 1.25, -1.025, 1.025, TE, ALU)
    box(f, "pack-front", ST, .3, .472, .1, 1.25, -1.025, 1.025, MU, ALU)
    box(f, "pack-pane", ST, .465, .48, .15, 1.2, -.975, .975, TE, ABSORBER)
    for end, a, b in (("near", -1.06, -1.02), ("far", 1.02, 1.06)):
        box(f, f"pack-stubs-low-{end}", ST, .16, .44, .15, .2, a, b, OR, COPPER)
        box(f, f"pack-stubs-high-{end}", ST, .16, .44, 1.15, 1.2, a, b, OR, COPPER)
    for tag, bone, x in (("b", CB, .52), ("a", CA, .65)):
        box(f, f"{tag}-frame", bone, x + .008, x + .08, .1, 1.25, -1.025, 1.025, MU, ALU)
        box(f, f"{tag}-pane", bone, x + .074, x + .088, .15, 1.2, -.975, .975, TE, ABSORBER, up=1.26)
        box(f, f"{tag}-back", bone, x, x + .012, .15, 1.2, -.975, .975, CR, SHEET, up=1.19)
        box(f, f"{tag}-rail-near", bone, x - .04, x, .1, 1.25, -.625, -.575, TE, ALU, up=1.1)
        box(f, f"{tag}-rail-far", bone, x - .04, x, .1, 1.25, .575, .625, TE, ALU, up=1.1)
        for end, a, b in (("near", -1.06, -1.02), ("far", 1.02, 1.06)):
            box(f, f"{tag}-stub-low-{end}", bone, x + .02, x + .07, .15, .2, a, b, OR, COPPER)
            box(f, f"{tag}-stub-high-{end}", bone, x + .02, x + .07, 1.15, 1.2, a, b, OR, COPPER)
    f.board("a-fog", CA, [(.08, -.93), (.08, .3), (.17, .4), (.29, .18), (.46, -.32), (.46, -.74), (.3, -.93)], -.09, -.086, CR, GLASS, (1.5, .741, 1.27))
    count = len(f.body)
    drawn = decisions(
        ("Stencil: orange cage with a cream diagonal in each end, a teal and mustard pack, two mustard-edged teal panes with their copper dots, and the cream field of fog as the one accent on A.", "Schablone: oranges Gestell mit einer cremefarbenen Diagonale in jedem Ende, ein Paket in Petrol und Senfgelb, zwei petrolfarbene Scheiben mit senfgelbem Rand und ihren Kupferpunkten, dazu das cremefarbene Beschlagfeld als einziger Akzent auf A."),
        ("Envelope 0.86 x 2.30 x 1.25 m. Posts taper from 64 x 80 mm to 52 x 60 mm; fence rails are 90 mm instead of 80 mm high, bearers 120 mm instead of 100 mm wide, frame borders and stubs 50 mm; the brace board is 130 mm instead of 100 mm and lies between the posts.", "Hüllmass 0,86 x 2,30 x 1,25 m. Die Pfosten verjüngen sich von 64 x 80 mm auf 52 x 60 mm; Längsholme 90 mm statt 80 mm hoch, Lagerhölzer 120 mm statt 100 mm breit, Rahmenränder und Stutzen 50 mm; das Strebenbrett ist 130 mm statt 100 mm breit und liegt zwischen den Pfosten."),
        ("Against 1:100: the pack is two slabs of two collectors each; a frame is one slab with a teal field on its face; the four pack stubs of a row are one bar, a loose stub is one 50 mm block; the fog is cut with seven straight snips.", "Gegenüber 1:100: das Paket besteht aus zwei Platten zu je zwei Kollektoren; ein Rahmen ist eine Platte mit petrolfarbenem Feld auf der Vorderseite; die vier Paketstutzen einer Reihe sind ein Balken, ein loser Stutzen ist ein Klotz von 50 mm; der Beschlag ist mit sieben geraden Schnitten geschnitten."),
        ("Risers, the glint on B and the dirt on the glass.", "Steigrohre, der Glanzstreifen auf B und der Schmutz auf dem Glas."))
    modelled = decisions(
        (f"The stencil in the round: {count} unlit solids; the open cage, the air gaps with the rails and both loose collectors stay separate bodies.", f"Die Schablone als Körper: {count} unbeleuchtete Volumen; das offene Gestell, die Luftspalte mit den Schienen und beide losen Kollektoren bleiben eigene Körper."),
        ("Extruded blocks throughout, tapered lofts for the four posts.", "Durchgehend extrudierte Blöcke, verjüngte Lofts für die vier Pfosten."),
        ("Pane and back sheet are plates standing 8 mm proud of the frame slab, the fog lies 2 mm on the pane.", "Scheibe und Rückblech sind Platten, die 8 mm vor der Rahmenplatte stehen, der Beschlag liegt 2 mm auf der Scheibe."),
        ("No recess behind the frame lip, no single collectors inside the pack, no risers.", "Kein Rücksprung hinter der Rahmenlippe, keine einzelnen Kollektoren im Paket, keine Steigrohre."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    box(f, "plinth", FR, 0, .86, 0, .1, -1.15, 1.15, OR, WOOD)
    for end, a, b in (("near", -1.15, -1.06), ("far", 1.06, 1.15)):
        f.slab(f"cage-{end}", FR, [(.02, .1), (.1, .1), (.12, 1.0), (.74, 1.0), (.76, .1), (.84, .1), (.84, 1.1), (.02, 1.1)], a, b, OR, WOOD, order(a, .84, 1.1))
    f.slab("brace-near", FR, [(.09, .14), (.75, .8), (.75, .98), (.09, .32)], -1.14, -1.06, CR, WOOD, order(-1.14, .75, .98))
    f.slab("brace-far", FR, [(.09, .14), (.75, .8), (.75, .98), (.09, .32)], 1.06, 1.14, CR, WOOD, order(1.06, .75, .98))
    box(f, "fence-back", FR, .04, .12, .77, .87, -1.06, 1.06, OR, WOOD)
    box(f, "fence-front", FR, .742, .822, .77, .87, -1.06, 1.06, OR, WOOD)
    box(f, "pack", ST, .12, .468, .1, 1.25, -1.06, 1.06, MU, ALU)
    box(f, "pack-pane", ST, .46, .48, .22, 1.14, -.96, .96, TE, ABSORBER)
    box(f, "b-rails", CB, .48, .535, .1, 1.25, -1.06, 1.06, TE, ALU, views=())
    box(f, "b-frame", CB, .535, .595, .1, 1.25, -1.06, 1.06, MU, ALU, views=())
    box(f, "b-frame", CB, .48, .595, .1, 1.25, -1.06, 1.06, MU, ALU, d3=False)
    box(f, "b-pane", CB, .59, .605, .22, 1.14, -.96, .96, TE, ABSORBER, up=1.251)
    box(f, "a-rails", CA, .61, .665, .1, 1.25, -1.06, 1.06, TE, ALU, views=())
    box(f, "a-frame", CA, .665, .725, .1, 1.25, -1.06, 1.06, MU, ALU, views=())
    box(f, "a-frame", CA, .61, .725, .1, 1.25, -1.06, 1.06, MU, ALU, up=1.255, d3=False)
    box(f, "a-pane", CA, .72, .735, .22, 1.14, -.96, .96, TE, ABSORBER, up=1.26)
    f.board("a-fog", CA, [(.16, -.92), (.16, .36), (.27, .46), (.52, -.3), (.52, -.92)], -.09, -.083, CR, GLASS, (1.5, .741, 1.27))
    count = len(f.body)
    drawn = decisions(
        ("Pictogram: a dark teal pane in an orange cage on a plinth, higher than the cage, with a cream field of fog in its lower left corner and a cream diagonal in each end.", "Piktogramm: eine dunkle petrolfarbene Scheibe in einem orangefarbenen Gestell auf einem Sockel, höher als das Gestell, mit einem cremefarbenen Beschlagfeld in der unteren linken Ecke und einer cremefarbenen Diagonale in jedem Ende."),
        ("Envelope 0.86 x 2.30 x 1.25 m. Cage legs widen from 80 mm at the plinth to 100 mm under the rail, fence rails are 100 mm instead of 80 mm high, the brace board is 180 mm instead of 100 mm high, a loose collector with its rails 125 mm thick and 2.12 m long, with frame borders of 100 to 120 mm instead of 25 mm.", "Hüllmass 0,86 x 2,30 x 1,25 m. Die Gestellbeine verbreitern sich von 80 mm am Sockel auf 100 mm unter dem Riegel, Längsholme 100 mm statt 80 mm hoch, das Strebenbrett 180 mm statt 100 mm hoch, ein loser Kollektor mit seinen Schienen 125 mm dick und 2,12 m lang, mit Rahmenrändern von 100 bis 120 mm statt 25 mm."),
        ("Against 1:200: bearers and soles are one plinth; posts and top rail of an end are one arch; the pack is one mustard block with a teal field; each loose collector is the same mustard frame with a teal field, and only the fog on A tells them apart.", "Gegenüber 1:200: Lagerhölzer und Schwellen sind ein Sockel; Pfosten und Riegel eines Endes sind ein Bügel; das Paket ist ein senfgelber Block mit petrolfarbenem Feld; jeder lose Kollektor ist derselbe senfgelbe Rahmen mit petrolfarbenem Feld, nur der Beschlag auf A unterscheidet die beiden."),
        ("Stubs, back sheets, the air gaps between the collectors and the rails, whose teal edge of 0.11 mm would drown between two key lines: the drawn frame takes in their depth.", "Stutzen, Rückbleche, die Luftspalte zwischen den Kollektoren und die Schienen, deren petrolfarbene Kante von 0,11 mm zwischen zwei Konturen unterginge: der gezeichnete Rahmen nimmt ihre Tiefe auf."))
    modelled = decisions(
        (f"The pictogram in the round: {count} unlit solids, both loose collectors on their own bones.", f"Das Piktogramm als Körper: {count} unbeleuchtete Volumen, beide losen Kollektoren an ihren eigenen Knochen."),
        ("Extruded blocks; each end of the cage is one open arch, so the pack is seen between its legs.", "Extrudierte Blöcke; jedes Ende des Gestells ist ein offener Bügel, sodass man das Paket zwischen den Beinen sieht."),
        ("The rails of a loose collector are one teal layer of 55 mm behind its mustard frame of 60 mm, which parts A from B without a key line. The teal fields stand 10 to 12 mm proud of their frames, the fog 5 mm on the field of A.", "Die Schienen eines losen Kollektors sind eine petrolfarbene Schicht von 55 mm hinter seinem senfgelben Rahmen von 60 mm, die A ohne Kontur von B trennt. Die petrolfarbenen Felder stehen 10 bis 12 mm vor ihren Rahmen, der Beschlag 5 mm auf dem Feld von A."),
        ("No gap under the pack, no single rails, no stubs.", "Kein Spalt unter dem Paket, keine einzelnen Schienen, keine Stutzen."))
    f.write(drawn, modelled)


s50()
s100()
s200()
s500()
