"""🚰️ Retro: reclaimed pedestal washbasin packed on a half pallet, basin on battens beside its upright pedestal, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/reclaimed-washbasin.md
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

SLUG, FOLDER = "reclaimed-washbasin", "🧱️components/reclaimed-washbasin"
P, B, D, T = "pallet", "basin", "pedestal", "trap"
CHINA, CHROME, WOOD = "vitreous-china", "chrome-brass", "softwood"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the reclaimed washbasin: cream china with a teal belly and teal bowl hollow, teal chrome with mustard heads, a waisted pedestal with a teal foot, timber in mustard, orange and brown-black.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Waschbeckens gezeichnet: cremefarbenes Porzellan mit petrolfarbenem Bauch und petrolfarbener Mulde, petrolfarbenes Chrom mit senfgelben Griffen, eine taillierte Säule mit petrolfarbenem Fuss, Holz in Senfgelb, Orange und Braunschwarz."}


def order(z, x, y):
    """🧭️ Paint order of a part from its near lateral face (the elevation is seen from -z), its forward and its upper face."""
    return (2 - z, x, y)


def under(z, x, y):
    """🧭️ Paint order of a pedestal part: in the plan it stays below the basin that covers it when reinstalled."""
    return (2 - z, x, .19 + .2 * y)


def plate(f, id, bone, outline, y0, y1, ink, material, z, **kw):
    """🍽️ A level plate from a world plan outline (ahead, left) between two world heights, stated in the frame of its bone."""
    o = f.rest[bone]["o"]
    f.board(id, bone, [(x - o[0], w - o[2]) for x, w in outline], y0 - o[1], y1 - o[1], ink, material, z, **kw)


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    for i, (a, b) in enumerate([(-.3, -.2), (-.05, .05), (.2, .3)]):
        plate(f, f"bottom-board-{i}", P, [(0, a + .008), (.008, a), (.792, a), (.8, a + .008), (.8, b - .008), (.792, b), (.008, b), (0, b - .008)], 0, .022, MU, WOOD, order(a, .8, .022))
        for j, x in enumerate([.05, .4, .75]):
            f.stack(f"block-{j}{i}", P, [(.022, x, .044, .044, 7), (.1, x, .05, .05, 7)], OR, WOOD, order(a, x + .05, .1), zc=(a + b) / 2)
    for j, (a, b) in enumerate([(0, .1), (.35, .45), (.7, .8)]):
        f.slab(f"stringer-{j}", P, [(a + .008, .1), (b - .008, .1), (b, .122), (a, .122)], -.3, .3, BB, WOOD, order(-.3, b, .122))
    for i, (a, b, ink) in enumerate([(-.3, -.2, OR), (-.175, -.075, MU), (-.05, .05, OR), (.075, .175, MU), (.2, .3, OR)]):
        plate(f, f"deck-board-{i}", P, [(0, a + .008), (.008, a), (.792, a), (.8, a + .008), (.8, b - .008), (.792, b), (.008, b), (0, b - .008)], .122, .144, ink, WOOD, order(a, .8, .144))
    f.slab("batten-0", P, [(.46, .144), (.52, .144), (.515, .224), (.465, .224)], -.28, .28, BB, WOOD, order(-.28, .52, .224))
    f.slab("batten-1", P, [(.63, .144), (.69, .144), (.685, .224), (.635, .224)], -.28, .28, BB, WOOD, order(-.28, .69, .224))
    f.slab("chock-0", P, [(.002, .144), (.042, .144), (.036, .184), (.008, .184)], -.14, .14, MU, WOOD, order(-.14, .042, .184))
    f.slab("chock-1", P, [(.213, .144), (.253, .144), (.247, .184), (.219, .184)], -.14, .14, MU, WOOD, order(-.14, .253, .184))
    ring = [(.3, -.002), (.3, -.3)] + arc(.55, 0, .23, .3, -90, 90, 16) + [(.3, .3), (.3, .002)] + arc(.575, 0, .165, .235, 179.5, -179.5, 24)
    plate(f, "basin-rim", B, ring, .361, .411, CR, CHINA, order(-.3, .78, .411), role="detail")
    plate(f, "basin-ledge", B, [(.3, -.27), (.388, -.27), (.405, -.24), (.415, -.1), (.418, 0), (.415, .1), (.405, .24), (.388, .27), (.3, .27)], .411, .426, CR, CHINA, order(-.27, .418, .426), role="detail")
    f.stack("basin-bowl", B, [(.221, .575, .075, .1, 2), (.236, .575, .122, .168, 2), (.27, .575, .16, .236, 2.2), (.32, .575, .18, .272, 2.4), (.361, .575, .185, .28, 2.5)], TE, CHINA, order(-.28, .76, .361), fine=2)
    f.stack("waste-flange", B, [(.361, .575, .032, .032, 2), (.366, .575, .03, .03, 2)], MU, CHROME, order(-.032, .607, .366), role="detail")
    f.stack("plug", B, [(.361, .615, .02, .02, 2), (.373, .615, .017, .017, 2)], BB, CHROME, order(.042, .635, .373), role="detail", zc=.062)
    f.path("plug-chain", B, [(.4, .43, 0, .004), (.432, .374, .012, .004), (.52, .366, .04, .004), (.6, .37, .06, .004)], MU, CHROME, order(0, .6, .434), slender=True)
    plate(f, "overflow-slot", B, [(.428, -.03), (.44, -.03), (.44, .03), (.428, .03)], .361, .365, BB, CHINA, order(-.03, .44, .365), role="detail")
    plate(f, "lime-streak", B, [(.478, -.114), (.563, -.028), (.557, -.022), (.462, -.096)], .361, .364, CR, CHINA, order(-.114, .563, .364), role="detail")
    f.slab("wall-sealant", B, [(.3, .426), (.314, .426), (.31, .435), (.3, .435)], -.26, .265, MU, CHINA, order(-.26, .314, .435))
    f.path("rim-craze-0", B, [(.74, .413, -.1, .003), (.748, .413, -.08, .003), (.752, .413, -.06, .003)], BB, CHINA, order(-.1, .755, .416), role="detail", slender=True)
    f.path("rim-craze-1", B, [(.6, .413, .25, .003), (.62, .413, .258, .003), (.635, .413, .262, .003)], BB, CHINA, order(.25, .638, .416), role="detail", slender=True)
    for tag, m, head in [("hot", -1, OR), ("cold", 1, MU)]:
        zc = m * .1
        f.stack(f"{tag}-tap-body", B, [(.426, .355, .024, .024, 2), (.434, .355, .024, .024, 2), (.44, .355, .016, .016, 2), (.49, .355, .013, .013, 2), (.506, .355, .019, .019, 2), (.514, .355, .015, .015, 2)], TE, CHROME, order(zc - .024, .379, .514), zc=zc)
        f.path(f"{tag}-tap-head-along", B, [(.321, .52, zc, .005), (.355, .52, zc, .008), (.389, .52, zc, .005)], head, CHROME, order(zc - .008, .389, .528))
        f.path(f"{tag}-tap-head-across", B, [(.355, .52, zc - .034, .005), (.355, .52, zc, .008), (.355, .52, zc + .034, .005)], head, CHROME, order(zc - .034, .363, .5281))
        f.path(f"{tag}-tap-nose", B, [(.365, .462, zc, .013), (.42, .458, zc, .011), (.465, .445, zc, .009)], TE, CHROME, order(zc - .013, .465, .475))
        f.path(f"{tag}-tap-tail", B, [(.355, .361, zc, .012), (.355, .306, zc, .01)], MU, CHROME, order(zc - .012, .367, .361))
    f.stack("waste", B, [(.151, .575, .021, .021, 2), (.2, .575, .021, .021, 2), (.208, .575, .032, .032, 2), (.225, .575, .032, .032, 2)], MU, CHROME, order(-.032, .607, .225))
    f.stack("trap-bottle", T, [(.144, .29, .03, .03, 2), (.156, .29, .036, .036, 2), (.262, .29, .036, .036, 2), (.278, .29, .024, .024, 2), (.297, .29, .024, .024, 2)], TE, CHROME, order(.174, .326, .297), zc=.21)
    f.stack("trap-nut", T, [(.297, .29, .032, .032, 5), (.321, .29, .03, .03, 5)], MU, CHROME, order(.178, .322, .321), zc=.21)
    f.path("trap-outlet", T, [(.26, .216, .21, .016), (.05, .216, .21, .016)], TE, CHROME, order(.194, .26, .232))
    f.path("trap-flange", T, [(.05, .216, .21, .035), (.015, .216, .21, .035)], MU, CHROME, order(.175, .05, .251))
    f.stack("pedestal-foot", D, [(.144, .126, .0855, .116, 4), (.182, .126, .0855, .116, 4), (.196, .127, .074, .1, 4)], TE, CHINA, under(-.116, .2115, .196))
    f.stack("pedestal-shaft", D, [(.196, .127, .074, .1, 4), (.3, .128, .062, .084, 3.5), (.42, .128, .056, .075, 3.5), (.56, .128, .06, .08, 3.5), (.63, .127, .066, .088, 3.5)], CR, CHINA, under(-.1, .201, .63), role="detail", fine=2)
    f.stack("pedestal-collar", D, [(.63, .127, .07, .094, 3.5), (.66, .126, .07, .094, 3.5)], TE, CHINA, under(-.094, .197, .66))
    f.stack("pedestal-cradle", D, [(.66, .126, .066, .09, 3.5), (.74, .1245, .082, .112, 3.8), (.814, .1233, .0966, .131, 4)], CR, CHINA, under(-.131, .22, .814), role="detail")
    f.slab("pedestal-hollow", D, [(.049, .21), (.055, .21), (.072, .42), (.064, .62), (.058, .62), (.066, .42)], -.05, .05, BB, CHINA, under(-.05, .072, .62), role="detail")
    f.orb("pedestal-chip", D, (.2115, .157, .05), (.004, .012, .015), OR, CHINA, under(.035, .2155, .169), role="detail")
    f.path("pedestal-craze-0", D, [(.12, .34, .082, .003), (.13, .38, .0785, .003), (.124, .42, .0765, .003)], BB, CHINA, under(.073, .133, .42), role="detail", slender=True)
    f.path("pedestal-craze-1", D, [(.12, .7, .106, .003), (.13, .74, .114, .003), (.126, .775, .122, .003)], BB, CHINA, under(.103, .133, .775), role="detail", slender=True)
    drawn = decisions(
        ("A cream D-shaped rim over a teal belly beside its taller waisted pedestal, on a half pallet in mustard, orange and brown-black; teal taps with one mustard and one worn orange cross head.", "Ein cremefarbener D-förmiger Rand über einem petrolfarbenen Bauch neben seiner höheren taillierten Säule, auf einer Halbpalette in Senfgelb, Orange und Braunschwarz; petrolfarbene Hähne mit einem senfgelben und einem abgegriffenen orangefarbenen Kreuzgriff."),
        ("Envelope 0.8 x 0.6 x 0.814 m. The pedestal is waisted from 148 mm at the foot to 112 mm at mid height and flares to 193 mm at the cradle; tap pillars are turned from a 48 mm flange to a 26 mm waist; battens and chocks are trapezoids, blocks splayed by 6 mm, boards with 8 mm cut corners.", "Hüllmass 0,8 x 0,6 x 0,814 m. Die Säule ist von 148 mm am Fuss auf 112 mm in halber Höhe tailliert und weitet sich an der Schale auf 193 mm; die Hahnsäulen sind von einem 48-mm-Flansch auf eine 26-mm-Taille gedreht; Lagerhölzer und Keile sind Trapeze, Klötze um 6 mm ausgestellt, Bretter mit 8 mm gebrochenen Ecken."),
        ("The rim is one C-shaped plate around the oval opening, its 4 mm slit hidden under the ledge; the bowl is a solid teal belly whose top shows as the hollow; the pedestal is drawn solid with a dark sliver for its open back; craze lines are four dark bars of 6 mm, the lime streak a cream wedge from the hot tap to the waste, the old sealant a mustard bead on the wall edge, the chip an orange bead of 30 mm on the foot.", "Der Rand ist eine C-förmige Platte um die ovale Öffnung, ihr 4-mm-Schlitz liegt unter der Ablage; die Schale ist ein massiver petrolfarbener Bauch, dessen Oberseite als Mulde erscheint; die Säule ist massiv gezeichnet mit einem dunklen Span für die offene Rückseite; Haarrisse sind vier dunkle Stäbe von 6 mm, die Kalkspur ein cremefarbener Keil vom Warmwasserhahn zum Ablauf, die alte Fuge ein senfgelber Wulst an der Wandkante, der Abplatzer eine orangefarbene Perle von 30 mm am Fuss."),
        ("Soap recesses, bowl contour lines, waste grid, back nuts of the tap shanks, pedestal flutes, grain and end-grain hatch.", "Seifenmulden, Höhenlinien der Schale, Ablaufsieb, Gegenmuttern der Hahnschäfte, Kanneluren der Säule, Maserung und Hirnholzschraffur."))
    modelled = decisions(
        ("The same cut-out in the round: 58 unlit solids on pallet, basin, pedestal and trap.", "Derselbe Scherenschnitt als Körper: 58 unbeleuchtete Volumen an Palette, Becken, Säule und Siphon."),
        ("Stacked lathe sections for belly, pedestal, taps, waste and trap; the rim an extruded C plate; trapezoid timbers.", "Gestapelte Drehquerschnitte für Bauch, Säule, Hähne, Ablauf und Siphon; der Rand eine extrudierte C-Platte; trapezförmige Hölzer."),
        ("The bowl is solid, recessed 50 mm below the rim, with flange, plug, chain, overflow and lime streak as 3 to 12 mm parts on its top; the pedestal is solid.", "Die Schale ist massiv, 50 mm unter dem Rand vertieft, mit Flansch, Stopfen, Kette, Überlauf und Kalkspur als 3 bis 12 mm starke Teile auf ihrer Oberseite; die Säule ist massiv."),
        ("The hollow of bowl and pedestal, recesses, grid, nuts and flutes have no solid.", "Die Höhlung von Schale und Säule, Mulden, Sieb, Muttern und Kanneluren haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    for i, (a, b) in enumerate([(-.3, -.2), (-.05, .05), (.2, .3)]):
        f.slab(f"runner-{i}", P, [(0, 0), (.8, 0), (.8, .1), (.7, .1), (.7, .022), (.45, .022), (.45, .1), (.35, .1), (.35, .022), (.1, .022), (.1, .1), (0, .1)], a, b, OR, WOOD, order(a, .8, .1))
    for j, (a, b) in enumerate([(0, .1), (.35, .45), (.7, .8)]):
        f.slab(f"stringer-{j}", P, [(a, .1), (b, .1), (b, .122), (a, .122)], -.3, .3, BB, WOOD, order(-.3, b, .122))
    for i, (a, b, ink) in enumerate([(-.3, -.2, OR), (-.175, -.075, MU), (-.05, .05, OR), (.075, .175, MU), (.2, .3, OR)]):
        plate(f, f"deck-board-{i}", P, [(0, a), (.8, a), (.8, b), (0, b)], .122, .144, ink, WOOD, order(a, .8, .144))
    f.slab("batten-0", P, [(.46, .144), (.52, .144), (.514, .224), (.466, .224)], -.28, .28, BB, WOOD, order(-.28, .52, .224))
    f.slab("batten-1", P, [(.63, .144), (.69, .144), (.684, .224), (.636, .224)], -.28, .28, BB, WOOD, order(-.28, .69, .224))
    f.slab("chock-0", P, [(.002, .144), (.042, .144), (.042, .184), (.002, .184)], -.14, .14, MU, WOOD, order(-.14, .042, .184))
    f.slab("chock-1", P, [(.213, .144), (.253, .144), (.253, .184), (.213, .184)], -.14, .14, MU, WOOD, order(-.14, .253, .184))
    ring = [(.3, -.003), (.3, -.3)] + arc(.55, 0, .23, .3, -90, 90, 12) + [(.3, .3), (.3, .003)] + arc(.578, 0, .16, .23, 179, -179, 20)
    plate(f, "basin-rim", B, ring, .361, .411, CR, CHINA, order(-.3, .78, .411), role="detail")
    plate(f, "basin-ledge", B, [(.3, -.27), (.4, -.27), (.422, 0), (.4, .27), (.3, .27)], .411, .431, CR, CHINA, order(-.27, .422, .431), role="detail")
    f.stack("basin-bowl", B, [(.221, .575, .08, .11, 2), (.25, .575, .14, .2, 2), (.31, .575, .178, .268, 2.3), (.361, .575, .185, .28, 2.5)], TE, CHINA, order(-.28, .76, .361), fine=2)
    f.stack("waste-flange", B, [(.361, .578, .034, .034, 2), (.369, .578, .034, .034, 2)], MU, CHROME, order(-.034, .612, .369), role="detail")
    plate(f, "lime-streak", B, [(.48, -.125), (.57, -.04), (.55, -.018), (.458, -.103)], .361, .367, CR, CHINA, order(-.125, .57, .367), role="detail")
    f.slab("wall-sealant", B, [(.3, .431), (.33, .431), (.324, .451), (.3, .451)], -.26, .265, MU, CHINA, order(-.26, .33, .451))
    for tag, m, head in [("hot", -1, OR), ("cold", 1, MU)]:
        zc = m * .1
        f.stack(f"{tag}-tap-body", B, [(.431, .355, .022, .022, 2), (.445, .355, .016, .016, 2), (.502, .355, .015, .015, 2)], TE, CHROME, order(zc - .022, .377, .502), zc=zc)
        f.stack(f"{tag}-tap-head", B, [(.502, .355, .034, .034, 2), (.526, .355, .03, .03, 2)], head, CHROME, order(zc - .034, .389, .526), zc=zc)
        f.path(f"{tag}-tap-nose", B, [(.367, .464, zc, .012), (.465, .452, zc, .01)], TE, CHROME, order(zc - .012, .465, .476))
    f.stack("waste", B, [(.151, .575, .024, .024, 2), (.223, .575, .024, .024, 2)], MU, CHROME, order(-.024, .599, .223))
    f.stack("trap-bottle", T, [(.144, .29, .03, .03, 2), (.16, .29, .036, .036, 2), (.265, .29, .036, .036, 2), (.295, .29, .024, .024, 2)], TE, CHROME, order(.174, .326, .295), zc=.21)
    f.stack("trap-nut", T, [(.295, .29, .033, .033, 5), (.321, .29, .03, .03, 5)], MU, CHROME, order(.177, .323, .321), zc=.21)
    f.path("trap-outlet", T, [(.26, .216, .21, .016), (.015, .216, .21, .016)], TE, CHROME, order(.194, .26, .232))
    f.stack("pedestal-foot", D, [(.144, .127, .084, .114, 4), (.19, .127, .084, .114, 4), (.204, .127, .072, .098, 4)], TE, CHINA, under(-.114, .211, .204))
    f.stack("pedestal-body", D, [(.204, .127, .072, .098, 4), (.42, .128, .056, .075, 3.5), (.63, .127, .066, .088, 3.5), (.74, .1245, .082, .112, 3.8), (.814, .1239, .0966, .131, 4)], CR, CHINA, under(-.131, .2205, .814), role="detail", fine=2)
    f.stack("pedestal-collar", D, [(.62, .127, .072, .095, 3.5), (.66, .126, .076, .101, 3.5)], TE, CHINA, under(-.101, .202, .66))
    f.orb("pedestal-chip", D, (.211, .164, .05), (.005, .016, .02), OR, CHINA, under(.03, .216, .18), role="detail")
    f.path("pedestal-craze", D, [(.12, .32, .087, .005), (.134, .38, .081, .005), (.124, .44, .079, .005)], BB, CHINA, under(.074, .139, .44), role="detail", slender=True)
    drawn = decisions(
        ("Poster cut: cream rim and teal belly beside the waisted pedestal with teal foot and collar, comb-shaped orange runners under an alternating deck.", "Plakatschnitt: cremefarbener Rand und petrolfarbener Bauch neben der taillierten Säule mit petrolfarbenem Fuss und Kragen, kammförmige orangefarbene Kufen unter einem wechselnden Deck."),
        ("Envelope 0.8 x 0.6 x 0.814 m. Pedestal waist 112 mm, cradle 193 mm; tap posts 30 mm under 68 mm disc heads; the ledge is drawn 20 mm instead of 15 mm and the sealant bead 30 x 20 mm.", "Hüllmass 0,8 x 0,6 x 0,814 m. Säulentaille 112 mm, Schale 193 mm; Hahnsäulen 30 mm unter 68-mm-Scheibengriffen; die Ablage ist 20 mm statt 15 mm stark, der Fugenwulst 30 x 20 mm."),
        ("Against 1:50: each bottom board and its three blocks are one comb-shaped runner; shaft and cradle of the pedestal are one body; flange, pillar and bonnet of a tap are one post, the cross head one disc; trap tube and wall flange are one tube; craze lines counted down from four to one of 10 mm, the lime streak widened to 30 mm, the chip to 40 mm.", "Gegenüber 1:50: jedes Bodenbrett und seine drei Klötze sind eine kammförmige Kufe; Schaft und Schale der Säule sind ein Körper; Flansch, Säule und Oberteil eines Hahns sind ein Pfosten, der Kreuzgriff eine Scheibe; Siphonrohr und Wandrosette sind ein Rohr; Haarrisse von vier auf einen von 10 mm reduziert, die Kalkspur auf 30 mm verbreitert, der Abplatzer auf 40 mm."),
        ("Plug and chain, overflow slot, tap shanks, the dark sliver of the open pedestal back, all chamfers.", "Stopfen und Kette, Überlaufschlitz, Hahnschäfte, der dunkle Span der offenen Säulenrückseite, alle Fasen."))
    modelled = decisions(
        ("The poster cut in the round: 36 unlit solids.", "Der Plakatschnitt als Körper: 36 unbeleuchtete Volumen."),
        ("Runners are extruded combs, the pedestal body one loft of five stations with a proud 40 mm collar, taps a post, a disc and a tapered nose.", "Die Kufen sind extrudierte Kämme, der Säulenkörper ein Loft aus fünf Stationen mit einem vorstehenden 40-mm-Kragen, die Hähne ein Pfosten, eine Scheibe und ein verjüngter Auslauf."),
        ("Bowl and pedestal are solid; flange and lime streak are 6 to 8 mm parts on the bowl top.", "Schale und Säule sind massiv; Flansch und Kalkspur sind 6 bis 8 mm starke Teile auf der Schalenoberseite."),
        ("Plug, chain, overflow, shanks and chamfers have no solid.", "Stopfen, Kette, Überlauf, Schäfte und Fasen haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for i, (a, b) in enumerate([(-.3, -.2), (-.05, .05), (.2, .3)]):
        f.slab(f"skid-{i}", P, [(0, 0), (.8, 0), (.8, .1), (0, .1)], a, b, MU, WOOD, order(a, .8, .1))
    f.slab("pallet-deck", P, [(0, .1), (.8, .1), (.8, .144), (0, .144)], -.3, .3, OR, WOOD, order(-.3, .8, .144))
    f.slab("spacer-block", P, [(.46, .144), (.69, .144), (.68, .224), (.47, .224)], -.28, .28, BB, WOOD, order(-.28, .69, .224))
    f.slab("chock-0", P, [(0, .144), (.05, .144), (.05, .194), (0, .194)], -.14, .14, MU, WOOD, order(-.14, .05, .194))
    f.slab("chock-1", P, [(.205, .144), (.255, .144), (.255, .194), (.205, .194)], -.14, .14, MU, WOOD, order(-.14, .255, .194))
    plate(f, "basin-rim", B, [(.3, -.3)] + arc(.55, 0, .23, .3, -90, 90, 8) + [(.3, .3)], .361, .411, CR, CHINA, order(-.3, .78, .411), role="detail")
    plate(f, "bowl-hollow", B, arc(.585, 0, .15, .22, 0, 360, 12), .411, .417, TE, CHINA, order(-.22, .735, .417), role="detail")
    f.stack("waste-flange", B, [(.417, .585, .04, .04, 2), (.423, .585, .04, .04, 2)], MU, CHROME, order(-.04, .625, .423), role="detail")
    f.stack("basin-bowl", B, [(.221, .575, .09, .13, 2), (.27, .575, .16, .24, 2.2), (.361, .575, .185, .28, 2.5)], TE, CHINA, order(-.28, .76, .361))
    for tag, m in [("hot", -1), ("cold", 1)]:
        z0, z1 = sorted((m * .078, m * .122))
        f.slab(f"{tag}-tap", B, [(.335, .411), (.379, .411), (.379, .46), (.465, .448), (.465, .486), (.385, .526), (.335, .526)], z0, z1, TE, CHROME, order(z0, .465, .526))
    f.stack("trap-bottle", T, [(.144, .29, .036, .036, 2), (.28, .29, .036, .036, 2), (.321, .29, .027, .027, 2)], TE, CHROME, order(.174, .326, .321), zc=.21)
    f.path("trap-outlet", T, [(.26, .216, .21, .018), (.015, .216, .21, .018)], TE, CHROME, order(.192, .26, .234))
    f.stack("pedestal-foot", D, [(.144, .131, .084, .114, 4), (.2, .131, .084, .114, 4)], TE, CHINA, under(-.114, .215, .2))
    f.stack("pedestal-body", D, [(.2, .131, .074, .1, 4), (.43, .131, .058, .078, 4), (.64, .131, .066, .09, 4), (.814, .1319, .0966, .131, 4)], CR, CHINA, under(-.131, .2285, .814), role="detail")
    drawn = decisions(
        ("Stencil: a cream D with a teal hollow and a mustard waste dot over a teal belly, two bent teal taps, the waisted cream pedestal on a teal foot, a dark spacer block on an orange deck with mustard skids.", "Schablone: ein cremefarbenes D mit petrolfarbener Mulde und senfgelbem Ablaufpunkt über einem petrolfarbenen Bauch, zwei gebogene petrolfarbene Hähne, die taillierte cremefarbene Säule auf petrolfarbenem Fuss, ein dunkler Lagerblock auf einem orangefarbenen Deck mit senfgelben Kufen."),
        ("Envelope 0.8 x 0.6 x 0.814 m. Taps are bent posts 44 mm wide, chocks 50 mm instead of 40 mm, the trap tube 36 mm instead of 32 mm, the waste dot 80 mm instead of 64 mm; pedestal waist 116 mm.", "Hüllmass 0,8 x 0,6 x 0,814 m. Die Hähne sind gebogene Pfosten von 44 mm Breite, die Keile 50 mm statt 40 mm, das Siphonrohr 36 mm statt 32 mm, der Ablaufpunkt 80 mm statt 64 mm; Säulentaille 116 mm."),
        ("Against 1:100: runners are plain skids and stringers with deck boards one 44 mm deck; both battens are one spacer block; the rim is a closed D with the hollow as a 6 mm teal oval on top; ledge and sealant are merged into the rim; post, head and nose of a tap are one bent plate; collar merged into the pedestal body; nut merged into the bottle.", "Gegenüber 1:100: die Kufen sind einfache Balken, Querbretter und Deckbretter ein 44-mm-Deck; beide Lagerhölzer sind ein Lagerblock; der Rand ist ein geschlossenes D mit der Mulde als 6 mm starkem petrolfarbenem Oval obenauf; Ablage und Fuge sind im Rand aufgegangen; Säule, Griff und Auslauf eines Hahns sind eine gebogene Platte; der Kragen ist im Säulenkörper aufgegangen, die Mutter in der Flasche."),
        ("Waste tail (hidden in the spacer block), lime streak, craze line, chip.", "Ablaufstutzen (im Lagerblock verborgen), Kalkspur, Haarriss, Abplatzer."))
    modelled = decisions(
        ("The stencil in the round: 17 unlit solids.", "Die Schablone als Körper: 17 unbeleuchtete Volumen."),
        ("Belly and pedestal as lofts of three and four stations, taps as bent extruded plates.", "Bauch und Säule als Lofts aus drei und vier Stationen, die Hähne als gebogene extrudierte Platten."),
        ("The hollow is a 6 mm plate on the closed rim with the waste dot on it; deck and skids are plain bars.", "Die Mulde ist eine 6-mm-Platte auf dem geschlossenen Rand mit dem Ablaufpunkt darauf; Deck und Kufen sind einfache Balken."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    f.slab("pallet", P, [(.02, 0), (.78, 0), (.8, .04), (.8, .144), (0, .144), (0, .04)], -.3, .3, MU, WOOD, order(-.3, .8, .144))
    f.slab("spacer-block", P, [(.46, .144), (.69, .144), (.69, .224), (.46, .224)], -.28, .28, BB, WOOD, order(-.28, .69, .224))
    plate(f, "basin-rim", B, [(.3, -.3), (.6, -.3), (.73, -.2), (.78, 0), (.73, .2), (.6, .3), (.3, .3)], .311, .411, CR, CHINA, order(-.3, .78, .411), role="detail", pen=.1)
    plate(f, "bowl-hollow", B, [(.44, -.1), (.52, -.2), (.65, -.2), (.72, -.1), (.72, .1), (.65, .2), (.52, .2), (.44, .1)], .411, .421, TE, CHINA, order(-.2, .72, .421), role="detail", pen=.1)
    f.stack("basin-bowl", B, [(.221, .575, .11, .16, 2.5), (.336, .575, .178, .27, 2.5)], TE, CHINA, order(-.27, .753, .336))
    for tag, m in [("hot", -1), ("cold", 1)]:
        f.stack(f"{tag}-tap", B, [(.411, .355, .04, .04, 6), (.526, .355, .04, .04, 6)], TE, CHROME, order(m * .1 - .04, .395, .526), zc=m * .1)
    f.stack("trap-bottle", T, [(.144, .29, .04, .04, 3), (.321, .29, .04, .04, 3)], TE, CHROME, order(.17, .33, .321), zc=.21)
    f.stack("pedestal", D, [(.144, .1385, .0975, .13, 4), (.42, .1385, .074, .096, 4), (.814, .1385, .0975, .13, 4)], CR, CHINA, under(-.13, .236, .814), role="detail", pen=.1)
    drawn = decisions(
        ("Pictogram: cream rim with a teal hollow over a teal belly, beside it the taller waisted cream pedestal, on a mustard pallet slab with a dark spacer block.", "Piktogramm: cremefarbener Rand mit petrolfarbener Mulde über petrolfarbenem Bauch, daneben die höhere taillierte cremefarbene Säule, auf einer senfgelben Palettenplatte mit dunklem Lagerblock."),
        ("Envelope 0.8 x 0.6 x 0.814 m. Rim 100 mm thick (the realistic 1:500 states 75 mm), so that cream stays open inside its 0.1 mm key line; as the realistic 1:500 states: tap posts and trap bottle 80 mm, pedestal 195 to 260 mm with a 148 mm waist drawn inside it.", "Hüllmass 0,8 x 0,6 x 0,814 m. Rand 100 mm stark (das realistische 1:500 gibt 75 mm an), damit innerhalb seiner Konturlinie von 0,1 mm Creme offen bleibt; wie das realistische 1:500 angibt: Hahnpfosten und Siphonflasche 80 mm, Säule 195 bis 260 mm mit einer nach innen gezeichneten Taille von 148 mm."),
        ("Against 1:200: deck and skids are one slab with cut lower corners; the rim is a seven-point D, the hollow an eight-point oval of 280 x 400 mm; the taps are plain posts; foot and body of the pedestal are one waisted block; three inks and cream.", "Gegenüber 1:200: Deck und Kufen sind eine Platte mit gebrochenen unteren Ecken; der Rand ist ein D aus sieben Punkten, die Mulde ein Oval aus acht Punkten von 280 x 400 mm; die Hähne sind einfache Pfosten; Fuss und Körper der Säule sind ein taillierter Block; drei Farben und Creme."),
        ("Chocks, trap tube, tap noses, the waste dot (below 100 mm).", "Keile, Siphonrohr, Hahnausläufe, der Ablaufpunkt (unter 100 mm)."))
    modelled = decisions(
        ("The pictogram in the round: 9 unlit solids.", "Das Piktogramm als Körper: 9 unbeleuchtete Volumen."),
        ("Belly and pedestal are boxy lofts of two and three stations; posts and bottle are 80 mm lofts.", "Bauch und Säule sind kantige Lofts aus zwei und drei Stationen; Pfosten und Flasche sind 80-mm-Lofts."),
        ("The hollow is a 10 mm plate on the closed rim.", "Die Mulde ist eine 10-mm-Platte auf dem geschlossenen Rand."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
