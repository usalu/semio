"""🗄️ Retro: used building automation control cabinet on its half pallet, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-control-cabinet.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, arc
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-control-cabinet", "🧱️components/used-control-cabinet"
P, C, D, DF, DI = "pallet", "cabinet", "door", "door-face", "door-inside"
WOOD, PAINT, DARK, GALV, DUCT, POLY, AMID, CABLE, CORE = "softwood", "painted-steel", "plinth-steel", "galvanised-steel", "pvc-duct", "polymer", "polyamide", "pvc-cable", "transformer-core"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used control cabinet: a tall teal carcass under a brown-black roof plate on a splayed brown-black plinth, a cream door with a dark operator panel, three lamps, a mustard isolator plate with a burnt-orange knob and the mustard ghosts of the removed labels, burnt-orange glands with chopped dark cable stubs and mustard lifting eyes on the roof, the ordered rows of teal, burnt-orange and dark devices between cream ducts on a mustard plate inside, on a pallet of mustard and burnt-orange boards.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Schaltschranks gezeichnet: ein hoher petrolfarbener Korpus unter einer braunschwarzen Dachplatte auf einem ausgestellten braunschwarzen Sockel, eine cremefarbene Tür mit dunklem Bedienpanel, drei Leuchtmeldern, einer senfgelben Hauptschalterplatte mit gebranntorangem Knebel und den senfgelben Schatten der entfernten Schilder, gebranntorange Verschraubungen mit gekappten dunklen Kabelstummeln und senfgelbe Hebeösen auf dem Dach, innen die geordneten Reihen petrolfarbener, gebranntoranger und dunkler Geräte zwischen cremefarbenen Kanälen auf einer senfgelben Platte, auf einer Palette aus senfgelben und gebranntorangen Brettern."}


def order(z, x, y):
    """🧭️ Paint order of a part from its near lateral face (the elevation is seen from -z), its forward and its upper face."""
    return (2 - z, x, y)


def box(f, id, bone, x0, x1, y0, y1, z0, z1, ink, material, cut=0.0, **kw):
    """📦️ A plate seen in the elevation (ahead x0 to x1, up y0 to y1) between two lateral positions, its four corners cut by `cut`."""
    c = cut
    outline = [(x0, y0 + c), (x0 + c, y0), (x1 - c, y0), (x1, y0 + c), (x1, y1 - c), (x1 - c, y1), (x0 + c, y1), (x0, y1 - c)] if c else [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    f.slab(id, bone, outline, z0, z1, ink, material, order(z0, x1, y1), **kw)


def level(f, id, outline, y0, y1, ink, material, **kw):
    """🍽️ A level plate of the cabinet with a plan outline (ahead, left) between two heights."""
    f.board(id, C, outline, y0 - .144, y1 - .144, ink, material, order(min(p[1] for p in outline), max(p[0] for p in outline), y1), **kw)


def hung(f, id, bone, outline, x0, x1, ink, material, rank, **kw):
    """🚪️ A plate hung on the door with a face outline (height, left) between two depths; `rank` is its paint order in the front view."""
    ys, zs = [p[0] for p in outline], [p[1] for p in outline]
    f.board(id, bone, [(y - .244, z - .4) for y, z in outline], .15 - x1, .15 - x0, ink, material, (2 - min(zs), rank, max(ys)), **kw)


def field(y0, y1, z0, z1, cut=0.0):
    """🔲️ A face outline (height, left) with its corners cut by `cut`."""
    c = cut
    return [(y0, z0 + c), (y0 + c, z0), (y1 - c, z0), (y1, z0 + c), (y1, z1 - c), (y1 - c, z1), (y0 + c, z1), (y0, z1 - c)] if c else [(y0, z0), (y1, z0), (y1, z1), (y0, z1)]


def fitted(f, id, outline, proud, ink, material, **kw):
    """🔘️ A fitting of the outer door face standing `proud` of it; its front rank grows with its reach from the hinge."""
    hung(f, id, DF, outline, .15, .15 + proud, ink, material, 5 + .4 - min(p[1] for p in outline), **kw)


def leaf(f, outline, thick, **kw):
    """🚪️ The door leaf: one plate for elevation, plan and body; in the front view its outer half on the bone of the fittings and its inner half on the door bone, which the depth order paints over leaf and fittings once the door has swung past the viewer."""
    hung(f, "door-leaf", DF, outline, .15 - thick, .15, CR, PAINT, 4.0, role="detail", views=("elevation", "plan"), **kw)
    hung(f, "door-leaf", DF, outline, .15 - thick / 2, .15, CR, PAINT, 4.0, role="detail", views=("front",), d3=False, **kw)
    hung(f, "door-leaf-inside", D, outline, .15 - thick, .15 - thick / 2, CR, PAINT, 3.8, role="detail", views=("front",), d3=False, **kw)


def pocket(f, outline, thick, deep):
    """🗂️ The document pocket of the inner door face; in the front view it stays behind the leaf in every pose (no shape of its outline lies on the outer face that could hand it the paint order)."""
    hung(f, "document-pocket", DI, outline, .15 - thick - deep, .15 - thick, TE, POLY, 3.7)


def carcass(f, wall, front, top):
    """🧰️ The hollow carcass: rear wall and two side walls of thickness `wall` up to the roof plate."""
    box(f, "rear-wall", C, -.15, -.15 + wall, .244, top, -.4, .4, TE, PAINT)
    box(f, "side-wall-right", C, -.15 + wall, front, .244, top, -.4, -.4 + wall, TE, PAINT)
    box(f, "side-wall-left", C, -.15 + wall, front, .244, top, .4 - wall, .4, TE, PAINT)


def s50():
    f = Fig(SLUG, FOLDER, 50)
    for i, x in enumerate([-.25, 0, .25]):
        box(f, f"bottom-board-{i}", P, x - .05, x + .05, 0, .022, -.4, .4, MU, WOOD, .005)
        for j, (a, b) in enumerate([(-.4, -.3), (-.05, .05), (.3, .4)]):
            f.slab(f"block-{i}{j}", P, [(x - .05, .022), (x + .05, .022), (x + .043, .1), (x - .043, .1)], a, b, OR, WOOD, order(a, x + .05, .1))
    for j, (a, b) in enumerate([(-.4, -.3), (-.05, .05), (.3, .4)]):
        box(f, f"cross-board-{j}", P, -.3, .3, .1, .122, a, b, BB, WOOD)
    for i, (x, ink) in enumerate([(-.25, OR), (-.125, MU), (0, OR), (.125, MU), (.25, OR)]):
        box(f, f"deck-board-{i}", P, x - .05, x + .05, .122, .144, -.4, .4, ink, WOOD, .005)
    f.slab("chock-front", P, [(.15, .144), (.19, .144), (.185, .174), (.15, .184)], -.38, .38, TE, WOOD, order(-.38, .19, .184))
    f.slab("chock-back", P, [(-.15, .144), (-.15, .184), (-.185, .174), (-.19, .144)], -.38, .38, TE, WOOD, order(-.38, -.15, .184))
    for i, (x, z) in enumerate([(.169, -.26), (.169, .22), (-.169, -.2), (-.169, .27)]):
        f.orb(f"chock-nail-{i}", P, (x, .181, z), (.007, .005, .007), BB, WOOD, order(z - .007, x + .007, .186))
    f.slab("plinth", C, [(-.15, .144), (.15, .144), (.138, .244), (-.138, .244)], -.4, .4, BB, DARK, order(-.4, .15, .244))
    f.orb("plinth-chip", C, (.147, .158, -.34), (.005, .012, .021), MU, GALV, order(-.361, .152, .17))
    carcass(f, .01, .125, 2.028)
    level(f, "carcass-floor", [(-.14, -.39), (.125, -.39), (.125, .39), (-.14, .39)], .244, .256, TE, PAINT)
    level(f, "roof-plate", [(-.15, -.392), (-.142, -.4), (.125, -.4), (.125, .4), (-.142, .4), (-.15, .392)], 2.028, 2.044, BB, PAINT)
    f.slab("side-scuff-0", C, [(-.1, .558), (-.092, .556), (.03, .612), (.028, .62)], -.404, -.4, CR, PAINT, order(-.404, .03, .62))
    f.slab("side-scuff-1", C, [(-.07, .518), (-.062, .516), (.062, .584), (.058, .592)], -.404, -.4, CR, PAINT, order(-.404, .062, .592))
    for i, (z, top) in enumerate([(-.2, 2.104), (-.1, 2.09), (0, 2.1), (.1, 2.084), (.2, 2.104)]):
        f.stack(f"gland-{i}", C, [(2.044, -.07, .019, .019, 2), (2.055, -.07, .019, .019, 2), (2.058, -.07, .014, .014, 2), (2.069, -.07, .012, .012, 2)], OR, AMID, order(z - .019, -.051, 2.069), zc=z)
        f.stack(f"cable-stub-{i}", C, [(2.069, -.07, .009, .009, 2), (top - .006, -.07, .008, .008, 2), (top, -.066, .007, .007, 2)], BB, CABLE, order(z - .009, -.059, top), zc=z)
    for i, (x, z) in enumerate([(.085, .36), (.085, -.36), (-.085, .36), (-.085, -.36)]):
        f.slab(f"eyebolt-{i}", C, [(x - .012, 2.044), (x + .012, 2.044)] + arc(x, 2.066, .021, .021, -60, 240, 10), z - .006, z + .006, MU, GALV, order(z - .006, x + .021, 2.087))
        f.slab(f"eyebolt-eye-{i}", C, arc(x, 2.066, .009, .009, n=8), z - .008, z + .008, BB, GALV, order(z - .008, x + .009, 2.075))
    box(f, "mounting-plate", C, -.125, -.11, .294, 1.994, -.35, .35, MU, GALV)
    for tag, a, b in [("right", -.35, -.31), ("left", .31, .35)]:
        box(f, f"duct-{tag}", C, -.11, -.05, .344, 1.964, a, b, CR, DUCT, role="detail")
    for i, y in enumerate([.364, .624, .904, 1.164, 1.424, 1.684, 1.944]):
        box(f, f"duct-{i}", C, -.11, -.052, y - .02, y + .02, -.31, .31, CR, DUCT, role="detail")
    box(f, "terminals-lower", C, -.11, -.065, .4715, .5165, -.29, .29, OR, POLY, .006)
    box(f, "terminals-upper", C, -.11, -.065, .7415, .7865, -.29, .29, OR, POLY, .006)
    for i in range(10):
        box(f, f"io-module-{i}", C, -.11, -.05, .984, 1.084, -.29 + .045 * i, -.245 + .045 * i, OR if i % 2 else TE, POLY)
    box(f, "coupling-relays", C, -.11, -.04, .994, 1.074, .18, .29, BB, POLY, .008)
    for i, z in enumerate([-.2, 0, .2]):
        f.stack(f"controller-{i}", C, [(1.239, -.078, .032, .09, 12), (1.33, -.078, .032, .09, 12), (1.349, -.082, .028, .08, 12)], TE, POLY, order(z - .09, -.046, 1.349), zc=z)
    f.stack("transformer", C, [(1.489, -.054, .056, .075, 10), (1.57, -.054, .056, .07, 10), (1.619, -.058, .046, .05, 10)], BB, CORE, order(.14, .002, 1.619), zc=.215)
    box(f, "power-supply-unit", C, -.11, 0, 1.4915, 1.6165, .06, .12, TE, POLY, .008)
    box(f, "fuse-terminals", C, -.11, -.05, 1.519, 1.589, -.28, 0, OR, POLY, .006)
    box(f, "main-switch", C, -.11, -.04, 1.769, 1.859, -.3, -.23, BB, POLY, .008)
    box(f, "residual-current-device", C, -.11, -.04, 1.769, 1.859, -.21, -.138, CR, POLY, .008, role="detail")
    box(f, "circuit-breakers", C, -.11, -.04, 1.769, 1.859, -.12, .024, TE, POLY, .008)
    f.stack("contactors", C, [(1.774, -.07, .04, .045, 10), (1.83, -.07, .04, .045, 10), (1.854, -.074, .032, .036, 10)], BB, POLY, order(.05, -.03, 1.854), zc=.095)
    box(f, "fuse-holders", C, -.11, -.04, 1.769, 1.859, .16, .214, OR, POLY, .008)
    leaf(f, field(.244, 2.044, -.4, .4, .012), .025)
    pocket(f, [(1.064, -.14), (1.064, .14), (1.394, .15), (1.394, -.15)], .025, .03)
    fitted(f, "touch-panel", field(1.644, 1.784, -.1, .1, .012), .014, BB, POLY)
    hung(f, "touch-screen", DF, field(1.676, 1.752, -.1, .1), .15, .168, TE, POLY, 5.501)
    for i, (z, ink) in enumerate([(-.085, OR), (-.035, MU), (.015, TE)]):
        f.orb(f"lamp-{i}", DF, (.15, 1.544, z), (.018, .018, .018), ink, POLY, (2 - z + .018, 5.4 - z, 1.562))
        fitted(f, f"label-ghost-{i}", field(1.482, 1.506, z - .018, z + .018), .004, MU, PAINT)
    fitted(f, "label-ghost-plant", [(1.884, -.105), (1.924, -.105), (1.924, .045), (1.896, .045), (1.884, .033)], .004, MU, PAINT)
    for i, z in enumerate([-.07, .01]):
        f.orb(f"rivet-hole-{i}", DF, (.153, 1.904, z), (.004, .006, .006), BB, PAINT, (2 - z + .006, 5.4 - z, 1.91))
    fitted(f, "isolator-plate", field(1.794, 1.864, -.3, -.23, .008), .012, MU, POLY)
    f.run("isolator-knob", DF, [(.162, 1.829, .022, .022, 2), (.171, 1.829, .022, .022, 2), (.173, 1.829, .026, .01, 4), (.195, 1.829, .022, .008, 4)], OR, POLY, (2.291, 5.692, 1.855), zc=-.265)
    fitted(f, "swing-handle", [(1.074, -.371), (1.074, -.349), (1.224, -.342), (1.224, -.378)], .022, BB, POLY)
    f.orb("handle-lock", DF, (.172, 1.199, -.36), (.006, .011, .011), MU, GALV, (2.371, 5.772, 1.21))
    drawn = decisions(
        ("A tall, shallow teal cabinet under a dark roof plate on a splayed dark plinth, standing between two teal chocks on a half pallet of mustard and burnt-orange boards. The cream door carries a dark panel with a teal screen band, three lamps in burnt orange, mustard and teal, the mustard isolator plate with its burnt-orange knob top right and a dark wedge of a swing handle; mustard plates stand where the labels were. Five burnt-orange glands with chopped dark cable stubs and four mustard lifting eyes on the roof.", "Ein hoher, flacher petrolfarbener Schrank unter einer dunklen Dachplatte auf einem ausgestellten dunklen Sockel, zwischen zwei petrolfarbenen Keilen auf einer Halbpalette aus senfgelben und gebranntorangen Brettern. Die cremefarbene Tür trägt ein dunkles Panel mit petrolfarbenem Bildschirmband, drei Leuchtmelder in Gebranntorange, Senfgelb und Petrol, oben rechts die senfgelbe Hauptschalterplatte mit gebranntorangem Knebel und einen dunklen Keil als Schwenkhebel; senfgelbe Platten stehen dort, wo die Schilder sassen. Auf dem Dach fünf gebranntorange Verschraubungen mit gekappten dunklen Kabelstummeln und vier senfgelbe Hebeösen."),
        ("Envelope 0.6 x 0.8 x 2.104 m. The plinth splays from 276 mm at the top to 300 mm at the pallet; carcass walls are drawn 10 mm (true 1.5 mm), the roof plate 16 mm, the mounting plate 15 mm (true 3 mm); glands are 38 mm beads (true 33 mm) with stubs of 18 to 14 mm cut at four different heights; lifting eyes are 42 mm rings of 12 mm (true 40 x 10 mm) with a dark 18 mm eye; lamps are 36 mm (true 30 mm); pallet blocks splay by 7 mm.", "Hüllmass 0,6 x 0,8 x 2,104 m. Der Sockel stellt sich von 276 mm oben auf 300 mm an der Palette aus; die Korpuswände sind 10 mm stark gezeichnet (wahr 1,5 mm), die Dachplatte 16 mm, die Montageplatte 15 mm (wahr 3 mm); die Verschraubungen sind 38-mm-Wülste (wahr 33 mm) mit Stummeln von 18 bis 14 mm, in vier Höhen gekappt; die Hebeösen sind 42-mm-Ringe von 12 mm (wahr 40 x 10 mm) mit dunklem 18-mm-Auge; die Leuchtmelder messen 36 mm (wahr 30 mm); die Palettenklötze sind um 7 mm ausgestellt."),
        ("The label ghosts are mustard plates 4 mm proud of the door (cleaner paint in reality), the large one with a cut corner and two dark rivet holes of 12 mm (true 8 mm); the two scuffs of the right side are cream bars of 8 mm; the chip of the plinth is a mustard bead of 42 x 24 mm; the screen is a teal band across the whole panel; the isolator knob is a collar with a flat grip; the chocks are teal wedges with two dark nail heads each. Inside, behind the door: seven cross ducts and two upright ducts in cream, two burnt-orange terminal strips, ten I/O modules alternating teal and burnt orange beside a dark relay block, three teal stations with sloped tops, a dark transformer wedge, a teal supply unit, burnt-orange fuse terminals, and a top row of dark main switch, cream residual-current device, teal breakers, dark contactors and burnt-orange fuse holders; a teal document pocket on the inner door face, which the front view keeps behind the leaf even when the door stands open.", "Die Schilderschatten sind senfgelbe Platten, die 4 mm vor der Tür stehen (in Wirklichkeit sauberer Lack), die grosse mit einer abgeschnittenen Ecke und zwei dunklen Nietlöchern von 12 mm (wahr 8 mm); die zwei Schrammen der rechten Seite sind cremefarbene Stäbe von 8 mm; die Abplatzung am Sockel ist eine senfgelbe Perle von 42 x 24 mm; der Bildschirm ist ein petrolfarbenes Band über das ganze Panel; der Hauptschalterknebel ist ein Kragen mit flachem Griff; die Keile sind petrolfarbene Keile mit je zwei dunklen Nagelköpfen. Innen, hinter der Tür: sieben Querkanäle und zwei stehende Kanäle in Creme, zwei gebranntorange Klemmenleisten, zehn E/A-Module abwechselnd petrol und gebranntorange neben einem dunklen Relaisblock, drei petrolfarbene Stationen mit geneigter Oberseite, ein dunkler Trafokeil, ein petrolfarbenes Netzteil, gebranntorange Sicherungsklemmen und eine oberste Reihe aus dunklem Hauptschalter, cremefarbenem FI-Schalter, petrolfarbenen Leitungsschutzschaltern, dunklen Schützen und gebranntorangen Sicherungshaltern; eine petrolfarbene Dokumententasche auf der Türinnenseite, die in der Vorderansicht auch bei offener Tür hinter dem Blatt bleibt."),
        ("DIN rails and plate rails, breaker poles, terminal lines, wiring, hinges, door seal and folds, gland nuts, nail pattern and grain of the pallet.", "Hutschienen und Plattenschienen, Schalterpole, Klemmenlinien, Verdrahtung, Bänder, Türdichtung und Kantungen, Muttern der Verschraubungen, Nagelbild und Maserung der Palette."))
    modelled = decisions(
        ("The same cut-out in the round: 104 unlit solids on pallet, cabinet and the door bones; the carcass is hollow, so the open door shows the device rows.", "Derselbe Scherenschnitt als Körper: 104 unbeleuchtete Volumen an Palette, Schrank und den Türknochen; der Korpus ist hohl, die offene Tür zeigt also die Gerätereihen."),
        ("Rear wall and side walls of the carcass are three plates between a floor and a roof plate; boards, plinth, ducts and devices are plates extruded across the cabinet; glands, stubs, stations, transformer and contactors are stacked sections; door, panel, plates and handle are plates extruded through the door; lamps, rivet holes, chip and nail heads are beads.", "Rückwand und Seitenwände des Korpus sind drei Platten zwischen Boden und Dachplatte; Bretter, Sockel, Kanäle und Geräte sind quer zum Schrank extrudierte Platten; Verschraubungen, Stummel, Stationen, Trafo und Schütze sind gestapelte Querschnitte; Tür, Panel, Platten und Hebel sind durch die Tür extrudierte Platten; Leuchtmelder, Nietlöcher, Abplatzung und Nagelköpfe sind Perlen."),
        ("Ghost plates and scuffs stand 4 mm proud of their sheet; the screen band stands 4 mm proud of the panel; the eye of each lifting ring is a dark disc 2 mm proud of both faces instead of a bore.", "Schattenplatten und Schrammen stehen 4 mm vor ihrem Blech; das Bildschirmband steht 4 mm vor dem Panel; das Auge jeder Hebeöse ist eine dunkle Scheibe, die beidseits 2 mm vorsteht, statt einer Bohrung."),
        ("Rails, wiring, hinges, seal, folds and nuts have no solid.", "Schienen, Verdrahtung, Bänder, Dichtung, Kantungen und Muttern haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    for i, x in enumerate([-.25, 0, .25]):
        box(f, f"bottom-board-{i}", P, x - .05, x + .05, 0, .03, -.4, .4, MU, WOOD)
        for j, (a, b) in enumerate([(-.4, -.3), (-.05, .05), (.3, .4)]):
            box(f, f"block-{i}{j}", P, x - .05, x + .05, .03, .1, a, b, OR, WOOD)
    for i, (x, ink) in enumerate([(-.25, OR), (-.125, MU), (0, OR), (.125, MU), (.25, OR)]):
        box(f, f"deck-board-{i}", P, x - .05, x + .05, .1, .144, -.4, .4, ink, WOOD)
    box(f, "chock-front", P, .15, .19, .144, .184, -.38, .38, TE, WOOD)
    box(f, "chock-back", P, -.19, -.15, .144, .184, -.38, .38, TE, WOOD)
    f.slab("plinth", C, [(-.15, .144), (.15, .144), (.136, .244), (-.136, .244)], -.4, .4, BB, DARK, order(-.4, .15, .244))
    carcass(f, .02, .125, 2.014)
    level(f, "roof-plate", [(-.15, -.4), (.125, -.4), (.125, .4), (-.15, .4)], 2.014, 2.044, BB, PAINT)
    f.slab("side-scuff", C, [(-.1, .52), (-.07, .51), (.05, .6), (.03, .62)], -.406, -.4, CR, PAINT, order(-.406, .05, .62))
    for i, (z, top) in enumerate([(-.2, 2.104), (0, 2.09), (.2, 2.104)]):
        f.stack(f"gland-{i}", C, [(2.044, -.07, .026, .026, 2), (2.074, -.07, .022, .022, 2)], OR, AMID, order(z - .026, -.044, 2.074), zc=z)
        f.stack(f"cable-stub-{i}", C, [(2.074, -.07, .015, .015, 2), (top, -.07, .015, .015, 2)], BB, CABLE, order(z - .015, -.055, top), zc=z)
    for i, (x, z) in enumerate([(.085, .36), (.085, -.36), (-.085, .36), (-.085, -.36)]):
        f.slab(f"lifting-lug-{i}", C, [(x - .022, 2.044), (x + .022, 2.044), (x + .014, 2.084), (x - .014, 2.084)], z - .01, z + .01, MU, GALV, order(z - .01, x + .022, 2.084))
    box(f, "mounting-plate", C, -.13, -.11, .294, 1.994, -.35, .35, MU, GALV)
    for tag, a, b in [("right", -.35, -.31), ("left", .31, .35)]:
        box(f, f"duct-{tag}", C, -.11, -.05, .344, 1.964, a, b, CR, DUCT, role="detail")
    for i, y in enumerate([.364, .624, .904, 1.164, 1.424, 1.684, 1.944]):
        box(f, f"duct-{i}", C, -.11, -.052, y - .02, y + .02, -.31, .31, CR, DUCT, role="detail")
    box(f, "terminals-lower", C, -.11, -.065, .4715, .5165, -.29, .29, OR, POLY)
    box(f, "terminals-upper", C, -.11, -.065, .7415, .7865, -.29, .29, OR, POLY)
    for i, (a, b) in enumerate([(-.29, -.2), (-.2, -.11), (-.11, -.02), (-.02, .07), (.07, .16)]):
        box(f, f"io-pair-{i}", C, -.11, -.05, .984, 1.084, a, b, OR if i % 2 else TE, POLY)
    box(f, "coupling-relays", C, -.11, -.04, .994, 1.074, .18, .29, BB, POLY)
    for i, z in enumerate([-.2, 0, .2]):
        box(f, f"controller-{i}", C, -.11, -.045, 1.239, 1.349, z - .09, z + .09, TE, POLY)
    f.stack("transformer", C, [(1.489, -.054, .056, .075, 10), (1.619, -.058, .046, .052, 10)], BB, CORE, order(.14, .002, 1.619), zc=.215)
    box(f, "power-supply-unit", C, -.11, 0, 1.4915, 1.6165, .06, .12, TE, POLY)
    box(f, "fuse-terminals", C, -.11, -.05, 1.519, 1.589, -.28, 0, OR, POLY)
    box(f, "main-switch", C, -.11, -.04, 1.769, 1.859, -.3, -.23, BB, POLY)
    box(f, "breaker-row", C, -.11, -.04, 1.769, 1.859, -.21, .024, TE, POLY)
    box(f, "contactor-row", C, -.11, -.03, 1.769, 1.859, .05, .214, BB, POLY)
    leaf(f, field(.244, 2.044, -.4, .4), .025)
    pocket(f, [(1.064, -.14), (1.064, .14), (1.394, .15), (1.394, -.15)], .025, .03)
    fitted(f, "touch-panel", field(1.634, 1.794, -.1, .1), .02, BB, POLY)
    hung(f, "touch-screen", DF, field(1.684, 1.744, -.1, .1), .15, .176, TE, POLY, 5.501)
    for i, (z, ink) in enumerate([(-.075, OR), (.005, TE)]):
        f.orb(f"lamp-{i}", DF, (.15, 1.544, z), (.024, .025, .025), ink, POLY, (2 - z + .025, 5.4 - z, 1.569), steps=5)
    fitted(f, "label-ghost-plant", field(1.874, 1.934, -.105, .045), .006, MU, PAINT)
    fitted(f, "isolator-plate", field(1.789, 1.869, -.305, -.225), .014, MU, POLY)
    f.run("isolator-knob", DF, [(.164, 1.829, .026, .026, 2), (.195, 1.829, .026, .015, 4)], OR, POLY, (2.291, 5.692, 1.855), zc=-.265)
    fitted(f, "swing-handle", [(1.074, -.375), (1.074, -.345), (1.224, -.342), (1.224, -.378)], .026, BB, POLY)
    drawn = decisions(
        ("Poster cut: the teal cabinet under a dark cap on a dark plinth, the cream door with a dark panel and its teal band, two lamps, the mustard isolator plate with a burnt-orange knob, a dark handle and one mustard label ghost; three burnt-orange glands with dark stubs and four mustard lugs on the roof; a pallet of boards and blocks with two teal chocks.", "Plakatschnitt: der petrolfarbene Schrank unter dunkler Kappe auf dunklem Sockel, die cremefarbene Tür mit dunklem Panel und petrolfarbenem Band, zwei Leuchtmeldern, der senfgelben Hauptschalterplatte mit gebranntorangem Knebel, dunklem Hebel und einem senfgelben Schilderschatten; auf dem Dach drei gebranntorange Verschraubungen mit dunklen Stummeln und vier senfgelbe Laschen; eine Palette aus Brettern und Klötzen mit zwei petrolfarbenen Keilen."),
        ("Envelope 0.6 x 0.8 x 2.104 m. Carcass walls are drawn 20 mm (true 1.5 mm), roof plate and bottom boards 30 mm (true 22 mm boards), deck boards 44 mm; glands are 52 mm beads (true 33 mm) with 30 mm stubs (true 14 mm); lifting lugs are wedges of 44 to 28 mm, 20 mm thick (true 10 mm); lamps measure 50 mm (true 30 mm); the mounting plate is 20 mm (true 3 mm); the handle is a wedge of 30 to 36 mm.", "Hüllmass 0,6 x 0,8 x 2,104 m. Die Korpuswände sind 20 mm stark gezeichnet (wahr 1,5 mm), Dachplatte und Bodenbretter 30 mm (wahr 22-mm-Bretter), Deckbretter 44 mm; die Verschraubungen sind 52-mm-Wülste (wahr 33 mm) mit 30-mm-Stummeln (wahr 14 mm); die Hebelaschen sind Keile von 44 auf 28 mm, 20 mm stark (wahr 10 mm); die Leuchtmelder messen 50 mm (wahr 30 mm); die Montageplatte misst 20 mm (wahr 3 mm); der Hebel ist ein Keil von 30 auf 36 mm."),
        ("Against 1:50: deck and cross boards are one layer of five 44 mm boards; glands counted down from five to three, lamps from three to two, scuffs from two to one bar of 30 mm, label ghosts from four to the large one, now 60 mm high and without rivet holes; the lifting eyes are solid lugs; I/O modules are five pairs; main switch, breakers and contactors are three blocks; collar and grip of the isolator are one knob; the carcass floor is merged into the plinth.", "Gegenüber 1:50: Deck- und Querbretter sind eine Lage aus fünf 44-mm-Brettern; Verschraubungen von fünf auf drei reduziert, Leuchtmelder von drei auf zwei, Schrammen von zwei auf einen 30-mm-Stab, Schilderschatten von vier auf den grossen, nun 60 mm hoch und ohne Nietlöcher; die Hebeösen sind volle Laschen; die E/A-Module sind fünf Paare; Hauptschalter, Leitungsschutzschalter und Schütze sind drei Blöcke; Kragen und Griff des Hauptschalters sind ein Knebel; der Korpusboden geht im Sockel auf."),
        ("Plinth chip, nail heads, rivet holes, small label ghosts, handle lock, all cut corners and splayed blocks.", "Abplatzung am Sockel, Nagelköpfe, Nietlöcher, kleine Schilderschatten, Hebelschloss, alle abgeschnittenen Ecken und ausgestellten Klötze."))
    modelled = decisions(
        ("The poster cut in the round: 72 unlit solids, the carcass still hollow behind the door.", "Der Plakatschnitt als Körper: 72 unbeleuchtete Volumen, der Korpus hinter der Tür weiterhin hohl."),
        ("Three wall plates for the carcass, plates for boards, plinth, ducts, devices and door fittings, stacked sections for glands, stubs and transformer, two beads for the lamps.", "Drei Wandplatten für den Korpus, Platten für Bretter, Sockel, Kanäle, Geräte und Türbeschläge, gestapelte Querschnitte für Verschraubungen, Stummel und Trafo, zwei Perlen für die Leuchtmelder."),
        ("The label ghost and the scuff stand 6 mm proud; the screen band stands 6 mm proud of the panel.", "Schilderschatten und Schramme stehen 6 mm vor; das Bildschirmband steht 6 mm vor dem Panel."),
        ("Chip, nails, rivet holes and the handle lock have no solid.", "Abplatzung, Nägel, Nietlöcher und das Hebelschloss haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for i, x in enumerate([-.25, 0, .25]):
        for j, (a, b) in enumerate([(-.4, -.3), (-.05, .05), (.3, .4)]):
            box(f, f"block-{i}{j}", P, x - .05, x + .05, 0, .1, a, b, BB, WOOD)
    box(f, "deck", P, -.3, .3, .1, .144, -.4, .4, OR, WOOD)
    box(f, "chock-front", P, .15, .2, .144, .194, -.38, .38, TE, WOOD)
    box(f, "chock-back", P, -.2, -.15, .144, .194, -.38, .38, TE, WOOD)
    box(f, "plinth", C, -.15, .15, .144, .244, -.4, .4, BB, DARK)
    carcass(f, .036, .114, 1.994)
    level(f, "roof-plate", [(-.15, -.4), (.114, -.4), (.114, .4), (-.15, .4)], 1.994, 2.044, BB, PAINT)
    box(f, "gland-row", C, -.095, -.045, 2.044, 2.104, -.23, .23, OR, AMID)
    for i, (x, z) in enumerate([(.06, .33), (.06, -.38), (-.11, .33), (-.11, -.38)]):
        box(f, f"lifting-lug-{i}", C, x, x + .05, 2.044, 2.094, z, z + .05, BB, GALV)
    box(f, "mounting-plate", C, -.114, -.078, .294, 1.994, -.35, .35, OR, GALV)
    for tag, a, b in [("right", -.35, -.3), ("left", .3, .35)]:
        box(f, f"duct-{tag}", C, -.078, -.03, .344, 1.964, a, b, CR, DUCT, role="detail")
    box(f, "terminal-band-lower", C, -.078, -.03, .469, .519, -.29, .29, BB, POLY)
    box(f, "terminal-band-upper", C, -.078, -.03, .739, .789, -.29, .29, BB, POLY)
    box(f, "io-band", C, -.078, -.02, .984, 1.084, -.29, .29, TE, POLY)
    box(f, "controller-band", C, -.078, -.015, 1.239, 1.349, -.29, .29, TE, POLY)
    box(f, "power-block", C, -.078, 0, 1.489, 1.619, .06, .29, BB, CORE)
    box(f, "switchgear-band", C, -.078, -.01, 1.764, 1.864, -.3, .214, TE, POLY)
    leaf(f, field(.244, 2.044, -.4, .4), .036)
    fitted(f, "touch-panel", field(1.624, 1.804, -.1, .1), .02, BB, POLY)
    fitted(f, "isolator", field(1.784, 1.874, -.31, -.22), .045, OR, POLY)
    drawn = decisions(
        ("Stencil: a teal block under a dark cap on a dark plinth, its cream door with one dark panel and the burnt-orange isolator, a burnt-orange gland bar and four dark lugs on the roof, a burnt-orange deck on dark blocks with two teal chocks.", "Schablone: ein petrolfarbener Block unter dunkler Kappe auf dunklem Sockel, seine cremefarbene Tür mit einem dunklen Panel und dem gebranntorangen Hauptschalter, auf dem Dach ein gebranntoranger Verschraubungsbalken und vier dunkle Laschen, ein gebranntoranges Deck auf dunklen Klötzen mit zwei petrolfarbenen Keilen."),
        ("Envelope 0.6 x 0.8 x 2.104 m. Door, carcass walls and mounting plate are drawn 36 mm (true 25, 1.5 and 3 mm), the roof plate 50 mm; the gland row is one bar of 50 x 60 x 460 mm (true 33 mm glands); lugs are 50 mm cubes (true 40 x 10 mm rings); chocks are 50 x 50 mm (true 40 mm), grown outwards on the deck; the isolator is one block of 90 x 90 x 45 mm (true 70 mm plate); the panel is 180 x 200 mm (true 140 x 200 mm); terminal bands are 50 mm high (true 45 mm); upright ducts 50 mm wide (true 40 mm).", "Hüllmass 0,6 x 0,8 x 2,104 m. Tür, Korpuswände und Montageplatte sind 36 mm stark gezeichnet (wahr 25, 1,5 und 3 mm), die Dachplatte 50 mm; die Verschraubungsreihe ist ein Balken von 50 x 60 x 460 mm (wahr 33-mm-Verschraubungen); die Laschen sind 50-mm-Würfel (wahr Ringe 40 x 10 mm); die Keile messen 50 x 50 mm (wahr 40 mm), auf dem Deck nach aussen gewachsen; der Hauptschalter ist ein Block von 90 x 90 x 45 mm (wahr 70-mm-Platte); das Panel misst 180 x 200 mm (wahr 140 x 200 mm); die Klemmenbänder sind 50 mm hoch (wahr 45 mm); die stehenden Kanäle 50 mm breit (wahr 40 mm)."),
        ("Against 1:100: bottom boards and blocks are nine dark blocks under one burnt-orange deck; glands and stubs are one bar; every device row is one band, the transformer and the supply unit one dark block; panel and screen are one dark plate; plate and knob of the isolator are one block; three inks remain beside cream: the mustard goes, the mounting plate turns burnt orange, lugs and terminal bands turn dark.", "Gegenüber 1:100: Bodenbretter und Klötze sind neun dunkle Klötze unter einem gebranntorangen Deck; Verschraubungen und Stummel sind ein Balken; jede Gerätereihe ist ein Band, Trafo und Netzteil ein dunkler Block; Panel und Bildschirm sind eine dunkle Platte; Platte und Knebel des Hauptschalters sind ein Block; neben Creme bleiben drei Farben: das Senfgelb entfällt, die Montageplatte wird gebranntorange, Laschen und Klemmenbänder werden dunkel."),
        ("Cross ducts, lamps, handle, document pocket, label ghost, scuff, the splay of the plinth.", "Querkanäle, Leuchtmelder, Hebel, Dokumententasche, Schilderschatten, Schramme, die Ausstellung des Sockels."))
    modelled = decisions(
        ("The stencil in the round: 34 unlit solids in teal, burnt orange and brown-black around a cream door.", "Die Schablone als Körper: 34 unbeleuchtete Volumen in Petrol, Gebranntorange und Braunschwarz um eine cremefarbene Tür."),
        ("Plates throughout: three walls for the carcass, boxes for everything else.", "Durchwegs Platten: drei Wände für den Korpus, Quader für alles Übrige."),
        ("The pallet keeps its nine blocks, so the fork openings stay open in both directions; the carcass stays hollow and the door still swings on its own bones.", "Die Palette behält ihre neun Klötze, die Gabelöffnungen bleiben also in beiden Richtungen offen; der Korpus bleibt hohl und die Tür schwingt weiter an ihren eigenen Knochen."),
        ("Cross ducts, lamps, handle, pocket and traces have no solid.", "Querkanäle, Leuchtmelder, Hebel, Tasche und Spuren haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    f.slab("pallet", P, [(-.3, 0), (-.2, 0), (-.2, .1), (-.05, .1), (-.05, 0), (.05, 0), (.05, .1), (.2, .1), (.2, 0), (.3, 0), (.3, .144), (-.3, .144)], -.4, .4, OR, WOOD, order(-.4, .3, .144))
    box(f, "plinth", C, -.15, .15, .144, .264, -.4, .4, BB, DARK)
    box(f, "cabinet-block", C, -.15, .05, .264, 2.044, -.4, .4, TE, PAINT)
    box(f, "gland-row", C, -.12, -.02, 2.044, 2.104, -.23, .23, OR, AMID)
    leaf(f, field(.264, 2.044, -.4, .4), .1, pen=.1)
    fitted(f, "device-patch", field(1.614, 1.814, -.1, .1), .02, BB, POLY)
    fitted(f, "isolator", field(1.774, 1.884, -.33, -.22), .03, OR, POLY)
    drawn = decisions(
        ("Pictogram: a tall teal block with a cream door strip on a dark plinth over a burnt-orange pallet comb, a burnt-orange bar on the roof, a dark panel patch and a burnt-orange isolator dot on the door.", "Piktogramm: ein hoher petrolfarbener Block mit cremefarbenem Türstreifen auf dunklem Sockel über einem gebranntorangen Palettenkamm, ein gebranntoranger Balken auf dem Dach, ein dunkler Panelfleck und ein gebranntoranger Hauptschalterpunkt auf der Tür."),
        ("Envelope 0.6 x 0.8 x 2.104 m. The door is drawn 100 mm thick (true 25 mm, the realistic 1:500 draws 50 mm) out of the block depth, so that cream stays open between its key lines when it is seen on edge, and the plinth 120 mm high (true 100 mm), as in the realistic 1:500; the gland bar is 100 mm deep (true 33 mm, the realistic 1:500 draws 75 mm); the panel patch is 200 x 200 mm (true 140 x 200 mm) and the isolator dot 110 x 110 mm (true 70 mm).", "Hüllmass 0,6 x 0,8 x 2,104 m. Die Tür ist 100 mm stark gezeichnet (wahr 25 mm, die realistische Fassung 1:500 zeichnet 50 mm), aus der Blocktiefe genommen, damit zwischen ihren Konturlinien Creme offen bleibt, wenn man sie von der Kante sieht, und der Sockel 120 mm hoch (wahr 100 mm), wie in der realistischen Fassung 1:500; der Verschraubungsbalken ist 100 mm tief (wahr 33 mm, die realistische Fassung 1:500 zeichnet 75 mm); der Panelfleck misst 200 x 200 mm (wahr 140 x 200 mm) und der Hauptschalterpunkt 110 x 110 mm (wahr 70 mm)."),
        ("Against 1:200: deck and blocks are one comb of three runners; carcass, roof plate and contents are one solid block; the key line of the door is 0.1 mm.", "Gegenüber 1:200: Deck und Klötze sind ein Kamm aus drei Kufen; Korpus, Dachplatte und Inhalt sind ein voller Block; die Konturlinie der Tür misst 0,1 mm."),
        ("Chocks, lifting lugs, the interior and every trace of use.", "Keile, Hebelaschen, das Innere und jede Gebrauchsspur."))
    modelled = decisions(
        ("The pictogram in the round: 7 unlit solids.", "Das Piktogramm als Körper: 7 unbeleuchtete Volumen."),
        ("One extruded comb for the pallet and six plates.", "Ein extrudierter Kamm für die Palette und sechs Platten."),
        ("The door keeps its own bone and still swings, panel patch and isolator dot ride on it; the block behind it is solid.", "Die Tür behält ihren eigenen Knochen und schwingt weiter, Panelfleck und Hauptschalterpunkt fahren mit; der Block dahinter ist voll."),
        ("Chocks, lugs, interior and traces have no solid.", "Keile, Laschen, Inneres und Spuren haben kein Volumen."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
