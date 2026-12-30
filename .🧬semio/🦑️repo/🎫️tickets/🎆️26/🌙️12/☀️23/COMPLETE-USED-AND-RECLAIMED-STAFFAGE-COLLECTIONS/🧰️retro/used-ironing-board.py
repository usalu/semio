"""👕️ Retro: used folding ironing board with a scorched cover, leaning folded against the wall, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-ironing-board.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-ironing-board", "🪑️objects/used-ironing-board"
TUBE, ZINC, COTTON, BURNT, PP, RUBBER = "steel-painted", "steel-galvanised", "cotton-cover", "cotton-scorched", "pp-white", "rubber-black"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used ironing board: a mustard surfboard of yellowed cotton with a cream washed-out lens and the scorch as a burnt-orange soleplate with a brown-black core, on a teal tray; the iron rest a burnt-orange tongue that widens outwards, on mustard rods; brown-black tube frames that thin towards the feet, teal foot caps and the one replaced cap in burnt orange.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Bügelbretts gezeichnet: ein senfgelbes Surfbrett aus vergilbter Baumwolle mit cremefarbener ausgewaschener Linse und dem Brandfleck als gebranntorange Bügelsohle mit braunschwarzem Kern, auf petrolfarbener Wanne; die Bügeleisenablage eine gebranntorange Zunge, die nach aussen breiter wird, auf senfgelben Stäben; braunschwarze Rohrgestelle, die zu den Füssen dünner werden, petrolfarbene Fusskappen und die eine ersetzte Kappe in Braunschwarz."}
O, U, V = (-.24275, 1.49334), (.173648, -.984808), (.984808, .173648)


def at(u, v, w):
    """📍️ World rest point of a place on the folded board: metres from the nose tip along the board, towards the cover and to the left."""
    return (O[0] + u * U[0] + v * V[0], O[1] + u * U[1] + v * V[1], w)


def layer(v, near):
    """🧭️ Paint order of a part of the leaning pack: the side elevation is seen from -z, front and plan see the cover side first."""
    return (10 - near, 10 + v, 10 + v)


def sym(half):
    """🪞️ A board outline (along, left) from its left half, nose first."""
    return half + [(u, -w) for u, w in reversed(half) if w > 0]


def spin(points, deg, u, w):
    """🔥️ An outline on the cover turned by deg degrees and set at a place (along, left)."""
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return [(u + a * c - b * s, w + a * s + b * c) for a, b in points]


def bar(f, id, bone, u, v, stations, ink, material, **kw):
    """🪈️ A cross bar of the pack: stations (left, radius) at one place along and off the board."""
    f.path(id, bone, [(*at(u, v, w), r) for w, r in stations], ink, material, layer(v + stations[0][1], stations[0][0]), **kw)


def tube(f, id, bone, stations, w, ink, material, v, **kw):
    """🥢️ A leg tube in the frame of its own bone: stations (along, half depth, half width), w metres to the left."""
    f.limb(id, bone, [(a, 0, d, b, 2, w) for a, d, b in stations], ink, material, layer(v, w - stations[0][2]), **kw)


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    f.board("tray", "board", sym([(0, 0), (.006, .014), (.02, .032), (.045, .052), (.085, .074), (.15, .1), (.24, .13), (.34, .156), (.45, .175), (.57, .186), (.7, .19), (1.165, .19), (1.2, .156)]), 0, .012, TE, ZINC, layer(.012, -.19))
    f.board("cover", "board", sym([(-.004, 0), (.003, .018), (.018, .037), (.043, .057), (.083, .079), (.148, .105), (.238, .135), (.338, .161), (.448, .18), (.568, .191), (.7, .194), (1.168, .194), (1.204, .158)]), .012, .0285, MU, COTTON, layer(.0285, -.194))
    f.board("cover-fade", "board", sym([(.2, 0), (.27, .026), (.4, .05), (.56, .062), (.74, .058), (.92, .04), (1.03, .02), (1.08, 0)]), .02, .029, CR, COTTON, layer(.029, -.074))
    sole = [(-.108, 0), (-.085, .02), (-.05, .042), (0, .057), (.06, .062), (.098, .056), (.108, .04), (.108, -.04), (.098, -.056), (.06, -.062), (0, -.057), (-.05, -.042), (-.085, -.02)]
    f.board("scorch", "board", spin(sole, 12, .52, .044), .02, .0295, OR, BURNT, layer(.0295, -.02))
    f.board("scorch-core", "board", spin([(-.07, 0), (-.04, .022), (.01, .034), (.062, .034), (.074, .022), (.074, -.022), (.062, -.034), (.01, -.034), (-.04, -.022)], 12, .528, .046), .02, .03, BB, BURNT, layer(.03, .012))
    f.board("rest", "board", [(1.2, .07), (1.43, .1), (1.458, .094), (1.47, .07), (1.47, -.07), (1.458, -.094), (1.43, -.1), (1.2, -.07)], .008, .02, OR, ZINC, layer(.02, -.1))
    for side, w in [("l", .06), ("r", -.06)]:
        f.limb(f"rest-rod-{side}", "board", [(1.14, .004, .004, .004, 2, w), (1.44, .004, .004, .004, 2, w * 1.25)], MU, ZINC, layer(.008, w - .004), slender=True)
        f.slab(f"clip-{side}", "board", [(.34, .001), (.38, .001), (.372, -.022), (.36, -.031), (.348, -.022)], w * 1.5 - .008, w * 1.5 + .008, BB, ZINC, layer(0, w * 1.5 - .008), world=False)
    f.slab("rail", "board", [(.8, 0), (1.19, 0), (1.19, -.024), (1.172, -.006), (1.148, -.024), (1.04, -.024), (1.024, -.006), (1, -.024), (.98, -.006), (.957, -.024), (.928, -.006), (.904, -.024), (.863, -.006), (.84, -.024), (.82, -.012)], -.008, .008, MU, ZINC, layer(0, -.008), world=False)
    bar(f, "lever", "board", .775, -.004, [(-.182, .004), (-.004, .004)], MU, ZINC, slender=True)
    f.limb("lever-grip", "board", [(.77, -.007, .008, .008, 2, -.186), (.85, -.007, .005, .005, 2, -.186)], BB, RUBBER, layer(.001, -.194))
    for side, w in [("l", .14), ("r", -.14)]:
        tube(f, f"inner-tube-{side}", "leg-inner", [(0, .011, .011), (.4, .011, .011), (1.14, .0075, .0075)], w, BB, TUBE, -.007)
        bar(f, f"rivet-{side}", "leg-inner", .76, -.018, [(w * .9, .006), (w * 1.28, .006)], MU, ZINC)
    bar(f, "inner-top", "leg-inner", .36, -.018, [(-.151, .011), (.151, .011)], BB, TUBE)
    bar(f, "inner-foot", "leg-inner", 1.5, -.018, [(-.2, .0075), (0, .011), (.2, .0075)], BB, TUBE)
    bar(f, "inner-cap-r", "leg-inner", 1.5, -.018, [(-.23, .013), (-.198, .013), (-.19, .009)], TE, PP)
    bar(f, "inner-cap-l", "leg-inner", 1.5, -.018, [(.188, .009), (.196, .013), (.236, .013)], OR, RUBBER)
    for side, w in [("l", .165), ("r", -.165)]:
        tube(f, f"outer-tube-{side}", "leg-outer", [(-.4, .011, .011), (0, .011, .011), (.74, .0075, .0075)], w, BB, TUBE, -.007)
    bar(f, "outer-top", "leg-outer", 1.16, -.018, [(-.176, .011), (.176, .011)], BB, TUBE)
    bar(f, "outer-foot", "leg-outer", .02, -.018, [(-.2, .0075), (0, .011), (.2, .0075)], BB, TUBE)
    bar(f, "outer-cap-r", "leg-outer", .02, -.018, [(-.23, .013), (-.198, .013), (-.19, .009)], TE, PP)
    bar(f, "outer-cap-l", "leg-outer", .02, -.018, [(.19, .009), (.198, .013), (.23, .013)], TE, PP)
    drawn = decisions(
        ("A household thing in print: the ironing surface is a mustard surfboard of yellowed cotton with a long tapered nose, a cream washed-out lens down its middle and the scorch as a burnt-orange soleplate with a brown-black core; behind it the teal tray, below it the iron rest as a burnt-orange tongue; brown-black tube frames with teal foot caps stand out beside the nose and under the rest, the one replaced cap is burnt orange.", "Ein Haushaltsding im Druck: die Bügelfläche ist ein senfgelbes Surfbrett aus vergilbter Baumwolle mit langer verjüngter Spitze, einer cremefarbenen ausgewaschenen Linse in der Mitte und dem Brandfleck als gebranntorange Bügelsohle mit braunschwarzem Kern; dahinter die petrolfarbene Wanne, darunter die Ablage als gebranntorange Zunge; braunschwarze Rohrgestelle mit petrolfarbenen Fusskappen stehen neben der Spitze und unter der Ablage vor, die eine ersetzte Kappe ist gebranntorange."),
        ("Envelope 0.302 x 0.466 x 1.502 m, leaning 10 degrees. The nose is drawn out: the board reaches its full 0.38 m only 0.70 m from the tip; the square end is cut 35 mm at both corners. Tubes thin from 22 mm at the hinge and rivet to 15 mm at the feet, the foot bars from 22 mm in the middle to 15 mm at the caps; the rest widens from 140 mm at the board to 200 mm and is cut at its outer corners; its rods splay from 120 to 150 mm.", "Hüllmass 0,302 x 0,466 x 1,502 m, 10 Grad angelehnt. Die Spitze ist ausgezogen: das Brett erreicht seine vollen 0,38 m erst 0,70 m hinter der Spitze; das gerade Ende ist an beiden Ecken 35 mm gebrochen. Die Rohre werden von 22 mm an Gelenk und Niet auf 15 mm an den Füssen dünner, die Fussrohre von 22 mm in der Mitte auf 15 mm an den Kappen; die Ablage wird von 140 mm am Brett auf 200 mm breiter und ist an den äusseren Ecken gebrochen; ihre Stäbe spreizen sich von 120 auf 150 mm."),
        ("The washed-out cloth is one cream lens of 0.88 x 0.12 m; the scorch a soleplate of 216 x 124 mm turned 12 degrees with a core of 144 x 68 mm; the rail a mustard saw of five teeth; the hinge brackets two brown-black wedges; the lever a mustard wire of 8 mm with a tapered brown-black grip; the rivets mustard pins of 12 mm; the caps bullets of 26 mm, the replaced one 48 mm long.", "Der ausgewaschene Stoff ist eine cremefarbene Linse von 0,88 x 0,12 m; der Brandfleck eine um 12 Grad gedrehte Bügelsohle von 216 x 124 mm mit einem Kern von 144 x 68 mm; die Rastschiene eine senfgelbe Säge mit fünf Zähnen; die Lagerlaschen zwei braunschwarze Keile; der Hebel ein senfgelber Draht von 8 mm mit verjüngtem braunschwarzem Griff; die Niete senfgelbe Stifte von 12 mm; die Kappen Kegelstümpfe von 26 mm, die ersetzte 48 mm lang."),
        ("The mesh of the expanded metal, the drawstring and the weave of the cover, screws and spot welds.", "Das Muster des Streckmetalls, Kordel und Gewebe des Bezugs, Schrauben und Schweisspunkte."))
    modelled = decisions(
        ("The same cut-out in the round: 27 unlit solids, each on its bone, so the pack opens to the scissor and the cover lies level.", "Derselbe Scherenschnitt als Körper: 27 unbeleuchtete Volumen, jedes an seinem Knochen, so dass sich das Paket zur Schere öffnet und der Bezug waagrecht liegt."),
        ("Tray, cover, lens, scorch and rest are plates cut in the plane of the board, 12, 16.5 and 12 mm thick; tubes and bars are lofts that thin to the feet; rail and brackets are side outlines 16 mm wide.", "Wanne, Bezug, Linse, Brandfleck und Ablage sind in der Brettebene geschnittene Platten von 12, 16,5 und 12 mm; Rohre und Stäbe sind Lofts, die zu den Füssen dünner werden; Schiene und Laschen sind 16 mm breite Seitenumrisse."),
        ("Lens, scorch and core stand 0.5 mm proud of each other so that the inks lie in order on the cover; rods and lever are slender bars of 8 mm.", "Linse, Brandfleck und Kern stehen je 0,5 mm voreinander, so dass die Farben geordnet auf dem Bezug liegen; Stäbe und Hebel sind schlanke Stangen von 8 mm."),
        ("Everything the drawing of this scale omits; iron, shirt and hands are loads only.", "Alles, was die Zeichnung dieses Massstabs weglässt; Bügeleisen, Hemd und Hände sind nur Lasten."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    f.board("tray", "board", sym([(0, 0), (.02, .03), (.07, .066), (.16, .104), (.3, .146), (.46, .176), (.68, .19), (1.165, .19), (1.2, .156)]), 0, .012, TE, ZINC, layer(.012, -.19))
    f.board("cover", "board", sym([(-.004, 0), (.016, .034), (.066, .07), (.156, .108), (.296, .15), (.456, .18), (.68, .194), (1.168, .194), (1.204, .158)]), .012, .0285, MU, COTTON, layer(.0285, -.194))
    f.board("cover-fade", "board", sym([(.22, 0), (.36, .044), (.58, .062), (.84, .05), (1.06, 0)]), .02, .029, CR, COTTON, layer(.029, -.062))
    f.board("scorch", "board", spin([(-.115, 0), (-.07, .036), (0, .06), (.075, .066), (.115, .05), (.115, -.05), (.075, -.066), (0, -.06), (-.07, -.036)], 12, .52, .044), .02, .0295, OR, BURNT, layer(.0295, -.022))
    f.board("scorch-core", "board", spin([(-.07, 0), (-.02, .03), (.07, .036), (.07, -.036), (-.02, -.03)], 12, .53, .046), .02, .03, BB, BURNT, layer(.03, .01))
    f.board("rest", "board", [(1.2, .07), (1.44, .1), (1.47, .07), (1.47, -.07), (1.44, -.1), (1.2, -.07)], .005, .02, OR, ZINC, layer(.02, -.1))
    f.slab("rail", "board", [(.8, 0), (1.19, 0), (1.19, -.024), (.84, -.024), (.8, -.008)], -.015, .015, MU, ZINC, layer(0, -.015), world=False)
    f.slab("bracket", "board", [(.336, .001), (.384, .001), (.374, -.031), (.346, -.031)], -.11, .11, BB, ZINC, layer(0, -.11), world=False)
    for side, w in [("l", .14), ("r", -.14)]:
        tube(f, f"inner-tube-{side}", "leg-inner", [(0, .012, .012), (1.14, .01, .01)], w, BB, TUBE, -.006)
    bar(f, "inner-top", "leg-inner", .36, -.018, [(-.152, .012), (.152, .012)], BB, TUBE)
    bar(f, "inner-foot", "leg-inner", 1.5, -.018, [(-.192, .01), (0, .012), (.192, .01)], BB, TUBE)
    bar(f, "inner-cap-r", "leg-inner", 1.5, -.018, [(-.23, .013), (-.19, .013)], TE, PP)
    bar(f, "inner-cap-l", "leg-inner", 1.5, -.018, [(.186, .013), (.236, .013)], OR, RUBBER)
    for side, w in [("l", .165), ("r", -.165)]:
        tube(f, f"outer-tube-{side}", "leg-outer", [(-.4, .012, .012), (.74, .01, .01)], w, BB, TUBE, -.006)
    bar(f, "outer-top", "leg-outer", 1.16, -.018, [(-.177, .012), (.177, .012)], BB, TUBE)
    bar(f, "outer-foot", "leg-outer", .02, -.018, [(-.192, .01), (0, .012), (.192, .01)], BB, TUBE)
    bar(f, "outer-cap-r", "leg-outer", .02, -.018, [(-.23, .013), (-.19, .013)], TE, PP)
    bar(f, "outer-cap-l", "leg-outer", .02, -.018, [(.19, .013), (.23, .013)], TE, PP)
    drawn = decisions(
        ("Poster cut: the mustard surfboard with its cream lens and the burnt-orange scorch with a dark core, the teal tray behind it, the burnt-orange tongue of the rest, brown-black tube frames with teal caps and the one burnt-orange cap.", "Plakatschnitt: das senfgelbe Surfbrett mit cremefarbener Linse und gebranntorangem Brandfleck mit dunklem Kern, dahinter die petrolfarbene Wanne, die gebranntorange Zunge der Ablage, braunschwarze Rohrgestelle mit petrolfarbenen Kappen und der einen gebranntorangen Kappe."),
        ("Envelope 0.302 x 0.466 x 1.502 m. The board reaches its full width 0.68 m from the tip; tubes thin from 24 mm to 20 mm, the least that prints, foot bars from 24 to 20 mm; the rest is 15 mm thick with its rods in it and widens from 140 to 200 mm; the rail is 30 mm wide instead of 16 mm, the caps are 40 and 50 mm long instead of 32 and 40 mm.", "Hüllmass 0,302 x 0,466 x 1,502 m. Das Brett erreicht seine volle Breite 0,68 m hinter der Spitze; die Rohre werden von 24 mm auf 20 mm dünner, das Mindestmass für den Druck, die Fussrohre von 24 auf 20 mm; die Ablage ist mit ihren Stäben 15 mm stark und wird von 140 auf 200 mm breiter; die Schiene ist 30 mm statt 16 mm breit, die Kappen sind 40 und 50 mm lang statt 32 und 40 mm."),
        ("Against 1:50: board, lens and scorch are cut with half the points, the scorch grows to 230 x 132 mm and its core to 140 x 72 mm; the rail loses its teeth and is one wedge; the two hinge brackets are merged into one brown-black bar across; the rest loses its second corner cut; the caps are plain cylinders.", "Gegenüber 1:50: Brett, Linse und Brandfleck sind mit halb so vielen Punkten geschnitten, der Brandfleck wächst auf 230 x 132 mm und sein Kern auf 140 x 72 mm; die Schiene verliert ihre Zähne und ist ein Keil; die beiden Lagerlaschen sind zu einem braunschwarzen Querbalken verschmolzen; die Ablage verliert ihren zweiten Eckschnitt; die Kappen sind einfache Zylinder."),
        ("Lever and grip, the scissor rivets, the rods of the rest as own parts.", "Hebel und Griff, die Scherenniete, die Stäbe der Ablage als eigene Teile."))
    modelled = decisions(
        ("The poster cut in the round: 20 unlit solids on the three moving bones.", "Der Plakatschnitt als Körper: 20 unbeleuchtete Volumen an den drei bewegten Knochen."),
        ("Plates in the plane of the board for tray, cover, lens, scorch and rest; eight lofts for tubes and bars, four cylinders for the caps; rail and bracket bar as side outlines 30 and 220 mm wide.", "Platten in der Brettebene für Wanne, Bezug, Linse, Brandfleck und Ablage; acht Lofts für Rohre und Stäbe, vier Zylinder für die Kappen; Schiene und Laschenbalken als 30 und 220 mm breite Seitenumrisse."),
        ("Lens, scorch and core stand 0.5 mm proud of each other; the rest plate takes the rods in.", "Linse, Brandfleck und Kern stehen je 0,5 mm voreinander; das Ablageblech nimmt die Stäbe auf."),
        ("Everything the drawing of this scale omits; iron, shirt and hands are loads only.", "Alles, was die Zeichnung dieses Massstabs weglässt; Bügeleisen, Hemd und Hände sind nur Lasten."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.07)
    f.board("tray", "board", sym([(0, 0), (.034, .046), (.144, .1), (.344, .158), (.62, .19), (1.165, .19), (1.2, .156)]), 0, .014, TE, ZINC, layer(.014, -.19))
    f.board("cover", "board", sym([(-.004, 0), (.03, .05), (.14, .104), (.34, .162), (.62, .194), (1.168, .194), (1.204, .158)]), .014, .0295, MU, COTTON, layer(.0295, -.194))
    f.board("scorch", "board", spin([(-.12, 0), (-.03, .058), (.12, .066), (.12, -.066), (-.03, -.058)], 12, .52, .044), .02, .03, BB, BURNT, layer(.03, -.03))
    f.board("rest", "board", [(1.2, .07), (1.44, .1), (1.47, .07), (1.47, -.07), (1.44, -.1), (1.2, -.07)], .006, .02, TE, ZINC, layer(.02, -.1))
    for side, w in [("l", .132), ("r", -.132)]:
        tube(f, f"inner-tube-{side}", "leg-inner", [(0, .011, .019), (1.135, .011, .018)], w, BB, TUBE, -.007)
    bar(f, "inner-foot", "leg-inner", 1.4947, -.018, [(-.23, .018), (.174, .018)], BB, TUBE)
    bar(f, "inner-cap-l", "leg-inner", 1.4947, -.018, [(.174, .018), (.23, .018)], TE, RUBBER)
    for side, w in [("l", .17), ("r", -.17)]:
        tube(f, f"outer-tube-{side}", "leg-outer", [(-.4, .011, .019), (.74, .011, .018)], w, BB, TUBE, -.007)
    bar(f, "outer-foot", "leg-outer", .02, -.015, [(-.23, .018), (.23, .018)], BB, TUBE)
    drawn = decisions(
        ("Stencil: a mustard surfboard with the scorch as one brown-black soleplate, the teal tray behind and the teal tongue of the rest below, brown-black tubes and foot bars, one teal cap.", "Schablone: ein senfgelbes Surfbrett mit dem Brandfleck als braunschwarzer Bügelsohle, dahinter die petrolfarbene Wanne und darunter die petrolfarbene Zunge der Ablage, braunschwarze Rohre und Fussrohre, eine petrolfarbene Kappe."),
        ("Envelope 0.304 x 0.466 x 1.503 m. Tubes are flat ovals 38 to 36 mm wide and 22 mm deep instead of round 22 mm, thickened sideways only; the inner pair is set 8 mm inwards and the outer pair 5 mm outwards so that the widened tubes do not run into each other; foot bars are 36 mm instead of 22 mm, the rear one set 5 mm up the board and the front one 3 mm towards the board so that they stay on the ground and off the wall; the replaced cap is 56 mm long.", "Hüllmass 0,304 x 0,466 x 1,503 m. Die Rohre sind flache Ovale von 38 bis 36 mm Breite und 22 mm Tiefe statt runder 22 mm, nur seitlich verdickt; das innere Paar sitzt 8 mm weiter innen und das äussere 5 mm weiter aussen, damit die verbreiterten Rohre nicht ineinanderlaufen; die Fussrohre messen 36 mm statt 22 mm, das hintere 5 mm brettaufwärts und das vordere 3 mm zum Brett versetzt, damit sie auf dem Boden und vor der Wand bleiben; die ersetzte Kappe ist 56 mm lang."),
        ("Against 1:100: three inks remain, the rest turns teal like the tray, the scorch is one brown-black shape of 240 x 132 mm without halo; the three teal caps are merged into the brown-black foot bars; the board is cut with six points a side.", "Gegenüber 1:100: drei Farben bleiben, die Ablage wird petrol wie die Wanne, der Brandfleck ist eine braunschwarze Form von 240 x 132 mm ohne Hof; die drei petrolfarbenen Kappen sind in die braunschwarzen Fussrohre verschmolzen; das Brett ist mit sechs Punkten je Seite geschnitten."),
        ("The washed-out lens, rail, bracket bar, the cross tubes at the leg tops.", "Die ausgewaschene Linse, Schiene, Laschenbalken, die Querrohre an den Beinköpfen."))
    modelled = decisions(
        ("The stencil in the round: 11 unlit solids; the four tubes stay single so that the scissor opens.", "Die Schablone als Körper: 11 unbeleuchtete Volumen; die vier Rohre bleiben einzeln, damit sich die Schere öffnet."),
        ("Four plates in the plane of the board, four flat tube lofts, two foot bars of 36 mm and the cap as cylinders.", "Vier Platten in der Brettebene, vier flache Rohr-Lofts, zwei Fussrohre von 36 mm und die Kappe als Zylinder."),
        ("The scorch stands 0.5 mm proud of the cover.", "Der Brandfleck steht 0,5 mm vor dem Bezug."),
        ("Everything the drawing of this scale omits; iron, shirt and hands are loads only.", "Alles, was die Zeichnung dieses Massstabs weglässt; Bügeleisen, Hemd und Hände sind nur Lasten."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    f.board("cover", "board", sym([(-.004, 0), (.08, .08), (.36, .165), (.66, .194), (1.204, .194)]), -.005, .0345, MU, COTTON, layer(.0345, -.194))
    f.board("scorch", "board", spin([(-.13, 0), (0, .07), (.12, .07), (.12, -.07), (0, -.07)], 12, .52, .044), .02, .035, BB, BURNT, layer(.035, -.03))
    f.board("rest", "board", [(1.2, .07), (1.47, .1), (1.47, -.1), (1.2, -.07)], -.002, .02, TE, ZINC, layer(.02, -.1))
    f.board("inner-frame", "leg-inner", [(0, .155), (1.125, .13), (1.125, -.13), (0, -.155)], -.015, 0, BB, TUBE, layer(-.018, -.155))
    f.board("outer-frame", "leg-outer", [(-.4, .18), (.74, .15), (.74, -.15), (-.4, -.18)], -.015, 0, BB, TUBE, layer(-.003, -.18))
    bar(f, "inner-foot", "leg-inner", 1.4879, -.018, [(-.23, .025), (.23, .025)], TE, PP)
    bar(f, "outer-foot", "leg-outer", .02, -.008, [(-.23, .025), (.23, .025)], TE, PP)
    drawn = decisions(
        ("Pictogram: the mustard surfboard with one dark scorch, the teal tongue of the rest, two brown-black frames and two teal foot bars that stand out left and right.", "Piktogramm: das senfgelbe Surfbrett mit einem dunklen Brandfleck, die petrolfarbene Zunge der Ablage, zwei braunschwarze Gestelle und zwei petrolfarbene Fussbalken, die links und rechts vorstehen."),
        ("Envelope 0.306 x 0.46 x 1.503 m, widened for print as the realistic drawing of this scale: the board is 40 mm thick instead of 30 mm, the rest 22 mm instead of 12 mm; each frame is one panel of 15 mm that narrows from 310 to 260 mm and from 360 to 300 mm towards its foot, the two lying side by side in the folded pack; the foot bars are 50 mm instead of 22 mm, set 12 mm up the board and 10 mm towards the board so that they stay on the ground and off the wall.", "Hüllmass 0,306 x 0,46 x 1,503 m, für den Druck verbreitert wie die realistische Zeichnung dieses Massstabs: das Brett ist 40 mm statt 30 mm stark, die Ablage 22 mm statt 12 mm; jedes Gestell ist eine Platte von 15 mm, die zum Fuss hin von 310 auf 260 mm und von 360 auf 300 mm schmaler wird, beide liegen im geklappten Paket nebeneinander; die Fussbalken messen 50 mm statt 22 mm, 12 mm brettaufwärts und 10 mm zum Brett versetzt, damit sie auf dem Boden und vor der Wand bleiben."),
        ("Against 1:200: tray and cover are one mustard board cut with four straight cuts a side, the scorch is enlarged to 250 x 140 mm, the two tubes of each frame are one tapered panel, feet and caps one teal bar per frame.", "Gegenüber 1:200: Wanne und Bezug sind ein senfgelbes Brett mit vier geraden Schnitten je Seite, der Brandfleck ist auf 250 x 140 mm vergrössert, die zwei Rohre jedes Gestells sind eine verjüngte Platte, Füsse und Kappen ein petrolfarbener Balken je Gestell."),
        ("The teal tray as its own part, the replaced cap, the corner cuts of board and rest.", "Die petrolfarbene Wanne als eigenes Teil, die ersetzte Kappe, die Eckschnitte von Brett und Ablage."))
    modelled = decisions(
        ("The pictogram in the round: 7 unlit solids, both frames on their own bones so that the scissor still opens.", "Das Piktogramm als Körper: 7 unbeleuchtete Volumen, beide Gestelle an ihren eigenen Knochen, so dass sich die Schere noch öffnet."),
        ("Three plates in the plane of the board, two frame panels of 15 mm in the planes of their bones, two foot bars of 50 mm.", "Drei Platten in der Brettebene, zwei Gestellplatten von 15 mm in den Ebenen ihrer Knochen, zwei Fussbalken von 50 mm."),
        ("The scorch stands 0.5 mm proud of the board.", "Der Brandfleck steht 0,5 mm vor dem Brett."),
        ("Everything the drawing of this scale omits; iron, shirt and hands are loads only.", "Alles, was die Zeichnung dieses Massstabs weglässt; Bügeleisen, Hemd und Hände sind nur Lasten."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    s50()
    s100()
    s200()
    s500()
