"""🌅️ Retro: reclaimed photovoltaic module pallet, a striped teal and cream record stack between burnt-orange corners on a mustard pallet, the loose module on top in a mustard frame, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/reclaimed-pv-module-pallet.md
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

SLUG, FOLDER = "reclaimed-pv-module-pallet", "🧱️components/reclaimed-pv-module-pallet"
PA, ST, PR, SR, MO, BK = "pallet", "stock", "protectors", "straps", "module", "module-back"
RU, RL, LU, LL = "rail-upper", "rail-lower", "leg-upper", "leg-lower"
WOOD, ALU, GLASS, CELL, SHEET, BOX, BOARD, PET = "pallet-softwood", "aluminium-anodised", "solar-glass", "cell-encapsulant", "backsheet-yellowed", "box-polymer", "solid-board", "pet-strap"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the reclaimed photovoltaic module pallet: the strapped stack is a striped teal and cream block between burnt-orange corner boards, the loose module a mustard frame with a cream rear and a teal cell face that turns to the sun on brown-black legs.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der Palette gebrauchter Photovoltaikmodule gezeichnet: der umreifte Stapel ist ein petrol und creme gestreifter Block zwischen gebranntorangen Kantenbrettern, das lose Modul ein senfgelber Rahmen mit cremefarbener Rückseite und petrolfarbener Zellenseite, die sich auf braunschwarzen Beinen zur Sonne dreht."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (2 - near, ahead, up)


def box(f, id, bone, x0, x1, y0, y1, z0, z1, ink, material, **kw):
    """📦️ A squared part between hand-set world bounds."""
    f.slab(id, bone, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], z0, z1, ink, material, order(z0, x1, y1), **kw)


def tile(f, id, bone, u0, u1, w0, w1, v0, v1, ink, material, z, **kw):
    """🀄️ A squared plate on the module: hand-set bounds along and across its bone, thickness along the normal."""
    f.board(id, bone, [(u0, w0), (u1, w0), (u1, w1), (u0, w1)], v0, v1, ink, material, z, **kw)


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.18)
    for tag, a, b in (("right", -.505, -.405), ("centre", -.05, .05), ("left", .405, .505)):
        f.slab(f"skid-{tag}", PA, [(0, .008), (.008, 0), (1.692, 0), (1.7, .008), (1.7, .022), (0, .022)], a, b, OR, WOOD, order(a, 1.7, .022))
        for row, c, d in (("rear", 0, .145), ("middle", .7775, .9225), ("front", 1.555, 1.7)):
            f.slab(f"block-{row}-{tag}", PA, [(c, .022), (d, .022), (d, .1), (c, .1)], a, b, MU, WOOD, order(a, d, .1))
    for row, c, d in (("rear", 0, .145), ("middle", .7775, .9225), ("front", 1.555, 1.7)):
        box(f, f"cross-board-{row}", PA, c, d, .1, .122, -.505, .505, OR, WOOD)
    for i, (a, ink) in enumerate(((-.505, MU), (-.353, OR), (-.202, MU), (-.05, OR), (.102, MU), (.253, OR), (.405, MU))):
        f.slab(f"deck-board-{i}", PA, [(0, .122), (1.7, .122), (1.7, .138), (1.694, .144), (.006, .144), (0, .138)], a, a + .1, ink, WOOD, order(a, 1.7, .144))

    for i, y in enumerate((.144, .184, .224, .264, .304, .344, .384, .424, .464, .504, .544, .584, .624, .664, .704, .744, .784, .824, .864, .904, .944, .984, 1.024), 1):
        f.slab(f"layer-{i:02d}", ST, [(.025, y), (1.675, y), (1.675, y + .034), (1.669, y + .04), (.031, y + .04), (.025, y + .034)], -.495, .495, TE if i % 2 else CR, ALU, order(-.495, 1.675, y + .04))
    box(f, "layer-24-right", ST, .025, 1.675, 1.064, 1.104, -.495, -.473, CR, ALU)
    box(f, "layer-24-left", ST, .025, 1.675, 1.064, 1.104, .473, .495, CR, ALU)
    box(f, "layer-24-rear", ST, .025, .047, 1.064, 1.104, -.473, .473, CR, ALU)
    box(f, "layer-24-front", ST, 1.653, 1.675, 1.064, 1.104, -.473, .473, CR, ALU)
    box(f, "layer-24-pane", ST, .047, 1.653, 1.08, 1.097, -.473, .473, TE, GLASS)
    for i, x in enumerate((.214, .373, .532, .691, .85, 1.009, 1.168, 1.327, 1.486), 1):
        box(f, f"layer-24-row-{i}", ST, x - .005, x + .005, 1.095, 1.1, -.473, .473, CR, CELL)
    for i, z in enumerate((-.318, -.159, 0, .159, .318), 1):
        box(f, f"layer-24-column-{i}", ST, .047, 1.653, 1.095, 1.1005, z - .005, z + .005, CR, CELL)

    f.board("protector-rear-right", PR, [(.017, -.503), (.077, -.503), (.077, -.495), (.025, -.495), (.025, -.443), (.017, -.443)], 0, .96, OR, BOARD, (2.503, .077, 1.104))
    f.board("protector-rear-left", PR, [(.017, .503), (.017, .443), (.025, .443), (.025, .495), (.077, .495), (.077, .503)], 0, .96, OR, BOARD, (1.557, .077, 1.104))
    f.board("protector-front-right", PR, [(1.683, -.503), (1.683, -.443), (1.675, -.443), (1.675, -.495), (1.623, -.495), (1.623, -.503)], 0, .96, OR, BOARD, (2.503, 1.683, 1.104))
    f.board("protector-front-left", PR, [(1.683, .503), (1.623, .503), (1.623, .495), (1.675, .495), (1.675, .443), (1.683, .443)], 0, .96, OR, BOARD, (1.557, 1.683, 1.104))
    for side, a, b in (("right", -.5042, -.5), ("left", .5, .5042)):
        for tag, scuff in (
            ("rear-low", [(.017, .3), (.017, .352), (.046, .342), (.034, .322)]),
            ("rear-high", [(.077, .8), (.05, .816), (.058, .834), (.044, .85), (.077, .858)]),
            ("front-low", [(1.683, .43), (1.652, .444), (1.662, .468), (1.683, .482)]),
            ("front-high", [(1.623, .93), (1.623, .982), (1.648, .972), (1.64, .95)])):
            f.slab(f"scuff-{tag}-{side}", PR, scuff, a, b, CR, BOARD, order(a, scuff[0][0], .9))
    f.slab("scuff-end-right", PR, [(1.68, .75), (1.6842, .75), (1.6842, .8), (1.68, .8)], -.48, -.452, CR, BOARD, order(-.48, 1.6842, .8))
    f.slab("scuff-end-left", PR, [(1.68, .36), (1.6842, .36), (1.6842, .42), (1.68, .42)], .458, .49, CR, BOARD, order(.458, 1.6842, .42))

    box(f, "girth-right", SR, .0155, 1.6845, .64, .66, -.505, -.5, BB, PET)
    box(f, "girth-left", SR, .0155, 1.6845, .64, .66, .5, .505, BB, PET)
    box(f, "girth-rear", SR, .015, .02, .64, .66, -.505, .505, BB, PET)
    box(f, "girth-front", SR, 1.68, 1.685, .64, .66, -.505, .505, BB, PET)
    for tag, x in (("rear", .375), ("front", 1.325)):
        box(f, f"strap-{tag}-right", SR, x - .01, x + .01, .114, 1.1046, -.5065, -.494, BB, PET)
        box(f, f"strap-{tag}-left", SR, x - .01, x + .01, .114, 1.1046, .494, .5065, BB, PET)
        box(f, f"strap-{tag}-top", SR, x - .01, x + .01, 1.1, 1.1047, -.5, .5, BB, PET)
        box(f, f"strap-{tag}-bottom", SR, x - .01, x + .01, .114, .1225, -.5, .5, BB, PET)

    tile(f, "frame-eave", MO, 1.628, 1.65, -.473, .473, -.04, 0, MU, ALU, (2.473, 1.60, 1.105))
    tile(f, "frame-right", MO, 0, 1.65, -.495, -.473, -.04, 0, MU, ALU, (2.495, 1.61, 1.106))
    tile(f, "frame-left", MO, 0, 1.65, .473, .495, -.04, 0, MU, ALU, (1.527, 1.61, 1.106))
    tile(f, "frame-ridge", BK, 0, .022, -.473, .473, -.04, 0, MU, ALU, (2.473, 1.675, 1.119))
    tile(f, "glass-pane", MO, .022, 1.628, -.473, .473, -.009, -.005, TE, GLASS, (2.472, 1.62, 1.110))
    for i, u in enumerate((.189, .348, .507, .666, .825, .984, 1.143, 1.302, 1.461), 1):
        tile(f, f"cell-row-{i}", MO, u - .005, u + .005, -.473, .473, -.0055, -.0025, CR, CELL, (2.471, 1.63, 1.111))
    for i, w in enumerate((-.318, -.159, 0, .159, .318), 1):
        tile(f, f"cell-column-{i}", MO, .022, 1.628, w - .005, w + .005, -.0055, -.0022, CR, CELL, (2.47, 1.631, 1.1112))
    f.board("dirt-band", MO, [(1.628, -.473), (1.628, .473), (1.578, .473), (1.556, .33), (1.584, .16), (1.552, -.02), (1.58, -.21), (1.55, -.36), (1.572, -.473)], -.0055, -.0015, BB, GLASS, (2.469, 1.64, 1.112))
    for tag, u in (("high", .39), ("low", 1.19)):
        tile(f, f"clamp-bite-{tag}-right", MO, u, u + .07, -.488, -.475, -.004, .0007, CR, ALU, (2.488, 1.65, 1.113))
        tile(f, f"clamp-bite-{tag}-left", MO, u, u + .07, .475, .488, -.004, .0007, CR, ALU, (1.524, 1.65, 1.113))

    tile(f, "backsheet", BK, .022, 1.628, -.473, .473, -.0135, -.009, CR, SHEET, (2.4725, 1.5, 1.12))
    f.board("browning-large", BK, blob([(.72, .18), (.76, .34), (.88, .39), (.99, .31), (.96, .19), (.84, .21)], 6), -.0165, -.013, MU, SHEET, (1.8, 1.45, 1.121))
    f.board("browning-core", BK, blob([(.77, .24), (.8, .33), (.88, .35), (.93, .28), (.84, .27)], 6), -.0185, -.016, OR, SHEET, (1.76, 1.46, 1.122))
    f.board("browning-small", BK, blob([(1.1, -.3), (1.13, -.18), (1.21, -.16), (1.24, -.26), (1.17, -.33)], 6), -.0165, -.013, MU, SHEET, (2.33, 1.44, 1.121))
    tile(f, "label-glue", BK, .8, .95, -.13, .01, -.0165, -.013, MU, SHEET, (2.13, 1.45, 1.121))
    tile(f, "label-ghost", BK, .814, .936, -.116, -.004, -.0185, -.016, CR, SHEET, (2.116, 1.46, 1.122))
    f.board("junction-box", BK, [(.12, -.043), (.132, -.055), (.223, -.055), (.235, -.043), (.235, .043), (.223, .055), (.132, .055), (.12, .043)], -.0345, -.013, BB, BOX, (2.055, 1.555, 1.135))
    tile(f, "junction-lid", BK, .14, .215, -.035, .035, -.038, -.034, OR, BOX, (2.035, 1.535, 1.136))
    for tag, s in (("plus", 1), ("minus", -1)):
        f.path(f"cable-{tag}", BK, [(1.445, 1.1235, s * .03, .006), (1.2, 1.1235, s * .03, .006), (1.05, 1.1235, s * .032, .006), (.998, 1.1235, s * .05, .006), (.972, 1.1235, s * .085, .006), (.972, 1.1235, s * .13, .006), (.996, 1.1235, s * .172, .006), (1.05, 1.1235, s * .197, .006), (1.2, 1.1235, s * .2, .006), (1.305, 1.1235, s * .2, .006)], BB, BOX, (2 - min(s * .03, s * .2), 1.445, 1.13), slender=True)
        f.path(f"connector-{tag}", BK, [(1.296, 1.1255, s * .2, .008), (1.312, 1.1255, s * .2, .012), (1.36, 1.1255, s * .2, .012), (1.373, 1.1255, s * .2, .008)], BB, BOX, (2 - s * .2, 1.373, 1.138))

    for bone, ahead in ((RU, 1.345), (RL, .395)):
        f.slab(bone, bone, [(0, -.034), (.006, -.04), (.034, -.04), (.04, -.034), (.04, 0), (.027, 0), (.027, -.014), (.013, -.014), (.013, 0), (0, 0)], -.505, .505, TE, ALU, order(-.505, ahead, 1.185), world=False)
        for side, w in (("right", -.4), ("left", .4)):
            f.slab(f"{bone}-hinge-{side}", bone, [(.04, -.038), (.066, -.038), (.084, -.026), (.084, -.004), (.04, -.004)], w - .024, w + .024, OR, ALU, order(w - .024, ahead - .04, 1.183), world=False)
    for bone, length, ahead in ((LU, .772, 1.298), (LL, .297, .348)):
        for side, w in (("right", -.4), ("left", .4)):
            f.limb(f"{bone}-{side}", bone, [(-.015, 0, .015, .017, 8, w), (.06, 0, .015, .017, 8, w), (length - .012, 0, .011, .012, 8, w)], BB, ALU, order(w - .017, ahead, 1.18))
            f.slab(f"{bone}-foot-{side}", bone, [(length - .024, -.012), (length - .012, -.02), (length, -.02), (length, .02), (length - .012, .02), (length - .024, .012)], w - .04, w + .04, OR, ALU, order(w - .04, ahead - .5, 1.1845), world=False)
    count = len(f.body)
    drawn = decisions(
        ("A striped block like a stack of records: twenty-four module layers in teal and cream by turns, held by burnt-orange corner boards and a brown-black cross of straps on a mustard and orange pallet; on top the loose module in mustard, showing a cream rear with black box and cable bows, and once turned over a teal face with its cream net of 6 x 10 cells.", "Ein gestreifter Block wie ein Schallplattenstapel: vierundzwanzig Modullagen abwechselnd petrol und creme, gehalten von gebranntorangen Kantenbrettern und einem braunschwarzen Kreuz aus Bändern auf einer senfgelb-orangen Palette; obenauf das lose Modul in Senfgelb mit cremefarbener Rückseite, schwarzer Dose und Kabelbögen, und umgedreht eine petrolfarbene Fläche mit cremefarbenem Netz aus 6 x 10 Zellen."),
        ("Envelope 1.70 x 1.01 x 1.19 m as built. Frame bars 22 mm wide instead of 11 mm at the lip, cell gaps 10 mm instead of 3 mm, straps 20 mm instead of 16 mm, cables 12 mm instead of 6 mm. The legs taper from 34 mm at the hinge to 24 mm above the splayed foot.", "Hüllmass 1,70 x 1,01 x 1,19 m wie gebaut. Rahmenstäbe 22 mm breit statt 11 mm an der Lippe, Zellfugen 10 mm statt 3 mm, Bänder 20 mm statt 16 mm, Kabel 12 mm statt 6 mm. Die Beine verjüngen sich von 34 mm am Gelenk auf 24 mm über dem ausgestellten Fuss."),
        ("Each strapped module is one slab, only the uppermost has a frame, a sunk pane and cells. Traces: ten torn cream scuffs of 25 to 60 mm on the corner boards, two browned patches on the backsheet, the larger with an orange core, the pale ghost of the type label in its rim of glue, a wavy black dirt band along the eave and four cream clamp bites of 70 mm on the long frame bars.", "Jedes umreifte Modul ist eine Platte, nur das oberste hat Rahmen, versenkte Scheibe und Zellen. Spuren: zehn cremefarbene Abschürfungen von 25 bis 60 mm an den Kantenbrettern, zwei gebräunte Flecken auf der Rückseitenfolie, der grössere mit orangem Kern, der blasse Geist des Typenschilds in seinem Klebstoffrand, ein welliges schwarzes Schmutzband an der Traufe und vier cremefarbene Klemmenabdrücke von 70 mm auf den langen Rahmenstäben."),
        ("The laminates inside the stack, which no pose opens; the back flange of the frames, the strap seals, wood grain and nails.", "Die Laminate im Inneren des Stapels, das keine Stellung öffnet; der Rückflansch der Rahmen, die Verschlusshülsen der Bänder, Holzmaserung und Nägel."))
    modelled = decisions(
        (f"The same cut-out in the round: {count} unlit solids on pallet, stack, corner boards, straps and the loose module, which leaves the stack, turns its cell face up and unfolds four legs.", f"Derselbe Scherenschnitt als Körper: {count} unbeleuchtete Volumen an Palette, Stapel, Kantenbrettern, Bändern und dem losen Modul, das den Stapel verlässt, seine Zellenseite nach oben dreht und vier Beine ausklappt."),
        ("Extruded boards and layers with cut upper edges, L-shaped corner boards 8 mm thick, tapered boxy lofts for the legs, round lofts for the cable bows.", "Extrudierte Bretter und Lagen mit gebrochenen Oberkanten, L-förmige Kantenbretter von 8 mm Dicke, verjüngte kantige Lofts für die Beine, runde Lofts für die Kabelbögen."),
        ("The loose module is a true tray: four bars around a pane 5 mm behind the lip, the backsheet 26 mm below the rear edge. Cell gaps, dirt, patches and scuffs are plates of 3 to 5 mm on their surface; the rails keep their slot.", "Das lose Modul ist eine echte Wanne: vier Stäbe um eine Scheibe 5 mm hinter der Lippe, die Rückseitenfolie 26 mm unter der hinteren Kante. Zellfugen, Schmutz, Flecken und Abschürfungen sind Platten von 3 bis 5 mm auf ihrer Fläche; die Schienen behalten ihre Nut."),
        ("No solid for the hidden laminates, the inner section of the frame bars, the bore of the leg tubes and the strap seals.", "Kein Volumen für die verborgenen Laminate, den inneren Querschnitt der Rahmenstäbe, die Bohrung der Beinrohre und die Verschlusshülsen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    for tag, a, b in (("right", -.505, -.405), ("centre", -.05, .05), ("left", .405, .505)):
        box(f, f"skid-{tag}", PA, 0, 1.7, 0, .03, a, b, OR, WOOD)
        for row, c, d in (("rear", 0, .145), ("middle", .7775, .9225), ("front", 1.555, 1.7)):
            box(f, f"block-{row}-{tag}", PA, c, d, .03, .105, a, b, MU, WOOD)
    for i, (a, b, ink) in enumerate(((-.505, -.39, MU), (-.32, -.21, OR), (-.13, .13, MU), (.21, .32, OR), (.39, .505, MU))):
        box(f, f"deck-plank-{i}", PA, 0, 1.7, .114, .144, a, b, ink, WOOD)
    for row, c, d in (("rear", 0, .145), ("middle", .7775, .9225), ("front", 1.555, 1.7)):
        box(f, f"cross-board-{row}", PA, c, d, .096, .124, -.504, .504, OR, WOOD)

    for i, y in enumerate((.144, .224, .304, .384, .464, .544, .624, .704, .784, .864, .944), 1):
        box(f, f"layer-pair-{i:02d}", ST, .025, 1.675, y, y + .08, -.495, .495, TE if i % 2 else CR, ALU)
    box(f, "layer-pair-12-right", ST, .025, 1.675, 1.024, 1.104, -.495, -.463, CR, ALU)
    box(f, "layer-pair-12-left", ST, .025, 1.675, 1.024, 1.104, .463, .495, CR, ALU)
    box(f, "layer-pair-12-rear", ST, .025, .057, 1.024, 1.104, -.463, .463, CR, ALU)
    box(f, "layer-pair-12-front", ST, 1.643, 1.675, 1.024, 1.104, -.463, .463, CR, ALU)
    box(f, "layer-pair-12-pane", ST, .057, 1.643, 1.07, 1.095, -.463, .463, TE, GLASS)
    for i, x in enumerate((.374, .691, 1.009, 1.326), 1):
        box(f, f"layer-pair-12-row-{i}", ST, x - .009, x + .009, 1.09, 1.099, -.463, .463, CR, CELL)
    for i, z in enumerate((-.155, .155), 1):
        box(f, f"layer-pair-12-column-{i}", ST, .057, 1.643, 1.09, 1.0995, z - .009, z + .009, CR, CELL)

    f.board("protector-rear-right", PR, [(.017, -.503), (.085, -.503), (.085, -.493), (.027, -.493), (.027, -.435), (.017, -.435)], 0, .96, OR, BOARD, (2.503, .085, 1.104))
    f.board("protector-rear-left", PR, [(.017, .503), (.017, .435), (.027, .435), (.027, .493), (.085, .493), (.085, .503)], 0, .96, OR, BOARD, (1.565, .085, 1.104))
    f.board("protector-front-right", PR, [(1.683, -.503), (1.683, -.435), (1.673, -.435), (1.673, -.493), (1.615, -.493), (1.615, -.503)], 0, .96, OR, BOARD, (2.503, 1.683, 1.104))
    f.board("protector-front-left", PR, [(1.683, .503), (1.615, .503), (1.615, .493), (1.673, .493), (1.673, .435), (1.683, .435)], 0, .96, OR, BOARD, (1.565, 1.683, 1.104))
    for side, a, b in (("right", -.5045, -.499), ("left", .499, .5045)):
        f.slab(f"scuff-rear-{side}", PR, [(.085, .8), (.045, .82), (.055, .85), (.085, .87)], a, b, CR, BOARD, order(a, .085, .87))
        f.slab(f"scuff-front-{side}", PR, [(1.683, .4), (1.64, .42), (1.652, .46), (1.683, .475)], a, b, CR, BOARD, order(a, 1.683, .475))

    box(f, "girth-right", SR, .0155, 1.6845, .636, .664, -.5055, -.499, BB, PET)
    box(f, "girth-left", SR, .0155, 1.6845, .636, .664, .499, .5055, BB, PET)
    box(f, "girth-rear", SR, .0145, .021, .636, .664, -.5055, .5055, BB, PET)
    box(f, "girth-front", SR, 1.679, 1.6855, .636, .664, -.5055, .5055, BB, PET)
    for tag, x in (("rear", .375), ("front", 1.325)):
        box(f, f"strap-{tag}-right", SR, x - .014, x + .014, .114, 1.1046, -.507, -.494, BB, PET)
        box(f, f"strap-{tag}-left", SR, x - .014, x + .014, .114, 1.1046, .494, .507, BB, PET)
        box(f, f"strap-{tag}-top", SR, x - .014, x + .014, 1.099, 1.1048, -.5, .5, BB, PET)

    tile(f, "frame-eave", MO, 1.618, 1.65, -.463, .463, -.04, 0, MU, ALU, (2.463, 1.60, 1.105))
    tile(f, "frame-right", MO, 0, 1.65, -.495, -.463, -.04, 0, MU, ALU, (2.495, 1.61, 1.106))
    tile(f, "frame-left", MO, 0, 1.65, .463, .495, -.04, 0, MU, ALU, (1.537, 1.61, 1.106))
    tile(f, "frame-ridge", BK, 0, .032, -.463, .463, -.04, 0, MU, ALU, (2.463, 1.675, 1.119))
    tile(f, "glass-pane", MO, .032, 1.618, -.463, .463, -.012, -.007, TE, GLASS, (2.462, 1.62, 1.110))
    for i, u in enumerate((.349, .666, .984, 1.301), 1):
        tile(f, f"cell-row-{i}", MO, u - .009, u + .009, -.463, .463, -.008, -.003, CR, CELL, (2.461, 1.63, 1.111))
    for i, w in enumerate((-.155, .155), 1):
        tile(f, f"cell-column-{i}", MO, .032, 1.618, w - .009, w + .009, -.008, -.0026, CR, CELL, (2.46, 1.631, 1.1112))
    f.board("dirt-band", MO, [(1.618, -.463), (1.618, .463), (1.552, .463), (1.572, .2), (1.54, -.08), (1.566, -.3), (1.546, -.463)], -.008, -.0018, BB, GLASS, (2.459, 1.64, 1.112))
    for tag, u in (("high", .38), ("low", 1.18)):
        tile(f, f"clamp-bite-{tag}-right", MO, u, u + .09, -.486, -.466, -.005, .0007, CR, ALU, (2.486, 1.65, 1.113))
        tile(f, f"clamp-bite-{tag}-left", MO, u, u + .09, .466, .486, -.005, .0007, CR, ALU, (1.534, 1.65, 1.113))

    tile(f, "backsheet", BK, .032, 1.618, -.463, .463, -.018, -.012, CR, SHEET, (2.4625, 1.5, 1.12))
    f.board("browning-large", BK, blob([(.75, .18), (.78, .33), (.9, .37), (.98, .28), (.9, .19)], 5), -.023, -.017, MU, SHEET, (1.8, 1.45, 1.121))
    f.board("browning-small", BK, blob([(1.09, -.3), (1.12, -.17), (1.22, -.17), (1.24, -.3)], 5), -.023, -.017, MU, SHEET, (2.33, 1.44, 1.121))
    tile(f, "junction-box", BK, .115, .24, -.06, .06, -.038, -.017, BB, BOX, (2.06, 1.56, 1.135))
    for tag, s in (("plus", 1), ("minus", -1)):
        f.path(f"cable-{tag}", BK, [(1.44, 1.132, s * .04, .01), (1.1, 1.132, s * .04, .01), (1.01, 1.132, s * .058, .01), (.975, 1.132, s * .11, .01), (1.01, 1.132, s * .168, .01), (1.1, 1.132, s * .19, .01), (1.29, 1.132, s * .19, .01)], BB, BOX, (2 - min(s * .04, s * .19), 1.44, 1.13), slender=True)

    box(f, RU, RU, 1.305, 1.345, 1.145, 1.185, -.505, .505, TE, ALU)
    box(f, RL, RL, .355, .395, 1.145, 1.185, -.505, .505, TE, ALU)
    for bone, length, ahead in ((LU, .772, 1.298), (LL, .297, .348)):
        for side, w in (("right", -.4), ("left", .4)):
            f.limb(f"{bone}-{side}", bone, [(-.015, 0, .017, .02, 10, w), (length - .02, 0, .014, .015, 10, w)], BB, ALU, order(w - .02, ahead, 1.182))
            f.slab(f"{bone}-foot-{side}", bone, [(length - .032, -.015), (length, -.0195), (length, .0195), (length - .032, .015)], w - .042, w + .042, OR, ALU, order(w - .042, ahead - .5, 1.1845), world=False)
    count = len(f.body)
    drawn = decisions(
        ("Twelve broad teal and cream stripes between orange corner boards, tied with a black cross and set on a mustard pallet; the mustard module on top turns from its cream rear with box and cable bows to a teal face with a cream net.", "Zwölf breite petrol- und cremefarbene Streifen zwischen orangen Kantenbrettern, mit einem schwarzen Kreuz verschnürt und auf eine senfgelbe Palette gesetzt; das senfgelbe Modul obenauf wechselt von der cremefarbenen Rückseite mit Dose und Kabelbögen zu einer petrolfarbenen Fläche mit cremefarbenem Netz."),
        ("Envelope as built. Frame bars 32 mm, cell gaps 18 mm, straps 28 mm, cables 20 mm, corner boards 68 mm wide and 10 mm thick, legs tapering from 40 to 30 mm; all widened inwards.", "Hüllmass wie gebaut. Rahmenstäbe 32 mm, Zellfugen 18 mm, Bänder 28 mm, Kabel 20 mm, Kantenbretter 68 mm breit und 10 mm dick, Beine von 40 auf 30 mm verjüngt; alles nach innen verbreitert."),
        ("One stripe of 80 mm stands for two modules; the net of fifteen fields stands for sixty cells; five deck planks stand for seven, the middle one 260 mm wide. Traces: four scuffs of 70 mm, two browned patches, the dirt band and four clamp bites of 90 mm.", "Ein Streifen von 80 mm steht für zwei Module; das Netz aus fünfzehn Feldern steht für sechzig Zellen; fünf Deckbretter stehen für sieben, das mittlere 260 mm breit. Spuren: vier Abschürfungen von 70 mm, zwei gebräunte Flecken, das Schmutzband und vier Klemmenabdrücke von 90 mm."),
        ("The core of the larger patch, the label ghost, the connectors, the lid of the box, the hinge blocks and the slot of the rails; the strap runs under the deck.", "Der Kern des grösseren Flecks, der Geist des Typenschilds, die Stecker, der Deckel der Dose, die Gelenkblöcke und die Nut der Schienen; die Bandläufe unter dem Deck."))
    modelled = decisions(
        (f"{count} unlit solids: striped block, corner boards, straps, pallet and the loose module with rails and four folding legs.", f"{count} unbeleuchtete Volumen: gestreifter Block, Kantenbretter, Bänder, Palette und das lose Modul mit Schienen und vier Klappbeinen."),
        ("Square-cut extrusions, L-shaped corner boards, tapered boxy lofts for the legs, round lofts for the cable bows.", "Rechtwinklig geschnittene Extrusionen, L-förmige Kantenbretter, verjüngte kantige Lofts für die Beine, runde Lofts für die Kabelbögen."),
        ("The module stays a tray: pane 7 mm behind the lip, backsheet 22 mm below the rear edge. Net, dirt, patches and scuffs are plates of 5 to 6 mm.", "Das Modul bleibt eine Wanne: Scheibe 7 mm hinter der Lippe, Rückseitenfolie 22 mm unter der hinteren Kante. Netz, Schmutz, Flecken und Abschürfungen sind Platten von 5 bis 6 mm."),
        ("No solid for the hidden laminates, connectors, hinge blocks, rail slots and the straps under the deck.", "Kein Volumen für verborgene Laminate, Stecker, Gelenkblöcke, Schienennuten und die Bänder unter dem Deck."))
    f.write(drawn, modelled, NOTES)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    box(f, "deck", PA, 0, 1.7, .094, .144, -.505, .505, MU, WOOD)
    for tag, a, b in (("right", -.505, -.395), ("centre", -.055, .055), ("left", .395, .505)):
        for row, c, d in (("rear", 0, .15), ("middle", .775, .925), ("front", 1.55, 1.7)):
            box(f, f"foot-{row}-{tag}", PA, c, d, 0, .094, a, b, OR, WOOD)
    for i, (y, ink) in enumerate(((.144, TE), (.304, CR), (.464, TE), (.624, CR), (.784, TE)), 1):
        box(f, f"band-{i}", ST, .025, 1.675, y, y + .16, -.495, .495, ink, ALU)
    box(f, "band-6", ST, .025, 1.675, .944, 1.09, -.495, .495, CR, ALU)
    box(f, "band-6-right", ST, .025, 1.675, 1.09, 1.104, -.495, -.445, CR, ALU)
    box(f, "band-6-left", ST, .025, 1.675, 1.09, 1.104, .445, .495, CR, ALU)
    box(f, "band-6-rear", ST, .025, .075, 1.09, 1.104, -.445, .445, CR, ALU)
    box(f, "band-6-front", ST, 1.625, 1.675, 1.09, 1.104, -.445, .445, CR, ALU)
    box(f, "band-6-pane", ST, .075, 1.625, 1.085, 1.097, -.445, .445, TE, GLASS)
    f.board("protector-rear-right", PR, [(.017, -.503), (.107, -.503), (.107, -.483), (.037, -.483), (.037, -.413), (.017, -.413)], 0, .96, OR, BOARD, (2.503, .107, 1.104))
    f.board("protector-rear-left", PR, [(.017, .503), (.017, .413), (.037, .413), (.037, .483), (.107, .483), (.107, .503)], 0, .96, OR, BOARD, (1.587, .107, 1.104))
    f.board("protector-front-right", PR, [(1.683, -.503), (1.683, -.413), (1.663, -.413), (1.663, -.483), (1.593, -.483), (1.593, -.503)], 0, .96, OR, BOARD, (2.503, 1.683, 1.104))
    f.board("protector-front-left", PR, [(1.683, .503), (1.593, .503), (1.593, .483), (1.663, .483), (1.663, .413), (1.683, .413)], 0, .96, OR, BOARD, (1.587, 1.683, 1.104))
    box(f, "girth-right", SR, .015, 1.685, .62, .664, -.506, -.49, BB, PET)
    box(f, "girth-left", SR, .015, 1.685, .62, .664, .49, .506, BB, PET)
    box(f, "girth-rear", SR, .014, .03, .62, .664, -.506, .506, BB, PET)
    box(f, "girth-front", SR, 1.67, 1.686, .62, .664, -.506, .506, BB, PET)
    for tag, x in (("rear", .375), ("front", 1.325)):
        box(f, f"strap-{tag}-right", SR, x - .021, x + .021, .114, 1.1046, -.508, -.49, BB, PET)
        box(f, f"strap-{tag}-left", SR, x - .021, x + .021, .114, 1.1046, .49, .508, BB, PET)
        box(f, f"strap-{tag}-top", SR, x - .021, x + .021, 1.096, 1.1048, -.5, .5, BB, PET)
    tile(f, "frame-eave", MO, 1.6, 1.65, -.445, .445, -.04, 0, MU, ALU, (2.445, 1.60, 1.105))
    tile(f, "frame-right", MO, 0, 1.65, -.495, -.445, -.04, 0, MU, ALU, (2.495, 1.61, 1.106))
    tile(f, "frame-left", MO, 0, 1.65, .445, .495, -.04, 0, MU, ALU, (1.555, 1.61, 1.106))
    tile(f, "frame-ridge", BK, 0, .05, -.445, .445, -.04, 0, MU, ALU, (2.445, 1.675, 1.119))
    tile(f, "glass-pane", MO, .05, 1.6, -.445, .445, -.015, -.007, TE, GLASS, (2.444, 1.62, 1.110))
    for i, u in enumerate((.567, 1.083), 1):
        tile(f, f"cell-row-{i}", MO, u - .018, u + .018, -.445, .445, -.009, -.0025, CR, CELL, (2.443, 1.63, 1.111))
    tile(f, "cell-column", MO, .05, 1.6, -.018, .018, -.009, -.002, CR, CELL, (2.442, 1.631, 1.1112))
    tile(f, "backsheet", BK, .05, 1.6, -.445, .445, -.024, -.015, CR, SHEET, (2.4445, 1.5, 1.12))
    f.board("browning", BK, blob([(.74, .1), (.78, .28), (.94, .3), (1.0, .16), (.88, .08)], 3), -.032, -.022, MU, SHEET, (1.9, 1.45, 1.121))
    tile(f, "junction-box", BK, .1, .25, -.075, .075, -.039, -.022, BB, BOX, (2.075, 1.575, 1.135))
    box(f, RU, RU, 1.303, 1.347, 1.143, 1.185, -.505, .505, TE, ALU)
    box(f, RL, RL, .353, .397, 1.143, 1.185, -.505, .505, TE, ALU)
    for bone, length, ahead in ((LU, .772, 1.298), (LL, .297, .348)):
        for side, w in (("right", -.4), ("left", .4)):
            f.limb(f"{bone}-{side}", bone, [(-.015, 0, .0195, .024, 14, w), (length, 0, .0195, .02, 14, w)], BB, ALU, order(w - .024, ahead, 1.1845))
    count = len(f.body)
    drawn = decisions(
        ("Six bold teal and cream bands with orange corners and a black cross of straps on a mustard pallet with orange feet; the mustard tray on top is cream behind and teal in front and stands on black legs when it is set up.", "Sechs kräftige petrol- und cremefarbene Bänder mit orangen Ecken und einem schwarzen Bandkreuz auf einer senfgelben Palette mit orangen Füssen; die senfgelbe Wanne obenauf ist hinten creme, vorn petrol und steht aufgestellt auf schwarzen Beinen."),
        ("Envelope as built. Frame bars 50 mm, straps 42 to 44 mm, corner boards 90 mm wide and 20 mm thick, rails 44 mm, legs 48 tapering to 40 mm; widened inwards to stay above 0.2 mm on paper.", "Hüllmass wie gebaut. Rahmenstäbe 50 mm, Bänder 42 bis 44 mm, Kantenbretter 90 mm breit und 20 mm dick, Schienen 44 mm, Beine von 48 auf 40 mm verjüngt; nach innen verbreitert, um über 0,2 mm auf dem Papier zu bleiben."),
        ("One band of 160 mm stands for four modules; the net of six fields stands for sixty cells; the pallet is one plate on nine feet. The one trace kept is a browned patch on the backsheet, enlarged to 260 mm.", "Ein Band von 160 mm steht für vier Module; das Netz aus sechs Feldern steht für sechzig Zellen; die Palette ist eine Platte auf neun Füssen. Als einzige Spur bleibt ein gebräunter Fleck auf der Rückseitenfolie, auf 260 mm vergrössert."),
        ("Skids and deck gaps of the pallet, scuffs, clamp bites and the dirt band, cables, cast feet, the net on the uppermost strapped module.", "Kufen und Deckfugen der Palette, Abschürfungen, Klemmenabdrücke und Schmutzband, Kabel, Gussfüsse, das Netz auf dem obersten umreiften Modul."))
    modelled = decisions(
        (f"{count} unlit solids: banded block, four corners, straps, plate on feet and the loose module with rails and legs.", f"{count} unbeleuchtete Volumen: gestreifter Block, vier Ecken, Bänder, Platte auf Füssen und das lose Modul mit Schienen und Beinen."),
        ("Plain extrusions; only the four legs taper.", "Schlichte Extrusionen; nur die vier Beine verjüngen sich."),
        ("The module keeps its sunk faces: pane 7 mm behind the lip, backsheet 16 mm below the rear edge. Net and patch are plates of 7 to 10 mm.", "Das Modul behält seine versenkten Flächen: Scheibe 7 mm hinter der Lippe, Rückseitenfolie 16 mm unter der hinteren Kante. Netz und Fleck sind Platten von 7 bis 10 mm."),
        ("No solid for skids, cables, cast feet and the small marks.", "Kein Volumen für Kufen, Kabel, Gussfüsse und die kleinen Spuren."))
    f.write(drawn, modelled, NOTES)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    f.slab("pallet", PA, [(0, 0), (.2, 0), (.2, .08), (.75, .08), (.75, 0), (.95, 0), (.95, .08), (1.5, .08), (1.5, 0), (1.7, 0), (1.7, .144), (0, .144)], -.505, .505, OR, WOOD, order(-.505, 1.7, .144))
    for i, (y, ink) in enumerate(((.144, MU), (.384, TE), (.624, MU), (.864, TE)), 1):
        box(f, f"band-{i}", ST, .025, 1.675, y, y + .24, -.495, .495, ink, ALU)
    tile(f, "module", BK, 0, 1.65, -.495, .495, -.071, -.004, MU, ALU, (2.495, 1.675, 1.119))
    tile(f, "glass", MO, .08, 1.57, -.415, .415, -.012, 0, TE, GLASS, (2.415, 1.62, 1.110))
    tile(f, "backsheet", BK, .11, 1.54, -.385, .385, -.0745, -.066, CR, SHEET, (2.385, 1.5, 1.13))
    for bone, length, ahead in ((LU, .772, 1.298), (LL, .297, .348)):
        for side, w in (("right", -.4), ("left", .4)):
            f.slab(f"{bone}-{side}", bone, [(-.015, -.0155), (length, -.0155), (length, .045), (-.015, .045)], w - .045, w + .045, BB, ALU, order(w - .045, ahead, 1.1805), world=False)
    drawn = decisions(
        ("A small flag of four stripes, mustard and teal by turns, on an orange pallet with two fork openings; above it the loose module as a mustard bar, cream behind, teal in front, on black legs when it stands in the yard.", "Eine kleine Flagge aus vier Streifen, abwechselnd senfgelb und petrol, auf einer orangen Palette mit zwei Gabelöffnungen; darüber das lose Modul als senfgelber Balken, hinten creme, vorn petrol, auf schwarzen Beinen, wenn es im Hof steht."),
        ("Envelope as in the realistic drawing: the module is widened from 40 to 75 mm there and here. Legs 90 x 61 mm instead of 30 mm; the feet of the pallet 200 mm instead of 145 mm.", "Hüllmass wie in der realistischen Zeichnung: das Modul ist dort wie hier von 40 auf 75 mm verbreitert. Beine 90 x 61 mm statt 30 mm; die Füsse der Palette 200 mm statt 145 mm."),
        ("One stripe of 240 mm stands for six modules; the cream stripes become mustard because cream has no edge on paper at this size; rails and frame merge into the module bar.", "Ein Streifen von 240 mm steht für sechs Module; die cremefarbenen Streifen werden senfgelb, weil Creme in dieser Grösse auf dem Papier keine Kante hat; Schienen und Rahmen gehen im Modulbalken auf."),
        ("Straps, corner boards, cells, junction box, cables, rails and all traces of use.", "Bänder, Kantenbretter, Zellen, Anschlussdose, Kabel, Schienen und alle Gebrauchsspuren."))
    modelled = decisions(
        ("Twelve unlit solids: pallet, four stripes, the module with its two faces and four legs.", "Zwölf unbeleuchtete Volumen: Palette, vier Streifen, das Modul mit seinen zwei Flächen und vier Beine."),
        ("Extrusions only; the pallet is one profile with both fork openings.", "Nur Extrusionen; die Palette ist ein Profil mit beiden Gabelöffnungen."),
        ("The teal face sits 4 mm proud inside an 80 mm rim of the module front, the cream field 3.5 mm proud on its rear; the folded legs lie inside the bar and show only their backs.", "Die petrolfarbene Fläche sitzt 4 mm erhaben in einem 80 mm breiten Rand der Modulvorderseite, das cremefarbene Feld 3,5 mm erhaben auf der Rückseite; die gefalteten Beine liegen im Balken und zeigen nur ihren Rücken."),
        ("No solid for straps, corner boards, rails, cells, box and cables.", "Kein Volumen für Bänder, Kantenbretter, Schienen, Zellen, Dose und Kabel."))
    f.write(drawn, modelled, NOTES)


for scale in (s50, s100, s200, s500):
    scale()
