"""🎠️ Retro: used wooden rocking horse on bow rockers with a replaced mane, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-rocking-horse.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, arc
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-23"

SLUG, FOLDER = "used-rocking-horse", "🪑️objects/used-rocking-horse"
RED, BARE, GREY, VINYL, YARN, SISAL, FELT, ZINC = "beech-painted", "beech-bare", "softwood-painted", "vinyl-foam", "wool-yarn", "sisal", "felt-blanket", "zinc-steel"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used rocking horse: a teal board-cut horse with cream dapples and brown-black wedge legs on mustard hooves, burnt-orange boomerang rockers thinning to worn mustard tips, a burnt-orange saddle, the replaced mane as a mustard scallop wider than the head board, cream dowels and tail, on a teal blanket with mustard ends.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Schaukelpferds gezeichnet: ein petrolfarbenes, aus Brettern geschnittenes Pferd mit cremefarbenen Apfelflecken und braunschwarzen Keilbeinen auf senfgelben Hufen, gebranntorange Bumerang-Kufen, die zu abgewetzten senfgelben Spitzen dünner werden, ein gebranntoranger Sattel, die ersetzte Mähne als senfgelber Bogenrand breiter als das Kopfbrett, cremefarbene Rundstäbe und Schweif, auf einer petrolfarbenen Decke mit senfgelben Enden."}
X, Y = (1, 0, 0), (0, 1, 0)


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (10 - near, 10 + ahead, 10 + up)


def on(deg, r):
    """🌙️ Point of the rocker circle (centre 1.30 m above the contact) at an angle from the plumb line and a radius."""
    return (.024 + r * math.sin(math.radians(deg)), 1.32 - r * math.cos(math.radians(deg)))


def bow(stations):
    """🪃️ Outline of a rocker piece: stations (angle, depth) along the rolling arc, the top edge thinned inwards."""
    return [on(d, 1.3) for d, _ in stations] + [on(d, 1.3 - t) for d, t in reversed(stations)]


def chip(f, id, bone, z0, z1, x, y, hx, hy, n, ink, material, lean=0, role="body", **kw):
    """🩹️ A plate lying on a side face between two lateral positions: centre (ahead, height), half length, half height, squareness, lean in degrees."""
    c, s = math.cos(math.radians(lean)), math.sin(math.radians(lean))
    f._loft(id, bone, [f.section(bone, (x, y, z), hx, hy, n, (c, s, 0), (-s, c, 0)) for z in (z0, z1)], ink, material, order(min(z0, z1), x + hx, y + hy), role, kit.VIEWS, True, kw)


def s50():
    f = Fig(SLUG, FOLDER, 50)
    f.slab("blanket", "blanket", [(-.53, 0), (.578, 0), (.578, .02), (-.53, .02)], -.25, .25, TE, FELT, order(-.25, .578, .02))
    f.slab("blanket-end-rear", "blanket", [(-.556, 0), (-.53, 0), (-.53, .02), (-.548, .02), (-.556, .012)], -.25, .25, MU, FELT, order(-.25, -.53, .02))
    f.slab("blanket-end-front", "blanket", [(.578, 0), (.604, 0), (.604, .012), (.596, .02), (.578, .02)], -.25, .25, MU, FELT, order(-.25, .604, .02))
    for side, a, b in [("r", -.152, -.126), ("l", .126, .152)]:
        f.slab(f"rocker-{side}", f"rocker-{side}", bow([(-21.2, .028), (-17, .034), (-11, .042), (-4, .049), (0, .05), (4, .049), (11, .042), (17, .034), (21.2, .028)]), a, b, OR, RED, order(a, .49, .15))
        f.slab(f"rocker-{side}-tip-rear", f"rocker-{side}", bow([(-22.55, .02), (-21.9, .027), (-21.2, .028)]), a, b, MU, BARE, order(a, -.44, .15))
        f.slab(f"rocker-{side}-tip-front", f"rocker-{side}", bow([(21.2, .028), (21.9, .027), (22.55, .02)]), a, b, MU, BARE, order(a, .5226, .16))
    for i, (side, d0, d1) in enumerate([("r", -15.5, -12.5), ("r", -3.5, 3), ("r", 10, 14), ("l", -8, -3), ("l", 5, 11)]):
        a, b = (-.1535, -.1245) if side == "r" else (.1245, .1535)
        f.slab(f"rocker-wear-{i + 1}", f"rocker-{side}", [on(d0, 1.3003), on((d0 + d1) / 2, 1.3003), on(d1, 1.3003), on(d1 - .4, 1.291), on((d0 + d1) / 2, 1.2895), on(d0 + .4, 1.291)], a, b, MU, BARE, order(a, on(d1, 1.3)[0], .08))
    chip(f, "mending-plate", "rocker-r", -.157, -.152, -.175, .0635, .057, .019, 8, TE, ZINC, lean=-8.5)
    for i, x in enumerate([-.212, -.138]):
        f.orb(f"plate-screw-{i + 1}", "rocker-r", (x, .0635 - .1495 * (x + .175), -.157), (.006, .006, .003), MU, ZINC, order(-.16, x + .006, .09))
    for side, z in [("r", -.152), ("l", .152)]:
        for i, (x, y) in enumerate([(.292, .086), (.318, .09), (-.28, .084), (-.306, .088)]):
            f.orb(f"bolt-{side}-{i + 1}", f"rocker-{side}", (x, y, z), (.007, .007, .004), BB, ZINC, order(z - .004, x + .007, y + .007))
    f.slab("crossbar-f", "crossbar-f", [(.4083, .0965), (.4747, .1187), (.4677, .1395), (.4013, .1173)], -.126, .126, BB, RED, order(-.126, .4747, .1395))
    f.slab("crossbar-r", "crossbar-r", [(-.3603, .0965), (-.4267, .1187), (-.4197, .1395), (-.3533, .1173)], -.126, .126, BB, RED, order(-.126, -.3533, .1395))
    for side, a, b in [("r", -.126, -.1), ("l", .1, .126)]:
        f.slab(f"leg-f{side}", f"leg-f{side}", [(.262, .125), (.327, .125), (.225, .44), (.105, .44), (.105, .395)], a, b, BB, GREY, order(a, .327, .44))
        f.slab(f"hoof-f{side}", f"leg-f{side}", [(.283, .066), (.338, .072), (.338, .1), (.327, .125), (.262, .125)], a, b, MU, GREY, order(a, .338, .125))
        f.slab(f"leg-r{side}", f"leg-r{side}", [(-.248, .125), (-.313, .125), (-.211, .44), (-.091, .44), (-.091, .395)], a, b, BB, GREY, order(a, -.091, .44))
        f.slab(f"hoof-r{side}", f"leg-r{side}", [(-.269, .066), (-.324, .072), (-.324, .1), (-.313, .125), (-.248, .125)], a, b, MU, GREY, order(a, -.248, .125))
    chip(f, "leg-scuff-front", "leg-fr", -.13, -.126, .236, .21, .008, .026, 2, CR, GREY, lean=18, role="texture", slender=True)
    chip(f, "leg-scuff-rear", "leg-rr", -.13, -.126, -.236, .21, .008, .026, 2, CR, GREY, lean=-18, role="texture", slender=True)
    f.run("barrel", "barrel", [(-.275, .42, .05, .06, 2.5), (-.24, .42, .08, .094, 3), (-.1, .42, .085, .102, 3), (.1, .42, .085, .102, 3), (.22, .424, .08, .092, 3), (.275, .43, .055, .062, 2.5)], TE, GREY, order(-.102, .275, .505))
    for i, (x, y, z, r) in enumerate([(-.19, .45, -.097, .02), (-.215, .405, -.099, .014), (-.155, .392, -.097, .016), (.16, .384, -.096, .015), (.2, .43, -.094, .012), (-.2, .44, .098, .018), (-.15, .395, .097, .015), (.17, .4, .096, .014)]):
        f.orb(f"dapple-{i + 1}", "barrel", (x, y, z), (r, r * .8, .008), CR, GREY, order(z - .008, x + r, y + r))
    f.slab("saddle", "saddle", [(-.06, .328), (.06, .328), (.098, .49), (.085, .512), (-.085, .512), (-.098, .49)], -.109, .109, OR, VINYL, order(-.109, .098, .512))
    chip(f, "saddle-crack-1", "saddle", -.113, -.109, -.044, .482, .004, .02, 2, BB, VINYL, lean=14, role="texture", slender=True)
    chip(f, "saddle-crack-2", "saddle", -.113, -.109, .018, .48, .004, .024, 2, BB, VINYL, lean=-12, role="texture", slender=True)
    f.slab("head", "head", [(.105, .43), (.15, .6), (.215, .715), (.24, .74), (.25, .777), (.259, .764), (.266, .77), (.274, .748), (.3, .735), (.4, .6), (.447, .555), (.447, .52), (.41, .505), (.345, .56), (.3, .585), (.27, .5), (.265, .43), (.25, .415)], -.017, .017, TE, GREY, order(-.017, .447, .777))
    chip(f, "ear-chip", "head", -.0205, .0205, .2625, .7675, .0045, .004, 2, CR, GREY, lean=40, role="texture")
    f.orb("eye", "head", (.318, .684, 0), (.009, .008, .0205), CR, GREY, order(-.0205, .327, .692), role="detail")
    f.slab("bridle-noseband", "head", [(.373, .633), (.389, .613), (.402, .512), (.386, .525)], -.0205, .0205, OR, GREY, order(-.0205, .402, .633))
    f.slab("bridle-cheek", "head", [(.292, .728), (.304, .735), (.392, .585), (.38, .578)], -.0205, .0205, OR, GREY, order(-.0205, .392, .735))
    f.slab("mane", "mane", [(.13, .5), (.1, .5), (.085, .54), (.11, .57), (.1, .61), (.13, .645), (.135, .69), (.17, .71), (.185, .755), (.225, .75), (.24, .735), (.21, .7), (.16, .6), (.135, .52)], -.03, .03, MU, YARN, order(-.03, .24, .755))
    f.slab("forelock", "mane", [(.262, .748), (.3, .742), (.33, .705), (.325, .688), (.295, .705), (.27, .73)], -.022, .022, MU, YARN, order(-.022, .33, .748))
    for i, (x, y) in enumerate([(.118, .54), (.168, .64)]):
        chip(f, f"mane-staple-{i + 1}", "mane", -.033, -.03, x, y, .006, .003, 14, BB, YARN, lean=62, role="texture", slender=True)
    f.slab("handle", "handle", arc(.328, .635, .012, .012, n=12), -.13, .13, CR, BARE, order(-.13, .34, .647), role="detail")
    f.slab("footrest", "footrest", arc(.245, .235, .013, .013, n=12), -.18, .18, CR, BARE, order(-.18, .258, .248), role="detail")
    f.path("tail", "tail", [(-.262, .455, 0, .014), (-.288, .4, 0, .026), (-.314, .31, 0, .03), (-.335, .215, 0, .012)], CR, SISAL, order(-.03, -.25, .46), role="detail")
    f.path("tail-whipping", "tail", [(-.266, .448, 0, .018), (-.275, .428, 0, .02)], BB, SISAL, order(-.031, -.249, .461))
    drawn = decisions(
        ("A toy in print: a teal board-cut horse with an arched neck and wedge head, cream dapples and a cream eye, brown-black wedge legs on mustard hooves, burnt-orange boomerang rockers thinning to worn mustard tips, a burnt-orange saddle and bridle, the replaced mane as a mustard scallop wider than the head, cream dowels and tail, on a teal blanket with mustard ends.", "Ein Spielzeug im Druck: ein petrolfarbenes Brettpferd mit gebogenem Hals und Keilkopf, cremefarbenen Apfelflecken und cremefarbenem Auge, braunschwarzen Keilbeinen auf senfgelben Hufen, gebranntorangen Bumerang-Kufen, die zu abgewetzten senfgelben Spitzen dünner werden, gebranntorangem Sattel und Zaum, der ersetzten Mähne als senfgelbem Bogenrand breiter als der Kopf, cremefarbenen Rundstäben und Schweif, auf einer petrolfarbenen Decke mit senfgelben Enden."),
        ("Envelope 1.16 x 0.5 x 0.777 m. The rockers thin inwards from 50 mm at the contact to 28 mm before the tips (realistic about 48 mm throughout), the rolling arc of 1.30 m is kept; legs taper from 120 mm at the barrel to 55 mm at the hoof; the saddle narrows from 196 mm at the seat to 120 mm at the girth; the tail swells from 28 to 60 mm and ends at 24 mm.", "Hüllmass 1,16 x 0,5 x 0,777 m. Die Kufen werden nach innen von 50 mm am Aufstandspunkt auf 28 mm vor den Spitzen dünner (realistisch durchgehend etwa 48 mm), der Rollbogen von 1,30 m bleibt; die Beine verjüngen sich von 120 mm am Rumpf auf 55 mm am Huf; der Sattel verengt sich von 196 mm am Sitz auf 120 mm am Gurt; der Schweif schwillt von 28 auf 60 mm an und endet bei 24 mm."),
        ("Worn paint is bare mustard wood: the four rocker tips of 30 mm and five bands of 10 mm on the undersides; the mending plate is a teal bar of 114 x 38 mm with two mustard screws of 12 mm instead of four of 6 mm; the chipped ear is a notch with a cream break of 9 mm; saddle cracks are two dark slits, leg scuffs two cream ovals, eight dapples of 24 to 40 mm on both flanks, two staples of 12 mm on the mane, the bridle two burnt-orange bands round the head board, the blanket binding two mustard ends of 26 mm.", "Abgewetzte Farbe ist blankes senfgelbes Holz: die vier Kufenspitzen von 30 mm und fünf Bänder von 10 mm an den Unterseiten; die Flickplatte ist ein petrolfarbener Balken von 114 x 38 mm mit zwei senfgelben Schrauben von 12 mm statt vier von 6 mm; das abgesplitterte Ohr ist eine Kerbe mit cremefarbenem Bruch von 9 mm; Sattelrisse sind zwei dunkle Schlitze, Beinschrammen zwei cremefarbene Ovale, acht Apfelflecken von 24 bis 40 mm auf beiden Flanken, zwei Klammern von 12 mm an der Mähne, der Zaum zwei gebranntorange Bänder um das Kopfbrett, die Deckeneinfassung zwei senfgelbe Enden von 26 mm."),
        ("The crack under the plate, nostril and mouth, the brow band, saddle seams, single strands of mane and tail, the third staple, the scuff on the muzzle.", "Der Riss unter der Platte, Nüster und Maul, das Stirnband, Sattelnähte, einzelne Strähnen von Mähne und Schweif, die dritte Klammer, die Schramme am Maul."))
    modelled = decisions(
        ("The same cut-out in the round: 62 unlit solids, every part on its bone, so the horse rocks on its bows and the tail swings.", "Derselbe Scherenschnitt als Körper: 62 unbeleuchtete Volumen, jedes Teil an seinem Knochen, so dass das Pferd auf seinen Kufen schaukelt und der Schweif schwingt."),
        ("Boards (rockers, legs, hooves, head, mane, saddle, crossbars, blanket) and dowels are side outlines pushed across the horse; the barrel is a loft through six stations, the tail a round bar through four.", "Bretter (Kufen, Beine, Hufe, Kopf, Mähne, Sattel, Querhölzer, Decke) und Rundstäbe sind quer durch das Pferd geschobene Seitenumrisse; der Rumpf ist ein Loft durch sechs Stationen, der Schweif ein Rundstab durch vier."),
        ("Dapples, screws and bolts are lenses 4 to 8 mm proud; plate, cracks, scuffs and staples are 3 to 5 mm plates on the right side; eye, ear chip and bridle pass through the head board and show on both faces.", "Apfelflecken, Schrauben und Bolzen sind 4 bis 8 mm vorstehende Linsen; Platte, Risse, Schrammen und Klammern sind 3 bis 5 mm starke Platten auf der rechten Seite; Auge, Ohrbruch und Zaum gehen durch das Kopfbrett und zeigen sich auf beiden Flächen."),
        ("Everything the drawing of this scale omits; the child is a load only.", "Alles, was die Zeichnung dieses Massstabs weglässt; das Kind ist nur eine Last."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    f.slab("blanket", "blanket", [(-.516, 0), (.564, 0), (.564, .02), (-.516, .02)], -.25, .25, TE, FELT, order(-.25, .564, .02))
    f.slab("blanket-end-rear", "blanket", [(-.556, 0), (-.516, 0), (-.516, .02), (-.556, .02)], -.25, .25, MU, FELT, order(-.25, -.516, .02))
    f.slab("blanket-end-front", "blanket", [(.564, 0), (.604, 0), (.604, .02), (.564, .02)], -.25, .25, MU, FELT, order(-.25, .604, .02))
    for side, a, b in [("r", -.152, -.126), ("l", .126, .152)]:
        f.slab(f"rocker-{side}", f"rocker-{side}", bow([(-20.3, .032), (-12, .042), (0, .052), (12, .042), (20.3, .032)]), a, b, OR, RED, order(a, .475, .15))
        f.slab(f"rocker-{side}-tip-rear", f"rocker-{side}", bow([(-22.55, .026), (-20.3, .032)]), a, b, MU, BARE, order(a, -.42, .15))
        f.slab(f"rocker-{side}-tip-front", f"rocker-{side}", bow([(20.3, .032), (22.55, .026)]), a, b, MU, BARE, order(a, .5226, .16))
    for side, a, b, d0, d1 in [("r", -.155, -.123, -4, 5), ("l", .123, .155, -9, -1)]:
        f.slab(f"rocker-wear-{side}", f"rocker-{side}", [on(d0, 1.3005), on((d0 + d1) / 2, 1.3005), on(d1, 1.3005), on(d1 - .5, 1.283), on(d0 + .5, 1.283)], a, b, MU, BARE, order(a, on(d1, 1.3)[0], .08))
    chip(f, "mending-plate", "rocker-r", -.16, -.152, -.175, .064, .06, .021, 8, TE, ZINC, lean=-8.5, slender=True)
    f.slab("crossbar-f", "crossbar-f", [(.4083, .0965), (.4747, .1187), (.4677, .1395), (.4013, .1173)], -.126, .126, BB, RED, order(-.126, .4747, .1395))
    f.slab("crossbar-r", "crossbar-r", [(-.3603, .0965), (-.4267, .1187), (-.4197, .1395), (-.3533, .1173)], -.126, .126, BB, RED, order(-.126, -.3533, .1395))
    for side, a, b in [("r", -.126, -.1), ("l", .1, .126)]:
        f.slab(f"leg-f{side}", f"leg-f{side}", [(.258, .13), (.326, .13), (.225, .44), (.105, .44)], a, b, BB, GREY, order(a, .326, .44))
        f.slab(f"hoof-f{side}", f"leg-f{side}", [(.28, .066), (.338, .072), (.326, .13), (.258, .13)], a, b, MU, GREY, order(a, .338, .13))
        f.slab(f"leg-r{side}", f"leg-r{side}", [(-.244, .13), (-.312, .13), (-.211, .44), (-.091, .44)], a, b, BB, GREY, order(a, -.091, .44))
        f.slab(f"hoof-r{side}", f"leg-r{side}", [(-.266, .066), (-.324, .072), (-.312, .13), (-.244, .13)], a, b, MU, GREY, order(a, -.244, .13))
    f.run("barrel", "barrel", [(-.275, .42, .055, .065, 2.5), (-.22, .42, .084, .1, 3), (.2, .422, .084, .1, 3), (.275, .43, .058, .066, 2.5)], TE, GREY, order(-.102, .275, .505))
    for i, (x, y, z, r) in enumerate([(-.19, .44, -.096, .024), (-.14, .395, -.096, .02), (.17, .4, -.095, .02), (-.19, .43, .096, .024), (.16, .41, .095, .02)]):
        f.orb(f"dapple-{i + 1}", "barrel", (x, y, z), (r, r * .8, .01), CR, GREY, order(z - .01, x + r, y + r))
    f.slab("saddle", "saddle", [(-.06, .328), (.06, .328), (.098, .512), (-.098, .512)], -.109, .109, OR, VINYL, order(-.109, .098, .512))
    f.slab("head", "head", [(.105, .43), (.15, .6), (.225, .725), (.25, .777), (.275, .745), (.3, .735), (.4, .6), (.447, .555), (.447, .52), (.41, .505), (.3, .585), (.265, .43)], -.017, .017, TE, GREY, order(-.017, .447, .777))
    f.orb("eye", "head", (.318, .682, 0), (.015, .013, .022), CR, GREY, order(-.022, .333, .695), role="detail")
    f.slab("bridle-noseband", "head", [(.366, .646), (.396, .606), (.412, .506), (.382, .526)], -.022, .022, OR, GREY, order(-.022, .412, .646))
    f.slab("mane", "mane", [(.13, .5), (.095, .5), (.082, .56), (.11, .6), (.115, .68), (.16, .71), (.185, .755), (.24, .74), (.16, .6)], -.03, .03, MU, YARN, order(-.03, .24, .755))
    f.slab("forelock", "mane", [(.262, .748), (.3, .742), (.33, .705), (.325, .688), (.27, .725)], -.024, .024, MU, YARN, order(-.024, .33, .748))
    f.slab("handle", "handle", arc(.328, .635, .013, .013, n=8), -.13, .13, CR, BARE, order(-.13, .341, .648), role="detail")
    f.slab("footrest", "footrest", arc(.245, .235, .014, .014, n=8), -.18, .18, CR, BARE, order(-.18, .259, .249), role="detail")
    f.path("tail", "tail", [(-.262, .455, 0, .016), (-.3, .36, 0, .03), (-.335, .215, 0, .014)], CR, SISAL, order(-.03, -.25, .46), role="detail")
    drawn = decisions(
        ("Poster cut: the teal board horse with wedge head, cream eye and five cream dapples, dark wedge legs on mustard hooves, burnt-orange rockers with mustard tips, burnt-orange saddle and noseband, the mustard scallop mane, cream dowels and tail, the teal blanket with mustard ends.", "Plakatschnitt: das petrolfarbene Brettpferd mit Keilkopf, cremefarbenem Auge und fünf cremefarbenen Apfelflecken, dunkle Keilbeine auf senfgelben Hufen, gebranntorange Kufen mit senfgelben Spitzen, gebranntoranger Sattel und Nasenriemen, die senfgelbe Bogenmähne, cremefarbene Rundstäbe und Schweif, die petrolfarbene Decke mit senfgelben Enden."),
        ("Envelope 1.16 x 0.5 x 0.777 m. Rockers thin from 52 to 32 mm; legs taper from 120 to 60 mm; the eye is 30 mm instead of 17 mm, dapples 40 to 48 mm, dowels 26 and 28 mm, the noseband 36 mm wide, the blanket ends 40 mm, the worn rocker tips 50 mm.", "Hüllmass 1,16 x 0,5 x 0,777 m. Die Kufen werden von 52 auf 32 mm dünner; die Beine verjüngen sich von 120 auf 60 mm; das Auge misst 30 mm statt 17 mm, die Apfelflecken 40 bis 48 mm, die Rundstäbe 26 und 28 mm, der Nasenriemen ist 36 mm breit, die Deckenenden 40 mm, die abgewetzten Kufenspitzen 50 mm."),
        ("Against 1:50: dapples counted down from eight to five and enlarged, wear bands from five of 10 mm to two of 17 mm, the bridle from two bands to the noseband; the ear is a plain point, leg and hoof outlines lose their cut corners, the mane four of its scallop points, rocker, barrel and tail two to four stations; the mending plate stays as a teal bar of 120 x 42 mm without screws.", "Gegenüber 1:50: die Apfelflecken sind von acht auf fünf reduziert und vergrössert, die Abriebbänder von fünf mit 10 mm auf zwei mit 17 mm, der Zaum von zwei Bändern auf den Nasenriemen; das Ohr ist eine einfache Spitze, Bein- und Hufumrisse verlieren ihre gebrochenen Ecken, die Mähne vier ihrer Bogenpunkte, Kufe, Rumpf und Schweif zwei bis vier Stationen; die Flickplatte bleibt als petrolfarbener Balken von 120 x 42 mm ohne Schrauben."),
        ("Bolts, plate screws, the ear chip, saddle cracks, leg scuffs, mane staples, the tail whipping, the cheek strap.", "Bolzen, Plattenschrauben, der Ohrbruch, Sattelrisse, Beinschrammen, Mähnenklammern, die Schweifwicklung, der Backenriemen."))
    modelled = decisions(
        ("The poster cut in the round: 37 unlit solids on the bones of the rocking rig.", "Der Plakatschnitt als Körper: 37 unbeleuchtete Volumen an den Knochen des Schaukelrigs."),
        ("Side outlines pushed across the horse for boards and dowels; the barrel is a loft through four stations, the tail a round bar through three.", "Quer durch das Pferd geschobene Seitenumrisse für Bretter und Rundstäbe; der Rumpf ist ein Loft durch vier Stationen, der Schweif ein Rundstab durch drei."),
        ("Dapples are lenses 10 mm proud of the flanks, the plate stands 8 mm proud of the right rocker, eye and noseband pass through the head board.", "Die Apfelflecken sind 10 mm vorstehende Linsen auf den Flanken, die Platte steht 8 mm vor der rechten Kufe, Auge und Nasenriemen gehen durch das Kopfbrett."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    f.slab("blanket", "blanket", [(-.506, 0), (.554, 0), (.554, .02), (-.506, .02)], -.25, .25, TE, FELT, order(-.25, .554, .02))
    f.slab("blanket-end-rear", "blanket", [(-.556, 0), (-.506, 0), (-.506, .02), (-.556, .02)], -.25, .25, MU, FELT, order(-.25, -.506, .02))
    f.slab("blanket-end-front", "blanket", [(.554, 0), (.604, 0), (.604, .02), (.554, .02)], -.25, .25, MU, FELT, order(-.25, .604, .02))
    for side, a, b in [("r", -.156, -.12), ("l", .12, .156)]:
        f.slab(f"rocker-{side}", f"rocker-{side}", bow([(-22.4, .036), (-11, .046), (0, .054), (11, .046), (22.4, .036)]), a, b, OR, RED, order(a, .5226, .16))
        f.slab(f"leg-f{side}", f"leg-f{side}", [(.275, .07), (.338, .07), (.225, .44), (.1, .44)], -.12 if side == "r" else .084, -.084 if side == "r" else .12, BB, GREY, order(-.12 if side == "r" else .084, .338, .44))
        f.slab(f"leg-r{side}", f"leg-r{side}", [(-.262, .07), (-.325, .07), (-.212, .44), (-.087, .44)], -.12 if side == "r" else .084, -.084 if side == "r" else .12, BB, GREY, order(-.12 if side == "r" else .084, -.087, .44))
    f.slab("crossbar-f", "crossbar-f", [(.405, .09), (.478, .114), (.467, .148), (.394, .124)], -.12, .12, BB, RED, order(-.12, .478, .148))
    f.slab("crossbar-r", "crossbar-r", [(-.357, .09), (-.43, .114), (-.419, .148), (-.346, .124)], -.12, .12, BB, RED, order(-.12, -.346, .148))
    f.run("barrel", "barrel", [(-.275, .42, .06, .07, 3), (-.2, .42, .085, .102, 3), (.2, .42, .085, .102, 3), (.275, .428, .06, .07, 3)], TE, GREY, order(-.102, .275, .505))
    for i, (x, y) in enumerate([(-.185, .43), (.175, .41)]):
        f.orb(f"dapple-{i + 1}", "barrel", (x, y, -.092), (.027, .025, .018), CR, GREY, order(-.11, x + .027, y + .025))
    f.slab("saddle", "saddle", [(-.07, .325), (.07, .325), (.098, .515), (-.098, .515)], -.112, .112, OR, VINYL, order(-.112, .098, .515))
    f.slab("head", "head", [(.1, .43), (.15, .61), (.25, .777), (.3, .735), (.445, .56), (.445, .51), (.3, .585), (.265, .43)], -.018, .018, TE, GREY, order(-.018, .445, .777))
    f.slab("mane", "mane", [(.125, .5), (.085, .5), (.08, .62), (.13, .7), (.185, .762), (.235, .745), (.16, .62)], -.03, .03, MU, YARN, order(-.03, .235, .762))
    f.slab("handle", "handle", [(.31, .635), (.328, .617), (.346, .635), (.328, .653)], -.13, .13, CR, BARE, order(-.13, .346, .653), role="detail")
    f.slab("footrest", "footrest", [(.227, .235), (.245, .217), (.263, .235), (.245, .253)], -.18, .18, CR, BARE, order(-.18, .263, .253), role="detail")
    f.path("tail", "tail", [(-.262, .452, 0, .02), (-.3, .36, 0, .03), (-.332, .222, 0, .018)], CR, SISAL, order(-.03, -.25, .46), role="detail")
    drawn = decisions(
        ("Stencil: the teal horse with wedge head and two cream dapples on four dark wedge legs, burnt-orange rockers and saddle, the mustard mane, cream dowels and tail, the teal blanket with mustard ends.", "Schablone: das petrolfarbene Pferd mit Keilkopf und zwei cremefarbenen Apfelflecken auf vier dunklen Keilbeinen, gebranntorange Kufen und Sattel, die senfgelbe Mähne, cremefarbene Rundstäbe und Schweif, die petrolfarbene Decke mit senfgelben Enden."),
        ("Envelope 1.16 x 0.5 x 0.777 m. Thickened to the 36 mm minimum: rocker and leg boards (from 26 mm), the head board (from 34 mm), the dowels as squares on edge (from 24 mm), the rocker depth at the tips (54 mm at the contact); legs taper from 125 to 63 mm; the dapples are 54 mm, the blanket ends 50 mm.", "Hüllmass 1,16 x 0,5 x 0,777 m. Auf das Mindestmass von 36 mm verstärkt: Kufen- und Beinbretter (von 26 mm), das Kopfbrett (von 34 mm), die Rundstäbe als übereck gestellte Quadrate (von 24 mm), die Kufenhöhe an den Spitzen (54 mm am Aufstandspunkt); die Beine verjüngen sich von 125 auf 63 mm; die Apfelflecken messen 54 mm, die Deckenenden 50 mm."),
        ("Against 1:100: hooves are merged into the legs and the worn tips into the rockers, the forelock into the mane; dapples counted down from five to two on the right flank; head and mane are cut with eight and seven straight edges; the crossbars are 36 mm thick.", "Gegenüber 1:100: die Hufe sind in den Beinen aufgegangen, die abgewetzten Spitzen in den Kufen, die Stirnlocke in der Mähne; die Apfelflecken sind von fünf auf zwei auf der rechten Flanke reduziert; Kopf und Mähne sind mit acht und sieben geraden Kanten geschnitten; die Querhölzer sind 36 mm stark."),
        ("Eye, noseband, mending plate, wear bands, the dapples of the left flank.", "Auge, Nasenriemen, Flickplatte, Abriebbänder, die Apfelflecken der linken Flanke."))
    modelled = decisions(
        ("The stencil in the round: 20 unlit solids, still rocking on its bows.", "Die Schablone als Körper: 20 unbeleuchtete Volumen, weiterhin auf den Kufen schaukelnd."),
        ("Side outlines pushed across the horse; the barrel is a loft through four stations, the tail a round bar through three.", "Quer durch das Pferd geschobene Seitenumrisse; der Rumpf ist ein Loft durch vier Stationen, der Schweif ein Rundstab durch drei."),
        ("The two dapples are lenses sunk into the right flank, 8 mm proud.", "Die zwei Apfelflecken sind in die rechte Flanke eingelassene Linsen, 8 mm vorstehend."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    f.slab("blanket", "blanket", [(-.556, 0), (.604, 0), (.604, .02), (-.556, .02)], -.25, .25, TE, FELT, order(-.25, .604, .02))
    for side, a, b in [("r", -.152, -.072), ("l", .072, .152)]:
        f.slab(f"rocker-{side}", f"rocker-{side}", bow([(-22.4, .08), (-11, .086), (0, .09), (11, .086), (22.4, .08)]), a, b, OR, RED, order(a, .5226, .19))
        f.slab(f"leg-f{side}", f"leg-f{side}", [(.25, .08), (.34, .08), (.23, .44), (.1, .44)], a, b, BB, GREY, order(a - .001, .34, .44))
        f.slab(f"leg-r{side}", f"leg-r{side}", [(-.236, .08), (-.326, .08), (-.216, .44), (-.086, .44)], a, b, BB, GREY, order(a - .001, -.086, .44))
    f.run("barrel", "barrel", [(-.275, .42, .075, .09, 3), (0, .42, .088, .104, 3), (.275, .425, .075, .09, 3)], TE, GREY, order(-.104, .275, .508))
    f.slab("saddle", "saddle", [(-.08, .323), (.08, .323), (.098, .517), (-.098, .517)], -.114, .114, OR, VINYL, order(-.114, .098, .517))
    f.slab("head", "head", [(.095, .43), (.25, .777), (.447, .56), (.447, .5), (.3, .58), (.27, .43)], -.04, .04, TE, GREY, order(-.04, .447, .777))
    f.slab("handle", "handle", [(.268, .635), (.328, .575), (.388, .635), (.328, .695)], -.13, .13, CR, BARE, order(-.13, .388, .695), role="detail", pen=.1)
    f.path("tail", "tail", [(-.262, .45, 0, .04), (-.325, .23, 0, .04)], BB, SISAL, order(-.04, -.25, .46))
    drawn = decisions(
        ("Pictogram: a teal wedge of neck and head on a teal barrel with a burnt-orange saddle, four dark leg wedges on two burnt-orange bows, a cream handle bar and a dark tail, on the teal blanket.", "Piktogramm: ein petrolfarbener Keil aus Hals und Kopf auf einem petrolfarbenen Rumpf mit gebranntorangem Sattel, vier dunkle Beinkeile auf zwei gebranntorangen Bögen, ein cremefarbener Griffstab und ein dunkler Schweif, auf der petrolfarbenen Decke."),
        ("Envelope 1.16 x 0.5 x 0.777 m. Widened as the realistic 1:500 states: rocker and leg boards 80 mm, rockers 80 to 90 mm deep, the head wedge 80 mm thick, the handle a 120 mm square on edge (80 mm in the realistic 1:500), so that cream stays open inside its 0.1 mm key line, the tail an 80 mm bar; legs taper from 130 to 90 mm.", "Hüllmass 1,16 x 0,5 x 0,777 m. Verbreitert wie im realistischen 1:500: Kufen- und Beinbretter 80 mm, Kufen 80 bis 90 mm hoch, der Kopfkeil 80 mm stark, der Griff ein übereck gestelltes Quadrat von 120 mm (80 mm im realistischen 1:500), damit innerhalb seiner Konturlinie von 0,1 mm Creme offen bleibt, der Schweif ein 80-mm-Stab; die Beine verjüngen sich von 130 auf 90 mm."),
        ("Against 1:200: the mane is merged into the neck wedge (its bone is not drawn at this scale), the blanket ends into the blanket, the tail takes the dark of the legs so teal, burnt orange, brown-black and the cream handle remain; the head is cut with six straight edges, the rockers keep five stations so the bow still rolls.", "Gegenüber 1:200: die Mähne ist im Halskeil aufgegangen (ihr Knochen wird in diesem Massstab nicht gezeichnet), die Deckenenden in der Decke, der Schweif übernimmt das Dunkel der Beine, es bleiben Petrol, Gebranntorange, Braunschwarz und der cremefarbene Griff; der Kopf ist mit sechs geraden Kanten geschnitten, die Kufen behalten fünf Stationen, damit der Bogen noch rollt."),
        ("Crossbars, footrest, dapples, the ear.", "Querhölzer, Fussstab, Apfelflecken, das Ohr."))
    modelled = decisions(
        ("The pictogram in the round: 12 unlit solids.", "Das Piktogramm als Körper: 12 unbeleuchtete Volumen."),
        ("Side outlines pushed across the horse; the barrel is a loft through three stations, the tail a straight round bar.", "Quer durch das Pferd geschobene Seitenumrisse; der Rumpf ist ein Loft durch drei Stationen, der Schweif ein gerader Rundstab."),
        ("Leg boards stand in the planes of the rockers as in the realistic 1:500 and overlap them at the hooves.", "Die Beinbretter stehen wie im realistischen 1:500 in den Ebenen der Kufen und überlappen sie an den Hufen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
