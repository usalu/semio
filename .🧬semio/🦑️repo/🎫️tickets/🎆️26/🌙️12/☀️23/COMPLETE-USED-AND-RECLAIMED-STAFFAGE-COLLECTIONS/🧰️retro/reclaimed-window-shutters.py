"""🪟️ Retro: a pair of reclaimed louvred window shutters stacked on two bearers, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/reclaimed-window-shutters.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "reclaimed-window-shutters", "🧱️components/reclaimed-window-shutters"
ST, SP = "stack", "spacers"
PAINT, BARE, IRON, SOFT = "pine-painted", "pine-bare", "wrought-iron", "softwood"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
FRAME = {"left": OR, "right": TE}
LEAVES = [("left", "leaf-left", "louvres-left", "hinge-left", .06, -1), ("right", "leaf-right", "louvres-right", "hinge-right", .12, 1)]
DOGS = [("left", "dog-left", .55), ("right", "dog-right", .95)]
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the reclaimed window shutters: one burnt-orange leaf with brown-black louvre stripes and one teal leaf with mustard stripes, brown-black strap hinges with rust-orange bolts, one mustard replacement slat and one missing slat, stacked with mustard spacers on two mustard bearers.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Fensterläden gezeichnet: ein orangefarbener Laden mit braunschwarzen und ein petrolfarbener Laden mit senfgelben Lamellenstreifen, braunschwarze Langbänder mit rostorangen Schraubenköpfen, eine senfgelbe Ersatzlamelle und eine fehlende Lamelle, mit senfgelben Leisten auf zwei senfgelben Lagerhölzern gestapelt."}


def order(z, x, y):
    """🧭️ Paint order of a part from its near lateral face (the elevation is seen from -z), its forward and its upper face."""
    return (2 - z, x, y)


def rect(x0, x1, q0, q1, c=0.0):
    """🔲️ A lying rectangle (ahead, across), its four corners cut by `c`."""
    return [(x0, q0 + c), (x0 + c, q0), (x1 - c, q0), (x1, q0 + c), (x1, q1 - c), (x1 - c, q1), (x0 + c, q1), (x0, q1 - c)] if c else [(x0, q0), (x1, q0), (x1, q1), (x0, q1)]


def plank(f, id, bone, outline, y0, y1, ink, material, s=1, **kw):
    """🪵️ A lying plate: outline (ahead, across towards the hinge edge when `s` is the leaf side) between two world heights, on its bone."""
    o = f.rest[bone]["o"]
    world = [(x, s * q) for x, q in outline]
    f.board(id, bone, [(x - o[0], z - o[2]) for x, z in world], y0 - o[1], y1 - o[1], ink, material, order(min(z for _, z in world), max(x for x, _ in world), y1), **kw)


def beam(f, id, bone, outline, z0, z1, ink, material, **kw):
    """🧱️ A cross bar: side outline (ahead, up) swept across the stack."""
    f.slab(id, bone, outline, z0, z1, ink, material, order(z0, max(x for x, _ in outline), max(y for _, y in outline)), **kw)


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    for name, x0 in [("front", .25), ("rear", 1.19)]:
        beam(f, f"bearer-{name}", ST, [(x0, 0), (x0 + .06, 0), (x0 + .06, .05), (x0 + .052, .06), (x0 + .008, .06), (x0, .05)], -.35, .35, MU, SOFT)
        beam(f, f"spacer-{name}", SP, [(x0 + .006, .1), (x0 + .01, .096), (x0 + .05, .096), (x0 + .054, .1), (x0 + .054, .116), (x0 + .05, .12), (x0 + .01, .12), (x0 + .006, .116)], -.3, .3, MU, SOFT)
    for tag, leaf, louvres, hinge, y0, s in LEAVES:
        y1 = y0 + .036
        plank(f, f"stile-hinge-{tag}", leaf, rect(0, 1.5, .205, .275, .006), y0, y1, FRAME[tag], PAINT, s)
        if tag == "left":
            plank(f, "stile-free-left", leaf, [(0, -.205), (0, -.248), (.022, -.252), (.03, -.262), (.041, -.275), (1.494, -.275), (1.5, -.269), (1.5, -.211), (1.494, -.205)], y0, y1, FRAME[tag], PAINT, s)
            plank(f, "horn-break", leaf, [(0, -.248), (.022, -.252), (.03, -.262), (.041, -.275), (.034, -.275), (.024, -.265), (.018, -.258), (0, -.254)], y0 + .004, y1 - .004, CR, BARE, s, role="detail")
        else:
            plank(f, "stile-free-right", leaf, rect(0, 1.5, -.275, -.205, .006), y0, y1, FRAME[tag], PAINT, s)
        for rail, a, b in [("bottom", 0, .11), ("mid", .725, .805), ("top", 1.42, 1.5)]:
            plank(f, f"rail-{rail}-{tag}", leaf, rect(a, b, -.205, .205), y0, y1, FRAME[tag], PAINT, s)
        for field, x0 in [("lower", .1146), ("upper", .8096)]:
            for i in range(12):
                if (tag, field, i) == ("right", "lower", 8):
                    continue
                a = x0 + i * .0503
                new = (tag, field, i) == ("left", "upper", 4)
                ink = MU if new else {"left": (BB, OR), "right": (MU, TE)}[tag][i % 2]
                if (tag, field, i) == ("right", "lower", 7):
                    f.slab("slat-right-lower-08", louvres, [(a + .034, y0 + .0007), (a + .0485, y0 + .0007), (a + .0205, y0 + .0293), (a + .0245, y0 + .0293), (a + .0185, y0 + .0353), (a, y0 + .0353)], -.205, .205, TE, PAINT, (2.205, a + .0525, y0 + .0353))
                    f.slab("gap-shadow", louvres, [(a + .0485, y0 + .0007), (a + .0525, y0 + .0007), (a + .0245, y0 + .0293), (a + .0205, y0 + .0293)], -.205, .205, BB, PAINT, (2.205, a + .0526, y0 + .0354))
                    continue
                f.slab(f"slat-{tag}-{field}-{i + 1:02d}", louvres, [(a + .034, y0 + .0007), (a + .0525, y0 + .0007), (a + .0185, y0 + .0353), (a, y0 + .0353)], -.205, .205, ink, BARE if new else PAINT, (2.205, a + .0525 + i * .0001, y0 + .0353 + i * .0001), role="detail" if new else "body")
        for n, xc in [(1, .055), (2, 1.46)]:
            plank(f, f"band-{tag}-{n}", hinge, [(xc - .02, .283), (xc + .02, .283), (xc + .011, .01), (xc + .019, -.012), (xc, -.056), (xc - .019, -.012), (xc - .011, .01)], y1, y1 + .006, BB, IRON, s)
            f.path(f"eye-{tag}-{n}", hinge, [(xc - .02, y1 - .005, s * .289, .0108), (xc + .02, y1 - .005, s * .289, .0108)], BB, IRON, order(s * .289 - .0108, xc + .02, y1 + .0058))
            for j, q in enumerate([.244, .129, .019]):
                f.orb(f"bolt-{tag}-{n}-{j + 1}", hinge, (xc, y1 + .006, s * q), (.008, .004, .008), OR, IRON, order(s * q - .008, xc + .008, y1 + .01))
        f.path(f"hook-{tag}", hinge, [(.06, y0 - .005, -s * .075, .004), (.06, y0 - .005, -s * .228, .004), (.073, y0 - .005, -s * .248, .004)], BB, IRON, order(min(-s * .071, -s * .254), .079, y0 - .001))
    plank(f, "flake-left-1", "leaf-left", [(.33, .262), (.37, .268), (.41, .258), (.4, .222), (.352, .216)], .096, .098, CR, BARE, -1, role="detail")
    plank(f, "flake-left-2", "leaf-left", [(.74, -.02), (.768, -.008), (.792, -.05), (.782, -.118), (.748, -.1)], .096, .098, CR, BARE, -1, role="detail")
    plank(f, "flake-left-3", "leaf-left", [(1.05, -.218), (1.1, -.212), (1.14, -.24), (1.118, -.264), (1.07, -.258)], .096, .098, CR, BARE, -1, role="detail")
    plank(f, "flake-right-1", "leaf-right", [(1.27, .222), (1.31, .214), (1.36, .23), (1.348, .262), (1.29, .266)], .156, .158, CR, BARE, 1, role="detail")
    plank(f, "flake-right-2", "leaf-right", [(.03, -.09), (.062, -.082), (.09, -.13), (.078, -.198), (.04, -.176)], .156, .158, CR, BARE, 1, role="detail")
    plank(f, "flake-right-3", "leaf-right", [(.58, -.218), (.63, -.212), (.66, -.236), (.648, -.266), (.598, -.26)], .156, .158, CR, BARE, 1, role="detail")
    for tag, leaf, louvres, hinge, y0, s in LEAVES:
        for j, q in enumerate([-.128, -.146, -.164]):
            plank(f, f"pair-mark-{tag}-{j + 1}", leaf, rect(1.438, 1.482, q - .01, q), y0 + .036, y0 + .038, CR, BARE, s, role="detail")
    for tag, bone, xc in DOGS:
        f.path(f"dog-{tag}", bone, [(xc - .071, .101, -.238, .004), (xc - .058, .101, -.227, .005), (xc - .034, .101, -.229, .005), (xc, .101, -.24, .005), (xc + .034, .101, -.251, .005), (xc + .058, .101, -.253, .005), (xc + .071, .101, -.242, .004)], BB, IRON, order(-.258, xc + .075, .106), n=4)
        f.orb(f"dog-hole-{tag}", bone, (xc, .105, -.24), (.005, .003, .005), CR, IRON, order(-.259, xc + .005, .108), role="detail")
    drawn = decisions(
        ("A teal shutter leaf striped mustard lying on a burnt-orange leaf striped brown-black, long brown-black strap hinges with spear points and three rust-orange bolt heads, mustard spacer battens between the leaves and two mustard bearers below; one mustard replacement slat, one missing slat, a broken horn, cream flakes and the pair mark III.", "Ein petrolfarbener, senfgelb gestreifter Laden auf einem orangefarbenen, braunschwarz gestreiften, lange braunschwarze Langbänder mit Speerspitze und drei rostorangen Schraubenköpfen, senfgelbe Leisten zwischen den Läden und zwei senfgelbe Lagerhölzer darunter; eine senfgelbe Ersatzlamelle, eine fehlende Lamelle, ein abgebrochenes Horn, cremefarbene Abplatzungen und das Paarzeichen III."),
        ("Envelope 1.5 x 0.7 x 0.166 m. Twelve slats of 13 x 49 mm at 45 degrees and 50 mm pitch stand for twenty of 9 x 40 mm at 30 mm; the bolt heads are beads of 16 mm (true 13 mm), the storm hooks bars of 8 mm, the dogs S-bars of 8 to 10 mm; bearers are chamfered by 8 mm at the top, spacers by 4 mm, stile ends by 6 mm.", "Hüllmass 1,5 x 0,7 x 0,166 m. Zwölf Lamellen von 13 x 49 mm unter 45 Grad mit 50 mm Teilung stehen für zwanzig von 9 x 40 mm mit 30 mm; die Schraubenköpfe sind Perlen von 16 mm (wahr 13 mm), die Sturmhaken Stäbe von 8 mm, die Ladenhalter S-Stäbe von 8 bis 10 mm; die Lagerhölzer sind oben um 8 mm gefast, die Leisten um 4 mm, die Friesenden um 6 mm."),
        ("The leaves are counterchanged so that they stay two bodies without a contour: the upper alternates mustard and teal slats, the lower brown-black and burnt orange; the missing slat (9th of 12, upper leaf, lower field) is a mustard one, so that its gap of 48 mm lies between two teal slats and shows the dark and orange slats below, and the slat face laid bare by it carries a brown-black shadow, 4 mm thick; the replacement slat (5th of 12, lower leaf, upper field) is mustard; flaked paint is three cream plates of 60 to 110 mm per leaf standing 2 mm proud, clear of the straps; the pair mark is three cream bars of 10 x 44 mm per top rail; the raw break of the horn is a cream sliver; the empty pivot hole of each dog is a cream bead.", "Die Läden sind im Farbtausch gehalten, damit sie ohne Kontur zwei Körper bleiben: am oberen wechseln senfgelbe und petrolfarbene Lamellen, am unteren braunschwarze und orangefarbene; die fehlende Lamelle (9. von 12, oberer Laden, unteres Feld) ist eine senfgelbe, sodass ihre Lücke von 48 mm zwischen zwei petrolfarbenen Lamellen liegt und die dunklen und orangefarbenen Lamellen darunter zeigt, und die dadurch freiliegende Lamellenfläche trägt einen 4 mm starken braunschwarzen Schatten; die Ersatzlamelle (5. von 12, unterer Laden, oberes Feld) ist senfgelb; die Farbabplatzungen sind je Laden drei cremefarbene Platten von 60 bis 110 mm, die 2 mm vorstehen und die Bänder freilassen; das Paarzeichen sind drei cremefarbene Stäbe von 10 x 44 mm je oberem Querfries; der rohe Bruch des Horns ist ein cremefarbener Span; das leere Drehpunktloch jedes Ladenhalters ist eine cremefarbene Perle."),
        ("Slat housings, tenons and their wedges, growth rings of the bearers, screw slots, the staple of the storm hook, the bore of the hinge eye.", "Lamellennuten, Zapfen und ihre Keile, Jahresringe der Lagerhölzer, Schraubenschlitze, die Krampe des Sturmhakens, die Bohrung des Bandauges."))
    modelled = decisions(
        ("The same cut-out in the round: 101 unlit solids on stack, spacers, two leaves, their louvres, their hinges and the two loose dogs.", "Derselbe Scherenschnitt als Körper: 101 unbeleuchtete Volumen an Stapel, Leisten, zwei Läden, ihren Lamellen, ihren Bändern und den zwei losen Ladenhaltern."),
        ("Lying plates for stiles, rails, straps, flakes and marks; slanted bars swept across the leaf for every slat, bearers and spacers swept across the stack; round bars for hinge eyes and hooks, square S-bars for the dogs, beads for the bolt heads.", "Liegende Platten für Friese, Bänder, Abplatzungen und Zeichen; schräge, quer über den Laden gezogene Stäbe für jede Lamelle, quer über den Stapel gezogene Lagerhölzer und Leisten; Rundstäbe für Bandaugen und Haken, vierkantige S-Stäbe für die Ladenhalter, Perlen für die Schraubenköpfe."),
        ("The louvre fields are open between the slats and the missing slat is a through gap of 48 mm; flakes and pair marks stand 2 mm proud of the outer face, the bolt heads 4 mm.", "Die Lamellenfelder sind zwischen den Lamellen offen und die fehlende Lamelle ist eine durchgehende Lücke von 48 mm; Abplatzungen und Paarzeichen stehen 2 mm vor der Aussenfläche, die Schraubenköpfe 4 mm."),
        ("Slat housings, tenons, screw slots and the bore of the hinge eye have no solid.", "Lamellennuten, Zapfen, Schraubenschlitze und die Bohrung des Bandauges haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    for name, x0 in [("front", .25), ("rear", 1.19)]:
        beam(f, f"bearer-{name}", ST, [(x0, 0), (x0 + .06, 0), (x0 + .06, .06), (x0, .06)], -.35, .35, MU, SOFT)
        beam(f, f"spacer-{name}", SP, [(x0 + .006, .096), (x0 + .054, .096), (x0 + .054, .12), (x0 + .006, .12)], -.3, .3, MU, SOFT)
    for tag, leaf, louvres, hinge, y0, s in LEAVES:
        y1 = y0 + .036
        plank(f, f"stile-hinge-{tag}", leaf, rect(0, 1.5, .205, .275), y0, y1, FRAME[tag], PAINT, s)
        plank(f, f"stile-free-{tag}", leaf, [(0, -.205), (0, -.245), (.05, -.275), (1.5, -.275), (1.5, -.205)] if tag == "left" else rect(0, 1.5, -.275, -.205), y0, y1, FRAME[tag], PAINT, s)
        for rail, a, b in [("bottom", 0, .11), ("mid", .725, .805), ("top", 1.42, 1.5)]:
            plank(f, f"rail-{rail}-{tag}", leaf, rect(a, b, -.205, .205), y0, y1, FRAME[tag], PAINT, s)
        for field, x0 in [("lower", .1152), ("upper", .8102)]:
            for i in range(8):
                if (tag, field, i) == ("right", "lower", 5):
                    continue
                a = x0 + i * .07494
                new = (tag, field, i) == ("left", "upper", 2)
                ink = MU if new else {"left": (BB, OR), "right": (TE, MU)}[tag][i % 2]
                if (tag, field, i) == ("right", "lower", 4):
                    f.slab("slat-right-lower-5", louvres, [(a + .034, y0 + .001), (a + .06, y0 + .001), (a + .026, y0 + .035), (a, y0 + .035)], -.205, .205, TE, PAINT, (2.205, a + .08, y0 + .035))
                    f.slab("gap-shadow", louvres, [(a + .06, y0 + .001), (a + .08, y0 + .001), (a + .046, y0 + .035), (a + .026, y0 + .035)], -.205, .205, BB, PAINT, (2.205, a + .0801, y0 + .0351))
                    continue
                f.slab(f"slat-{tag}-{field}-{i + 1}", louvres, [(a + .034, y0 + .001), (a + .08, y0 + .001), (a + .046, y0 + .035), (a, y0 + .035)], -.205, .205, ink, BARE if new else PAINT, (2.205, a + .08 + i * .0001, y0 + .035 + i * .0001), role="detail" if new else "body")
        for n, xc in [(1, .055), (2, 1.46)]:
            plank(f, f"band-{tag}-{n}", hinge, [(xc - .022, .285), (xc + .022, .285), (xc + .019, .11), (xc - .019, .11)], y1 - .006, y1 + .006, BB, IRON, s)
            plank(f, f"band-rust-{tag}-{n}", hinge, [(xc - .019, .11), (xc + .019, .11), (xc + .015, -.041), (xc - .015, -.041)], y1 - .006, y1 + .006, MU if tag == "left" else OR, IRON, s)
            f.path(f"eye-{tag}-{n}", hinge, [(xc - .018, y1 - .0052, s * .289, .0105), (xc + .018, y1 - .0052, s * .289, .0105)], BB, IRON, order(s * .289 - .0105, xc + .018, y1 + .0053))
    plank(f, "flake-left-1", "leaf-left", [(.34, .265), (.43, .258), (.41, .215), (.355, .222)], .096, .099, CR, BARE, -1, role="detail")
    plank(f, "flake-left-2", "leaf-left", [(1.04, -.215), (1.15, -.225), (1.13, -.265), (1.06, -.26)], .096, .099, CR, BARE, -1, role="detail")
    plank(f, "flake-right-1", "leaf-right", [(1.26, .22), (1.38, .215), (1.365, .265), (1.28, .262)], .156, .159, CR, BARE, 1, role="detail")
    plank(f, "flake-right-2", "leaf-right", [(.025, -.09), (.085, -.1), (.08, -.2), (.035, -.18)], .156, .159, CR, BARE, 1, role="detail")
    for tag, bone, xc in DOGS:
        plank(f, f"dog-{tag}", bone, [(xc - .075, -.24), (xc, -.258), (xc + .075, -.24), (xc, -.222)], .096, .108, BB, IRON)
    drawn = decisions(
        ("Poster cut: a teal frame with broad mustard and teal slats over a burnt-orange frame with brown-black and orange slats, eight per field, brown-black straps running out into rust-orange tips (mustard on the orange leaf), mustard spacers and bearers, one mustard replacement slat, one gap, the cut horn and two cream flakes per leaf.", "Plakatschnitt: ein petrolfarbener Rahmen mit breiten senfgelben und petrolfarbenen Lamellen über einem orangefarbenen Rahmen mit braunschwarzen und orangefarbenen Lamellen, acht je Feld, braunschwarze Bänder, die in rostorange Spitzen auslaufen (senfgelb am orangefarbenen Laden), senfgelbe Leisten und Lagerhölzer, eine senfgelbe Ersatzlamelle, eine Lücke, das abgeschnittene Horn und zwei cremefarbene Abplatzungen je Laden."),
        ("Envelope 1.5 x 0.7 x 0.162 m. Eight slats of 32 x 48 mm at 45 degrees and 75 mm pitch per field stand for twenty of 9 x 40 mm (the realistic 1:100 draws thirteen of 16 mm); the straps are wedges from 44 to 30 mm, 12 mm thick (true 6 mm), grown 6 mm into the leaf; the eyes are 21 mm rolls; the dogs are lozenges of 150 x 36 mm, 12 mm thick (true 8 mm).", "Hüllmass 1,5 x 0,7 x 0,162 m. Acht Lamellen von 32 x 48 mm unter 45 Grad mit 75 mm Teilung je Feld stehen für zwanzig von 9 x 40 mm (die realistische Fassung 1:100 zeichnet dreizehn von 16 mm); die Bänder sind Keile von 44 auf 30 mm, 12 mm stark (wahr 6 mm), 6 mm in den Laden gewachsen; die Augen sind Rollen von 21 mm; die Ladenhalter sind Rauten von 150 x 36 mm, 12 mm stark (wahr 8 mm)."),
        ("Against 1:50: slats counted down from twelve to eight per field (missing: 6th of the lower field of the upper leaf, a mustard one between two teal, the bared half of the 5th slat brown-black as its shadow; mustard replacement: 3rd of the upper field of the lower leaf); the spear point and the three bolt heads of a strap become one tip half in rust orange, on the orange leaf in mustard; flakes counted down from three to two per leaf and enlarged to 60 to 120 mm, 3 mm proud; the horn is a straight cut of 30 x 50 mm (true 25 x 40 mm); all chamfers are dropped.", "Gegenüber 1:50: Lamellen von zwölf auf acht je Feld reduziert (fehlend: 6. des unteren Feldes des oberen Ladens, eine senfgelbe zwischen zwei petrolfarbenen, die freiliegende Hälfte der 5. Lamelle braunschwarz als ihr Schatten; senfgelber Ersatz: 3. des oberen Feldes des unteren Ladens); Speerspitze und die drei Schraubenköpfe eines Bandes werden zu einer Spitzenhälfte in Rostorange, am orangefarbenen Laden in Senfgelb; Abplatzungen von drei auf zwei je Laden reduziert und auf 60 bis 120 mm vergrössert, 3 mm vorstehend; das Horn ist ein gerader Schnitt von 30 x 50 mm (wahr 25 x 40 mm); alle Fasen entfallen."),
        ("Storm hooks, bolt heads, pair marks, the raw break face, the pivot holes of the dogs, tenons.", "Sturmhaken, Schraubenköpfe, Paarzeichen, die rohe Bruchfläche, die Drehpunktlöcher der Ladenhalter, Zapfen."))
    modelled = decisions(
        ("The poster cut in the round: 64 unlit solids.", "Der Plakatschnitt als Körper: 64 unbeleuchtete Volumen."),
        ("Lying plates for frame, straps, dogs and flakes, slanted bars for the slats, cross bars for bearers and spacers, round rolls for the hinge eyes.", "Liegende Platten für Rahmen, Bänder, Ladenhalter und Abplatzungen, schräge Stäbe für die Lamellen, Querstäbe für Lagerhölzer und Leisten, runde Rollen für die Bandaugen."),
        ("The fields stay open between the slats, the missing slat is a through gap of 70 mm; black root and coloured tip of a strap are two plates on the hinge bone.", "Die Felder bleiben zwischen den Lamellen offen, die fehlende Lamelle ist eine durchgehende Lücke von 70 mm; schwarze Wurzel und farbige Spitze eines Bandes sind zwei Platten am Bandknochen."),
        ("Hooks, bolt heads, pair marks and the pivot holes have no solid.", "Haken, Schraubenköpfe, Paarzeichen und Drehpunktlöcher haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for name, x0 in [("front", .25), ("rear", 1.19)]:
        beam(f, f"bearer-{name}", ST, [(x0, 0), (x0 + .06, 0), (x0 + .06, .06), (x0, .06)], -.35, .35, MU, SOFT)
        beam(f, f"spacer-{name}", SP, [(x0 + .004, .096), (x0 + .056, .096), (x0 + .056, .12), (x0 + .004, .12)], -.3, .3, MU, SOFT)
    for tag, leaf, louvres, hinge, y0, s in LEAVES:
        y1 = y0 + .036
        plank(f, f"comb-{tag}", leaf, [(0, .275), (1.5, .275), (1.5, -.205), (1.42, -.205), (1.42, .205), (.805, .205), (.805, -.205), (.725, -.205), (.725, .205), (.11, .205), (.11, -.205), (0, -.205)], y0, y1, FRAME[tag], PAINT, s)
        plank(f, f"stile-free-{tag}", leaf, rect(0, 1.5, -.275, -.205), y0, y1, FRAME[tag], PAINT, s)
        if tag == "left":
            plank(f, "panel-left-lower", louvres, rect(.11, .725, -.205, .205), y0 + .005, y0 + .031, BB, PAINT, s)
            plank(f, "panel-left-upper", louvres, rect(.805, 1.42, -.205, .205), y0 + .005, y0 + .031, BB, PAINT, s)
            ribs = [("lower-1", .224, OR), ("lower-2", .388, OR), ("lower-3", .551, OR), ("upper-1", .919, OR), ("upper-2", 1.083, MU), ("upper-3", 1.246, OR)]
        else:
            plank(f, "panel-right-lower-a", louvres, rect(.11, .361, -.205, .205), y0 + .005, y0 + .031, MU, PAINT, s)
            plank(f, "panel-right-lower-b", louvres, rect(.465, .725, -.205, .205), y0 + .005, y0 + .031, MU, PAINT, s)
            plank(f, "gap-shadow-a", louvres, rect(.361, .385, -.205, .205), y0 + .005, y0 + .031, BB, PAINT, s)
            plank(f, "gap-shadow-b", louvres, rect(.441, .465, -.205, .205), y0 + .005, y0 + .031, BB, PAINT, s)
            plank(f, "panel-right-upper", louvres, rect(.805, 1.42, -.205, .205), y0 + .005, y0 + .031, MU, PAINT, s)
            ribs = [("lower-1", .224, TE), ("lower-3", .551, TE), ("upper-1", .919, TE), ("upper-2", 1.083, TE), ("upper-3", 1.246, TE)]
        for name, a, ink in ribs:
            plank(f, f"rib-{tag}-{name}", louvres, rect(a, a + .05, -.205, .205), y0, y1, ink, BARE if ink == MU else PAINT, s, role="detail" if ink == MU else "body")
        for n, x0 in [(1, .03), (2, 1.435)]:
            plank(f, f"strap-{tag}-{n}", hinge, [(x0, .3), (x0 + .05, .3), (x0 + .043, -.041), (x0 + .007, -.041)], y1 - .005, y1 + .006, BB, IRON, s)
    for tag, bone, xc in DOGS:
        plank(f, f"dog-{tag}", bone, rect(xc - .075, xc + .075, -.26, -.22), .096, .108, BB, IRON)
    for shape in f.views["front"]:
        if shape["id"].startswith("rib-"):
            shape["z"] = 1.43
    drawn = decisions(
        ("Stencil: a teal ladder with mustard panels over a burnt-orange ladder with brown-black panels, each field crossed by three ribs in the ink of its frame, four brown-black strap wedges, mustard spacers and bearers; one rib of the orange leaf is mustard, one of the teal leaf is missing with a slot through the panel.", "Schablone: eine petrolfarbene Leiter mit senfgelben Platten über einer orangefarbenen Leiter mit braunschwarzen Platten, jedes Feld mit drei Rippen in der Farbe seines Rahmens, vier braunschwarze Bandkeile, senfgelbe Leisten und Lagerhölzer; eine Rippe des orangefarbenen Ladens ist senfgelb, eine des petrolfarbenen fehlt mit einem Schlitz durch die Platte."),
        ("Envelope 1.5 x 0.7 x 0.162 m. Three ribs of 50 mm at 164 mm pitch stand for the twenty slats of a field; the straps are wedges from 50 to 36 mm (true 40 mm), 11 mm thick with the eye taken in as in the realistic 1:200; the dogs are bars of 150 x 40 mm, 12 mm thick; the spacers are 52 mm wide (true 48 mm) and keep their 24 mm.", "Hüllmass 1,5 x 0,7 x 0,162 m. Drei Rippen von 50 mm mit 164 mm Teilung stehen für die zwanzig Lamellen eines Feldes; die Bänder sind Keile von 50 auf 36 mm (wahr 40 mm), 11 mm stark mit eingeschlossenem Auge wie in der realistischen Fassung 1:200; die Ladenhalter sind Stäbe von 150 x 40 mm, 12 mm stark; die Leisten sind 52 mm breit (wahr 48 mm) und behalten ihre 24 mm."),
        ("Against 1:100: hinge stile and three rails are one comb per leaf; the eight slats of a field are one recessed panel of 26 mm with three ribs; the replacement slat is the mustard middle rib of the upper field of the lower leaf, the missing slat a through slot of 56 mm, its two flanks lined brown-black by 24 mm as its shadow, in place of the middle rib of the lower field of the upper leaf; strap, rust tip and eye are one wedge; the dog is a plain bar.", "Gegenüber 1:100: Bandfries und drei Querfriese sind je Laden ein Kamm; die acht Lamellen eines Feldes sind eine zurückgesetzte Platte von 26 mm mit drei Rippen; die Ersatzlamelle ist die senfgelbe mittlere Rippe des oberen Feldes des unteren Ladens, die fehlende Lamelle ein durchgehender Schlitz von 56 mm, dessen zwei Flanken als Schatten 24 mm breit braunschwarz gefasst sind, anstelle der mittleren Rippe des unteren Feldes des oberen Ladens; Band, Rostspitze und Auge sind ein Keil; der Ladenhalter ist ein gerader Stab."),
        ("The broken horn (25 mm), flaked paint, hooks, bolt heads, pair marks.", "Das abgebrochene Horn (25 mm), Farbabplatzungen, Haken, Schraubenköpfe, Paarzeichen."))
    modelled = decisions(
        ("The stencil in the round: 32 unlit solids.", "Die Schablone als Körper: 32 unbeleuchtete Volumen."),
        ("One comb plate and one stile plate per leaf, recessed panel plates with full-depth ribs on the louvre bones, wedge plates on the hinge bones, cross bars below and between.", "Je Laden eine Kammplatte und eine Friesplatte, zurückgesetzte Feldplatten mit Rippen in voller Tiefe an den Lamellenknochen, Keilplatten an den Bandknochen, Querstäbe darunter und dazwischen."),
        ("The panels lie 5 mm behind both faces of the frame so that the ribs stand out on either side; the slot of the missing slat goes through.", "Die Platten liegen 5 mm hinter beiden Rahmenflächen, sodass die Rippen beidseits vortreten; der Schlitz der fehlenden Lamelle geht durch."),
        ("Horn, flakes, hooks and marks have no solid.", "Horn, Abplatzungen, Haken und Zeichen haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    for name, x0 in [("front", .25), ("rear", 1.19)]:
        beam(f, f"bearer-{name}", ST, [(x0, 0), (x0 + .06, 0), (x0 + .06, .06), (x0, .06)], -.35, .35, MU, SOFT)
    for tag, leaf, louvres, y0, s in [("left", "leaf-left", "louvres-left", .06, -1), ("right", "leaf-right", "louvres-right", .114, 1)]:
        plank(f, f"comb-{tag}", leaf, [(0, .275), (1.5, .275), (1.5, -.175), (1.39, -.175), (1.39, .175), (.815, .175), (.815, -.175), (.715, -.175), (.715, .175), (.12, .175), (.12, -.175), (0, -.175)], y0, y0 + .042, FRAME[tag], PAINT, s)
        plank(f, f"stile-free-{tag}", leaf, rect(0, 1.5, -.275, -.175), y0, y0 + .042, FRAME[tag], PAINT, s)
        plank(f, f"panel-{tag}-lower", louvres, rect(.12, .715, -.175, .175), y0 + .006, y0 + .036, BB if tag == "left" else MU, PAINT, s)
        plank(f, f"panel-{tag}-upper", louvres, rect(.815, 1.39, -.175, .175), y0 + .006, y0 + .036, BB if tag == "left" else MU, PAINT, s)
    drawn = decisions(
        ("Pictogram: a teal ladder with two mustard fields lying on a burnt-orange ladder with two brown-black fields, a slit between them, on two mustard bearers.", "Piktogramm: eine petrolfarbene Leiter mit zwei senfgelben Feldern auf einer orangefarbenen Leiter mit zwei braunschwarzen Feldern, mit einem Schlitz dazwischen, auf zwei senfgelben Lagerhölzern."),
        ("Envelope 1.5 x 0.7 x 0.156 m. Each leaf is 42 mm thick (true 36 mm, the realistic 1:500 draws 48 mm) and leaves a slit of 12 mm for the 24 mm spacers; stiles and the two upper rails are widened to 100 and 110 mm (true 70 and 80 mm), the bottom rail to 120 mm (true 110 mm), all grown into the fields, which shrink to 350 mm width.", "Hüllmass 1,5 x 0,7 x 0,156 m. Jeder Laden ist 42 mm stark (wahr 36 mm, die realistische Fassung 1:500 zeichnet 48 mm) und lässt einen Schlitz von 12 mm für die 24-mm-Leisten; Längsfriese und die zwei oberen Querfriese sind auf 100 und 110 mm verbreitert (wahr 70 und 80 mm), der untere Querfries auf 120 mm (wahr 110 mm), alle in die Felder gewachsen, die auf 350 mm Breite schrumpfen."),
        ("Against 1:200: each field is one panel without ribs; the leaves take in their straps; the frame is one comb and one stile per leaf.", "Gegenüber 1:200: jedes Feld ist eine Platte ohne Rippen; die Läden schliessen ihre Bänder ein; der Rahmen ist je Laden ein Kamm und ein Fries."),
        ("Spacers, dogs, straps, every slat, the missing and the replaced slat.", "Leisten, Ladenhalter, Bänder, jede Lamelle, die fehlende und die ersetzte Lamelle."))
    modelled = decisions(
        ("The pictogram in the round: 10 unlit solids.", "Das Piktogramm als Körper: 10 unbeleuchtete Volumen."),
        ("Comb and stile plates of 42 mm per leaf, panels of 30 mm on the louvre bones, two cross bars.", "Kamm- und Friesplatten von 42 mm je Laden, Platten von 30 mm an den Lamellenknochen, zwei Querstäbe."),
        ("The panels lie 6 mm behind both faces; the two leaves stay two bodies on their own bones with an open slit of 12 mm.", "Die Platten liegen 6 mm hinter beiden Flächen; die zwei Läden bleiben zwei Körper an ihren eigenen Knochen mit einem offenen Schlitz von 12 mm."),
        ("Spacers, dogs and straps have no solid.", "Leisten, Ladenhalter und Bänder haben kein Volumen."))
    f.write(drawn, modelled)


s50()
s100()
s200()
s500()
