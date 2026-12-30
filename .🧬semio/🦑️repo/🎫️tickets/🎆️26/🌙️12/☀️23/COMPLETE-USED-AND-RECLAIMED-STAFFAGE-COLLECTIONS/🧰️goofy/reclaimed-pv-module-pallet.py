"""🍰 Goofy reclaimed photovoltaic module pallet: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 reclaimed-pv-module-pallet.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/reclaimed-pv-module-pallet.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/reclaimed-pv-module-pallet"
ALU, GLASS, CELL, SHEET, POLYMER, WOOD, BOARD, STRAP = "aluminium-anodised", "solar-glass", "cell-encapsulant", "backsheet-yellowed", "box-polymer", "pallet-softwood", "solid-board", "pet-strap"
SIDES = (("near", -1), ("far", 1))


def tyre(k, y, back, front, half, corner, r):
    """🛟 The frame of the loose module: one cream hose bent to a lying rounded rectangle (its centre line from `back` to `front`, `half` to each side)."""
    path = [(back, 0.0)]
    for x, z, start in ((back + corner, half - corner, -90), (front - corner, half - corner, 0), (front - corner, corner - half, 90), (back + corner, corner - half, 180)):
        path += [(x + corner * math.sin(math.radians(start + a)), z + corner * math.cos(math.radians(start + a))) for a in (0, 22.5, 45, 67.5, 90)]
    path += [(back, 0.0), (back, 0.03)]
    k.bend("module-frame", "module", "cream", ALU, [(x, y, z, r) for x, z in path], sagittal=False)
    k.near["module-frame"].update(e=1.0, f=1.0)


def hoop(k, id, x, half, low, high, out):
    """🎀 One vertical strap: a flat green belt round the whole stack, proud on both long sides and on top."""
    k.egg(id, "straps", "grass", STRAP, "y", [(low, x, half, out), (low + 0.02, x, half, out), (high - 0.01, x, half, out), (high, x, half, out - 0.006)], exponent=9)
    k.near[id].update(e=0.6, f=-1.5, p=0.497)


def girth(k, y, half, ahead, out):
    """🎗️ The strap round the waist of the stack: one flat green belt, proud on all four sides."""
    k.egg("girth", "straps", "grass", STRAP, "y", [(y - half, 0.850, ahead - 0.003, out - 0.003), (y - half * 0.6, 0.850, ahead, out), (y + half * 0.6, 0.850, ahead, out), (y + half, 0.850, ahead - 0.003, out - 0.003)], exponent=24)
    k.near["girth"].update(e=0.7, f=0.9)


def rail(k, tag, x, y, thick, high, half):
    k.box("rail-" + tag, "rail-" + tag, "sky", ALU, x, y, 0.0, thick, high, half)
    k.near["rail-" + tag].update(e=1.1)


def character(k):
    k.pen = 0.12
    for tag, z in (("near", -0.450), ("middle", 0.0), ("far", 0.450)):
        k.box("skid-" + tag, "pallet", "shade", WOOD, 0.850, 0.015, z, 0.850, 0.015, 0.053)
        for end, x in (("back", 0.080), ("middle", 0.850), ("front", 1.620)):
            k.box("block-%s-%s" % (end, tag), "pallet", "sunflower", WOOD, x, 0.063, z, 0.078, 0.036, 0.054)
    for tag, x in (("back", 0.094), ("middle", 0.850), ("front", 1.606)):
        k.box("cross-board-" + tag, "pallet", "shade", WOOD, x, 0.1165, 0.0, 0.078, 0.0215, 0.503)
        k.near["cross-board-" + tag].update(f=-1.0)
    for j, z in enumerate((-0.453, -0.302, -0.151, 0.0, 0.151, 0.302, 0.453)):
        k.box("deck-board-%d" % (j + 1), "pallet", "shade", WOOD, 0.850, 0.132, z, 0.850, 0.014, 0.052)
    for j, y in enumerate((0.184, 0.264, 0.343, 0.423, 0.502, 0.582, 0.661, 0.741, 0.820, 0.900, 0.979, 1.059)):
        k.box("layer-%02d" % (j + 1), "stock", "sky" if j % 2 else "cream", ALU, 0.850, y, 0.0, 0.825, 0.041, 0.495)
    for tag, x in (("1", 0.560), ("2", 0.850), ("3", 1.140)):
        k.box("top-gap-" + tag, "stock", "cream", CELL, x, 1.099, 0.0, 0.023, 0.003, 0.430)
    for side, s in SIDES:
        k.box("top-gap-long-" + side, "stock", "cream", CELL, 0.850, 1.099, s * 0.155, 0.760, 0.003, 0.023)
    for end, x in (("back", 0.054), ("front", 1.646)):
        for side, s in SIDES:
            k.box("protector-%s-%s" % (end, side), "protectors", "sunflower", BOARD, x, 0.622, s * 0.461, 0.043, 0.476, 0.043)
            k.near["protector-%s-%s" % (end, side)].update(p=0.2)
    for tag, x, y, r in (("1", 0.052, 0.300, 0.034), ("2", 0.060, 0.860, 0.026), ("3", 1.648, 0.440, 0.038)):
        k.bead("scuff-near-" + tag, "protectors", "shade", BOARD, (x, y, -0.504), (0.022, r, 0.004))
    for tag, y, z in (("1", 0.330, -0.462), ("2", 0.880, 0.464)):
        k.bead("scuff-front-" + tag, "protectors", "shade", BOARD, (1.689, y, z), (0.004, 0.034, 0.022))
    hoop(k, "strap-back", 0.375, 0.030, 0.112, 1.1040, 0.508)
    hoop(k, "strap-front", 1.325, 0.030, 0.112, 1.1040, 0.508)
    girth(k, 0.622, 0.028, 0.843, 0.508)
    k.box("pane", "module", "cream", GLASS, 0.850, 1.115, 0.0, 0.815, 0.005, 0.480)
    for i, x in enumerate((0.300, 0.591, 0.882, 1.173, 1.464)):
        for j, z in enumerate((-0.288, 0.0, 0.288)):
            k.box("cell-%d-%d" % (i + 1, j + 1), "module", "sky", CELL, x, 1.109, z, 0.132, 0.004, 0.130)
    k.box("dirt-band", "module", "shade", GLASS, 0.110, 1.109, 0.0, 0.026, 0.004, 0.390)
    tyre(k, 1.131, 0.052, 1.648, 0.468, 0.130, 0.027)
    for end, x in (("lower", 0.485), ("upper", 1.215)):
        for side, s in SIDES:
            k.box("clamp-bite-%s-%s" % (end, side), "module", "cherry", ALU, x, 1.1085, s * 0.460, 0.075, 0.006, 0.034)
    k.box("backsheet", "module-back", "sunflower", SHEET, 0.850, 1.127, 0.0, 0.815, 0.006, 0.480)
    k.bead("burn-1", "module-back", "shade", SHEET, (0.740, 1.134, 0.270), (0.130, 0.005, 0.095))
    k.bead("burn-2", "module-back", "shade", SHEET, (0.560, 1.134, -0.180), (0.090, 0.005, 0.120))
    k.box("label-ghost", "module-back", "cream", SHEET, 0.205, 1.135, 0.0, 0.070, 0.004, 0.120)
    k.box("junction-box", "module-back", "ink", POLYMER, 1.490, 1.150, 0.0, 0.080, 0.020, 0.085)
    for side, s in SIDES:
        k.bend("cable-" + side, "module-back", "ink", POLYMER, [(1.430, 1.145, s * 0.045, 0.011), (1.200, 1.145, s * 0.050, 0.011), (1.020, 1.145, s * 0.045, 0.011), (0.960, 1.145, s * 0.065, 0.011), (0.935, 1.145, s * 0.125, 0.011), (0.960, 1.145, s * 0.185, 0.011), (1.020, 1.145, s * 0.210, 0.011), (1.130, 1.145, s * 0.205, 0.011)], sagittal=False)
        k.bar("plug-" + side, "module-back", "cherry", POLYMER, (1.140, 1.152, s * 0.205), (1.230, 1.152, s * 0.205), 0.024, 0.018)
    rail(k, "upper", 1.325, 1.163, 0.024, 0.022, 0.505)
    rail(k, "lower", 0.375, 1.163, 0.024, 0.022, 0.505)
    for tag, hinge, toe in (("upper", 1.283, 0.526), ("lower", 0.333, 0.051)):
        for side, s in SIDES:
            k.bead("hinge-%s-%s" % (tag, side), "rail-" + tag, "shade", ALU, (hinge, 1.160, s * 0.400), (0.036, 0.022, 0.036))
            k.bar("leg-%s-%s" % (tag, side), "leg-" + tag, "sky", ALU, (hinge - 0.010, 1.164, s * 0.400), (toe + 0.012, 1.164, s * 0.400), 0.018, 0.021)
            k.bead("shoe-%s-%s" % (tag, side), "leg-" + tag, "cherry", ALU, (toe, 1.153, s * 0.400), (0.015, 0.032, 0.052))
    return (
        text("The character: a layer cake of solar modules. Twelve cushions in cream and sky blue lie on a cocoa pallet with sunflower blocks, squeezed by green belts, with sunflower corner boards. The cherry on top is the loose module: a cream lilo with a sun-yellowed back, black box with two noodle cables, folded sky-blue legs in cherry shoes; turned over it is a chocolate bar of blue cells.", "Die Figur: eine Schichttorte aus Solarmodulen. Zwölf Kissen in Creme und Himmelblau liegen auf einer kakaobraunen Palette mit sonnengelben Klötzen, von grünen Gürteln zusammengedrückt, mit sonnengelben Eckpappen. Die Krönung ist das lose Modul: eine cremeweiße Luftmatratze mit sonnenvergilbtem Rücken, schwarzer Dose mit zwei Nudelkabeln, eingeklappten himmelblauen Beinen in kirschroten Schuhen; gewendet ist es eine Schokoladentafel aus blauen Zellen."),
        text("Straps 56 to 60 mm instead of 16 mm wide, protectors 86 mm instead of 60 mm, the module frame a 54 mm hose instead of a 40 mm profile with an 11 mm lip, cables 22 mm instead of 6 mm, plugs 48 mm instead of 18 mm, clamp bites 150 x 68 mm instead of 70 x 16 mm, shoes 104 mm instead of 80 mm wide. The outer box is that of the real pallet.", "Bänder 56 bis 60 mm statt 16 mm breit, Eckpappen 86 mm statt 60 mm, der Modulrahmen ein 54-mm-Schlauch statt eines 40-mm-Profils mit 11-mm-Lippe, Kabel 22 mm statt 6 mm, Stecker 48 mm statt 18 mm, Klemmstellen 150 x 68 mm statt 70 x 16 mm, Schuhe 104 mm statt 80 mm breit. Der äußere Umriss ist der der echten Palette."),
        text("Twenty-four modules are twelve cushions of 80 mm, sixty cells are fifteen pillows. The loose module is an open ring with a cell side and a back sheet. Traces of use: the sunflower yellow of the back sheet, two scorched clouds, the pale ghost of the label, the dirt band along the lower glass edge, four cherry clamp bites on the long frame bars of the glass side, five scuffs on the corner boards, the weathered pallet boards.", "Vierundzwanzig Module sind zwölf Kissen von 80 mm, sechzig Zellen sind fünfzehn Polster. Das lose Modul ist ein offener Ring mit einer Zellenseite und einer Rückseitenfolie. Gebrauchsspuren: das Sonnengelb der Rückseitenfolie, zwei angesengte Wolken, der blasse Schatten des Typenschilds, das Schmutzband an der unteren Glaskante, vier kirschrote Klemmstellen auf den langen Rahmenseiten der Glasseite, fünf Schrammen an den Eckpappen, die verwitterten Palettenbretter."),
        text("The bottom run of the straps between the blocks, rail slots, single hinge cheeks, wood grain.", "Der untere Lauf der Bänder zwischen den Klötzen, Schienennuten, einzelne Scharnierwangen, Holzmaserung."),
    )


def toy(k):
    k.pen = 0.08
    for tag, z in (("near", -0.440), ("middle", 0.0), ("far", 0.440)):
        k.box("skid-" + tag, "pallet", "shade", WOOD, 0.850, 0.018, z, 0.850, 0.018, 0.063)
        for end, x in (("back", 0.088), ("middle", 0.850), ("front", 1.612)):
            k.box("block-%s-%s" % (end, tag), "pallet", "sunflower", WOOD, x, 0.070, z, 0.086, 0.040, 0.064)
    for tag, x in (("back", 0.100), ("middle", 0.850), ("front", 1.600)):
        k.box("cross-board-" + tag, "pallet", "shade", WOOD, x, 0.119, 0.0, 0.084, 0.019, 0.500)
        k.near["cross-board-" + tag].update(f=-1.0)
    for j, z in enumerate((-0.432, -0.216, 0.0, 0.216, 0.432)):
        k.box("deck-board-%d" % (j + 1), "pallet", "shade", WOOD, 0.850, 0.125, z, 0.850, 0.021, 0.072)
    for j, y in enumerate((0.205, 0.324, 0.443, 0.562, 0.682, 0.801, 0.920, 1.039)):
        k.box("layer-%d" % (j + 1), "stock", "sky" if j % 2 else "cream", ALU, 0.850, y, 0.0, 0.825, 0.061, 0.495)
    for tag, x in (("1", 0.580), ("2", 0.850), ("3", 1.120)):
        k.box("top-gap-" + tag, "stock", "cream", CELL, x, 1.099, 0.0, 0.032, 0.003, 0.420)
    k.box("top-gap-long", "stock", "cream", CELL, 0.850, 1.099, 0.0, 0.750, 0.003, 0.032)
    for end, x in (("back", 0.062), ("front", 1.638)):
        for side, s in SIDES:
            k.box("protector-%s-%s" % (end, side), "protectors", "sunflower", BOARD, x, 0.622, s * 0.453, 0.052, 0.476, 0.052)
            k.near["protector-%s-%s" % (end, side)].update(p=0.2)
    k.bead("scuff-near-1", "protectors", "shade", BOARD, (0.062, 0.330, -0.504), (0.030, 0.050, 0.005))
    k.bead("scuff-near-3", "protectors", "shade", BOARD, (1.638, 0.860, -0.504), (0.030, 0.050, 0.005))
    k.bead("scuff-front-1", "protectors", "shade", BOARD, (1.690, 0.330, -0.453), (0.005, 0.050, 0.030))
    hoop(k, "strap-back", 0.375, 0.042, 0.106, 1.1040, 0.509)
    hoop(k, "strap-front", 1.325, 0.042, 0.106, 1.1040, 0.509)
    girth(k, 0.622, 0.036, 0.844, 0.509)
    k.box("pane", "module", "cream", GLASS, 0.850, 1.116, 0.0, 0.815, 0.006, 0.480)
    for i, x in enumerate((0.345, 0.706, 1.067, 1.428)):
        for j, z in enumerate((-0.212, 0.212)):
            k.box("cell-%d-%d" % (i + 1, j + 1), "module", "sky", CELL, x, 1.109, z, 0.162, 0.005, 0.192)
    k.box("dirt-band", "module", "shade", GLASS, 0.120, 1.109, 0.0, 0.034, 0.005, 0.380)
    tyre(k, 1.133, 0.055, 1.645, 0.465, 0.140, 0.030)
    k.box("backsheet", "module-back", "sunflower", SHEET, 0.850, 1.129, 0.0, 0.815, 0.007, 0.480)
    k.bead("burn-1", "module-back", "shade", SHEET, (0.740, 1.136, 0.230), (0.140, 0.006, 0.100))
    k.bead("burn-2", "module-back", "shade", SHEET, (0.590, 1.136, -0.170), (0.095, 0.006, 0.130))
    k.box("junction-box", "module-back", "ink", POLYMER, 1.490, 1.152, 0.0, 0.090, 0.022, 0.095)
    for side, s in SIDES:
        k.bend("cable-" + side, "module-back", "ink", POLYMER, [(1.430, 1.147, s * 0.055, 0.014), (1.200, 1.147, s * 0.058, 0.014), (1.060, 1.147, s * 0.060, 0.014), (0.985, 1.147, s * 0.090, 0.014), (0.985, 1.147, s * 0.160, 0.014), (1.050, 1.147, s * 0.195, 0.014), (1.130, 1.147, s * 0.200, 0.014)], sagittal=False)
        k.bar("plug-" + side, "module-back", "cherry", POLYMER, (1.140, 1.152, s * 0.200), (1.220, 1.152, s * 0.200), 0.032, 0.026)
    rail(k, "upper", 1.325, 1.160, 0.030, 0.025, 0.505)
    rail(k, "lower", 0.375, 1.160, 0.030, 0.025, 0.505)
    for tag, hinge, toe in (("upper", 1.283, 0.530), ("lower", 0.333, 0.055)):
        for side, s in SIDES:
            k.bar("leg-%s-%s" % (tag, side), "leg-" + tag, "sky", ALU, (hinge - 0.010, 1.159, s * 0.390), (toe + 0.012, 1.159, s * 0.390), 0.025, 0.027)
            k.bead("shoe-%s-%s" % (tag, side), "leg-" + tag, "cherry", ALU, (toe, 1.145, s * 0.390), (0.019, 0.041, 0.066))
    return (
        text("The toy: the same layer cake with eight fat cushions, green belts and sunflower corners; on top the cream lilo with its yellow back, black box and noodle cables, sky-blue legs in cherry shoes.", "Das Spielzeug: dieselbe Schichttorte mit acht dicken Kissen, grünen Gürteln und sonnengelben Ecken; obenauf die cremeweiße Luftmatratze mit gelbem Rücken, schwarzer Dose und Nudelkabeln, himmelblauen Beinen in kirschroten Schuhen."),
        text("Straps 72 to 84 mm instead of 16 mm wide, protectors 104 mm instead of 60 mm, frame hose 60 mm, legs 50 to 54 mm instead of 30 mm, plugs 64 mm instead of 18 mm, shoes 132 mm instead of 80 mm wide, blocks 128 mm instead of 100 mm. The outer box is unchanged.", "Bänder 72 bis 84 mm statt 16 mm breit, Eckpappen 104 mm statt 60 mm, Rahmenschlauch 60 mm, Beine 50 bis 54 mm statt 30 mm, Stecker 64 mm statt 18 mm, Schuhe 132 mm statt 80 mm breit, Klötze 128 mm statt 100 mm. Der äußere Umriss ist unverändert."),
        text("Eight cushions stand for twenty-four modules, eight cell pillows for sixty, five deck boards for seven. The loose module stays an open ring with cell side and back sheet; two scorched clouds, the dirt band and three scuffs remain.", "Acht Kissen stehen für vierundzwanzig Module, acht Zellenpolster für sechzig, fünf Deckbretter für sieben. Das lose Modul bleibt ein offener Ring mit Zellenseite und Rückseitenfolie; zwei angesengte Wolken, das Schmutzband und drei Schrammen bleiben."),
        text("Hinges, clamp bites, label ghost.", "Scharniere, Klemmstellen, Schatten des Typenschilds."),
    )


def pictogram(k):
    k.pen = 0.05
    for side, z in (("near", -0.425), ("middle", 0.0), ("far", 0.425)):
        for end, x in (("back", 0.100), ("middle", 0.850), ("front", 1.600)):
            k.box("block-%s-%s" % (end, side), "pallet", "sunflower", WOOD, x, 0.048, z, 0.100, 0.048, 0.080)
    k.box("deck", "pallet", "shade", WOOD, 0.850, 0.115, 0.0, 0.850, 0.032, 0.505)
    for j, y in enumerate((0.241, 0.431, 0.621, 0.811, 1.002)):
        k.box("layer-%d" % (j + 1), "stock", "cream" if j % 2 else "sky", ALU, 0.850, y, 0.0, 0.825, 0.097, 0.495)
    for tag, x in (("1", 0.620), ("2", 1.080)):
        k.box("top-gap-" + tag, "stock", "cream", CELL, x, 1.099, 0.0, 0.040, 0.003, 0.400)
    for end, x in (("back", 0.078), ("front", 1.622)):
        for side, s in SIDES:
            k.box("protector-%s-%s" % (end, side), "protectors", "sunflower", BOARD, x, 0.622, s * 0.438, 0.068, 0.476, 0.068)
            k.near["protector-%s-%s" % (end, side)].update(p=0.2)
    hoop(k, "strap-back", 0.375, 0.060, 0.100, 1.1040, 0.511)
    hoop(k, "strap-front", 1.325, 0.060, 0.100, 1.1040, 0.511)
    girth(k, 0.622, 0.050, 0.846, 0.511)
    k.box("pane", "module", "cream", GLASS, 0.850, 1.117, 0.0, 0.805, 0.007, 0.475)
    for i, x in enumerate((0.375, 0.850, 1.325)):
        for j, z in enumerate((-0.205, 0.205)):
            k.box("cell-%d-%d" % (i + 1, j + 1), "module", "sky", CELL, x, 1.109, z, 0.205, 0.006, 0.180)
    tyre(k, 1.136, 0.062, 1.638, 0.458, 0.150, 0.036)
    k.box("backsheet", "module-back", "sunflower", SHEET, 0.850, 1.132, 0.0, 0.805, 0.008, 0.475)
    k.bead("burn-1", "module-back", "shade", SHEET, (0.780, 1.140, 0.090), (0.190, 0.008, 0.150))
    k.box("junction-box", "module-back", "ink", POLYMER, 1.490, 1.154, 0.0, 0.080, 0.026, 0.110)
    rail(k, "upper", 1.325, 1.156, 0.044, 0.029, 0.505)
    rail(k, "lower", 0.375, 1.156, 0.044, 0.029, 0.505)
    for tag, hinge, toe in (("upper", 1.283, 0.536), ("lower", 0.333, 0.061)):
        for side, s in SIDES:
            k.bar("leg-%s-%s" % (tag, side), "leg-" + tag, "sky", ALU, (hinge - 0.010, 1.149, s * 0.370), (toe + 0.015, 1.149, s * 0.370), 0.036)
            k.bead("shoe-%s-%s" % (tag, side), "leg-" + tag, "cherry", ALU, (toe, 1.143, s * 0.370), (0.025, 0.042, 0.088))
    return (
        text("The pictogram: a five-layer cake in sky blue and cream with a green cross of belts and sunflower corners, on nine sunflower feet; on top the yellow-backed module with black box and cherry shoes.", "Das Piktogramm: eine fünfstöckige Torte in Himmelblau und Creme mit grünem Gürtelkreuz und sonnengelben Ecken auf neun sonnengelben Füßen; obenauf das Modul mit gelbem Rücken, schwarzer Dose und kirschroten Schuhen."),
        text("Straps 100 to 120 mm instead of 16 mm wide, protectors 136 mm instead of 60 mm, frame hose 72 mm, rails 88 mm instead of 40 mm, legs 72 mm instead of 30 mm, shoes 176 mm instead of 80 mm wide.", "Bänder 100 bis 120 mm statt 16 mm breit, Eckpappen 136 mm statt 60 mm, Rahmenschlauch 72 mm, Schienen 88 mm statt 40 mm, Beine 72 mm statt 30 mm, Schuhe 176 mm statt 80 mm breit."),
        text("Five layers of 192 mm, six cell pillows, one scorched cloud; skids and blocks are nine feet, the deck is one plate. The loose module keeps ring, cells, back sheet, rails and all four legs, because it leaves the pallet.", "Fünf Schichten von 192 mm, sechs Zellenpolster, eine angesengte Wolke; Kufen und Klötze sind neun Füße, das Deck ist eine Platte. Das lose Modul behält Ring, Zellen, Rückseitenfolie, Schienen und alle vier Beine, weil es die Palette verlässt."),
        text("Cables and plugs, dirt band, scuffs, single boards.", "Kabel und Stecker, Schmutzband, Schrammen, einzelne Bretter."),
    )


def confetti(k):
    k.pen = 0.04
    for end, x in (("back", 0.130), ("middle", 0.850), ("front", 1.570)):
        k.box("block-" + end, "pallet", "sunflower", WOOD, x, 0.055, 0.0, 0.130, 0.055, 0.490)
    k.box("deck", "pallet", "shade", WOOD, 0.850, 0.115, 0.0, 0.850, 0.045, 0.505)
    for j, y in enumerate((0.317, 0.630, 0.942)):
        k.box("layer-%d" % (j + 1), "stock", "cream" if j % 2 else "sky", ALU, 0.850, y, 0.0, 0.825, 0.160, 0.495)
    for end, x in (("back", 0.100), ("front", 1.600)):
        for side, s in SIDES:
            k.box("protector-%s-%s" % (end, side), "protectors", "sunflower", BOARD, x, 0.632, s * 0.414, 0.090, 0.466, 0.090)
            k.near["protector-%s-%s" % (end, side)].update(p=0.2)
    hoop(k, "strap-back", 0.425, 0.090, 0.110, 1.1040, 0.512)
    hoop(k, "strap-front", 1.275, 0.090, 0.110, 1.1040, 0.512)
    k.box("module-frame", "module", "cream", ALU, 0.850, 1.135, 0.0, 0.825, 0.035, 0.495)
    k.near["module-frame"].update(e=1.0, f=1.0)
    for tag, x in (("lower", 0.470), ("upper", 1.230)):
        k.box("cell-" + tag, "module", "sky", CELL, x, 1.104, 0.0, 0.325, 0.008, 0.390)
    k.box("backsheet", "module-back", "sunflower", SHEET, 0.850, 1.166, 0.0, 0.740, 0.010, 0.410)
    k.bead("junction-box", "module-back", "ink", POLYMER, (1.490, 1.166, 0.0), (0.075, 0.018, 0.110))
    for tag, hinge, toe in (("upper", 1.283, 0.541), ("lower", 0.333, 0.066)):
        for side, s in SIDES:
            k.bar("leg-%s-%s" % (tag, side), "leg-" + tag, "sky", ALU, (hinge - 0.010, 1.144, s * 0.330), (toe + 0.020, 1.144, s * 0.330), 0.040)
            k.bead("shoe-%s-%s" % (tag, side), "leg-" + tag, "cherry", ALU, (toe + 0.012, 1.142, s * 0.330), (0.042, 0.042, 0.105))
            k.near["leg-%s-%s" % (tag, side)].update(p=0.1)
            k.near["shoe-%s-%s" % (tag, side)].update(p=0.11)
    return (
        text("The confetti: three fat layers with two green belts on a cocoa plate, a yellow-backed lid with four sky-blue legs.", "Das Konfetti: drei dicke Schichten mit zwei grünen Gürteln auf einem kakaobraunen Teller, ein Deckel mit gelbem Rücken und vier himmelblauen Beinen."),
        text("Straps 180 mm instead of 16 mm wide, protectors 180 mm instead of 60 mm, the module 70 mm instead of 40 mm thick, legs 80 mm instead of 30 mm, shoes 210 mm instead of 80 mm wide.", "Bänder 180 mm statt 16 mm breit, Eckpappen 180 mm statt 60 mm, das Modul 70 mm statt 40 mm dick, Beine 80 mm statt 30 mm, Schuhe 210 mm statt 80 mm breit."),
        text("Three layers of 320 mm, three cross feet, the loose module one slab with two cell pillows below and a yellow back above; its four legs stay figures of their own. The yellowed back is the one trace of use.", "Drei Schichten von 320 mm, drei Querfüße, das lose Modul eine Platte mit zwei Zellenpolstern unten und gelbem Rücken oben; seine vier Beine bleiben eigene Figuren. Der vergilbte Rücken ist die eine Gebrauchsspur."),
        text("Girth strap, rails, scorched clouds, cables.", "Umlaufendes Band, Schienen, angesengte Wolken, Kabel."),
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
