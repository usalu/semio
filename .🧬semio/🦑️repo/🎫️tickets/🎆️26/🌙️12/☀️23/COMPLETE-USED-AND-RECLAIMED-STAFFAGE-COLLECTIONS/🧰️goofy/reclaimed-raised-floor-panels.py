"""🧇 Goofy reclaimed raised floor panels: every number placed by hand (rest-pose metres: ahead, up, left; the stack stands at the rear of the pallet, the crate of pedestals at its front; pedestals are typed in the frame of their bone, metres up from the base plate).

Usage: python3 reclaimed-raised-floor-panels.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/reclaimed-raised-floor-panels.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/reclaimed-raised-floor-panels"
TRAY, CARPET, TIMBER, STEEL, STRAP = "tray-steel", "carpet-worn", "pallet-timber", "pedestal-steel", "pet-strap"
FIELD = ((1, 0.352, 0.800), (2, 0.350, 0.844), (3, 0.354, 0.888), (4, 0.348, 0.932), (5, 0.353, 0.976), (6, 0.350, 1.020))
RUSTY = (2, 7, 12)


def panels(k, tray, tile, inset):
    """🟦 The six panels that travel to the field: a sky tray with its cocoa carpet tile let into the top, each on its own bone."""
    for i, x, y in FIELD:
        k.box("panel-%d-tray" % i, "panel-%d" % i, "sky", TRAY, x, y + tray, 0.0, 0.300, tray, 0.300)
        k.box("panel-%d-carpet" % i, "panel-%d" % i, "shade", CARPET, x, y + 0.044 - tile, 0.0, 0.300 - inset, tile, 0.300 - inset)


def pedestals(k, rows, head=None):
    """🍄 The twelve pedestals in the crate, each on its own bone: a turned stem and, where given, a soap-bar head; the rusty ones are cherry."""
    for i in range(1, 13):
        swatch = "cherry" if i in RUSTY else "cream"
        k.own("pedestal-%02d-stem" % i, "pedestal-%02d" % i, swatch, STEEL, rows)
        if head:
            k.own("pedestal-%02d-head" % i, "pedestal-%02d" % i, swatch, STEEL, head, exponent=5)


def straps(k, radius, low, split, high, over, z):
    """🎗️ The two green straps round the stack: lower halves on the pallet, upper halves and the run over the top on the sliding strap bones."""
    for tag, x in (("rear", 0.215), ("front", 0.485)):
        for side, sign in (("right", -1), ("left", 1)):
            k.bar("strap-%s-lower-%s" % (tag, side), "pallet", "grass", STRAP, (x, low, sign * z), (x, split - 0.005, sign * z), radius)
            k.bar("strap-%s-upper-%s" % (tag, side), "strap-%s-top" % tag, "grass", STRAP, (x, split + 0.005, sign * z), (x, high, sign * z), radius)
        k.bar("strap-%s-over" % tag, "strap-%s-top" % tag, "grass", STRAP, (x, over, -z), (x, over, z), radius)
        k.near["strap-%s-over" % tag]["p"] = 0.05


def character(k):
    k.pen = 0.12
    for tag, z, half in (("right", -0.350, 0.050), ("centre", 0.0, 0.0725), ("left", 0.350, 0.050)):
        k.box("bottom-board-" + tag, "pallet", "sunflower", TIMBER, 0.600, 0.016, z, 0.600, 0.016, half)
        for row, x in (("rear", 0.0725), ("middle", 0.600), ("front", 1.1275)):
            k.box("block-%s-%s" % (row, tag), "pallet", "shade", TIMBER, x, 0.066, z, 0.0725, 0.036, half)
    for i, (z, half) in enumerate(((-0.330, 0.070), (-0.165, 0.045), (0.0, 0.070), (0.165, 0.045), (0.330, 0.070))):
        k.box("deck-board-%d" % (i + 1), "pallet", "sunflower", TIMBER, 0.600, 0.122, z, 0.600, 0.022, half)
    for tag, x in (("rear", 0.080), ("middle", 0.350), ("front", 0.620)):
        k.box("batten-" + tag, "pallet", "shade", TIMBER, x, 0.164, 0.0, 0.035, 0.020, 0.300)
    for i, shift in enumerate((0.0, -0.012, 0.008, -0.016, 0.0, 0.016, -0.008, -0.020, 0.004, 0.0, -0.012, 0.012, -0.004, 0.020)):
        k.box("stock-%02d" % (i + 1), "stack", "sky", TRAY, 0.350 + shift, 0.206 + 0.044 * i, 0.0, 0.300, 0.0195, 0.300)
    panels(k, 0.0195, 0.005, 0.012)
    k.bead("hole-6", "panel-6", "ink", CARPET, (0.470, 1.065, 0.120), (0.040, 0.004, 0.040))
    k.bead("hole-3", "panel-3", "ink", CARPET, (0.204, 0.933, -0.100), (0.040, 0.004, 0.040))
    k.bead("cut-corner-5", "panel-5", "sky", TRAY, (0.588, 1.021, 0.240), (0.050, 0.004, 0.045))
    k.bead("cut-corner-2", "panel-2", "sky", TRAY, (0.585, 0.889, 0.240), (0.046, 0.004, 0.048))
    k.bead("worn-6", "panel-6", "cream", CARPET, (0.250, 1.065, 0.040), (0.110, 0.004, 0.080))
    k.bead("worn-4", "panel-4", "cream", CARPET, (0.380, 0.977, 0.070), (0.090, 0.004, 0.110))
    k.bead("worn-1", "panel-1", "cream", CARPET, (0.300, 0.845, 0.020), (0.120, 0.004, 0.070))
    k.box("crate-bottom", "crate", "sunflower", TIMBER, 0.950, 0.157, 0.0, 0.200, 0.013, 0.300)
    k.box("crate-wall-rear", "crate", "shade", TIMBER, 0.768, 0.247, 0.0, 0.018, 0.077, 0.300)
    k.box("crate-wall-front", "crate", "shade", TIMBER, 1.132, 0.247, 0.0, 0.018, 0.077, 0.300)
    k.box("crate-end-right", "crate", "shade", TIMBER, 0.950, 0.247, -0.282, 0.164, 0.077, 0.018)
    k.box("crate-end-left", "crate", "shade", TIMBER, 0.950, 0.247, 0.282, 0.164, 0.077, 0.018)
    k.box("crate-cleat-right", "crate", "sunflower", TIMBER, 0.950, 0.280, -0.312, 0.100, 0.020, 0.016)
    k.box("crate-cleat-left", "crate", "sunflower", TIMBER, 0.950, 0.280, 0.312, 0.100, 0.020, 0.016)
    pedestals(k, [(0.0, 0.0, 0.046, 0.046), (0.012, 0.0, 0.050, 0.050), (0.026, 0.0, 0.046, 0.046), (0.040, 0.0, 0.020, 0.020), (0.180, 0.0, 0.020, 0.020)], [(0.168, 0.0, 0.046, 0.046), (0.176, 0.0, 0.050, 0.050), (0.192, 0.0, 0.050, 0.050), (0.200, 0.0, 0.046, 0.046)])
    straps(k, 0.016, 0.190, 0.624, 1.050, 1.062, 0.312)
    return (
        text("The character: a tall, ragged stack of twenty blue soap-bar plates with an ink line between each and a cocoa carpet tile on top, tied with two green straps, on battens on a yellow pallet with cocoa feet, beside a cocoa crate from which twelve cream and cherry mushroom pedestals stick out.", "Die Figur: ein hoher, zerzauster Stapel aus zwanzig blauen Seifenplatten mit einer Tintenlinie dazwischen und einer kakaobraunen Teppichfliese obenauf, mit zwei grünen Bändern verschnürt, auf Latten auf einer gelben Palette mit kakaobraunen Klötzen, neben einer kakaobraunen Kiste, aus der zwölf cremeweisse und kirschrote Pilzstützen ragen."),
        text("Stacking offsets up to 20 mm instead of 5 mm; pedestal stems 40 mm instead of 25 mm tubes, heads 100 mm soap bars 32 mm thick instead of 90 by 8 mm plates; crate walls 36 mm instead of 18 mm; pallet boards 32 and 44 mm instead of 22 mm; straps 32 mm hoses instead of 16 mm bands, half let into the stack. The pen is set to 0.12 mm (0.3 mm contour) on every shape: the plates are 44 mm thick.", "Stapelversatz bis 20 mm statt 5 mm; Stützenschäfte 40 mm statt 25-mm-Rohre, Köpfe 100-mm-Seifenstücke von 32 mm Dicke statt Platten von 90 mal 8 mm; Kistenwände 36 mm statt 18 mm; Palettenbretter 32 und 44 mm statt 22 mm; Bänder 32 mm dicke Schläuche statt 16-mm-Bänder, halb in den Stapel eingelassen. Der Stift ist an jeder Form auf 0,12 mm gesetzt (0,3 mm Kontur): die Platten sind 44 mm dick."),
        text("A plate is one soap bar 39 mm thick with a 5 mm joint that prints as the dark tile line; the six plates that go to the field carry their carpet tile as a thin cocoa slab let into the top; cross boards and deck boards of the pallet are one layer of five boards; nut, stud and tube of a pedestal are one stem on a round base. Traces of use: the ragged stock, an ink cable hole in plates 6 and 3, the bare blue corner where the carpet was cut on plates 5 and 2, cream worn patches on the tiles of plates 6, 4 and 1, three rusty cherry pedestals among the cream ones.", "Eine Platte ist ein Seifenstück von 39 mm Dicke mit 5 mm Fuge, die als dunkle Fliesenlinie druckt; die sechs Platten, die ins Feld gehen, tragen ihre Teppichfliese als dünne kakaobraune Scheibe in der Oberseite; Quer- und Deckbretter der Palette sind eine Lage aus fünf Brettern; Mutter, Gewindestab und Rohr einer Stütze sind ein Schaft auf runder Fussplatte. Gebrauchsspuren: der zerzauste Vorrat, ein tintenschwarzes Kabelloch in den Platten 6 und 3, die blanke blaue Ecke, wo der Teppich geschnitten wurde, an den Platten 5 und 2, cremeweisse Laufspuren auf den Fliesen der Platten 6, 4 und 1, drei rostige kirschrote Stützen zwischen den cremeweissen."),
        text("Strap runs under the stack, strap seals, carpet tiles of the fourteen stock plates, lock nuts, gasket crosses, nails.", "Bandverlauf unter dem Stapel, Bandverschlüsse, Teppichfliesen der vierzehn Vorratsplatten, Kontermuttern, Dichtungskreuze, Nägel."),
    )


def toy(k):
    k.pen = 0.09
    for tag, z, half in (("right", -0.345, 0.055), ("centre", 0.0, 0.075), ("left", 0.345, 0.055)):
        k.box("bottom-board-" + tag, "pallet", "sunflower", TIMBER, 0.600, 0.022, z, 0.600, 0.022, half)
        for row, x in (("rear", 0.075), ("middle", 0.600), ("front", 1.125)):
            k.box("block-%s-%s" % (row, tag), "pallet", "shade", TIMBER, x, 0.072, z, 0.075, 0.030, half)
    k.box("deck-board-3", "pallet", "sunflower", TIMBER, 0.600, 0.121, 0.0, 0.600, 0.023, 0.400)
    for tag, x in (("rear", 0.080), ("middle", 0.350), ("front", 0.620)):
        k.box("batten-" + tag, "pallet", "shade", TIMBER, x, 0.164, 0.0, 0.040, 0.022, 0.300)
    for i, shift in enumerate((0.0, -0.014, 0.012, -0.008, 0.016, -0.018, 0.006)):
        k.box("stock-%02d" % (2 * i + 1), "stack", "sky", TRAY, 0.350 + shift, 0.228 + 0.088 * i, 0.0, 0.300, 0.0415, 0.300)
    panels(k, 0.0195, 0.005, 0.016)
    k.bead("hole-6", "panel-6", "ink", CARPET, (0.470, 1.065, 0.120), (0.045, 0.004, 0.045))
    k.bead("hole-3", "panel-3", "ink", CARPET, (0.204, 0.933, -0.100), (0.045, 0.004, 0.045))
    k.bead("cut-corner-5", "panel-5", "sky", TRAY, (0.582, 1.021, 0.234), (0.055, 0.004, 0.050))
    k.bead("worn-6", "panel-6", "cream", CARPET, (0.250, 1.065, 0.040), (0.120, 0.004, 0.085))
    k.bead("worn-1", "panel-1", "cream", CARPET, (0.300, 0.845, 0.020), (0.125, 0.004, 0.075))
    k.box("crate-bottom", "crate", "sunflower", TIMBER, 0.950, 0.160, 0.0, 0.200, 0.016, 0.300)
    k.box("crate-wall-rear", "crate", "shade", TIMBER, 0.7725, 0.250, 0.0, 0.0225, 0.074, 0.300)
    k.box("crate-wall-front", "crate", "shade", TIMBER, 1.1275, 0.250, 0.0, 0.0225, 0.074, 0.300)
    k.box("crate-end-right", "crate", "shade", TIMBER, 0.950, 0.250, -0.2775, 0.155, 0.074, 0.0225)
    k.box("crate-end-left", "crate", "shade", TIMBER, 0.950, 0.250, 0.2775, 0.155, 0.074, 0.0225)
    pedestals(k, [(0.0, 0.0, 0.048, 0.048), (0.016, 0.0, 0.052, 0.052), (0.040, 0.0, 0.024, 0.024), (0.160, 0.0, 0.024, 0.024), (0.172, 0.0, 0.052, 0.052), (0.200, 0.0, 0.050, 0.050)])
    straps(k, 0.0225, 0.195, 0.624, 1.045, 1.060, 0.312)
    return (
        text("The toy: the blue stack of seven thick stock plates under six thin ones with the cocoa tile on top, two green straps, the yellow pallet with cocoa feet and the cocoa crate with twelve cream and cherry mushrooms.", "Das Spielzeug: der blaue Stapel aus sieben dicken Vorratsplatten unter sechs dünnen mit der kakaobraunen Fliese obenauf, zwei grüne Bänder, die gelbe Palette mit kakaobraunen Klötzen und die kakaobraune Kiste mit zwölf cremeweissen und kirschroten Pilzen."),
        text("Stock plates in pairs of 83 mm, pedestals one turned body with a 48 mm stem and a 104 mm round head, crate walls 45 mm, pallet boards 44 and 46 mm, straps 45 mm, cable holes 90 mm instead of 80 mm; the pen is set to 0.09 mm (0.225 mm contour) on every shape so that plates and straps keep a colour core.", "Vorratsplatten paarweise zu 83 mm, Stützen ein gedrehter Körper mit 48-mm-Schaft und rundem 104-mm-Kopf, Kistenwände 45 mm, Palettenbretter 44 und 46 mm, Bänder 45 mm, Kabellöcher 90 mm statt 80 mm; der Stift ist an jeder Form auf 0,09 mm gesetzt (0,225 mm Kontur), damit Platten und Bänder einen Farbkern behalten."),
        text("Fourteen stock plates are seven pairs, the deck of the pallet is one plate, stem and head of a pedestal one turned body with a round head. Traces of use: the ragged stock, the two ink cable holes, one bare blue cut corner, two cream worn patches, three rusty cherry pedestals.", "Vierzehn Vorratsplatten sind sieben Paare, das Deck der Palette ist eine Platte, Schaft und Kopf einer Stütze ein gedrehter Körper mit rundem Kopf. Gebrauchsspuren: der zerzauste Vorrat, die zwei tintenschwarzen Kabellöcher, eine blanke blaue Schnittecke, zwei cremeweisse Laufspuren, drei rostige kirschrote Stützen."),
        text("Crate cleats, single deck boards, one cut corner, one worn patch, square pedestal heads and everything omitted at 1:50.", "Kistenleisten, einzelne Deckbretter, eine Schnittecke, eine Laufspur, eckige Stützenköpfe und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.06
    for tag, z, half in (("right", -0.340, 0.060), ("centre", 0.0, 0.070), ("left", 0.340, 0.060)):
        k.box("bottom-board-" + tag, "pallet", "shade", TIMBER, 0.600, 0.048, z, 0.600, 0.048, half)
    k.box("deck-board-3", "pallet", "sunflower", TIMBER, 0.600, 0.116, 0.0, 0.600, 0.028, 0.400)
    k.box("stock-01", "stack", "sky", TRAY, 0.350, 0.242, 0.0, 0.300, 0.095, 0.300)
    k.box("stock-05", "stack", "sky", TRAY, 0.334, 0.415, 0.0, 0.300, 0.0745, 0.300)
    k.box("stock-09", "stack", "sky", TRAY, 0.364, 0.569, 0.0, 0.300, 0.0745, 0.300)
    k.box("stock-13", "stack", "sky", TRAY, 0.340, 0.723, 0.0, 0.300, 0.0745, 0.300)
    k.box("stock-14", "stack", "sky", TRAY, 0.352, 0.896, 0.0, 0.312, 0.094, 0.312)
    panels(k, 0.0195, 0.005, 0.024)
    k.near["stock-14"].update(e=0.2, f=0.1)
    k.bead("hole-6", "panel-6", "ink", CARPET, (0.470, 1.065, 0.120), (0.050, 0.004, 0.050))
    k.bead("worn-6", "panel-6", "cream", CARPET, (0.250, 1.065, 0.040), (0.125, 0.004, 0.090))
    k.box("crate-wall-front", "crate", "shade", TIMBER, 0.950, 0.234, 0.0, 0.200, 0.090, 0.300)
    k.near["crate-wall-front"].update(e=0.4, f=0.4)
    pedestals(k, [(0.0, 0.0, 0.050, 0.050), (0.030, 0.0, 0.054, 0.054), (0.060, 0.0, 0.032, 0.032), (0.150, 0.0, 0.032, 0.032), (0.168, 0.0, 0.054, 0.054), (0.200, 0.0, 0.052, 0.052)])
    straps(k, 0.030, 0.200, 0.624, 1.040, 1.054, 0.314)
    return (
        text("The pictogram: four fat blue slabs under six thin plates with the cocoa tile, two green straps, a yellow deck on three cocoa runners and a cocoa block with twelve mushroom heads.", "Das Piktogramm: vier dicke blaue Scheiben unter sechs dünnen Platten mit der kakaobraunen Fliese, zwei grüne Bänder, ein gelbes Deck auf drei kakaobraunen Kufen und ein kakaobrauner Klotz mit zwölf Pilzköpfen."),
        text("Stock in four slabs of 149 to 190 mm, pedestals 64 mm stems with 108 mm heads, straps 60 mm, cable hole 100 mm, runners 96 mm high, deck 56 mm; the pen is set to 0.06 mm (0.15 mm contour) on every shape, as for a small figure: the pallet is exactly 1.2 m long.", "Vorrat in vier Scheiben von 149 bis 190 mm, Stützen mit 64-mm-Schaft und 108-mm-Kopf, Bänder 60 mm, Kabelloch 100 mm, Kufen 96 mm hoch, Deck 56 mm; der Stift ist an jeder Form auf 0,06 mm gesetzt (0,15 mm Kontur) wie bei einer kleinen Figur: die Palette ist genau 1,2 m lang."),
        text("Fourteen stock plates and the battens are four slabs, bottom boards and blocks three runners, the crate is a filled block. Traces of use: the ragged stock, the ink cable hole and the cream worn patch on the top tile, three rusty cherry pedestals.", "Vierzehn Vorratsplatten und die Latten sind vier Scheiben, Bodenbretter und Klötze drei Kufen, die Kiste ist ein gefüllter Klotz. Gebrauchsspuren: der zerzauste Vorrat, das tintenschwarze Kabelloch und die cremeweisse Laufspur auf der obersten Fliese, drei rostige kirschrote Stützen."),
        text("Battens, blocks, crate walls, the second cable hole, cut corner and every smaller part.", "Latten, Klötze, Kistenwände, das zweite Kabelloch, Schnittecke und alle kleineren Teile."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("deck-board-3", "pallet", "sunflower", TIMBER, 0.600, 0.072, 0.0, 0.600, 0.072, 0.400)
    k.box("stock-01", "stack", "sky", TRAY, 0.350, 0.567, 0.0, 0.312, 0.423, 0.312)
    panels(k, 0.0195, 0.005, 0.040)
    k.near["stock-01"].update(e=0.2, f=0.1)
    k.bead("hole-6", "panel-6", "ink", CARPET, (0.470, 1.065, 0.120), (0.055, 0.004, 0.055))
    k.box("crate-wall-front", "crate", "shade", TIMBER, 0.950, 0.197, 0.0, 0.200, 0.053, 0.300)
    k.near["crate-wall-front"].update(e=0.4, f=0.4)
    pedestals(k, [(0.0, 0.0, 0.052, 0.052), (0.040, 0.0, 0.056, 0.056), (0.080, 0.0, 0.040, 0.040), (0.140, 0.0, 0.040, 0.040), (0.170, 0.0, 0.056, 0.056), (0.200, 0.0, 0.054, 0.054)])
    straps(k, 0.036, 0.200, 0.624, 1.030, 1.046, 0.318)
    return (
        text("The confetti: a blue block with a striped cap and a cocoa tile, two green straps, a yellow pallet slab and a cocoa block with twelve cream and cherry dots.", "Das Konfetti: ein blauer Klotz mit gestreifter Kappe und kakaobrauner Fliese, zwei grüne Bänder, eine gelbe Palettenscheibe und ein kakaobrauner Klotz mit zwölf cremeweissen und kirschroten Punkten."),
        text("Straps 72 mm (4.5 times the band), pedestals 80 mm stems with 112 mm heads, cable hole 110 mm, pallet one 144 mm slab: every colour that can is at least twice the 0.1 mm contour of the thin pen. The six field plates stay 39 mm thick on their bones and print as an ink-striped cap of the stack; they show their blue and cocoa when laid out.", "Bänder 72 mm (4,5-faches Band), Stützen mit 80-mm-Schaft und 112-mm-Kopf, Kabelloch 110 mm, Palette eine 144-mm-Scheibe: jede Farbe, die es kann, misst mindestens das Doppelte der 0,1-mm-Kontur des dünnen Stifts. Die sechs Feldplatten bleiben an ihren Knochen 39 mm dick und drucken als tintengestreifte Kappe des Stapels; ausgelegt zeigen sie ihr Blau und Kakaobraun."),
        text("Stock and battens are one block, the pallet one slab, the crate one block; every field plate, pedestal and strap half keeps its own part because it moves alone. Trace of use: the ink cable hole in the top tile; three pedestals stay rusty cherry.", "Vorrat und Latten sind ein Klotz, die Palette eine Scheibe, die Kiste ein Klotz; jede Feldplatte, jede Stütze und jede Bandhälfte behält ihr eigenes Teil, weil sie sich allein bewegt. Gebrauchsspur: das tintenschwarze Kabelloch in der obersten Fliese; drei Stützen bleiben rostig kirschrot."),
        text("Pallet feet, ragged stacking, worn patch and every smaller part.", "Palettenfüsse, Stapelversatz, Laufspur und alle kleineren Teile."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
