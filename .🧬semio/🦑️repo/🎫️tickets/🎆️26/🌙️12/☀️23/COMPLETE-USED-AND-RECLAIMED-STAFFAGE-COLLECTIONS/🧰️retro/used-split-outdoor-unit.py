"""🪭️ Retro: used split outdoor unit on a small pallet, a teal box with a mustard sunburst guard, burnt-orange sickle blades and a sun-bleached cream field, its two brackets upside down beside it; every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-split-outdoor-unit.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, arc, bez, blob, turn
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-split-outdoor-unit", "🧱️components/used-split-outdoor-unit"
PAL, UNIT, FAN, NEAR, FAR = "pallet", "unit", "fan", "bracket-near", "bracket-far"
WOOD, PAINT, GALV, FINS, WIRE, BLADE, COVER, BRASS, STEEL, ANCHOR = "spruce-weathered", "bleached-paint", "galvanised-steel", "fins-aluminium", "guard-wire", "fan-plastic", "cover-plastic", "brass", "bracket-steel", "anchor-steel"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
FY, FZ = .40, -.03
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used split outdoor unit: a teal box on a burnt-orange base pan, a mustard sunburst guard over a brown-black opening with three burnt-orange sickle blades, a cream field where the sun has bleached the paint, mustard fins with brown-black stripes and a cream flattened patch, and the two wall brackets, one teal and one brown-black, upside down beside it on a pallet of mustard and orange boards.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Split-Aussengeräts gezeichnet: ein petrolfarbener Kasten auf gebranntoranger Bodenwanne, ein senfgelbes Strahlengitter vor einer braunschwarzen Öffnung mit drei gebranntorangen Sichelflügeln, ein cremefarbenes Feld, wo die Sonne den Lack gebleicht hat, senfgelbe Lamellen mit braunschwarzen Streifen und einer cremefarbenen plattgedrückten Stelle, daneben kopfüber die zwei Wandkonsolen, eine petrolfarben, eine braunschwarz, auf einer Palette aus senfgelben und orangen Brettern."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (2 - near, ahead, up)


def box(f, id, bone, x0, x1, y0, y1, z0, z1, ink, material, **kw):
    """📦️ A box between two corners in world rest metres."""
    f.slab(id, bone, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], z0, z1, ink, material, order(z0, x1, y1), **kw)


def mark(f, id, x0, x1, outline, ink, material=PAINT, role="body"):
    """🏷️ A thin plate on the front panel with an outline (across, up), drawn in the front view."""
    f.plate(id, UNIT, "yz", [(y, z) for z, y in outline], x0, x1, ink, material)
    f.flat("front", id, UNIT, outline, ink, x1, role=role)


def lid_mark(f, id, y0, y1, outline, ink, role="body"):
    """☀️ A thin plate on the lid with an outline (ahead, across), drawn in the plan."""
    f.plate(id, UNIT, "zx", [(z, x) for x, z in outline], y0, y1, ink, PAINT)
    f.flat("plan", id, UNIT, outline, ink, y1, role=role)


def front_panel(f, x0, x1, y0, y1, opening, n):
    """🚪️ The front panel with its round opening; the front view shows the opening as a dark disc."""
    f.solid("front-panel", "extrude", UNIT, TE, PAINT, "body", {"profile": [[y0, -.3], [y1, -.3], [y1, .46], [y0, .46]], "holes": [[[round(y, 5), round(z, 5)] for z, y in arc(FZ, FY, opening, opening, n=n)]], "plane": "yz", "from": x0, "to": x1}, f.place(UNIT))
    f.flat("elevation", "front-panel", UNIT, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], TE, 2.299, role="body")
    f.flat("front", "front-panel", UNIT, [(-.3, y0), (.46, y0), (.46, y1), (-.3, y1)], TE, x1, role="body")
    f.flat("plan", "front-panel", UNIT, [(x0, -.3), (x1, -.3), (x1, .46), (x0, .46)], TE, y1, role="body")
    f.flat("front", "opening", UNIT, arc(FZ, FY, opening, opening, n=n), BB, x1 + .0001, role="body")


def coil(f, x0, thick, z0, y0, y1, x1, z1):
    """🧱️ The dark inside of the coil: an L round the back and the coil end."""
    f.plate("coil-core", UNIT, "zx", [(z0, x0), (z1, x0), (z1, x0 + thick), (z0 + thick, x0 + thick), (z0 + thick, x1), (z0, x1)], y0, y1, BB, FINS)


def hoop(f, id, x0, x1, r0, r1, n):
    """⭕️ A flat guard ring about the fan axis."""
    at, d = f.loc(UNIT, (0, FY, FZ)), lambda points: "M" + " L".join(f"{round(a, 4)} {round(b, 4)}" for a, b in points) + " Z"
    o = f.rest[UNIT]["o"][0]
    f.solid(id, "revolve", UNIT, MU, WIRE, "body", {"profile": [[round(x - o, 5), r] for x, r in ((x0, r0), (x0, r1), (x1, r1), (x1, r0), (x0, r0))], "axis": [1, 0, 0], "origin": [0, at[1], at[2]]})
    f.shape(("front",), {**f.base(id, UNIT, MU, x1), "kind": "path", "d": d(arc(FZ, FY, r1, r1, n=n)) + " " + d(list(reversed(arc(FZ, FY, r0, r0, n=n))))})


def ray(f, i, deg, x0, r0, w0, x1, r1, w1, n=2):
    """🌟️ One tapered ray of the guard from the cap to the rim."""
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    f.path(f"guard-ray-{i}", UNIT, [(x0, FY + r0 * s, FZ + r0 * c, w0), (x1, FY + r1 * s, FZ + r1 * c, w1)], MU, WIRE, x1 + .002, n=n, views=("front",))


def bulge(f, edge, out, rim, cap):
    """🎈️ The guard edge-on: one bulged field in the side elevation and in the plan."""
    side = [(edge, -rim), (edge + .007, -rim), (out, -cap), (out, cap), (edge + .007, rim), (edge, rim)]
    f.flat("elevation", "guard-bulge", UNIT, [(x, FY + r) for x, r in side], MU, 2.26, role="body")
    f.flat("plan", "guard-bulge", UNIT, [(x, FZ + r) for x, r in side], MU, FY + rim, role="body")


def blades(f, outline, pitch, x, thick, z):
    """🌀️ Three sickle blades, each turned about its radius by the pitch and about the shaft by a third."""
    for k in range(3):
        m = kit.matmul(turn("x", 120 * k), turn("y", pitch))
        f.solid(f"fan-blade-{k + 1}", "extrude", FAN, OR, BLADE, "body", {"profile": [[round(a, 5), round(b, 5)] for a, b in outline], "plane": "yz", "from": -thick / 2, "to": thick / 2}, {"rotation": kit.quat(m), "translation": [x, 0, 0]})
        q = [kit.apply(m, (0, a, b)) for a, b in outline]
        f.flat("front", f"fan-blade-{k + 1}", FAN, [(FZ + p[2], FY + p[1]) for p in q], OR, z + k * .00001, role="body")


def channels(f, tag, bone, c, ink):
    """🔧️ One bracket at 1:50: arm and wall leg as open channels, drawn as two bars."""
    f.slab(f"arm-{tag}", bone, [(.13, .106), (.136, .1), (.55, .1), (.55, .13), (.13, .13)], c - .02, c + .02, ink, STEEL, order(c - .02, .55, .13), d3=False)
    f.slab(f"leg-{tag}", bone, [(.52, .13), (.55, .13), (.55, .394), (.544, .4), (.52, .4)], c - .02, c + .02, ink, STEEL, order(c - .02, .55, .4), d3=False)
    f.plate(f"arm-{tag}", bone, "yz", [(.1, c - .02), (.1, c + .02), (.13, c + .02), (.13, c + .01), (.11, c + .01), (.11, c - .01), (.13, c - .01), (.13, c - .02)], .13, .55, ink, STEEL)
    f.plate(f"leg-{tag}", bone, "zx", [(c - .02, .55), (c + .02, .55), (c + .02, .52), (c + .01, .52), (c + .01, .54), (c - .01, .54), (c - .01, .52), (c - .02, .52)], .13, .4, ink, STEEL)
    f.slab(f"strut-{tag}", bone, [(.532, .372), (.514, .394), (.2, .13), (.236, .13)], c - .005, c + .005, OR, STEEL, order(c - .005, .5501, .4001))
    for name, y in (("upper", .16), ("lower", .3)):
        f.path(f"anchor-{tag}-{name}", bone, [(.549, y, c, .006), (.506, y, c, .006)], MU, ANCHOR, order(c - .006, .549, y), n=2)
        f.path(f"anchor-nut-{tag}-{name}", bone, [(.539, y, c, .0095), (.524, y, c, .0095)], OR, ANCHOR, order(c - .0095, .539, y + .001), n=2)


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.18)
    box(f, "bearer-near", PAL, 0, .6, 0, .08, -.5, -.42, BB, WOOD)
    box(f, "bearer-mid", PAL, 0, .6, 0, .08, -.04, .04, BB, WOOD)
    box(f, "bearer-far", PAL, 0, .6, 0, .08, .42, .5, BB, WOOD)
    f.slab("bearer-split", PAL, [(.02, .044), (.15, .03), (.31, .042), (.18, .046), (.11, .062)], -.502, -.5, CR, WOOD, order(-.502, .31, .062), role="texture")
    box(f, "deck-board-1", PAL, 0, .1, .08, .1, -.5, .5, MU, WOOD)
    box(f, "deck-board-2", PAL, .125, .225, .08, .1, -.5, .5, OR, WOOD)
    box(f, "deck-board-3", PAL, .25, .35, .08, .1, -.5, .5, MU, WOOD)
    box(f, "deck-board-4", PAL, .375, .475, .08, .1, -.5, .5, OR, WOOD)
    box(f, "deck-board-5", PAL, .5, .6, .08, .1, -.5, .5, MU, WOOD)

    box(f, "foot-near", UNIT, .03, .31, .1, .12, -.215, -.165, BB, GALV)
    box(f, "foot-far", UNIT, .03, .31, .1, .12, .325, .375, BB, GALV)
    box(f, "base-pan", UNIT, .03, .295, .12, .15, -.3, .46, OR, GALV)
    coil(f, .042, .022, -.288, .15, .638, .235, .22)
    box(f, "coil-end-fins", UNIT, .03, .235, .15, .638, -.297, -.288, MU, FINS)
    f.plate("coil-back-fins", UNIT, "yz", [(.15, -.297), (.638, -.297), (.638, .22), (.15, .22)], .033, .042, MU, FINS)
    for i, x in enumerate((.048, .074, .1, .126, .152, .178, .204), 1):
        box(f, f"fin-stripe-{i}", UNIT, x, x + .011, .165, .623, -.3, -.297, BB, FINS)
    for i, z in enumerate((-.27, -.222, -.174, -.126, -.078, -.03, .018, .066, .114, .162), 1):
        f.plate(f"back-stripe-{i}", UNIT, "yz", [(.165, z), (.623, z), (.623, z + .018), (.165, z + .018)], .03, .033, BB, FINS)
    f.slab("flattened-fins-end", UNIT, blob([(.07, .43), (.092, .388), (.142, .394), (.17, .446), (.155, .512), (.108, .532), (.076, .492)], n=4), -.302, -.3, CR, FINS, order(-.302, .17, .532), role="detail")
    f.slab("bent-fin-1", UNIT, [(.094, .42), (.106, .418), (.118, .458), (.1, .502), (.09, .498), (.105, .458)], -.304, -.302, OR, FINS, order(-.304, .118, .502))
    f.slab("bent-fin-2", UNIT, [(.128, .414), (.14, .416), (.15, .462), (.134, .508), (.123, .504), (.138, .462)], -.304, -.302, OR, FINS, order(-.304, .15, .508))
    f.plate("flattened-fins-back", UNIT, "yz", blob([(.27, -.21), (.3, -.245), (.37, -.235), (.41, -.19), (.4, -.09), (.35, -.04), (.29, -.07), (.258, -.14)], n=4), .028, .03, CR, FINS)
    f.plate("bent-fin-back-1", UNIT, "yz", [(.282, -.196), (.284, -.21), (.32, -.196), (.35, -.168), (.384, -.176), (.382, -.16), (.346, -.152), (.316, -.18)], .026, .028, OR, FINS)
    f.plate("bent-fin-back-2", UNIT, "yz", [(.296, -.104), (.294, -.118), (.33, -.128), (.366, -.104), (.364, -.09), (.33, -.112)], .026, .028, OR, FINS)

    box(f, "back-panel", UNIT, .03, .042, .15, .638, .22, .46, TE, PAINT)
    box(f, "partition", UNIT, .042, .283, .15, .638, .22, .232, BB, GALV, views=())
    box(f, "side-panel", UNIT, .042, .283, .15, .638, .448, .46, TE, PAINT)
    box(f, "corner-strip", UNIT, .235, .283, .15, .638, -.3, -.288, TE, PAINT)
    f.slab("strip-bleach", UNIT, [(.25, .625), (.277, .625), (.273, .5), (.262, .36), (.256, .5)], -.302, -.3, CR, PAINT, order(-.302, .277, .625), role="texture")
    front_panel(f, .283, .295, .15, .638, .215, 36)
    f.slab("lid", UNIT, [(.03, .638), (.295, .638), (.295, .642), (.29, .647), (.035, .647), (.03, .642)], -.3, .46, TE, PAINT, order(-.3, .295, .647))
    lid_mark(f, "lid-bleach", .647, .65, [(.281, .445)] + [(.281, -.286), (.072, -.286)] + bez((.072, -.286), (.075, -.17), (.19, -.14), (.186, -.02), 8)[1:] + bez((.186, -.02), (.182, .1), (.06, .12), (.062, .25), 8) + bez((.062, .25), (.064, .35), (.13, .39), (.13, .445), 6, True), CR, role="detail")
    lid_mark(f, "lid-seam", .65, .652, [(.036, .21), (.289, .21), (.289, .221), (.036, .221)], BB)
    lid_mark(f, "lid-rib-1", .65, .653, [(.215, -.25), (.227, -.256), (.227, .17), (.215, .164)], MU)
    lid_mark(f, "lid-rib-2", .65, .653, [(.247, -.25), (.259, -.256), (.259, .17), (.247, .164)], MU)
    mark(f, "sun-bleach", .295, .297, arc(FZ, FY, .248, .248, -62, 62, n=18) + [(.445, .619), (.445, .181)], CR, role="detail")
    mark(f, "label-ghost", .297, .299, [(.288, .452), (.412, .452), (.412, .542), (.288, .542)], TE)
    mark(f, "bleach-line", .297, .299, [(.268, .566), (.43, .56), (.43, .572), (.268, .577)], MU)
    mark(f, "label-line-1", .299, .301, [(.302, .506), (.398, .506), (.398, .522), (.302, .522)], CR, role="texture")
    mark(f, "label-line-2", .299, .301, [(.302, .474), (.36, .474), (.36, .488), (.302, .488)], CR, role="texture")
    mark(f, "rust-run-corner", .297, .299, [(-.294, .15), (-.226, .15), (-.24, .19), (-.253, .168), (-.268, .272), (-.281, .185), (-.294, .222)], OR)
    mark(f, "rust-run-door", .297, .299, [(.342, .15), (.436, .15), (.424, .212), (.411, .178), (.394, .268), (.377, .178), (.36, .202)], OR)

    f.path("fan-motor", UNIT, [(.1, FY, FZ, .036), (.112, FY, FZ, .045), (.2, FY, FZ, .045)], TE, GALV, 0, views=())
    box(f, "motor-rail-near", UNIT, .112, .128, .15, .638, -.078, -.06, BB, GALV, views=())
    box(f, "motor-rail-far", UNIT, .112, .128, .15, .638, 0, .018, BB, GALV, views=())
    blades(f, bez((.036, -.03), (.09, -.085), (.15, -.1), (.2, -.052), 8) + bez((.2, -.052), (.21, -.01), (.206, .03), (.186, .066), 5) + bez((.186, .066), (.165, .005), (.1, .0), (.036, .03), 8, True), 25, .03, .01, .2952)
    f.path("fan-hub", FAN, [(.2, FY, FZ, .05), (.246, FY, FZ, .05), (.258, FY, FZ, .034)], CR, BLADE, .2954, views=("front",), role="detail")
    hoop(f, "guard-rim", .295, .305, .217, .231, 36)
    hoop(f, "guard-ring-1", .3, .307, .158, .169, 32)
    hoop(f, "guard-ring-2", .304, .311, .098, .109, 28)
    for i, a in enumerate((0, 45, 90, 135, 180, 225, 270, 315), 1):
        ray(f, i, a, .311, .03, .0075, .3, .222, .0042)
    f.path("guard-cap", UNIT, [(.306, FY, FZ, .04), (.313, FY, FZ, .036), (.318, FY, FZ, .018)], MU, WIRE, .318, views=("front",))
    f.flat("front", "guard-cap-eye", UNIT, arc(FZ, FY, .018, .018, n=16), BB, .3185, role="body")
    f.path("guard-cap-eye", UNIT, [(.314, FY, FZ, .018), (.3185, FY, FZ, .018)], BB, WIRE, 0, views=())
    bulge(f, .295, .318, .231, .036)

    f.slab("side-cover", UNIT, [(.098, .31), (.232, .31), (.24, .318), (.24, .542), (.232, .55), (.098, .55), (.09, .542), (.09, .318)], .46, .48, CR, COVER, order(.46, .24, .55), role="detail")
    box(f, "cover-grip", UNIT, .12, .21, .5, .518, .48, .483, BB, COVER)
    f.path("liquid-valve", UNIT, [(.19, .2, .46, .015), (.19, .2, .466, .015), (.19, .2, .467, .01), (.19, .2, .487, .01)], MU, BRASS, order(.46, .205, .215))
    f.path("liquid-flare-cap", UNIT, [(.19, .2, .487, .013), (.19, .2, .497, .013), (.19, .2, .5, .009)], OR, BRASS, order(.487, .2055, .216))
    f.path("liquid-stem-cap", UNIT, [(.198, .2, .474, .008), (.222, .2, .474, .008)], OR, BRASS, order(.466, .222, .2155))
    f.path("gas-valve", UNIT, [(.19, .255, .46, .018), (.19, .255, .466, .018), (.19, .255, .467, .012), (.19, .255, .487, .012)], MU, BRASS, order(.46, .208, .273))
    f.path("gas-flare-cap", UNIT, [(.19, .255, .487, .015), (.19, .255, .497, .015), (.19, .255, .5, .011)], OR, BRASS, order(.487, .2085, .274))
    f.path("gas-stem-cap", UNIT, [(.2, .255, .474, .008), (.224, .255, .474, .008)], OR, BRASS, order(.466, .224, .2735))

    channels(f, "near", NEAR, -.45, TE)
    channels(f, "far", FAR, -.38, BB)
    f.slab("bracket-rust", NEAR, [(.522, .298), (.535, .316), (.549, .306), (.549, .392), (.54, .372), (.531, .392), (.522, .358)], -.472, -.47, OR, STEEL, order(-.472, .5495, .392), views=("elevation",))
    drawn = decisions(
        ("A machine poster in five inks: a teal box with one big off-centre opening, a mustard sunburst of eight tapered rays over three burnt-orange sickle blades and a cream hub, a cream sun-bleached field that hugs the round guard, a zebra of mustard fins and black stripes on the coil end, and beside it two brackets standing on their heads.", "Ein Maschinenplakat in fünf Farben: ein petrolfarbener Kasten mit einer grossen, aus der Mitte gerückten Öffnung, ein senfgelber Strahlenkranz aus acht verjüngten Strahlen vor drei gebranntorangen Sichelflügeln und cremefarbener Nabe, ein cremefarbenes ausgebleichtes Feld, das sich an das runde Gitter schmiegt, ein Zebra aus senfgelben Lamellen und schwarzen Streifen auf der Registerseite und daneben zwei Konsolen, die auf dem Kopf stehen."),
        ("Envelope 0.60 x 1.00 x 0.65 m, unit 0.80 x 0.55 x 0.29 m. Sheet-metal walls 12 mm instead of 0.8 mm; guard rim 14 mm and rings 11 mm wide instead of 4 mm wires, rays tapering from 15 to 8 mm; blade tips at 212 mm; bracket channels with 10 mm walls, struts 10 mm thick.", "Hüllmass 0,60 x 1,00 x 0,65 m, Gerät 0,80 x 0,55 x 0,29 m. Blechwände 12 mm statt 0,8 mm; Gitterrand 14 mm und Ringe 11 mm breit statt 4-mm-Drähten, Strahlen von 15 auf 8 mm verjüngt; Flügelspitzen bei 212 mm; Konsolen als Kanäle mit 10 mm Wänden, Streben 10 mm dick."),
        ("The fins are seven stripes on the coil end and ten at the back; of the label only its teal ghost with two cream lines and the mustard bleach line above remain; traces: cream flattened fin patches with two bent orange fins each, rust running up from the base pan at the front corner and at the service panel, bleached lid and corner strip, cut mustard anchors with orange nuts in the bracket legs, rust on the near leg, orange caps on both valves, a cream split in the near bearer.", "Die Lamellen sind sieben Streifen auf der Registerseite und zehn auf der Rückseite; vom Aufkleber bleiben nur sein petrolfarbener Schatten mit zwei cremefarbenen Zeilen und die senfgelbe Bleichkante darüber; Spuren: cremefarbene plattgedrückte Lamellenstellen mit je zwei verbogenen orangen Lamellen, Rost, der an der Vorderkante und am Servicefeld aus der Bodenwanne aufsteigt, gebleichter Deckel und Eckstreifen, abgeschnittene senfgelbe Anker mit orangen Muttern in den Konsolenschenkeln, Rost am nahen Schenkel, orange Kappen auf beiden Ventilen, ein cremefarbener Riss im nahen Kantholz."),
        ("Compressor, accumulator and control box behind the partition, screws, one of the three guard rings, wood grain and nails; the flattened patch at the back exists only in the body.", "Verdichter, Abscheider und Elektrokasten hinter der Trennwand, Schrauben, einer der drei Gitterringe, Maserung und Nägel; die plattgedrückte Stelle hinten gibt es nur im Körper."))
    modelled = decisions(
        ("The same poster as a hollow box: plates round an empty fan chamber with a black coil lining, so the orange blades turn in the dark behind the sunburst guard.", "Dasselbe Plakat als hohler Kasten: Platten um eine leere Ventilatorkammer mit schwarz ausgekleidetem Register, so drehen sich die orangen Flügel im Dunkeln hinter dem Strahlengitter."),
        ("Extruded plates for casing, fins, boards and channels, turned rings for the guard, round lofts for rays, cap, hub, valves and anchors; blades 10 mm thick and pitched by 25 degrees.", "Extrudierte Platten für Gehäuse, Lamellen, Bretter und Kanäle, gedrehte Ringe für das Gitter, runde Lofts für Strahlen, Kappe, Nabe, Ventile und Anker; Flügel 10 mm dick und um 25 Grad angestellt."),
        ("Surface marks are 2 to 3 mm plates on the face they mark; fin stripes are plates 3 mm proud of the fin skin.", "Oberflächenspuren sind 2 bis 3 mm starke Platten auf ihrer Fläche; Lamellenstreifen sind Platten, die 3 mm vor der Lamellenhaut stehen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    box(f, "bearer-near", PAL, 0, .6, 0, .08, -.5, -.42, BB, WOOD)
    box(f, "bearer-mid", PAL, 0, .6, 0, .08, -.04, .04, BB, WOOD)
    box(f, "bearer-far", PAL, 0, .6, 0, .08, .42, .5, BB, WOOD)
    box(f, "deck-board-1", PAL, 0, .16, .08, .1, -.5, .5, OR, WOOD)
    box(f, "deck-board-2", PAL, .22, .38, .08, .1, -.5, .5, MU, WOOD)
    box(f, "deck-board-3", PAL, .44, .6, .08, .1, -.5, .5, OR, WOOD)

    box(f, "foot-near", UNIT, .03, .31, .1, .12, -.215, -.165, BB, GALV)
    box(f, "foot-far", UNIT, .03, .31, .1, .12, .325, .375, BB, GALV)
    box(f, "base-pan", UNIT, .03, .295, .12, .155, -.3, .46, OR, GALV)
    coil(f, .046, .024, -.284, .155, .63, .235, .22)
    box(f, "coil-end-fins", UNIT, .03, .235, .155, .63, -.296, -.284, MU, FINS)
    f.plate("coil-back-fins", UNIT, "yz", [(.155, -.296), (.63, -.296), (.63, .22), (.155, .22)], .034, .046, MU, FINS)
    for i, x in enumerate((.056, .102, .148, .194), 1):
        box(f, f"fin-stripe-{i}", UNIT, x, x + .02, .18, .605, -.3, -.296, BB, FINS)
    for i, z in enumerate((-.262, -.182, -.102, -.022, .058, .138), 1):
        f.plate(f"back-stripe-{i}", UNIT, "yz", [(.18, z), (.605, z), (.605, z + .034), (.18, z + .034)], .03, .034, BB, FINS)
    f.slab("flattened-fins-end", UNIT, blob([(.066, .44), (.09, .386), (.146, .39), (.178, .448), (.158, .52), (.1, .53)], n=4), -.303, -.3, CR, FINS, order(-.303, .178, .53), role="detail")
    f.plate("flattened-fins-back", UNIT, "yz", blob([(.26, -.2), (.31, -.25), (.39, -.22), (.42, -.14), (.37, -.04), (.28, -.06)], n=4), .027, .03, CR, FINS)

    box(f, "back-panel", UNIT, .03, .05, .155, .63, .22, .46, TE, PAINT)
    box(f, "partition", UNIT, .05, .275, .155, .63, .22, .24, BB, GALV, views=())
    box(f, "side-panel", UNIT, .05, .275, .155, .63, .44, .46, TE, PAINT)
    box(f, "corner-strip", UNIT, .235, .275, .155, .63, -.3, -.284, TE, PAINT)
    front_panel(f, .275, .295, .155, .63, .213, 32)
    box(f, "lid", UNIT, .03, .295, .63, .647, -.3, .46, TE, PAINT)
    lid_mark(f, "lid-bleach", .647, .65, [(.275, .44), (.275, -.28), (.08, -.28)] + bez((.08, -.28), (.085, -.15), (.2, -.12), (.19, .0), 6)[1:] + bez((.19, .0), (.18, .13), (.065, .14), (.07, .27), 6) + bez((.07, .27), (.075, .36), (.14, .38), (.14, .44), 4, True), CR, role="detail")
    lid_mark(f, "lid-rib", .65, .653, [(.222, -.24), (.246, -.246), (.246, .186), (.222, .18)], MU)
    mark(f, "sun-bleach", .295, .298, arc(FZ, FY, .254, .254, -58, 58, n=14) + [(.438, .615), (.438, .185)], CR, role="detail")
    mark(f, "label-ghost", .298, .301, [(.286, .44), (.41, .44), (.41, .55), (.286, .55)], TE)
    mark(f, "rust-run-door", .298, .301, [(.33, .155), (.438, .155), (.424, .21), (.4, .29), (.374, .196)], OR)
    mark(f, "rust-run-corner", .295, .298, [(-.3, .155), (-.23, .155), (-.252, .19), (-.278, .275), (-.3, .23)], OR)

    f.path("fan-motor", UNIT, [(.1, FY, FZ, .045), (.2, FY, FZ, .045)], TE, GALV, 0, views=())
    box(f, "motor-post", UNIT, .105, .13, .155, .63, -.045, -.015, BB, GALV, views=())
    blades(f, bez((.034, -.034), (.09, -.095), (.16, -.105), (.2, -.05), 6) + bez((.2, -.05), (.212, .0), (.204, .04), (.184, .074), 4) + bez((.184, .074), (.16, .015), (.1, .01), (.034, .034), 6, True), 25, .03, .015, .2952)
    f.path("fan-hub", FAN, [(.2, FY, FZ, .058), (.252, FY, FZ, .058)], CR, BLADE, .2954, views=("front",), role="detail")
    hoop(f, "guard-rim", .295, .307, .211, .231, 32)
    hoop(f, "guard-ring", .301, .311, .128, .146, 28)
    for i, a in enumerate((30, 90, 150, 210, 270, 330), 1):
        ray(f, i, a, .31, .03, .011, .302, .22, .0075)
    f.path("guard-cap", UNIT, [(.304, FY, FZ, .04), (.318, FY, FZ, .034)], MU, WIRE, .318, views=("front",))
    bulge(f, .295, .318, .231, .036)

    box(f, "side-cover", UNIT, .09, .24, .31, .55, .46, .48, CR, COVER, role="detail")
    f.path("liquid-valve", UNIT, [(.19, .193, .46, .015), (.19, .193, .5, .015)], OR, BRASS, order(.46, .205, .208))
    f.path("gas-valve", UNIT, [(.19, .256, .46, .019), (.19, .256, .5, .019)], MU, BRASS, order(.46, .209, .275))

    for tag, bone, c, ink in (("near", NEAR, -.45, TE), ("far", FAR, -.38, BB)):
        box(f, f"arm-{tag}", bone, .13, .55, .1, .13, c - .02, c + .02, ink, STEEL)
        box(f, f"leg-{tag}", bone, .52, .55, .13, .4, c - .02, c + .02, ink, STEEL)
        f.slab(f"strut-{tag}", bone, [(.53, .366), (.52, .396), (.2, .13), (.242, .13)], c - .009, c + .009, OR, STEEL, order(c - .009, .519, .4001))
        f.slab(f"anchor-{tag}", bone, [(.498, .19), (.52, .19), (.52, .215), (.498, .215)], c - .0115, c + .0115, MU, ANCHOR, order(c - .0115, .518, .215))
    drawn = decisions(
        ("The teal box, the mustard sunburst with six rays and the cream field beside it carry the picture; coil end and brackets give it a striped and an upside-down neighbour.", "Der petrolfarbene Kasten, der senfgelbe Strahlenkranz mit sechs Strahlen und das cremefarbene Feld daneben tragen das Bild; Registerseite und Konsolen geben ihm einen gestreiften und einen kopfstehenden Nachbarn."),
        ("Same envelope. Walls 20 mm; guard rim 20 mm and the one ring 18 mm wide, rays from 22 to 15 mm; hub widened to 116 mm; valves widened to 30 and 38 mm; bracket bars 40 x 30 mm, struts 18 mm thick; three deck boards of 160 mm instead of five of 100 mm.", "Gleiches Hüllmass. Wände 20 mm; Gitterrand 20 mm und der eine Ring 18 mm breit, Strahlen von 22 auf 15 mm; Nabe auf 116 mm verbreitert; Ventile auf 30 und 38 mm verbreitert; Konsolenstäbe 40 x 30 mm, Streben 18 mm dick; drei Deckbretter von 160 mm statt fünf von 100 mm."),
        ("Eight rays become six, two rings one, seven fin stripes four of 20 mm; the label ghost is a plain teal field; traces kept: one cream flattened patch per coil face, one rust run at the corner and one at the service panel, bleached lid, one cut anchor of 22 mm per bracket leg, the valves in two inks.", "Aus acht Strahlen werden sechs, aus zwei Ringen einer, aus sieben Lamellenstreifen vier von 20 mm; der Aufkleberschatten ist ein glattes petrolfarbenes Feld; behaltene Spuren: je eine cremefarbene plattgedrückte Stelle pro Registerseite, eine Rostfahne an der Kante und eine am Servicefeld, gebleichter Deckel, je ein abgeschnittener Anker von 22 mm pro Konsolenschenkel, die Ventile in zwei Farben."),
        ("Bent single fins, bleach line and label lines, lid seam, cap eye, flare and stem caps, anchor nuts, cover grip, rust on the bracket, split bearer.", "Einzelne verbogene Lamellen, Bleichkante und Aufkleberzeilen, Deckelfuge, Kappenauge, Bördel- und Spindelkappen, Ankermuttern, Griff der Abdeckung, Rost an der Konsole, Riss im Kantholz."))
    modelled = decisions(
        ("A hollow box of 20 mm plates with the fan free in its dark chamber behind a guard of one ring and six rays.", "Ein hohler Kasten aus 20-mm-Platten, der Ventilator frei in seiner dunklen Kammer hinter einem Gitter aus einem Ring und sechs Strahlen."),
        ("Extruded plates, turned rings, round lofts; blades 15 mm thick and pitched by 25 degrees; bracket bars solid.", "Extrudierte Platten, gedrehte Ringe, runde Lofts; Flügel 15 mm dick und um 25 Grad angestellt; Konsolenstäbe massiv."),
        ("Surface marks are 3 mm plates; six stripes of 34 mm stand for the fins at the back.", "Oberflächenspuren sind 3-mm-Platten; sechs Streifen von 34 mm stehen für die Lamellen der Rückseite."),
        ("Everything the drawing of this scale omits; compressor and control box behind the partition.", "Alles, was die Zeichnung dieses Massstabs weglässt; Verdichter und Elektrokasten hinter der Trennwand."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    box(f, "bearer-near", PAL, 0, .6, 0, .06, -.5, -.42, BB, WOOD)
    box(f, "bearer-mid", PAL, 0, .6, 0, .06, -.04, .04, BB, WOOD)
    box(f, "bearer-far", PAL, 0, .6, 0, .06, .42, .5, BB, WOOD)
    box(f, "deck", PAL, 0, .6, .06, .1, -.5, .5, MU, WOOD)

    box(f, "base-pan", UNIT, .03, .295, .1, .155, -.3, .46, OR, GALV)
    coil(f, .06, .03, -.27, .155, .615, .235, .22)
    box(f, "coil-end-fins", UNIT, .03, .235, .155, .615, -.294, -.27, MU, FINS)
    f.plate("coil-back-fins", UNIT, "yz", [(.155, -.294), (.615, -.294), (.615, .22), (.155, .22)], .036, .06, MU, FINS)
    box(f, "fin-stripe-1", UNIT, .064, .104, .195, .575, -.3, -.294, BB, FINS)
    box(f, "fin-stripe-2", UNIT, .154, .194, .195, .575, -.3, -.294, BB, FINS)
    for i, z in enumerate((-.24, -.1, .04, .14), 1):
        f.plate(f"back-stripe-{i}", UNIT, "yz", [(.195, z), (.575, z), (.575, z + .06), (.195, z + .06)], .03, .036, BB, FINS)
    f.slab("flattened-fins-end", UNIT, [(.075, .43), (.12, .37), (.185, .42), (.17, .51), (.095, .52)], -.305, -.3, CR, FINS, order(-.305, .185, .52), role="detail")

    box(f, "back-panel", UNIT, .03, .06, .155, .615, .22, .46, TE, PAINT)
    box(f, "partition", UNIT, .06, .265, .155, .615, .22, .25, BB, GALV, views=())
    box(f, "side-panel", UNIT, .06, .265, .155, .615, .43, .46, TE, PAINT)
    box(f, "corner-strip", UNIT, .235, .265, .155, .615, -.3, -.27, TE, PAINT)
    front_panel(f, .265, .295, .155, .615, .2, 24)
    box(f, "lid", UNIT, .03, .295, .615, .646, -.3, .46, TE, PAINT)
    lid_mark(f, "lid-bleach", .646, .65, [(.262, .42), (.262, -.26), (.09, -.26), (.12, -.14), (.18, -.04), (.17, .06), (.1, .16), (.085, .28), (.14, .42)], CR, role="detail")
    mark(f, "sun-bleach", .295, .299, arc(FZ, FY, .265, .265, -48, 48, n=8) + [(.425, .595), (.425, .2)], CR, role="detail")
    mark(f, "label-ghost", .299, .303, [(.285, .43), (.38, .43), (.38, .54), (.285, .54)], TE)
    mark(f, "rust-run-door", .299, .303, [(.31, .155), (.425, .155), (.395, .3)], OR)

    f.path("fan-motor", UNIT, [(.09, FY, FZ, .045), (.2, FY, FZ, .045)], TE, GALV, 0, views=())
    blades(f, [(.03, -.045), (.1, -.11), (.17, -.1), (.198, -.03), (.186, .06), (.15, .03), (.09, .02), (.03, .045)], 0, .025, .03, .2952)
    f.path("fan-hub", FAN, [(.2, FY, FZ, .06), (.255, FY, FZ, .06)], CR, BLADE, .2954, views=("front",), role="detail")
    hoop(f, "guard-rim", .295, .31, .2, .231, 24)
    for i, a in enumerate((45, 135, 225, 315), 1):
        ray(f, i, a, .308, .02, .014, .304, .21, .012)
    f.path("guard-cap", UNIT, [(.302, FY, FZ, .042), (.318, FY, FZ, .036)], MU, WIRE, .318, views=("front",))
    bulge(f, .295, .318, .231, .04)
    box(f, "valve-block", UNIT, .165, .215, .18, .28, .46, .5, OR, BRASS)

    angle = [(.13, .1), (.55, .1), (.55, .4), (.514, .4), (.514, .136), (.13, .136)]
    f.slab("bracket-angle-near", NEAR, angle, -.472, -.432, TE, STEEL, order(-.472, .55, .4))
    f.slab("bracket-angle-far", FAR, angle, -.398, -.358, BB, STEEL, order(-.398, .5499, .3999))
    drawn = decisions(
        ("Box, bullseye and bracket: a teal box with a mustard ring and cross over orange blades, a cream sun-bleached field to its side, and two plain angles standing upside down at the coil end.", "Kasten, Zielscheibe und Konsole: ein petrolfarbener Kasten mit senfgelbem Ring und Kreuz vor orangen Flügeln, daneben ein cremefarbenes ausgebleichtes Feld, und an der Registerseite zwei schlichte Winkel, die auf dem Kopf stehen."),
        ("Same envelope. Walls 30 mm; guard rim 31 mm wide, the four rays 28 to 24 mm, cap 84 mm; bracket angles 40 mm wide and 36 mm thick; deck 40 mm; both valves one block of 50 x 100 mm.", "Gleiches Hüllmass. Wände 30 mm; Gitterrand 31 mm breit, die vier Strahlen 28 bis 24 mm, Kappe 84 mm; Konsolenwinkel 40 mm breit und 36 mm dick; Deck 40 mm; beide Ventile ein Block von 50 x 100 mm."),
        ("The deck is one mustard slab on three black bearers; feet and pan are one burnt-orange plinth; two fin stripes of 40 mm; traces kept: the cream flattened patch on the coil end, the label ghost, one rust wedge, the bleached lid.", "Das Deck ist eine senfgelbe Platte auf drei schwarzen Kanthölzern; Füsse und Wanne sind ein gebranntoranger Sockel; zwei Lamellenstreifen von 40 mm; behaltene Spuren: die cremefarbene plattgedrückte Stelle an der Registerseite, der Aufkleberschatten, ein Rostkeil, der gebleichte Deckel."),
        ("Inner guard ring, side cover, bracket struts and anchors, lid rib, rust at the corner, gaps of the deck, the flattened patch at the back.", "Innerer Gitterring, Seitenabdeckung, Konsolenstreben und Anker, Deckelsicke, Rost an der Kante, Fugen des Decks, die plattgedrückte Stelle hinten."))
    modelled = decisions(
        ("Still a hollow box: the blades stand free behind an open ring and cross in a dark chamber.", "Immer noch ein hohler Kasten: die Flügel stehen frei hinter offenem Ring und Kreuz in einer dunklen Kammer."),
        ("Extruded plates of 30 mm, one turned rim, four round rays; blades flat, 30 mm thick.", "Extrudierte Platten von 30 mm, ein gedrehter Rand, vier runde Strahlen; Flügel flach, 30 mm dick."),
        ("Surface marks are 4 to 5 mm plates; four stripes of 60 mm stand for the fins at the back.", "Oberflächenspuren sind 4 bis 5 mm starke Platten; vier Streifen von 60 mm stehen für die Lamellen der Rückseite."),
        ("Everything the drawing of this scale omits; compressor and control box behind the partition.", "Alles, was die Zeichnung dieses Massstabs weglässt; Verdichter und Elektrokasten hinter der Trennwand."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    box(f, "deck", PAL, 0, .6, 0, .1, -.5, .5, MU, WOOD)
    box(f, "base-pan", UNIT, .03, .295, .1, .2, -.3, .46, OR, GALV)
    box(f, "casing", UNIT, .11, .295, .2, .65, -.3, .46, TE, PAINT, views=("front",))
    box(f, "casing-back", UNIT, .03, .11, .2, .65, .22, .46, TE, PAINT, views=())
    box(f, "coil-back", UNIT, .03, .11, .2, .55, -.3, .22, MU, FINS, views=())
    box(f, "coil-lid", UNIT, .03, .11, .55, .65, -.3, .22, TE, PAINT, views=())
    f.flat("elevation", "casing", UNIT, [(.03, .2), (.295, .2), (.295, .65), (.03, .65)], TE, 2.299, role="body")
    f.flat("plan", "casing", UNIT, [(.03, -.3), (.295, -.3), (.295, .46), (.03, .46)], TE, .65, role="body")
    box(f, "coil-end", UNIT, .03, .19, .2, .55, -.31, -.3, MU, FINS, views=("elevation",))
    lid_mark(f, "lid-bleach", .65, .656, [(.24, .39), (.24, -.23), (.13, -.23), (.13, .39)], CR, role="detail")
    mark(f, "sun-bleach", .295, .301, [(.22, .27), (.4, .27), (.4, .58), (.22, .58)], CR, role="detail")
    f.path("guard-disc", UNIT, [(.27, FY, FZ, .185), (.3, FY, FZ, .185)], MU, WIRE, .3, views=("front",))
    f.path("opening-disc", UNIT, [(.3, FY, FZ, .135), (.31, FY, FZ, .135)], BB, WIRE, .31, views=("front",))
    trefoil = blob([(.125, 0), (.075, .05), (.02, .035), (-.0625, .10825), (-.0808, .03995), (-.0403, -.0002), (-.0625, -.10825), (.0058, -.08995), (.0203, -.0348)], n=3)
    f.solid("fan-trefoil", "extrude", FAN, OR, BLADE, "body", {"profile": [[round(a, 5), round(b, 5)] for a, b in trefoil], "plane": "yz", "from": .11, "to": .118})
    f.flat("front", "fan-trefoil", FAN, [(FZ + b, FY + a) for a, b in trefoil], OR, .318, role="body")
    f.flat("elevation", "guard-bulge", UNIT, [(.295, .215), (.31, .215), (.318, .29), (.318, .51), (.31, .585), (.295, .585)], MU, 2.26, role="body")
    f.flat("plan", "guard-bulge", UNIT, [(.295, -.215), (.31, -.215), (.318, -.14), (.318, .08), (.31, .155), (.295, .155)], MU, .585, role="body")
    box(f, "valve-block", UNIT, .12, .22, .22, .34, .46, .5, OR, BRASS)
    f.slab("angle-pair", NEAR, [(.13, .1), (.55, .1), (.55, .4), (.47, .4), (.47, .18), (.13, .18)], -.4725, -.3575, TE, STEEL, order(-.4725, .55, .4))
    drawn = decisions(
        ("A sign of nine shapes: teal box on an orange plinth, a mustard and black target with an orange trefoil, a cream field beside it and one teal angle upside down on a mustard slab.", "Ein Zeichen aus neun Formen: petrolfarbener Kasten auf orangem Sockel, eine senfgelb-schwarze Zielscheibe mit orangem Dreiblatt, daneben ein cremefarbenes Feld und ein petrolfarbener Winkel kopfüber auf senfgelber Platte."),
        ("Same envelope. The guard is a disc of 370 mm with a dark field of 270 mm, the trefoil 250 mm across; plinth 100 mm instead of 50 mm; both brackets are one angle 115 mm wide and 80 mm thick; the valve block is 100 x 120 mm.", "Gleiches Hüllmass. Das Gitter ist eine Scheibe von 370 mm mit dunklem Feld von 270 mm, das Dreiblatt misst 250 mm; Sockel 100 mm statt 50 mm; beide Konsolen sind ein Winkel von 115 mm Breite und 80 mm Dicke; der Ventilblock misst 100 x 120 mm."),
        ("Three blades are one trefoil that still turns; the pallet is one slab; the coil end is one mustard field; of the traces only the bleached fields on lid and front remain.", "Drei Flügel sind ein Dreiblatt, das sich weiterhin dreht; die Palette ist eine Platte; die Registerseite ist ein senfgelbes Feld; von den Spuren bleiben nur die gebleichten Felder auf Deckel und Front."),
        ("Guard wires, fin stripes, flattened fins, label ghost, rust, side cover, gap between the brackets, bearers.", "Gitterdrähte, Lamellenstreifen, plattgedrückte Lamellen, Aufkleberschatten, Rost, Seitenabdeckung, Lücke zwischen den Konsolen, Kanthölzer."))
    modelled = decisions(
        ("Closed coloured blocks: at this size the opening is a dark disc on the box, not a hole.", "Geschlossene Farbblöcke: in dieser Grösse ist die Öffnung eine dunkle Scheibe auf dem Kasten, kein Loch."),
        ("Boxes for slab, plinth, casing and coil, two round discs, one extruded trefoil on the fan shaft, one extruded angle.", "Quader für Platte, Sockel, Gehäuse und Register, zwei runde Scheiben, ein extrudiertes Dreiblatt auf der Ventilatorwelle, ein extrudierter Winkel."),
        ("The cream fields and the dark disc are plates 6 to 10 mm proud of their face.", "Die cremefarbenen Felder und die dunkle Scheibe sind Platten, die 6 bis 10 mm vor ihrer Fläche stehen."),
        ("Everything the drawing of this scale omits, and the hollow inside.", "Alles, was die Zeichnung dieses Massstabs weglässt, und der Hohlraum."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    s50()
    s100()
    s200()
    s500()
