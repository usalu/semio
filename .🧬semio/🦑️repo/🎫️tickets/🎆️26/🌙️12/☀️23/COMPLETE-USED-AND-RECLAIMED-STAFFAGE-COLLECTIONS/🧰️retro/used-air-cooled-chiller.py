"""🧊️ Retro: used air-cooled scroll chiller on two bearers, teal block on a dark rail, mustard V of coils, two cream cowls over open fan rings, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-air-cooled-chiller.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, arc, pts, VIEWS, X, Z
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-air-cooled-chiller", "🧱️components/used-air-cooled-chiller"
BR, UN, IS, FF, FR, SP = "bearers", "unit", "isolators", "fan-front", "fan-rear", "service-panel"
WOOD, GALV, COAT, FINS, WIRE, STEEL, COPPER, FOAM, PIPE, CAP, CABLE = "bearer-softwood", "galvanised-steel", "powder-coat-faded", "aluminium-fins", "coated-wire", "painted-steel", "copper-oxidised", "elastomer-foam", "steel-pipe", "pe-cap", "rubber-cable"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used air-cooled chiller: a teal casing on a brown-black rail with mustard lifting eyes, the open bay glowing burnt orange behind two dark compressor shells and the black evaporator, a mustard V of coils with orange fins and dark guard wires between cream end panels, a teal deck with two real openings, cream cowls, orange impellers and the loose teal panel on the floor between a mustard and an orange bearer.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten luftgekühlten Kaltwassersatzes gezeichnet: petrolfarbenes Gehäuse auf braunschwarzem Holm mit senfgelben Anschlagaugen, das offene Fach leuchtet gebranntorange hinter zwei dunklen Verdichtermänteln und dem schwarzen Verdampfer, ein senfgelbes V aus Registern mit orangefarbenen Lamellen und dunklen Schutzdrähten zwischen cremefarbenen Stirnblechen, ein petrolfarbenes Deck mit zwei echten Öffnungen, cremefarbene Düsen, orangefarbene Laufräder und die lose petrolfarbene Klappe am Boden zwischen einem senfgelben und einem orangefarbenen Kantholz."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (2 - near, ahead, up)


def block(f, id, bone, x0, x1, y0, y1, z0, z1, ink, material, cut=0.0, z=None, **kw):
    """🧱️ A plate between two lateral positions with its two upper edges cut."""
    outline = [(x0, y0), (x1, y0), (x1, y1 - cut), (x1 - cut, y1), (x0 + cut, y1), (x0, y1 - cut)] if cut else [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    f.slab(id, bone, outline, z0, z1, ink, material, z or order(z0, x1, y1), **kw)


def tilt(f, id, bone, sections, ink, material, z, **kw):
    """📐️ A prism through level sections that may lean sideways: (height, centre ahead, centre left, half length, half width, squareness)."""
    role = kw.pop("role", "body")
    f._loft(id, bone, [f.section(bone, (x, y, zc), hz, hx, n, Z, X) for y, x, zc, hx, hz, n in sections], ink, material, z, role, VIEWS, True, kw)


def upright(f, id, bone, cx, outer, inner, ink, material, z, role="body"):
    """🏺️ A ring or disc turned about a vertical axis at (cx, 0) on a bone whose frame is level: outer and inner stations (height, radius)."""
    o = f.rest[bone]["o"]
    loop = [(y - o[1], r) for y, r in outer] + [(y - o[1], r) for y, r in inner]
    loop = loop + [loop[0]] if inner else [(outer[0][0] - o[1], 0)] + loop + [(outer[-1][0] - o[1], 0)]
    f.solid(id, "revolve", bone, ink, material, "body", {"profile": pts(loop), "axis": [0, 1, 0], "origin": [round(cx - o[0], 5), 0, 0]})
    side = lambda c: [(c - r, y) for y, r in outer] + [(c + r, y) for y, r in reversed(outer)]
    f.flat("elevation", id, bone, side(cx), ink, z[0], role=role)
    f.flat("front", id, bone, side(0), ink, z[1], role=role)
    return max(r for _, r in outer)


def disc(f, id, bone, cx, r, n, ink, z, role="body"):
    f.flat("plan", id, bone, arc(cx, 0, r, r, n=n)[:n], ink, z, role=role)


def hoop(f, id, bone, cx, y, r, t, n, ink, material, z):
    """⭕️ A level wire ring: a ring with a hole in the plan, a bar in both elevations."""
    upright(f, id, bone, cx, [(y - t, r + t), (y + t, r + t)], [(y + t, r - t), (y - t, r - t)], ink, material, z)
    d = lambda points: "M" + " L".join(f"{round(a, 4)} {round(b, 4)}" for a, b in points) + " Z"
    f.shape(("plan",), {**f.base(id, bone, ink, z[2]), "kind": "path", "d": d(arc(cx, 0, r + t, r + t, n=n)[:n]) + " " + d(list(reversed(arc(cx, 0, r - t, r - t, n=n)[:n])))})


def petal(f, id, bone, cx, y0, y1, mid, half_length, half_width, deg, twist, ink, material, z):
    """🍃️ One blade: an oval lying level, its lower face turned back and its upper face turned ahead by the pitch."""
    out = []
    for y, a in ((y0, math.radians(deg - twist)), (y1, math.radians(deg + twist))):
        d, t = (math.cos(a), 0, math.sin(a)), (-math.sin(a), 0, math.cos(a))
        out.append(f.section(bone, (cx + d[0] * mid, y, d[2] * mid), half_width, half_length, 2, t, d))
    f._loft(id, bone, out, ink, material, z, "body", VIEWS, True, {})


def deck(f, id, side, length, half, holes, r, n, v0, v1, cut, ink):
    """🕳️ One half of the fan deck: its inner edge is bitten out by half of every opening, so the two halves leave real holes."""
    edge = [(0.0, 0.0)]
    for c in holes:
        edge += [(c + r * math.cos(math.radians(180 - 180 * i / n)), r * math.sin(math.radians(180 - 180 * i / n))) for i in range(n + 1)]
    edge += [(length, 0.0), (length, half - cut), (length - cut, half), (cut, half), (0.0, half - cut)]
    f.board(id, UN, [(u, side * w) for u, w in edge], v0, v1, ink, COAT, order(-half, 1.0, v1 + 0.14))


def s50():
    f = Fig(SLUG, FOLDER, 50)
    block(f, "bearer-rear", BR, -.67, -.53, 0, .14, -.6, .6, MU, WOOD, cut=.012)
    block(f, "bearer-front", BR, .53, .67, 0, .14, -.6, .6, OR, WOOD, cut=.012, z=(2.6, 1.03, .14))
    block(f, "service-panel", SP, -.31, .31, 0, .025, -.46, .46, TE, COAT, z=(2.46, 1.02, .025))
    for tag, x, zc in [("r-rear", -.85, -.47), ("r-front", .85, -.47), ("l-rear", -.85, .47), ("l-front", .85, .47)]:
        o = (2 - zc + .05, 1.04, .14)
        f.stack(f"iso-plate-{tag}", IS, [(.02, x, .08, .05, 10), (.03, x, .08, .05, 10)], MU, GALV, o, zc=zc)
        f.stack(f"iso-spring-{tag}", IS, [(.03, x, .035, .035, 2), (.044, x, .027, .027, 2), (.058, x, .035, .035, 2), (.072, x, .027, .027, 2), (.086, x, .035, .035, 2), (.1, x, .027, .027, 2), (.115, x, .035, .035, 2)], OR, STEEL, o, zc=zc)
        f.stack(f"iso-cap-{tag}", IS, [(.115, x, .06, .05, 10), (.125, x, .06, .05, 10), (.126, x, .014, .014, 2), (.14, x, .012, .012, 2)], MU, GALV, o, zc=zc)
    sled = [(-.978, .14), (.978, .14), (1, .162), (1, .28), (-1, .28), (-1, .162)]
    f.slab("rail-r", UN, sled, -.5, -.44, BB, GALV, order(-.5, 1, .28))
    f.slab("rail-l", UN, sled, .44, .5, BB, GALV, order(.44, 1, .28))
    block(f, "cross-rail-rear", UN, -1, -.94, .162, .28, -.44, .44, BB, GALV)
    block(f, "cross-rail-front", UN, .94, 1, .162, .28, -.44, .44, BB, GALV)
    for tag, x, z0, z1 in [("r-rear", -.75, -.504, -.436), ("r-front", .75, -.504, -.436), ("l-rear", -.75, .436, .504), ("l-front", .75, .436, .504)]:
        f.path(f"lifting-eye-{tag}", UN, [(x, .21, z0, .025), (x, .21, z1, .025)], MU, GALV, order(z0 - .01, 1.001, .281))
    block(f, "rear-casing", UN, -1, .4, .28, .94, -.5, .5, TE, COAT)
    block(f, "bay-bulkhead", UN, .4, .41, .3, .92, -.48, .48, OR, STEEL)
    block(f, "bay-floor", UN, .4, 1, .28, .3, -.5, .5, MU, GALV)
    block(f, "bay-roof", UN, .4, 1, .92, .94, -.5, .5, TE, COAT)
    block(f, "bay-wall-r", UN, .4, 1, .3, .92, -.5, -.48, TE, COAT)
    block(f, "bay-wall-l", UN, .4, 1, .3, .92, .48, .5, TE, COAT)
    block(f, "bay-post-r", UN, .96, 1, .3, .92, -.48, -.44, TE, COAT)
    block(f, "bay-post-l", UN, .96, 1, .3, .92, .44, .48, TE, COAT)
    for i, zc in [(1, -.3), (2, -.02)]:
        f.stack(f"comp-feet-{i}", UN, [(.3, .72, .12, .12, 8), (.34, .72, .12, .12, 8)], CR, STEEL, order(zc - .12, .84, .34), zc=zc)
        f.stack(f"compressor-{i}", UN, [(.34, .72, .098, .098, 2), (.372, .72, .118, .118, 2), (.5, .72, .118, .118, 2), (.7, .72, .112, .112, 2), (.79, .72, .1, .1, 2), (.848, .72, .068, .068, 2), (.88, .72, .03, .03, 2)], BB, STEEL, order(zc - .118, .838, .88), zc=zc)
        f.stack(f"compressor-band-{i}", UN, [(.5, .72, .12, .12, 2), (.53, .72, .12, .12, 2)], MU, STEEL, order(zc - .12, .84, .881), zc=zc)
        f.run(f"terminal-box-{i}", UN, [(.83, .6, .05, .05, 8), (.9, .6, .05, .05, 8)], CR, STEEL, order(zc - .121, .9, .882), zc=zc)
    f.path("suction-header", UN, [(.855, .76, -.3, .017), (.855, .76, -.02, .017)], MU, COPPER, order(-.33, .872, .883))
    block(f, "hx-bracket", UN, .62, .81, .3, .34, .14, .42, CR, GALV)
    f.run("evaporator", UN, [(.62, .62, .28, .14, 8), (.81, .62, .28, .14, 8)], BB, FOAM, order(.14, .81, .9), zc=.28)
    for tag, s in [("r", -1), ("l", 1)]:
        tilt(f, f"coil-{tag}", UN, [(.94, 0, s * .1575, .92, .0525, 14), (1.68, 0, s * .4375, .92, .0525, 14)], MU, FINS, order(s * .49 if s < 0 else .105, .92, 1.68))
        for i, x in enumerate([-.81, -.63, -.45, -.27, -.09, .09, .27, .45, .63, .81], 1):
            f.path(f"fin-rib-{tag}-{i}", UN, [(x, .97, s * .2174, .008), (x, 1.65, s * .4746, .008)], OR, FINS, order(s * .5, .921, 1.681), n=4, slender=True)
        for i, (y, zo) in enumerate([(1.03, .246), (1.123, .281), (1.216, .316), (1.309, .352), (1.402, .387), (1.495, .422), (1.588, .457)], 1):
            f.path(f"guard-wire-{tag}-{i}", UN, [(-.92, y, s * zo, .006), (.92, y, s * zo, .006)], BB, WIRE, order(s * .51, .922, 1.682), slender=True)
    slope = (0, .9353, -.3539)
    f._loft("dented-fins", UN, [f.section(UN, (.4, 1.2865, -.3518), .118, .068, 4, X, slope), f.section(UN, (.4, 1.2921, -.3368), .15, .0925, 4, X, slope)], CR, FINS, order(-.52, .923, 1.683), "detail", VIEWS, True, {})
    for tag, x in [("rear", -.95), ("front", .95)]:
        tilt(f, f"end-panel-{tag}", UN, [(.94, x, 0, .03, .21, 14), (1.68, x, 0, .03, .49, 14)], CR, COAT, order(-.49, x + .03, 1.68), role="detail")
    deck(f, "fan-deck-r", -1, 2.0, .5, [.5, 1.5], .37, 14, 1.54, 1.58, .008, TE)
    deck(f, "fan-deck-l", 1, 2.0, .5, [.5, 1.5], .37, 14, 1.54, 1.58, .008, TE)
    for tag, bone, cx in [("front", FF, .5), ("rear", FR, -.5)]:
        upright(f, f"cowl-{tag}", UN, cx, [(1.72, .4), (1.735, .391), (1.76, .384), (1.8, .378), (1.84, .376)], [(1.84, .358), (1.8, .361), (1.76, .366), (1.72, .37)], CR, COAT, (2.4, cx + .4, 1.73), role="detail")
        disc(f, f"cowl-{tag}", UN, cx, .4, 28, CR, 1.73, role="detail")
        disc(f, f"plenum-{tag}", UN, cx, .359, 28, BB, 1.731, role="detail")
        for i, deg in enumerate([180, 108, 36, -36, -108], 1):
            petal(f, f"fan-{tag}-blade-{i}", bone, cx, 1.703, 1.737, .212, .138, .066, deg, 9, OR, STEEL, (2.354, cx + .35, 1.74))
        f.stack(f"fan-{tag}-hub", bone, [(1.69, cx, .07, .07, 2), (1.74, cx, .07, .07, 2)], BB, STEEL, (2.07, cx + .07, 1.745), zc=0)
        f.stack(f"motor-{tag}", UN, [(1.745, cx, .066, .066, 2), (1.762, cx, .09, .09, 2), (1.806, cx, .09, .09, 2), (1.826, cx, .058, .058, 2)], MU, STEEL, (2.09, cx + .09, 1.83), zc=0)
        for i, r in [(1, .2), (2, .3)]:
            hoop(f, f"fanguard-hoop-{tag}-{i}", UN, cx, 1.832, r, .006, 24, BB, WIRE, (2.41, cx + .41, 1.84))
        for i, deg in enumerate([22.5, 67.5, 112.5, 157.5], 1):
            c, s = .37 * math.cos(math.radians(deg)), .37 * math.sin(math.radians(deg))
            f.path(f"fanguard-spoke-{tag}-{i}", UN, [(cx - c, 1.832, -s, .006), (cx + c, 1.832, s, .006)], BB, WIRE, (2.42, cx + .42, 1.841), slender=True)
    for tag, y in [("supply", .45), ("return", .75)]:
        f.path(f"water-stub-{tag}", UN, [(-1, y, .3, .03), (-1.08, y, .3, .03)], MU, PIPE, order(.27, -1, y + .03))
        f.path(f"stub-cap-{tag}", UN, [(-1.08, y, .3, .036), (-1.1, y, .3, .034)], OR, CAP, order(.264, -1, y + .036))
    f.path("cable-stub", UN, [(-1, .6, -.3, .016), (-1.055, .6, -.3, .016), (-1.092, .594, -.3, .014)], BB, CABLE, order(-.316, -1, .616))
    block(f, "type-plate", UN, -.3, -.14, .7, .8, -.504, -.5, CR, FINS, role="detail")
    block(f, "main-switch", UN, -.21, -.15, .61, .67, -.506, -.5, OR, COAT)
    block(f, "door-seam-1", UN, -.705, -.695, .3, .92, -.503, -.5, BB, COAT)
    block(f, "door-seam-2", UN, -.025, -.015, .3, .92, -.503, -.5, BB, COAT)
    drawn = decisions(
        ("Three storeys in flat inks: a teal casing on a brown-black sled rail with four mustard lifting eyes, the open bay as a burnt-orange window with two dark round-shouldered compressor shells, their mustard bands and the black evaporator, a mustard field of coil with ten orange fins and seven dark guard wires between cream funnel panels, and a thin teal deck carrying two cream cowls with orange five-blade impellers under a dark wire spider.", "Drei Geschosse in flächigen Farben: petrolfarbenes Gehäuse auf braunschwarzem Kufenholm mit vier senfgelben Anschlagaugen, das offene Fach als gebranntorange Fenster mit zwei dunklen, rundschultrigen Verdichtermänteln, ihren senfgelben Bändern und dem schwarzen Verdampfer, ein senfgelbes Registerfeld mit zehn orangefarbenen Lamellen und sieben dunklen Schutzdrähten zwischen cremefarbenen Trichterblechen und ein dünnes petrolfarbenes Deck mit zwei cremefarbenen Düsen und orangefarbenen Fünfblattlaufrädern unter einer dunklen Drahtspinne."),
        ("Envelope 2.1 x 1.2 x 1.84 m. Rails end as sleds cut back 22 mm, bearers have 12 mm cut edges, cowls flare from 752 mm at the lip to 800 mm at the deck, compressor shells narrow from 236 mm to 60 mm over five stations, blades are ovals of 276 x 132 mm pitched by 9 degrees.", "Hüllmass 2,1 x 1,2 x 1,84 m. Die Holme enden als um 22 mm zurückgeschnittene Kufen, die Kanthölzer haben 12 mm gebrochene Kanten, die Düsen weiten sich von 752 mm an der Lippe auf 800 mm am Deck, die Verdichtermäntel verjüngen sich über fünf Stationen von 236 mm auf 60 mm, die Schaufeln sind um 9 Grad angestellte Ovale von 276 x 132 mm."),
        ("The fins of each coil are ten square orange ribs of 16 mm, the guard wires seven bars of 12 mm, the guard two hoops and four diameters of 12 mm; the dented patch is a cream facetted blister of 300 x 185 mm over the ribs; the faded paint is the flat teal itself; door seams are two dark strips of 10 mm, the type plate a cream plate, the main switch an orange square; stud and cap of an isolator are one part, the spring a turned bead of four coils.", "Die Lamellen jedes Registers sind zehn orangefarbene Vierkantrippen von 16 mm, die Schutzdrähte sieben Stäbe von 12 mm, das Schutzgitter zwei Ringe und vier Durchmesser von 12 mm; die verbeulte Stelle ist eine cremefarbene, facettierte Blase von 300 x 185 mm über den Rippen; der verblichene Lack ist das flächige Petrol selbst; Türfugen sind zwei dunkle Streifen von 10 mm, das Typenschild ein cremefarbenes Schild, der Hauptschalter ein orangefarbenes Quadrat; Bolzen und Kappe eines Isolators sind ein Teil, die Feder ein gedrehter Wulst mit vier Windungen."),
        ("Single fins, tube bends and headers of the coils, screws, hinges and louvres of the casing, refrigerant piping other than the suction header, compressor feet bolts, the receiver and switchgear behind the closed casing, cable strands, grain of the bearers.", "Einzelne Lamellen, Rohrbögen und Sammler der Register, Schrauben, Scharniere und Lüftungsschlitze des Gehäuses, Kältemittelleitungen ausser dem Saugsammler, Schrauben der Verdichterfüsse, Sammler und Schaltgeräte hinter dem geschlossenen Gehäuse, Kabeladern, Maserung der Kanthölzer."))
    modelled = decisions(
        ("Unlit spot-colour solids of the same hand-set parts: the bay is a real room of floor, roof, two walls, two posts and an orange bulkhead, the deck two halves that leave two real openings of 740 mm, the cowls turned rings one can look through onto the impellers and into the V between the leaning coil slabs.", "Unbeleuchtete Schmuckfarbenkörper derselben handgesetzten Teile: Das Fach ist ein echter Raum aus Boden, Decke, zwei Wänden, zwei Pfosten und orangefarbener Rückwand, das Deck besteht aus zwei Hälften, die zwei echte Öffnungen von 740 mm lassen, die Düsen sind gedrehte Ringe, durch die man auf die Laufräder und in das V zwischen den geneigten Registerplatten sieht."),
        ("Coils are sheared prisms 105 mm thick leaning from 420 mm to 980 mm overall width; end panels are 60 mm funnel lofts; cowl walls are 18 mm thick; ribs sit 4 mm and wires 8 mm proud of the coil face.", "Die Register sind gescherte Prismen von 105 mm Dicke, die sich von 420 mm auf 980 mm Gesamtbreite neigen; die Stirnbleche sind 60 mm starke Trichterkörper; die Düsenwände sind 18 mm dick; die Rippen stehen 4 mm, die Drähte 8 mm über die Registerfläche vor."),
        ("The lifting holes are four mustard pins of 50 mm through the rails instead of bores; the rails are solid; the deck seam on the centre line is the joint of its two halves; the dark plenum disc of the plan exists only in the drawing, the body shows the true void.", "Die Anschlaglöcher sind vier senfgelbe Bolzen von 50 mm durch die Holme statt Bohrungen; die Holme sind massiv; die Deckfuge auf der Mittellinie ist der Stoss seiner zwei Hälften; die dunkle Plenumscheibe des Grundrisses gibt es nur in der Zeichnung, der Körper zeigt den wahren Hohlraum."),
        ("Interior of the closed casing, coil tubes, sheet thickness of casing and deck below 20 mm, threads, cable glands, fan motor brackets.", "Das Innere des geschlossenen Gehäuses, Registerrohre, Blechdicken von Gehäuse und Deck unter 20 mm, Gewinde, Kabelverschraubungen, Halter der Ventilatormotoren."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100)
    block(f, "bearer-rear", BR, -.67, -.53, 0, .14, -.6, .6, MU, WOOD, cut=.02)
    block(f, "bearer-front", BR, .53, .67, 0, .14, -.6, .6, OR, WOOD, cut=.02, z=(2.6, 1.03, .14))
    block(f, "service-panel", SP, -.31, .31, 0, .03, -.46, .46, TE, COAT, z=(2.46, 1.02, .03))
    for tag, x, zc in [("r-rear", -.85, -.46), ("r-front", .85, -.46), ("l-rear", -.85, .46), ("l-front", .85, .46)]:
        f.stack(f"iso-plate-{tag}", IS, [(.02, x, .08, .04, 8), (.035, x, .08, .04, 8)], MU, GALV, (2.5 - zc, 1.04, .14), zc=zc)
        f.stack(f"iso-spring-{tag}", IS, [(.035, x, .04, .04, 2), (.07, x, .03, .03, 2), (.105, x, .04, .04, 2), (.14, x, .03, .03, 2)], OR, STEEL, (2.5 - zc, 1.04, .14), zc=zc)
    sled = [(-.97, .14), (.97, .14), (1, .17), (1, .28), (-1, .28), (-1, .17)]
    f.slab("rail-r", UN, sled, -.5, -.44, BB, GALV, order(-.5, 1, .28))
    f.slab("rail-l", UN, sled, .44, .5, BB, GALV, order(.44, 1, .28))
    block(f, "cross-rail-rear", UN, -1, -.94, .17, .28, -.44, .44, BB, GALV)
    block(f, "cross-rail-front", UN, .94, 1, .17, .28, -.44, .44, BB, GALV)
    for tag, x, z0, z1 in [("r-rear", -.75, -.506, -.434), ("r-front", .75, -.506, -.434), ("l-rear", -.75, .434, .506), ("l-front", .75, .434, .506)]:
        f.path(f"lifting-eye-{tag}", UN, [(x, .21, z0, .03), (x, .21, z1, .03)], MU, GALV, order(z0 - .01, 1.001, .281))
    block(f, "rear-casing", UN, -1, .4, .28, .94, -.5, .5, TE, COAT)
    block(f, "bay-bulkhead", UN, .4, .43, .31, .91, -.44, .44, OR, STEEL)
    block(f, "bay-floor", UN, .4, 1, .28, .31, -.5, .5, MU, GALV)
    block(f, "bay-roof", UN, .4, 1, .91, .94, -.5, .5, TE, COAT)
    block(f, "bay-wall-r", UN, .4, 1, .31, .91, -.5, -.44, TE, COAT)
    block(f, "bay-wall-l", UN, .4, 1, .31, .91, .44, .5, TE, COAT)
    for i, zc in [(1, -.3), (2, -.02)]:
        f.stack(f"compressor-{i}", UN, [(.31, .72, .1, .1, 2), (.345, .72, .12, .12, 2), (.68, .72, .115, .115, 2), (.8, .72, .095, .095, 2), (.87, .72, .045, .045, 2)], BB, STEEL, order(zc - .12, .84, .87), zc=zc)
        f.run(f"terminal-box-{i}", UN, [(.83, .6, .05, .05, 6), (.9, .6, .05, .05, 6)], CR, STEEL, order(zc - .121, .9, .871), zc=zc)
    f.run("evaporator", UN, [(.62, .605, .295, .14, 8), (.81, .605, .295, .14, 8)], BB, FOAM, order(.14, .81, .9), zc=.28)
    for tag, s in [("r", -1), ("l", 1)]:
        tilt(f, f"coil-{tag}", UN, [(.94, 0, s * .1575, .92, .0525, 12), (1.68, 0, s * .4375, .92, .0525, 12)], MU, FINS, order(s * .49 if s < 0 else .105, .92, 1.68))
        for i, x in enumerate([-.72, -.36, 0, .36, .72], 1):
            f.path(f"fin-rib-{tag}-{i}", UN, [(x, .975, s * .215, .015), (x, 1.645, s * .469, .015)], OR, FINS, order(s * .5, .921, 1.681), n=4, slender=True)
        for i, (y, zo) in enumerate([(1.05, .255), (1.22, .319), (1.39, .383), (1.56, .448)], 1):
            f.path(f"guard-wire-{tag}-{i}", UN, [(-.92, y, s * zo, .01), (.92, y, s * zo, .01)], BB, WIRE, order(s * .51, .922, 1.682), slender=True)
    slope = (0, .9353, -.3539)
    f._loft("dented-fins", UN, [f.section(UN, (.4, 1.283, -.361), .12, .07, 3, X, slope), f.section(UN, (.4, 1.2921, -.3368), .15, .0925, 3, X, slope)], CR, FINS, order(-.52, .923, 1.683), "detail", VIEWS, True, {})
    for tag, x in [("rear", -.95), ("front", .95)]:
        tilt(f, f"end-panel-{tag}", UN, [(.94, x, 0, .03, .21, 12), (1.68, x, 0, .03, .49, 12)], CR, COAT, order(-.49, x + .03, 1.68), role="detail")
    deck(f, "fan-deck-r", -1, 2.0, .5, [.5, 1.5], .36, 10, 1.54, 1.58, .015, TE)
    deck(f, "fan-deck-l", 1, 2.0, .5, [.5, 1.5], .36, 10, 1.54, 1.58, .015, TE)
    for tag, bone, cx in [("front", FF, .5), ("rear", FR, -.5)]:
        upright(f, f"cowl-{tag}", UN, cx, [(1.72, .4), (1.78, .385), (1.84, .376)], [(1.84, .346), (1.72, .36)], CR, COAT, (2.4, cx + .4, 1.73), role="detail")
        disc(f, f"cowl-{tag}", UN, cx, .4, 22, CR, 1.73, role="detail")
        disc(f, f"plenum-{tag}", UN, cx, .347, 22, BB, 1.731, role="detail")
        for i, deg in enumerate([180, 108, 36, -36, -108], 1):
            petal(f, f"fan-{tag}-blade-{i}", bone, cx, 1.7, 1.74, .205, .14, .075, deg, 5, OR, STEEL, (2.345, cx + .345, 1.74))
        f.stack(f"fan-{tag}-hub", bone, [(1.69, cx, .07, .07, 2), (1.745, cx, .07, .07, 2)], BB, STEEL, (2.07, cx + .07, 1.745), zc=0)
        f.stack(f"motor-{tag}", UN, [(1.745, cx, .09, .09, 2), (1.8, cx, .09, .09, 2), (1.818, cx, .06, .06, 2)], MU, STEEL, (2.09, cx + .09, 1.83), zc=0)
        for i, (c, s) in enumerate([(.262, .262), (-.262, .262)], 1):
            f.path(f"fanguard-spoke-{tag}-{i}", UN, [(cx - c, 1.828, -s, .01), (cx + c, 1.828, s, .01)], BB, WIRE, (2.42, cx + .42, 1.841), slender=True)
    for tag, y in [("supply", .45), ("return", .75)]:
        f.path(f"water-stub-{tag}", UN, [(-1, y, .3, .03), (-1.065, y, .3, .03), (-1.07, y, .3, .036), (-1.1, y, .3, .036)], MU, PIPE, order(.264, -1, y + .036))
    f.path("cable-stub", UN, [(-1, .6, -.3, .016), (-1.1, .6, -.3, .016)], BB, CABLE, order(-.316, -1, .616))
    block(f, "type-plate", UN, -.31, -.13, .69, .81, -.505, -.5, CR, FINS, role="detail")
    drawn = decisions(
        ("The same three storeys with fewer strokes: teal casing on the dark sled rail with four mustard eyes, the orange bay window with two dark shells, their cream terminal boxes and the black evaporator, a mustard coil with five orange ribs under four dark wires and the cream dent, cream funnel panels, teal deck, two cream cowls with orange impellers under a dark wire cross.", "Dieselben drei Geschosse mit weniger Strichen: petrolfarbenes Gehäuse auf dunklem Kufenholm mit vier senfgelben Augen, das orangefarbene Fachfenster mit zwei dunklen Mänteln, ihren cremefarbenen Klemmenkästen und dem schwarzen Verdampfer, ein senfgelbes Register mit fünf orangefarbenen Rippen unter vier dunklen Drähten und der cremefarbenen Beule, cremefarbene Trichterbleche, petrolfarbenes Deck, zwei cremefarbene Düsen mit orangefarbenen Laufrädern unter einem dunklen Drahtkreuz."),
        ("Envelope 2.1 x 1.2 x 1.84 m. Sled ends cut back 30 mm, bearer edges 20 mm, cowl wall 30 mm flaring from 752 mm to 800 mm, compressor shells in five stations from 240 mm to 90 mm.", "Hüllmass 2,1 x 1,2 x 1,84 m. Kufenenden um 30 mm zurückgeschnitten, Kantholzkanten 20 mm, Düsenwand 30 mm, von 752 mm auf 800 mm geweitet, Verdichtermäntel in fünf Stationen von 240 mm auf 90 mm."),
        ("Ribs counted down from ten to five and widened to 30 mm, wires from seven to four at 20 mm, the guard from two hoops and four diameters to two diameters of 20 mm; isolators are a plate and a spring bead of 80 mm; caps are a swelling of 72 mm at the end of the mustard stubs; the lifting eyes grow to 60 mm; the panel is drawn 30 mm thick instead of 25 mm; bay posts are merged into walls of 60 mm; the type plate grows to 180 x 120 mm.", "Rippen von zehn auf fünf reduziert und auf 30 mm verbreitert, Drähte von sieben auf vier mit 20 mm, das Schutzgitter von zwei Ringen und vier Durchmessern auf zwei Durchmesser von 20 mm; die Isolatoren sind eine Platte und ein Federwulst von 80 mm; die Kappen sind eine Verdickung von 72 mm am Ende der senfgelben Stutzen; die Anschlagaugen wachsen auf 60 mm; die Klappe ist 30 mm statt 25 mm dick gezeichnet; die Fachpfosten sind in 60 mm starke Wände eingegangen; das Typenschild wächst auf 180 x 120 mm."),
        ("Guard hoops, compressor feet and bands, the suction header, the evaporator bracket, door seams, the main switch, isolator caps and studs, the droop of the cut cable.", "Schutzgitterringe, Verdichterfüsse und -bänder, der Saugsammler, die Verdampferkonsole, Türfugen, der Hauptschalter, Kappen und Bolzen der Isolatoren, das Durchhängen des abgeschnittenen Kabels."))
    modelled = decisions(
        ("Spot-colour solids part for part as drawn: the bay stays a room with floor, roof, two walls of 60 mm and the orange bulkhead, the deck keeps its two real openings of 720 mm and the cowls stay rings over the impellers.", "Schmuckfarbenkörper Teil für Teil wie gezeichnet: Das Fach bleibt ein Raum mit Boden, Decke, zwei 60 mm starken Wänden und orangefarbener Rückwand, das Deck behält seine zwei echten Öffnungen von 720 mm, und die Düsen bleiben Ringe über den Laufrädern."),
        ("Coils are sheared prisms of 105 mm leaning from 420 mm to 980 mm; ribs stand 8 mm and wires 13 mm proud; blades are ovals of 280 x 150 mm pitched by 5 degrees.", "Die Register sind gescherte Prismen von 105 mm, von 420 mm auf 980 mm geneigt; die Rippen stehen 8 mm, die Drähte 13 mm vor; die Schaufeln sind um 5 Grad angestellte Ovale von 280 x 150 mm."),
        ("Lifting holes are four mustard pins of 60 mm; bay floor and roof are 30 mm plates, the bulkhead a 30 mm plate; stub and cap are one turned bar; the dented patch is a blister standing 10 mm proud.", "Die Anschlaglöcher sind vier senfgelbe Bolzen von 60 mm; Fachboden und -decke sind 30 mm starke Platten, die Rückwand eine 30 mm starke Platte; Stutzen und Kappe sind ein gedrehter Stab; die verbeulte Stelle ist eine 10 mm vorstehende Blase."),
        ("Everything the drawing of this scale omits, and the interior of the closed casing.", "Alles, was die Zeichnung dieses Massstabs weglässt, sowie das Innere des geschlossenen Gehäuses."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.13)
    block(f, "bearer-rear", BR, -.67, -.53, 0, .14, -.6, .6, MU, WOOD)
    block(f, "bearer-front", BR, .53, .67, 0, .14, -.6, .6, OR, WOOD, z=(2.6, 1.03, .14))
    block(f, "service-panel", SP, -.31, .31, 0, .05, -.46, .46, TE, COAT, z=(2.46, 1.02, .05))
    for tag, x, zc in [("r-rear", -.85, -.45), ("r-front", .85, -.45), ("l-rear", -.85, .45), ("l-front", .85, .45)]:
        f.stack(f"iso-block-{tag}", IS, [(.02, x, .036, .036, 6), (.14, x, .05, .05, 6)], OR, STEEL, (2.5 - zc, 1.04, .14), zc=zc)
    block(f, "rail-r", UN, -1, 1, .14, .28, -.5, -.44, BB, GALV)
    block(f, "rail-l", UN, -1, 1, .14, .28, .44, .5, BB, GALV)
    block(f, "cross-rail-rear", UN, -1, -.94, .14, .28, -.44, .44, BB, GALV)
    block(f, "cross-rail-front", UN, .94, 1, .14, .28, -.44, .44, BB, GALV)
    for tag, x, z0, z1 in [("r-rear", -.75, -.51, -.43), ("r-front", .75, -.51, -.43), ("l-rear", -.75, .43, .51), ("l-front", .75, .43, .51)]:
        f.path(f"lifting-eye-{tag}", UN, [(x, .21, z0, .036), (x, .21, z1, .036)], MU, GALV, order(z0 - .01, 1.001, .281))
    block(f, "rear-casing", UN, -1, .4, .28, .94, -.5, .5, TE, COAT)
    block(f, "bay-bulkhead", UN, .4, .45, .33, .89, -.45, .45, OR, STEEL)
    block(f, "bay-floor", UN, .4, 1, .28, .33, -.5, .5, MU, GALV)
    block(f, "bay-roof", UN, .4, 1, .89, .94, -.5, .5, TE, COAT)
    block(f, "bay-wall-r", UN, .4, 1, .33, .89, -.5, -.45, TE, COAT)
    block(f, "bay-wall-l", UN, .4, 1, .33, .89, .45, .5, TE, COAT)
    f.stack("compressor-1", UN, [(.33, .72, .095, .095, 2), (.37, .72, .105, .105, 2), (.72, .72, .1, .1, 2), (.87, .72, .05, .05, 2)], BB, STEEL, order(-.42, .84, .87), zc=-.315)
    f.stack("compressor-2", UN, [(.33, .72, .095, .095, 2), (.37, .72, .105, .105, 2), (.72, .72, .1, .1, 2), (.87, .72, .05, .05, 2)], BB, STEEL, order(-.15, .84, .87), zc=-.045)
    f.run("evaporator", UN, [(.62, .615, .285, .13, 6), (.81, .615, .285, .13, 6)], BB, FOAM, order(.16, .81, .9), zc=.29)
    for tag, s in [("r", -1), ("l", 1)]:
        tilt(f, f"coil-{tag}", UN, [(.94, 0, s * .1575, .92, .0525, 10), (1.68, 0, s * .4375, .92, .0525, 10)], MU, FINS, order(s * .49 if s < 0 else .105, .92, 1.68))
        for i, x in enumerate([-.6, 0, .6], 1):
            f.path(f"fin-rib-{tag}-{i}", UN, [(x, .99, s * .217, .025), (x, 1.63, s * .459, .025)], OR, FINS, order(s * .5, .921, 1.681), n=4)
    slope = (0, .9353, -.3539)
    f._loft("dented-fins", UN, [f.section(UN, (.3, 1.279, -.3725), .12, .075, 3, X, slope), f.section(UN, (.3, 1.2921, -.3368), .16, .1, 3, X, slope)], CR, FINS, order(-.52, .923, 1.683), "detail", VIEWS, True, {})
    for tag, x in [("rear", -.95), ("front", .95)]:
        tilt(f, f"end-panel-{tag}", UN, [(.94, x, 0, .03, .21, 10), (1.68, x, 0, .03, .49, 10)], CR, COAT, order(-.49, x + .03, 1.68), role="detail")
    deck(f, "fan-deck-r", -1, 2.0, .5, [.5, 1.5], .345, 8, 1.53, 1.58, .02, TE)
    deck(f, "fan-deck-l", 1, 2.0, .5, [.5, 1.5], .345, 8, 1.53, 1.58, .02, TE)
    for tag, bone, cx in [("front", FF, .5), ("rear", FR, -.5)]:
        upright(f, f"fan-drum-{tag}", UN, cx, [(1.72, .4), (1.84, .385)], [(1.84, .335), (1.72, .345)], CR, COAT, (2.4, cx + .4, 1.73), role="detail")
        disc(f, f"fan-drum-{tag}", UN, cx, .4, 16, CR, 1.73, role="detail")
        disc(f, f"fan-opening-{tag}", UN, cx, .336, 16, BB, 1.731, role="detail")
        petal(f, f"fan-{tag}-blades", bone, cx, 1.69, 1.74, 0, .32, .085, 25, 0, OR, STEEL, (2.32, cx + .32, 1.74))
        f.stack(f"fan-{tag}-hub", bone, [(1.69, cx, .1, .1, 2), (1.79, cx, .08, .08, 2)], MU, STEEL, (2.1, cx + .1, 1.79), zc=0)
    for tag, y in [("supply", .45), ("return", .75)]:
        f.path(f"water-stub-{tag}", UN, [(-1, y, .3, .036), (-1.1, y, .3, .036)], MU, PIPE, order(.264, -1, y + .036))
    drawn = decisions(
        ("A teal block on a dark rail with mustard eyes, the bay as an orange window holding two dark shells and a dark box, a mustard coil storey with three orange ribs and one cream dent between cream funnels, a teal deck and two cream drums, each open onto an orange two-blade impeller with a mustard hub.", "Ein petrolfarbener Block auf dunklem Holm mit senfgelben Augen, das Fach als orangefarbenes Fenster mit zwei dunklen Mänteln und einem dunklen Kasten, ein senfgelbes Registergeschoss mit drei orangefarbenen Rippen und einer cremefarbenen Beule zwischen cremefarbenen Trichtern, ein petrolfarbenes Deck und zwei cremefarbene Trommeln, jede offen auf ein orangefarbenes Zweiblattlaufrad mit senfgelber Nabe."),
        ("Envelope 2.1 x 1.2 x 1.84 m. Carriers are at least 50 mm: bay walls, floor and roof 50 mm, drum wall 50 mm, deck 50 mm thickened downwards, panel 50 mm instead of 25 mm, isolator blocks taper from 100 mm under the rail to 72 mm at the tip.", "Hüllmass 2,1 x 1,2 x 1,84 m. Tragende Teile sind mindestens 50 mm stark: Fachwände, -boden und -decke 50 mm, Trommelwand 50 mm, Deck 50 mm, nach unten verstärkt, Klappe 50 mm statt 25 mm, die Isolatorblöcke verjüngen sich von 100 mm unter dem Holm auf 72 mm an der Spitze."),
        ("Ribs counted down to three of 50 mm, the impeller is one oval of 640 x 170 mm through a hub of 200 mm, the lifting eyes grow to 72 mm, the dent to 320 x 200 mm, the stubs to 72 mm; rails lose their sled ends; compressors are four stations of at most 210 mm, set 60 mm apart so the orange shows between them.", "Rippen auf drei von 50 mm reduziert, das Laufrad ist ein Oval von 640 x 170 mm durch eine Nabe von 200 mm, die Anschlagaugen wachsen auf 72 mm, die Beule auf 320 x 200 mm, die Stutzen auf 72 mm; die Holme verlieren ihre Kufenenden; die Verdichter haben vier Stationen von höchstens 210 mm, mit 60 mm Abstand, damit das Orange dazwischen sichtbar bleibt."),
        ("Guard wires on coils and fans, motors, terminal boxes, the cable stub, the type plate, isolator plates and springs, stub caps.", "Schutzdrähte an Registern und Ventilatoren, Motoren, Klemmenkästen, der Kabelstummel, das Typenschild, Platten und Federn der Isolatoren, Stutzenkappen."))
    modelled = decisions(
        ("The same parts as solids in spot colours: the bay is still hollow (floor, roof, two walls, bulkhead, each 50 mm), the deck still has two openings of 690 mm and the drums are rings.", "Dieselben Teile als Körper in Schmuckfarben: Das Fach ist weiterhin hohl (Boden, Decke, zwei Wände, Rückwand, je 50 mm), das Deck hat weiterhin zwei Öffnungen von 690 mm, und die Trommeln sind Ringe."),
        ("Coils lean from 420 mm to 980 mm as sheared prisms; ribs are square bars of 50 mm standing 13 mm proud; the hub rises 70 mm above the blades to stay visible in the drum.", "Die Register neigen sich als gescherte Prismen von 420 mm auf 980 mm; die Rippen sind 50 mm starke Vierkantstäbe, 13 mm vorstehend; die Nabe ragt 70 mm über die Schaufeln, damit sie in der Trommel sichtbar bleibt."),
        ("One oval stands for five blades; lifting eyes are pins of 72 mm; the dent is a blister standing 25 mm proud.", "Ein Oval steht für fünf Schaufeln; die Anschlagaugen sind Bolzen von 72 mm; die Beule ist eine 25 mm vorstehende Blase."),
        ("All guards, motors, boxes, cable, plate and the single blades.", "Alle Schutzgitter, Motoren, Kästen, Kabel, Schild und die einzelnen Schaufeln."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    block(f, "bearer-rear", BR, -.67, -.53, 0, .14, -.6, .6, MU, WOOD)
    block(f, "bearer-front", BR, .53, .67, 0, .14, -.6, .6, MU, WOOD, z=(2.6, 1.03, .14))
    block(f, "service-panel", SP, -.31, .31, 0, .08, -.46, .46, TE, COAT, z=(2.46, 1.02, .08))
    for tag, x, zc in [("r-rear", -.85, -.45), ("r-front", .85, -.45), ("l-rear", -.85, .45), ("l-front", .85, .45)]:
        f.stack(f"iso-block-{tag}", IS, [(.02, x, .05, .05, 6), (.14, x, .05, .05, 6)], BB, STEEL, (2.5 - zc, 1.04, .14), zc=zc)
    block(f, "lower-block", UN, -1, .4, .14, .94, -.5, .5, TE, COAT)
    block(f, "bay-bulkhead", UN, .4, .5, .34, .84, -.4, .4, MU, STEEL)
    block(f, "bay-floor", UN, .4, 1, .14, .34, -.5, .5, TE, COAT)
    block(f, "bay-roof", UN, .4, 1, .84, .94, -.5, .5, TE, COAT)
    block(f, "bay-wall-r", UN, .4, 1, .34, .84, -.5, -.4, TE, COAT)
    block(f, "bay-wall-l", UN, .4, 1, .34, .84, .4, .5, TE, COAT)
    f.stack("compressor-1", UN, [(.34, .72, .12, .09, 2), (.84, .72, .12, .09, 2)], BB, STEEL, order(-.38, .84, .84), zc=-.29)
    f.stack("compressor-2", UN, [(.34, .72, .12, .09, 2), (.84, .72, .12, .09, 2)], BB, STEEL, order(-.1, .84, .84), zc=-.01)
    f.run("evaporator", UN, [(.62, .59, .25, .1, 5), (.81, .59, .25, .1, 5)], BB, FOAM, order(.18, .81, .84), zc=.28)
    tilt(f, "coil-prism", UN, [(.94, 0, 0, 1, .21, 8), (1.62, 0, 0, 1, .49, 8)], MU, FINS, order(-.49, 1, 1.62))
    block(f, "fan-deck", UN, -1, 1, 1.62, 1.72, -.5, .5, TE, COAT)
    for tag, cx in [("front", .5), ("rear", -.5)]:
        upright(f, f"fan-drum-{tag}", UN, cx, [(1.72, .4), (1.84, .4)], [(1.84, .29), (1.72, .29)], MU, COAT, (2.4, cx + .4, 1.84))
        disc(f, f"fan-drum-{tag}", UN, cx, .4, 10, MU, 1.84)
        f.stack(f"fan-well-{tag}", UN, [(1.72, cx, .29, .29, 2), (1.77, cx, .29, .29, 2)], BB, STEEL, (2.29, cx + .29, 1.841), zc=0)
    block(f, "water-stub-block", UN, -1.1, -1, .4, .8, .25, .35, MU, PIPE)
    drawn = decisions(
        ("Three inks, five masses: a teal block with the bay cut open as a mustard window holding three dark shapes, a mustard funnel of coil, a teal deck and two mustard drums with dark wells, on two mustard bearers with the teal panel between them.", "Drei Farben, fünf Massen: ein petrolfarbener Block mit dem aufgeschnittenen Fach als senfgelbem Fenster mit drei dunklen Formen, ein senfgelber Registertrichter, ein petrolfarbenes Deck und zwei senfgelbe Trommeln mit dunklen Mulden, auf zwei senfgelben Kanthölzern mit der petrolfarbenen Klappe dazwischen."),
        ("Envelope 2.1 x 1.2 x 1.84 m. Nothing is thinner than 100 mm except the panel at 80 mm (25 mm in reality, the widening the realistic drawing states): bay walls and roof 100 mm, bay floor 200 mm with the rail in it, so that the panel closes the whole bay when it is back on the end, deck 100 mm thickened downwards, drum wall 110 mm, isolator blocks 100 mm.", "Hüllmass 2,1 x 1,2 x 1,84 m. Nichts ist dünner als 100 mm ausser der Klappe mit 80 mm (in Wirklichkeit 25 mm, die Verbreiterung der realistischen Zeichnung): Fachwände und -decke 100 mm, Fachboden 200 mm samt Holm, damit die Klappe wieder an der Stirnseite das ganze Fach schliesst, Deck 100 mm, nach unten verstärkt, Trommelwand 110 mm, Isolatorblöcke 100 mm."),
        ("Rails and casing are one teal block; both coils and the end panels are one funnel prism; the compressors are two oval cylinders of 180 x 240 mm and the evaporator a box of 200 mm, all 500 mm high, set 100 mm apart so the mustard shows between them; the two stubs are one mustard block of 100 x 100 x 400 mm; the open bay is the only trace of use kept.", "Holme und Gehäuse sind ein petrolfarbener Block; beide Register und die Stirnbleche sind ein Trichterprisma; die Verdichter sind zwei ovale Zylinder von 180 x 240 mm und der Verdampfer ein Kasten von 200 mm, alle 500 mm hoch, mit 100 mm Abstand, damit das Senfgelb dazwischen sichtbar bleibt; die zwei Stutzen sind ein senfgelber Block von 100 x 100 x 400 mm; das offene Fach ist die einzige erhaltene Gebrauchsspur."),
        ("Lifting eyes, ribs, the dent, impellers, the gap between the coils, cable, caps and every fitting below 100 mm.", "Anschlagaugen, Rippen, die Beule, Laufräder, der Spalt zwischen den Registern, Kabel, Kappen und jedes Kleinteil unter 100 mm."))
    modelled = decisions(
        ("Five masses as spot-colour solids; the bay is still a hollow of floor, roof, two walls and a mustard bulkhead, the drums are rings over a dark well.", "Fünf Massen als Schmuckfarbenkörper; das Fach ist weiterhin ein Hohlraum aus Boden, Decke, zwei Wänden und senfgelber Rückwand, die Trommeln sind Ringe über einer dunklen Mulde."),
        ("The funnel prism widens from 420 mm to 980 mm over 680 mm; the drum well lies 70 mm below the rim.", "Das Trichterprisma weitet sich über 680 mm von 420 mm auf 980 mm; die Trommelmulde liegt 70 mm unter dem Rand."),
        ("The deck is closed under the drums; the impellers are not modelled, so the fan bones carry nothing at this scale; the panel is 80 mm thick as drawn.", "Das Deck ist unter den Trommeln geschlossen; die Laufräder sind nicht modelliert, die Ventilatorknochen tragen in diesem Massstab also nichts; die Klappe ist wie gezeichnet 80 mm dick."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


s50()
s100()
s200()
s500()
