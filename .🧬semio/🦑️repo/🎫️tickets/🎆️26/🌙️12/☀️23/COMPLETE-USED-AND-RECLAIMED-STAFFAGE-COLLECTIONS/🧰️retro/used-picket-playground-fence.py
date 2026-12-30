"""🚸️ Retro: used timber picket playground fence with self-closing gate, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-picket-playground-fence.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, arc
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-23"

SLUG, FOLDER = "used-picket-playground-fence", "🧱️components/used-picket-playground-fence"
OLD, FRESH, ZINC, CONCRETE = "pine-weathered", "pine-fresh", "zinc-weathered", "concrete-weathered"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
POSTS = [-3.135, -.545, .545, 3.135]
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used playground fence: a comb of paddle-shaped pickets alternating mustard and burnt orange with one cream replacement, teal posts with pointed heads on mustard anchors, brown-black rails and brace, teal strap hinges.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Spielplatzzauns gezeichnet: ein Kamm paddelförmiger Latten im Wechsel von Senfgelb und Gebranntorange mit einer cremefarbenen Ersatzlatte, petrolfarbene Pfosten mit spitzen Köpfen auf senfgelben Ankern, braunschwarze Riegel und Strebe, petrolfarbene Ladenbänder."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (10 - near, 10 + ahead, 10 + up)


def s50():
    f = Fig(SLUG, FOLDER, 50)

    def picket(id, bone, x, ink, top=.96, foot=.05, material=OLD, lean=0, role="body"):
        w = .031 + .009 * (foot - .05) / .91
        outline = [(x - w, foot), (x + w, foot)] + arc(x, top, .04, .04, 0, 180, 8)
        f.slab(id, bone, [(a + lean * (b - .05), b) for a, b in outline], -.035, -.015, ink, material, order(-.035, x + .04 + lean, top + .04), role=role)

    for n, x in enumerate(POSTS, 1):
        f.slab(f"footing-{n}", f"footing-{n}", [(x - .15, -.78), (x - .13, -.8), (x + .13, -.8), (x + .15, -.78), (x + .15, 0), (x - .15, 0)], -.15, .15, CR, CONCRETE, order(-.15, x + .15, 0), role="detail")
        for tag, a, b in [("n", -.055, -.045), ("f", .045, .055)]:
            f.slab(f"anchor-{n}{tag}", f"footing-{n}", [(x - .03, -.36), (x + .03, -.36), (x + .03, .2), (x + .018, .24), (x - .018, .24), (x - .03, .2)], a, b, MU, ZINC, order(a, x + .03, .24))
        f.slab(f"anchor-{n}w", f"footing-{n}", [(x - .03, .04), (x + .03, .04), (x + .03, .05), (x - .03, .05)], -.045, .045, MU, ZINC, order(-.045, x + .03, .05))
        f.slab(f"post-{n}", f"post-{n}", [(x - .045, .05), (x + .045, .05), (x + .036, 1.0), (x, 1.05), (x - .036, 1.0)], -.045, .045, TE, OLD, order(-.045, x + .045, 1.05))
        f.slab(f"post-check-{n}", f"post-{n}", [(x - .014 + .006 * n, .32), (x - .008 + .006 * n, .32), (x - .005 + .006 * n, .9), (x - .011 + .006 * n, .9)], -.048, -.045, BB, OLD, order(-.048, x + .02, .9), role="detail")
    for tag, bone, a, b in [("a", "field-a", -3.1, -.58), ("b", "field-b", .58, 3.1)]:
        f.slab(f"rail-{tag}-lower", bone, [(a, .265), (b, .265), (b, .335), (a, .335)], -.015, .025, BB, OLD, order(-.015, b, .335))
        f.slab(f"rail-{tag}-upper", bone, [(a, .765), (b, .765), (b, .835), (a, .835)], -.015, .025, BB, OLD, order(-.015, b, .835))
    for i in range(18):
        x = -3.0215 + .139 * i
        mossy = i in (1, 5, 12, 16)
        if i == 10:
            picket("picket-fresh", "pickets-a", x, CR, material=FRESH, role="detail")
        else:
            picket(f"picket-a-{i + 1:02d}", "pickets-a", x, OR if i % 2 else MU, foot=.13 if mossy else .05)
        if mossy:
            f.slab(f"algae-a-{i + 1:02d}", "pickets-a", [(x - .031, .05), (x + .031, .05), (x + .0318, .13), (x - .0318, .13)], -.035, -.015, TE, OLD, order(-.035, x + .032, .13))
    for i in range(18):
        x = .6585 + .139 * i
        mossy = i in (0, 4, 10, 15)
        if i == 6:
            f.slab("picket-chipped", "pickets-b", [(x - .031, .05), (x + .031, .05), (x + .0385, .9), (x + .012, .93), (x - .01, .905), (x - .039, .945)], -.035, -.015, MU, OLD, order(-.035, x + .039, .945))
            f.slab("picket-chip-raw", "pickets-b", [(x + .0385, .9), (x + .039, .916), (x + .012, .946), (x - .01, .921), (x - .039, .961), (x - .039, .945), (x - .01, .905), (x + .012, .93)], -.035, -.015, CR, OLD, order(-.035, x + .039, .961), role="detail")
        elif i == 13:
            picket("picket-leaning", "pickets-b", x, OR, lean=.05)
        else:
            picket(f"picket-b-{i + 1:02d}", "pickets-b", x, OR if i % 2 else MU, foot=.13 if mossy else .05)
        if mossy:
            f.slab(f"algae-b-{i + 1:02d}", "pickets-b", [(x - .031, .05), (x + .031, .05), (x + .0318, .13), (x - .0318, .13)], -.035, -.015, TE, OLD, order(-.035, x + .032, .13))
    f.slab("gate-rail-lower", "gate", [(-.485, .265), (.485, .265), (.485, .335), (-.485, .335)], -.015, .025, BB, OLD, order(-.015, .485, .335))
    f.slab("gate-rail-upper", "gate", [(-.485, .765), (.485, .765), (.485, .835), (-.485, .835)], -.015, .025, BB, OLD, order(-.015, .485, .835))
    f.slab("gate-brace", "gate", [(-.485, .335), (-.4, .335), (.485, .765), (.4, .765)], -.015, .025, BB, OLD, order(-.015, .485, .765))
    for i in range(7):
        x = -.417 + .139 * i
        picket(f"gate-picket-{i + 1}", "gate-pickets", x, MU if i % 2 else OR)
    for i, x in enumerate([-.278, 0, .278]):
        f.slab(f"kick-scuff-{i + 1}", "gate-pickets", [(x - .025, .118), (x + .022, .124), (x + .025, .142), (x - .02, .136)], -.039, -.035, CR, OLD, order(-.039, x + .025, .142), role="detail")
    for tag, y in [("lower", .3), ("upper", .8)]:
        f.slab(f"pintle-plate-{tag}", "post-2", [(-.565, y - .05), (-.555, y - .06), (-.505, y - .06), (-.505, y + .06), (-.555, y + .06), (-.565, y + .05)], -.055, -.045, MU, ZINC, order(-.055, -.505, y + .06))
        f.stack(f"hinge-barrel-{tag}", "post-2", [(y - .06, -.489, .012, .012, 2), (y + .06, -.489, .012, .012, 2)], TE, ZINC, order(-.059, -.477, y + .06), zc=-.047)
        f.slab(f"strap-{tag}", "gate", [(-.485, y - .025), (-.2, y - .012), (-.19, y), (-.2, y + .012), (-.485, y + .025)], -.045, -.035, TE, ZINC, order(-.045, -.19, y + .025))
    f.slab("latch", "gate", [(.385, .775), (.44, .76), (.488, .76), (.488, .82), (.44, .82), (.385, .805)], -.055, -.035, TE, ZINC, order(-.055, .488, .82))
    f.slab("latch-keeper", "post-3", [(.488, .765), (.56, .765), (.552, .815), (.488, .815)], -.055, -.045, MU, ZINC, order(-.055, .56, .815))
    f.slab("rust-run-hinge-lower", "post-2", [(-.548, .14), (-.538, .14), (-.535, .24), (-.551, .24)], -.049, -.045, OR, ZINC, order(-.049, -.535, .24), role="detail")
    f.slab("rust-run-hinge-upper", "post-2", [(-.53, .6), (-.521, .6), (-.518, .74), (-.533, .74)], -.049, -.045, OR, ZINC, order(-.049, -.518, .74), role="detail")
    f.slab("rust-run-keeper", "post-3", [(.528, .67), (.537, .67), (.541, .765), (.524, .765)], -.049, -.045, OR, ZINC, order(-.049, .541, .765), role="detail")
    f.slab("sticker-residue", "post-3", [(.515, .52), (.57, .525), (.572, .6), (.513, .595)], -.049, -.045, CR, OLD, order(-.049, .572, .6), role="detail")
    drawn = decisions(
        ("A comb of 43 paddle-shaped pickets alternating mustard and burnt orange before brown-black rails, four teal posts with pointed heads on mustard anchors, the gate with its brace and two teal strap hinges; one cream replacement picket.", "Ein Kamm aus 43 paddelförmigen Latten im Wechsel von Senfgelb und Gebranntorange vor braunschwarzen Riegeln, vier petrolfarbene Pfosten mit spitzen Köpfen auf senfgelben Ankern, das Tor mit Strebe und zwei petrolfarbenen Ladenbändern; eine cremefarbene Ersatzlatte."),
        ("Envelope 6.57 x 0.3 x 1.85 m. Pickets taper from the 80 mm round head to 62 mm at the foot and posts from 90 mm at the anchor to 72 mm under the point, both thinned inwards; straps taper from 50 to 24 mm; anchor and pintle plates are drawn 10 mm instead of 6 mm.", "Hüllmass 6,57 x 0,3 x 1,85 m. Die Latten verjüngen sich vom 80 mm runden Kopf auf 62 mm am Fuss, die Pfosten von 90 mm am Anker auf 72 mm unter der Spitze, beide nach innen; die Bänder verjüngen sich von 50 auf 24 mm; Anker- und Kloben­platten sind 10 mm statt 6 mm stark."),
        ("The chipped head is a jagged cut with a cream break; the leaning picket is sheared by 50 mm instead of 26 mm; algae are teal feet of 80 mm on eight pickets; drying checks are one dark bar of 6 mm per post, rust runs three orange wedges of 10 to 16 mm, kick scuffs three cream patches of 50 mm, the sticker residue one cream patch.", "Der abgesplitterte Kopf ist ein gezackter Schnitt mit cremefarbenem Bruch; die schiefe Latte ist um 50 mm statt 26 mm geschert; Algen sind petrolfarbene Füsse von 80 mm an acht Latten; Trockenrisse sind ein dunkler Stab von 6 mm je Pfosten, Rostläufe drei orangefarbene Keile von 10 bis 16 mm, Trittspuren drei cremefarbene Flecken von 50 mm, der Kleberest ein cremefarbener Fleck."),
        ("Anchor bolts, screw heads, grain lines, concrete stipple, the second check of each post, the latch lever.", "Ankerbolzen, Schraubenköpfe, Maserung, Betonpunktierung, der zweite Riss je Pfosten, der Fallenhebel."))
    modelled = decisions(
        ("The same cut-out in the round: 98 unlit solids, every picket its own plate on the bone of its row, the gate on its hinge axis.", "Derselbe Scherenschnitt als Körper: 98 unbeleuchtete Volumen, jede Latte eine eigene Platte am Knochen ihrer Reihe, das Tor an seiner Bandachse."),
        ("Every part is an elevation outline extruded across the fence; pickets 20 mm, rails 40 mm, posts 90 mm deep.", "Jedes Teil ist ein über den Zaun extrudierter Ansichtsumriss; Latten 20 mm, Riegel 40 mm, Pfosten 90 mm tief."),
        ("Hinge barrels are 24 mm cylinders; rust runs, checks, scuffs and sticker are 3 to 4 mm plates proud of their timber.", "Die Bandrollen sind 24-mm-Zylinder; Rostläufe, Risse, Trittspuren und Kleberest sind 3 bis 4 mm starke Platten vor ihrem Holz."),
        ("Bolts, screws and the latch lever have no solid.", "Bolzen, Schrauben und Fallenhebel haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100)

    def picket(id, bone, x, ink, foot=.05, material=OLD, role="body"):
        f.slab(id, bone, [(x - .035, foot), (x + .035, foot), (x + .045, .95), (x + .02, 1.0), (x - .02, 1.0), (x - .045, .95)], -.035, -.015, ink, material, order(-.035, x + .045, 1.0), role=role)

    for n, x in enumerate(POSTS, 1):
        f.slab(f"footing-{n}", f"footing-{n}", [(x - .15, -.8), (x + .15, -.8), (x + .15, 0), (x - .15, 0)], -.15, .15, CR, CONCRETE, order(-.15, x + .15, 0), role="detail")
        for tag, a, b in [("n", -.065, -.045), ("f", .045, .065)]:
            f.slab(f"anchor-{n}{tag}", f"footing-{n}", [(x - .03, -.36), (x + .03, -.36), (x + .03, .24), (x - .03, .24)], a, b, MU, ZINC, order(a, x + .03, .24))
        f.slab(f"post-{n}", f"post-{n}", [(x - .045, .05), (x + .045, .05), (x + .035, .99), (x, 1.05), (x - .035, .99)], -.045, .045, TE, OLD, order(-.045, x + .045, 1.05))
    for n, x in [(1, -3.135), (4, 3.135)]:
        f.slab(f"post-check-{n}", f"post-{n}", [(x - .005, .3), (x + .005, .3), (x + .005, .86), (x - .005, .86)], -.05, -.045, BB, OLD, order(-.05, x + .005, .86), role="detail")
    for tag, bone, a, b in [("a", "field-a", -3.1, -.58), ("b", "field-b", .58, 3.1)]:
        f.slab(f"rail-{tag}-lower", bone, [(a, .265), (b, .265), (b, .335), (a, .335)], -.015, .025, BB, OLD, order(-.015, b, .335))
        f.slab(f"rail-{tag}-upper", bone, [(a, .765), (b, .765), (b, .835), (a, .835)], -.015, .025, BB, OLD, order(-.015, b, .835))
    for i in range(15):
        x = -3.0165 + .16807 * i
        mossy = i in (2, 11)
        if i == 9:
            picket("picket-fresh", "pickets-a", x, CR, material=FRESH, role="detail")
        else:
            picket(f"picket-a-{i + 1:02d}", "pickets-a", x, OR if i % 2 else MU, foot=.15 if mossy else .05)
        if mossy:
            f.slab(f"algae-a-{i + 1:02d}", "pickets-a", [(x - .035, .05), (x + .035, .05), (x + .036, .15), (x - .036, .15)], -.035, -.015, TE, OLD, order(-.035, x + .036, .15))
    for i in range(15):
        x = .6635 + .16807 * i
        mossy = i in (3, 12)
        if i == 5:
            f.slab("picket-chipped", "pickets-b", [(x - .035, .05), (x + .035, .05), (x + .0445, .9), (x - .045, .94)], -.035, -.015, MU, OLD, order(-.035, x + .045, .94))
            f.slab("picket-chip-raw", "pickets-b", [(x + .0445, .9), (x + .045, .93), (x - .045, .97), (x - .045, .94)], -.035, -.015, CR, OLD, order(-.035, x + .045, .97), role="detail")
        else:
            picket(f"picket-b-{i + 1:02d}", "pickets-b", x, OR if i % 2 else MU, foot=.15 if mossy else .05)
        if mossy:
            f.slab(f"algae-b-{i + 1:02d}", "pickets-b", [(x - .035, .05), (x + .035, .05), (x + .036, .15), (x - .036, .15)], -.035, -.015, TE, OLD, order(-.035, x + .036, .15))
    f.slab("gate-rail-lower", "gate", [(-.485, .265), (.485, .265), (.485, .335), (-.485, .335)], -.015, .025, BB, OLD, order(-.015, .485, .335))
    f.slab("gate-rail-upper", "gate", [(-.485, .765), (.485, .765), (.485, .835), (-.485, .835)], -.015, .025, BB, OLD, order(-.015, .485, .835))
    f.slab("gate-brace", "gate", [(-.485, .335), (-.395, .335), (.485, .765), (.395, .765)], -.015, .025, BB, OLD, order(-.015, .485, .765))
    for i in range(6):
        picket(f"gate-picket-{i + 1}", "gate-pickets", -.4175 + .167 * i, MU if i % 2 else OR)
    f.slab("kick-scuff", "gate-pickets", [(-.03, .11), (.03, .12), (.03, .15), (-.03, .14)], -.041, -.035, CR, OLD, order(-.041, .03, .15), role="detail")
    for tag, y in [("lower", .3), ("upper", .8)]:
        f.slab(f"hinge-{tag}", "post-2", [(-.56, y - .06), (-.477, y - .06), (-.477, y + .06), (-.56, y + .06)], -.069, -.045, TE, ZINC, order(-.069, -.477, y + .06))
        f.slab(f"strap-{tag}", "gate", [(-.477, y - .025), (-.2, y - .015), (-.2, y + .015), (-.477, y + .025)], -.055, -.035, TE, ZINC, order(-.055, -.2, y + .025))
    f.slab("latch", "gate", [(.385, .76), (.488, .76), (.488, .82), (.385, .82)], -.055, -.035, TE, ZINC, order(-.055, .488, .82))
    f.slab("latch-keeper", "post-3", [(.488, .76), (.56, .76), (.56, .82), (.488, .82)], -.065, -.045, MU, ZINC, order(-.065, .56, .82))
    f.slab("rust-run-hinge", "post-2", [(-.55, .12), (-.53, .12), (-.525, .24), (-.555, .24)], -.051, -.045, OR, ZINC, order(-.051, -.525, .24), role="detail")
    f.slab("rust-run-keeper", "post-3", [(.522, .64), (.542, .64), (.547, .76), (.517, .76)], -.051, -.045, OR, ZINC, order(-.051, .547, .76), role="detail")
    f.slab("sticker-residue", "post-3", [(.513, .5), (.573, .5), (.573, .59), (.513, .59)], -.051, -.045, CR, OLD, order(-.051, .573, .59), role="detail")
    drawn = decisions(
        ("Poster cut: 36 pickets with cut heads alternating mustard and burnt orange before dark rails, teal pointed posts on mustard anchors, gate with brace and teal straps, one cream replacement.", "Plakatschnitt: 36 Latten mit geschnittenen Köpfen im Wechsel von Senfgelb und Gebranntorange vor dunklen Riegeln, petrolfarbene spitze Pfosten auf senfgelben Ankern, Tor mit Strebe und petrolfarbenen Bändern, eine cremefarbene Ersatzlatte."),
        ("Envelope 6.57 x 0.3 x 1.85 m. Pickets are 90 mm at the head and 70 mm at the foot with a gap of 78 mm; posts taper from 90 to 70 mm; anchor plates, straps and latch are drawn 20 mm thick.", "Hüllmass 6,57 x 0,3 x 1,85 m. Die Latten sind am Kopf 90 mm und am Fuss 70 mm breit bei 78 mm Lücke; die Pfosten verjüngen sich von 90 auf 70 mm; Ankerplatten, Bänder und Falle sind 20 mm stark."),
        ("Against 1:50: the rows are counted down from 18 to 15 pickets per field and from 7 to 6 on the gate, the round head becomes three straight cuts; pintle plate and barrel are one hinge block, the anchor web is in the plates; algae feet counted down from eight to four of 100 mm, checks from four to two of 10 mm, rust runs from three to two of 20 to 30 mm, scuffs from three to one of 60 mm; the chipped head is one slanted cut with a 30 mm cream break.", "Gegenüber 1:50: die Reihen sind von 18 auf 15 Latten je Feld und von 7 auf 6 am Tor reduziert, der runde Kopf wird zu drei geraden Schnitten; Klobenplatte und Bandrolle sind ein Bandblock, der Ankersteg liegt in den Platten; Algenfüsse von acht auf vier mit 100 mm reduziert, Risse von vier auf zwei mit 10 mm, Rostläufe von drei auf zwei mit 20 bis 30 mm, Trittspuren von drei auf eine mit 60 mm; der abgesplitterte Kopf ist ein Schrägschnitt mit 30 mm cremefarbenem Bruch."),
        ("The lean of the one picket, footing chamfers, cut corners of plates.", "Die Schieflage der einen Latte, Fasen der Fundamente, gebrochene Plattenecken."))
    modelled = decisions(
        ("The poster cut in the round: 76 unlit solids.", "Der Plakatschnitt als Körper: 76 unbeleuchtete Volumen."),
        ("Extruded elevation outlines as in the drawing; pickets 20 mm, rails 40 mm, posts 90 mm deep.", "Extrudierte Ansichtsumrisse wie in der Zeichnung; Latten 20 mm, Riegel 40 mm, Pfosten 90 mm tief."),
        ("Hinges are 24 mm blocks; rust runs, checks, scuff and sticker are 5 to 6 mm plates.", "Die Bänder sind 24-mm-Blöcke; Rostläufe, Risse, Trittspur und Kleberest sind 5 bis 6 mm starke Platten."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200)

    def pale(id, bone, x, ink, material=OLD, role="body"):
        f.slab(id, bone, [(x - .05, .05), (x + .05, .05), (x + .06, .94), (x, 1.0), (x - .06, .94)], -.046, -.01, ink, material, order(-.046, x + .06, 1.0), role=role)

    for n, x in enumerate(POSTS, 1):
        f.slab(f"footing-{n}", f"footing-{n}", [(x - .15, -.8), (x + .15, -.8), (x + .15, 0), (x - .15, 0)], -.15, .15, CR, CONCRETE, order(-.15, x + .15, 0), role="detail")
        f.slab(f"shoe-{n}", f"footing-{n}", [(x - .075, 0), (x + .075, 0), (x + .06, .24), (x - .06, .24)], -.06, .06, MU, ZINC, order(-.06, x + .075, .24))
        f.slab(f"post-{n}", f"post-{n}", [(x - .045, .05), (x + .045, .05), (x + .036, .99), (x, 1.05), (x - .036, .99)], -.045, .045, TE, OLD, order(-.045, x + .045, 1.05))
    for tag, bone, a, b in [("a", "field-a", -3.1, -.58), ("b", "field-b", .58, 3.1)]:
        f.slab(f"rail-{tag}-lower", bone, [(a, .265), (b, .265), (b, .335), (a, .335)], -.01, .03, BB, OLD, order(-.01, b, .335))
        f.slab(f"rail-{tag}-upper", bone, [(a, .765), (b, .765), (b, .835), (a, .835)], -.01, .03, BB, OLD, order(-.01, b, .835))
    for i in range(10):
        x = -3.0015 + .25811 * i
        if i == 6:
            pale("pale-fresh", "pickets-a", x, CR, material=FRESH, role="detail")
        else:
            pale(f"pale-a-{i + 1:02d}", "pickets-a", x, OR if i % 2 else MU)
    for i in range(10):
        x = .6785 + .25811 * i
        if i == 3:
            f.slab("pale-chipped", "pickets-b", [(x - .05, .05), (x + .05, .05), (x + .059, .85), (x - .06, .93)], -.046, -.01, OR, OLD, order(-.046, x + .06, .93))
        else:
            pale(f"pale-b-{i + 1:02d}", "pickets-b", x, OR if i % 2 else MU)
    f.slab("gate-rail-lower", "gate", [(-.485, .265), (.485, .265), (.485, .335), (-.485, .335)], -.01, .03, BB, OLD, order(-.01, .485, .335))
    f.slab("gate-rail-upper", "gate", [(-.485, .765), (.485, .765), (.485, .835), (-.485, .835)], -.01, .03, BB, OLD, order(-.01, .485, .835))
    f.slab("gate-brace", "gate", [(-.485, .335), (-.385, .335), (.485, .765), (.385, .765)], -.01, .03, BB, OLD, order(-.01, .485, .765))
    for i, x in enumerate([-.41, -.1367, .1367, .41]):
        pale(f"gate-pale-{i + 1}", "gate-pickets", x, MU if i % 2 else OR)
    for tag, y in [("lower", .3), ("upper", .8)]:
        f.slab(f"strap-{tag}", "gate", [(-.47, y - .025), (-.25, y - .025), (-.22, y), (-.25, y + .025), (-.47, y + .025)], -.082, -.046, TE, ZINC, order(-.082, -.22, y + .025))
    f.slab("latch", "gate", [(.385, .75), (.485, .75), (.485, .83), (.385, .83)], -.082, -.046, TE, ZINC, order(-.082, .485, .83))
    drawn = decisions(
        ("Stencil: 24 pointed pales alternating mustard and burnt orange before dark rails, teal pointed posts in mustard shoes, gate with brace, two teal straps and latch, one cream replacement pale.", "Schablone: 24 spitze Latten im Wechsel von Senfgelb und Gebranntorange vor dunklen Riegeln, petrolfarbene spitze Pfosten in senfgelben Schuhen, Tor mit Strebe, zwei petrolfarbenen Bändern und Falle, eine cremefarbene Ersatzlatte."),
        ("Envelope 6.57 x 0.3 x 1.85 m. Pales are 120 mm at the head and 100 mm at the foot, 36 mm thick, with a gap of 138 mm; straps are 50 mm high and 36 mm thick, the latch 100 x 80 mm; the brace is 100 mm wide.", "Hüllmass 6,57 x 0,3 x 1,85 m. Die Latten sind am Kopf 120 mm und am Fuss 100 mm breit, 36 mm stark, bei 138 mm Lücke; die Bänder sind 50 mm hoch und 36 mm stark, die Falle 100 x 80 mm; die Strebe ist 100 mm breit."),
        ("Against 1:100: rows counted down from 15 to 10 pales per field and from 6 to 4 on the gate with one point instead of three cuts; the H-anchor is one mustard shoe of 150 mm around the post foot; hinge blocks are merged into the straps and the keeper into the latch; the chipped pale is cut 110 mm short without a break piece.", "Gegenüber 1:100: die Reihen sind von 15 auf 10 Latten je Feld und von 6 auf 4 am Tor reduziert, mit einer Spitze statt dreier Schnitte; der H-Anker ist ein senfgelber Schuh von 150 mm um den Pfostenfuss; die Bandblöcke sind in den Bändern aufgegangen, das Schliessblech in der Falle; die abgesplitterte Latte ist ohne Bruchstück um 110 mm gekürzt."),
        ("Algae feet, drying checks, rust runs, kick scuff, sticker residue.", "Algenfüsse, Trockenrisse, Rostläufe, Trittspur, Kleberest."))
    modelled = decisions(
        ("The stencil in the round: 46 unlit solids, the gate still on its hinge axis.", "Die Schablone als Körper: 46 unbeleuchtete Volumen, das Tor weiterhin an seiner Bandachse."),
        ("Extruded outlines: pales 36 mm, rails 40 mm, posts 90 mm and shoes 120 mm deep.", "Extrudierte Umrisse: Latten 36 mm, Riegel 40 mm, Pfosten 90 mm und Schuhe 120 mm tief."),
        ("Straps and latch are 36 mm plates before the pales.", "Bänder und Falle sind 36-mm-Platten vor den Latten."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)

    def pale(id, bone, x, ink, material=OLD, role="body"):
        f.slab(id, bone, [(x - .085, .05), (x + .085, .05), (x + .1, .93), (x, 1.0), (x - .1, .93)], -.09, -.01, ink, material, order(-.09, x + .1, 1.0), role=role)

    for n, x in enumerate(POSTS, 1):
        f.slab(f"footing-{n}", f"footing-{n}", [(x - .15, -.8), (x + .15, -.8), (x + .15, 0), (x - .15, 0)], -.15, .15, CR, CONCRETE, order(-.15, x + .15, 0), role="detail")
        f.slab(f"post-{n}", f"post-{n}", [(x - .05, 0), (x + .05, 0), (x + .04, 1.05), (x - .04, 1.05)], -.05, .05, TE, OLD, order(-.05, x + .05, 1.05))
    for tag, bone, a, b in [("a", "field-a", -3.09, -.59), ("b", "field-b", .59, 3.09)]:
        f.slab(f"rail-{tag}-lower", bone, [(a, .26), (b, .26), (b, .34), (a, .34)], -.01, .07, TE, OLD, order(-.01, b, .34))
        f.slab(f"rail-{tag}-upper", bone, [(a, .76), (b, .76), (b, .84), (a, .84)], -.01, .07, TE, OLD, order(-.01, b, .84))
    for i in range(5):
        x = -2.985 + .5725 * i
        if i == 3:
            pale("pale-fresh", "pickets-a", x, CR, material=FRESH, role="detail")
        else:
            pale(f"pale-a-{i + 1}", "pickets-a", x, OR if i % 2 else MU)
        pale(f"pale-b-{i + 1}", "pickets-b", .695 + .5725 * i, MU if i % 2 else OR)
    f.slab("gate-rail-lower", "gate", [(-.485, .26), (.485, .26), (.485, .34), (-.485, .34)], -.01, .07, TE, OLD, order(-.01, .485, .34))
    f.slab("gate-rail-upper", "gate", [(-.485, .76), (.485, .76), (.485, .84), (-.485, .84)], -.01, .07, TE, OLD, order(-.01, .485, .84))
    pale("gate-pale-1", "gate-pickets", -.385, MU)
    pale("gate-pale-2", "gate-pickets", .385, OR)
    drawn = decisions(
        ("Pictogram: twelve pointed pales in mustard and burnt orange with one cream replacement on a teal ladder of posts and rails, the gate as two pales on two rails.", "Piktogramm: zwölf spitze Latten in Senfgelb und Gebranntorange mit einer cremefarbenen Ersatzlatte auf einer petrolfarbenen Leiter aus Pfosten und Riegeln, das Tor als zwei Latten auf zwei Riegeln."),
        ("Envelope 6.57 x 0.3 x 1.85 m. Widened as the realistic 1:500 states: posts 100 mm tapering to 80 mm, rails 80 x 80 mm, pales 200 mm at the head and 170 mm at the foot, 80 mm thick, with a gap of 373 mm.", "Hüllmass 6,57 x 0,3 x 1,85 m. Verbreitert wie im realistischen 1:500: Pfosten 100 mm, auf 80 mm verjüngt, Riegel 80 x 80 mm, Latten am Kopf 200 mm und am Fuss 170 mm breit, 80 mm stark, bei 373 mm Lücke."),
        ("Against 1:200: rows counted down from 10 to 5 pales per field and from 4 to 2 on the gate; shoes are merged into posts that reach the ground; rails take the teal of the posts, so three inks and cream remain; the replacement pale stays because it is 200 mm wide.", "Gegenüber 1:200: die Reihen sind von 10 auf 5 Latten je Feld und von 4 auf 2 am Tor reduziert; die Schuhe sind in den bis zum Boden reichenden Pfosten aufgegangen; die Riegel übernehmen das Petrol der Pfosten, es bleiben drei Farben und Creme; die Ersatzlatte bleibt, weil sie 200 mm breit ist."),
        ("Brace, straps, latch, the chipped pale, pointed post heads.", "Strebe, Bänder, Falle, die abgesplitterte Latte, spitze Pfostenköpfe."))
    modelled = decisions(
        ("The pictogram in the round: 26 unlit solids.", "Das Piktogramm als Körper: 26 unbeleuchtete Volumen."),
        ("Extruded outlines: pales 80 mm before 80 mm rails, posts 100 mm deep.", "Extrudierte Umrisse: Latten 80 mm vor 80-mm-Riegeln, Pfosten 100 mm tief."),
        ("Pales stand in front of the rails instead of in their plane, so no faces coincide.", "Die Latten stehen vor den Riegeln statt in ihrer Ebene, damit keine Flächen zusammenfallen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
