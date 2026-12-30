"""📯️ Retro: used double horn lying in its open fixed-bell case, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-french-horn.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, blob
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-23"

SLUG, FOLDER = "used-french-horn", "🪑️objects/used-french-horn"
C, L, H, B = "case", "lid", "horn", "bell"
TOLEX, TORN, FOAM, STEEL, PVC, BRASS, WORN, NICKEL, SILVER, PE, CLOTH = "case-ply-tolex", "tolex-torn", "foam-plush", "nickel-steel", "handle-pvc", "brass-lacquer", "brass-worn", "nickel-silver", "silver-plate", "pe-bottle", "microfibre"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
VALVES = [("thumb", -.078, -.084, .003), ("1", -.036, -.052, .013), ("2", .006, -.028, .031), ("3", .048, -.004, .049)]
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used double horn: a burnt-orange tray with a teal bed and a teal lid lined in mustard, a mustard and orange coil, cream valves and levers and the big mustard bell with an orange mouth.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Doppelhorns gezeichnet: eine gebranntorange Wanne mit petrolfarbenem Bett und petrolfarbenem, senfgelb gefüttertem Deckel, eine Windung in Senf und Orange, cremefarbene Ventile und Hebel und das grosse senfgelbe Schallstück mit oranger Mündung."}


def rank(near, ahead, top):
    """🧭️ Paint order of a part: elevation by its near (lowest lateral) face, front by its forward face, plan by its top."""
    return (3 - near, ahead, top)


def lid(v, w):
    """🧭️ Paint order of a lid part from its nearest point (normal v, lateral w) in the frame of the open lid."""
    return (3 - (.215 + .966 * v - .259 * w), .315, .21 - .259 * v - .966 * w)


def tray(points):
    """📐️ A plan outline in world rest metres (ahead, left) in the frame of the case bone."""
    return [(x + .315, z + .243) for x, z in points]


def ring(y, r, a0, a1, n, tube):
    """⭕️ Stations of a tube on a level circle about the centre of the coil, from a0 to a1 degrees."""
    return [(-.095 + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)), y, -.012 + r * math.sin(math.radians(a0 + (a1 - a0) * i / n)), tube) for i in range(n + 1)]


def crook(x0, x1, y, z, r, tube):
    """🪃️ Stations of a level slide crook: two legs from x0 to x1 beside the lateral z and a bow of radius r towards the bell."""
    return [(x0, y, z - r, tube), (x1, y, z - r, tube), (x1 + .71 * r, y, z - .71 * r, tube), (x1 + r, y, z, tube), (x1 + .71 * r, y, z + .71 * r, tube), (x1, y, z + r, tube), (x0, y, z + r, tube)]


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    f.board("bottom", C, tray([(-.315, -.203), (-.303, -.215), (.303, -.215), (.315, -.203), (.315, .203), (.303, .215), (-.303, .215), (-.315, .203)]), -.15, -.144, OR, TOLEX, rank(-.215, .315, .006))
    for tag, z0, z1 in [("near", -.215, -.209), ("far", .209, .215)]:
        f.slab(f"wall-{tag}", C, [(-.315, .018), (-.303, .006), (.303, .006), (.315, .018), (.315, .21), (-.315, .21)], z0, z1, OR, TOLEX, rank(z0, .315, .21))
    for tag, x in [("mouthpiece-end", -.312), ("bell-end", .312)]:
        f.stack(f"wall-{tag}", C, [(.006, x, .003, .197, 9), (.018, x, .003, .209, 9), (.21, x, .003, .209, 9)], OR, TOLEX, rank(-.209, x + .003, .21))
    f.board("bed-pad", C, tray([(-.309, -.209), (.309, -.209), (.309, .209), (-.309, .209)]), -.144, -.128, TE, FOAM, rank(-.209, .309, .022))
    f.board("bed-block", C, tray([(-.309, -.209), (.07, -.209), (.07, -.16), (-.2, -.16), (-.222, -.138), (-.222, .083), (-.2, .105), (.01, .105), (.01, .209), (-.309, .209)]), -.128, .059, TE, FOAM, rank(-.209, .07, .209))
    f.board("compartment-floor", C, tray([(.07, -.209), (.309, -.209), (.309, -.125), (.07, -.125)]), -.128, -.01, MU, FOAM, rank(-.209, .309, .14))
    f.board("cloth", C, tray([(.245, -.203), (.303, -.203), (.303, -.143), (.291, -.131), (.245, -.131)]), -.01, .002, CR, CLOTH, rank(-.203, .303, .152), role="detail")
    f.turned("oil-bottle", "oil-bottle", [(0, 0), (0, .014), (.004, .016), (.056, .016), (.064, .009), (.066, 0)], CR, PE, rank(-.184, .216, .171), role="detail")
    f.turned("oil-bottle-cap", "oil-bottle", [(.066, 0), (.066, .008), (.08, .007), (.087, .004), (.088, 0)], OR, PE, rank(-.176, .238, .163))
    for i, m in enumerate([-1, 1]):
        f.slab(f"latch-{i + 1}", C, [(m * .2 - .022, .176), (m * .2 + .022, .176), (m * .2 + .017, .222), (m * .2 - .017, .222)], -.223, -.215, MU, STEEL, rank(-.223, m * .2 + .022, .222))
        f.path(f"hinge-{i + 1}", C, [(m * .2 - .03, .21, .218, .006), (m * .2 + .03, .21, .218, .006)], MU, STEEL, rank(.212, m * .2 + .03, .216))
    for i, (mx, mz) in enumerate([(-1, -1), (1, -1), (-1, 1), (1, 1)]):
        f.stack(f"corner-{i + 1}", C, [(0, mx * .301, .017, .017, 8), (.032, mx * .303, .014, .014, 8)], MU, STEEL, rank(mz * .201 - .017, mx * .301 + .017, .032), zc=mz * .201)
    f.path("handle", C, [(-.066, .15, -.215, .007), (-.054, .15, -.243, .011), (.054, .15, -.243, .011), (.066, .15, -.215, .007)], BB, PVC, rank(-.254, .066, .161))
    f.slab("tolex-tear", C, [(.215, .03), (.285, .038), (.27, .058), (.283, .08), (.232, .074)], -.2175, -.215, CR, TORN, rank(-.2175, .285, .08), role="detail")
    f.slab("scuffed-edge", C, [(-.26, 0), (.18, 0), (.18, .01), (.05, .013), (-.1, .009), (-.26, .012)], -.2175, -.215, CR, TORN, rank(-.2175, .18, .013), role="detail")
    f.board("lid-top", L, [(0, -.422), (.008, -.43), (.622, -.43), (.63, -.422), (.63, -.008), (.622, 0), (.008, 0), (0, -.008)], .144, .15, TE, TOLEX, lid(.144, 0))
    for tag, w0, w1 in [("near", -.43, -.424), ("far", -.006, 0)]:
        f.board(f"lid-rim-{tag}", L, [(0, w0), (.63, w0), (.63, w1), (0, w1)], 0, .144, TE, TOLEX, lid(0, w1))
    for tag, u0, u1 in [("mouthpiece-end", 0, .006), ("bell-end", .624, .63)]:
        f.board(f"lid-rim-{tag}", L, [(u0, -.424), (u1, -.424), (u1, -.006), (u0, -.006)], 0, .144, TE, TOLEX, (lid(0, -.006)[0], u1 - .315, lid(0, -.424)[2]))
    f.board("lid-foam", L, [(.006, -.424), (.624, -.424), (.624, -.006), (.006, -.006)], .124, .144, MU, FOAM, lid(.124, -.006))
    for i, (u, w) in enumerate([(-.003, -.433), (.599, -.433), (-.003, -.001), (.599, -.001)]):
        f.board(f"lid-corner-{i + 1}", L, [(u, w), (u + .034, w), (u + .034, w + .034), (u, w + .034)], .118, .153, MU, STEEL, (lid(.118, w + .034)[0], u + .034 - .315, lid(.118, w)[2]))
    f.board("inventory-sticker", L, [(.165, -.325), (.255, -.325), (.255, -.28), (.24, -.265), (.165, -.265)], .15, .1525, CR, TORN, lid(.15, -.265), role="detail")
    f.board("lid-scuff", L, blob([(.41, -.12), (.45, -.165), (.53, -.17), (.565, -.12), (.52, -.07), (.44, -.075)], 4), .15, .152, BB, TORN, lid(.15, -.07), role="detail")
    f.path("leadpipe", H, [(-.291, .226, -.182, .005), (-.263, .226, -.078, .0056), (-.235, .226, .0255, .0065)], MU, BRASS, rank(-.187, -.229, .2325))
    f.path("receiver", H, [(-.2915, .226, -.184, .0075), (-.283, .226, -.153, .0075)], CR, NICKEL, rank(-.1915, -.276, .2335), role="detail")
    f.path("leadpipe-wear", H, [(-.274, .226, -.119, .0068), (-.248, .226, -.023, .0074)], OR, WORN, rank(-.126, -.241, .2334))
    f.path("ring-outer", H, ring(.226, .145, 165, -100, 18, .0065), MU, BRASS, rank(-.1635, .0565, .2325))
    f.path("ring-middle", H, ring(.226, .131, 2, 358, 24, .0065), OR, BRASS, rank(-.1495, .0425, .2325))
    f.path("valve-outlet", H, [(-.13, .226, .066, .006), (-.13, .226, .112, .006)], MU, BRASS, rank(.06, -.124, .232))
    f.path("main-crook", "main-slide", crook(-.075, -.033, .226, -.101, .011, .006), MU, BRASS, rank(-.118, -.016, .232))
    f.path("main-stock-upper", H, [(-.091, .226, -.112, .0074), (-.059, .226, -.112, .0074)], CR, NICKEL, rank(-.1194, -.059, .2334), role="detail")
    f.path("main-stock-lower", H, [(-.111, .226, -.09, .0074), (-.059, .226, -.09, .0074)], CR, NICKEL, rank(-.0974, -.059, .2334), role="detail")
    for tag, z, lz, skew in VALVES:
        f.turned(f"casing-{tag}", f"valve-{tag}", [(-.0335, 0), (-.0335, .006), (-.031, .0165), (-.027, .019), (.027, .019), (.029, .013), (.029, 0)], CR, NICKEL, rank(z - .019, -.111, .255), role="detail")
        f.limb(f"stop-arm-{tag}", f"rotor-{tag}", [(0, .009, .009, .005, 6), (.005, .009, .009, .005, 6)], BB, NICKEL, rank(z - .005, -.13, .26), role="detail")
        f.board(f"lever-{tag}", f"lever-{tag}", [(-.07, -.006), (-.064, -.0085), (-.03, -.0085), (-.012, -.004), (.046, skew), (.046, skew + .007), (-.012, .004), (-.03, .0085), (-.064, .0085), (-.07, .006)], 0, .008, CR, NICKEL, rank(lz - .0085, -.147, .27), role="detail")
    f.path("lever-rod", H, [(-.193, .255, -.1, .004), (-.193, .255, .076, .004)], MU, NICKEL, rank(-.104, -.189, .259), role="detail", slender=True)
    for tag, x1, y, z, ink in [("f1", -.038, .24, -.036, MU), ("b1", -.068, .212, -.036, OR), ("f2", -.073, .24, .006, MU), ("b2", -.089, .212, .006, OR), ("f3", -.008, .24, .048, MU), ("b3", -.051, .212, .048, OR)]:
        f.path(f"crook-{tag}", f"slide-{tag}", crook(-.111, x1, y, z, .009, .006), ink, BRASS, rank(z - .015, x1 + .015, y + .006))
    f.path("bell-tail", B, [(-.163, .178, -.134, .0065), (-.197, .178, -.099, .008), (-.21, .178, -.052, .0097), (-.197, .178, -.005, .0113), (-.163, .178, .03, .013), (-.115, .178, .043, .0145), (.02, .178, .043, .019)], MU, BRASS, rank(-.1405, .02, .197))
    f.path("tail-knuckle", H, [(-.1625, .178, -.134, .0065), (-.1625, .226, -.134, .0065)], MU, BRASS, rank(-.1405, -.156, .226))
    f.turned("bell", B, [(.115, 0), (.115, .019), (.165, .0225), (.21, .028), (.25, .036), (.285, .047), (.315, .063), (.34, .085), (.36, .11), (.375, .135), (.384, .152), (.388, .156), (.388, 0)], MU, BRASS, rank(-.113, .293, .334))
    f.turned("bell-mouth", B, [(.388, 0), (.388, .138), (.39, .138), (.39, 0)], OR, BRASS, rank(-.095, .295, .316), role="detail")
    f.turned("bell-wear", B, [(.328, .0745), (.352, .1), (.352, .103), (.328, .0775)], OR, WORN, rank(-.06, .257, .281))
    f.turned("mouthpiece", "mouthpiece", [(0, 0), (0, .0045), (.024, .005), (.042, .007), (.056, .0115), (.063, .013), (.065, .012), (.065, 0)], CR, SILVER, rank(-.193, .118, .1655), role="detail")
    drawn = decisions(
        ("The open horn case cut from four inks, 12.6 mm long on paper: a burnt-orange tray with a teal foam bed, the teal lid standing open with its mustard lining, in it the coil as a mustard and an orange ring round four cream valve drums with a fan of four cream levers, two decks of slide crooks in mustard over orange, and the big mustard bell with an orange mouth standing half above the rim.", "Der offene Hornkoffer aus vier Farben geschnitten, 12,6 mm lang auf dem Papier: eine gebranntorange Wanne mit petrolfarbenem Schaumbett, der petrolfarbene Deckel steht offen mit seinem senfgelben Futter, darin die Windung als ein senfgelber und ein oranger Ring um vier cremefarbene Ventiltrommeln mit einem Fächer aus vier cremefarbenen Hebeln, zwei Lagen Zugbögen in Senf über Orange und das grosse senfgelbe Schallstück mit oranger Mündung, zur Hälfte über dem Rand."),
        ("Envelope kept at 0.63 x 0.73 x 0.625 m. The leadpipe tapers from 10 to 13 mm and the bell tail from 13 to 38 mm; tray walls and bottom have 12 mm cut corners, the corner fittings are splayed blocks of 34 mm, latches trapezoids, the handle swells from 14 to 22 mm; pen 0.13 mm.", "Hüllmass 0,63 x 0,73 x 0,625 m gehalten. Das Mundrohr verjüngt sich von 10 auf 13 mm, der Schallstückbogen von 13 auf 38 mm; Wannenwände und Boden haben 12 mm gebrochene Ecken, die Eckbeschläge sind ausgestellte Klötze von 34 mm, die Schlösser Trapeze, der Griff schwillt von 14 auf 22 mm an; Stift 0,13 mm."),
        ("The three coil tubes are two level rings 13 mm thick in two inks, without the hairpin; each slide is one crook that runs back to its valve, stockings only on the main slide; casing, bearing and cap are one turned drum, hub and stop arm one dark bar of 18 x 10 mm, levers 8 mm plates; the bell is a filled flare with the bead in its rim and an orange mouth disc. Traces of use: the bare band on the leadpipe and the bare band outside the bell in burnt orange, the torn tolex as a cream wedge and the scuffed bottom edge as a cream strip on the handle side, the cream inventory sticker with a cut corner and a brown-black scuff kidney on the lid top.", "Die drei Rohre der Windung sind zwei waagrechte, 13 mm starke Ringe in zwei Farben, ohne die Haarnadel; jeder Zug ist ein Bogen, der bis zu seinem Ventil zurückläuft, Zughülsen nur am Hauptstimmzug; Gehäuse, Lager und Deckel sind eine gedrehte Trommel, Nabe und Anschlagarm ein dunkler Stab von 18 x 10 mm, die Hebel 8-mm-Platten; das Schallstück ist ein gefüllter Trichter mit dem Wulst im Rand und einer orangen Mündungsscheibe. Gebrauchsspuren: das blanke Band am Mundrohr und das blanke Band aussen am Schallstück in Gebranntorange, das gerissene Tolex als cremefarbener Keil und die abgestossene Bodenkante als cremefarbener Streifen auf der Griffseite, der cremefarbene Inventarkleber mit geschnittener Ecke und eine braunschwarze Schürfniere auf dem Deckel."),
        ("Third coil ring and hairpin, slide stockings and ports, finger hook, braces, rod posts, partitions, edge strips, hinge pins beyond two short bars.", "Dritter Ring und Haarnadel, Zughülsen und Stutzen, Fingerhaken, Stützen, Stangenpfosten, Trennwände, Kantenleisten, Scharniere ausser zwei kurzen Stäben."))
    modelled = decisions(
        ("The same cut-out in the round: 68 unlit solids, one per drawn part, on case, lid, horn, bell, slides, valves, rotors, levers, oil bottle and mouthpiece.", "Derselbe Scherenschnitt als Körper: 68 unbeleuchtete Volumen, eines je gezeichnetem Teil, an Koffer, Deckel, Horn, Schallstück, Zügen, Ventilen, Rotoren, Hebeln, Ölflasche und Mundstück."),
        ("Tubes are round lofts with the tapers of the drawing, valves, bell, bottle and mouthpiece lathe work, tray and lid extruded plates and boxy lofts.", "Rohre sind runde Lofts mit den Verjüngungen der Zeichnung, Ventile, Schallstück, Flasche und Mundstück Drehteile, Wanne und Deckel extrudierte Platten und kantige Lofts."),
        ("The bell is solid with a 2 mm mouth disc; wear bands are sleeves 1 to 3 mm proud of their tube; tear, scuffs and sticker are plates 2 to 2.5 mm proud of the tolex.", "Das Schallstück ist massiv mit einer 2-mm-Mündungsscheibe; die blanken Bänder sind Hülsen, 1 bis 3 mm über ihrem Rohr; Riss, Schürfstellen und Kleber sind Platten, 2 bis 2,5 mm über dem Tolex."),
        ("Third ring, hairpin, stockings, ports, hook, braces and partitions have no solid.", "Dritter Ring, Haarnadel, Hülsen, Stutzen, Haken, Stützen und Trennwände haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    f.board("bottom", C, tray([(-.315, -.185), (-.285, -.215), (.285, -.215), (.315, -.185), (.315, .185), (.285, .215), (-.285, .215), (-.315, .185)]), -.15, -.13, OR, TOLEX, rank(-.215, .315, .02))
    for tag, z0, z1 in [("near", -.215, -.195), ("far", .195, .215)]:
        f.slab(f"wall-{tag}", C, [(-.315, .02), (.315, .02), (.315, .21), (-.315, .21)], z0, z1, OR, TOLEX, rank(z0, .315, .21))
    for tag, x in [("mouthpiece-end", -.305), ("bell-end", .305)]:
        f.stack(f"wall-{tag}", C, [(.02, x, .01, .195, 9), (.21, x, .01, .195, 9)], OR, TOLEX, rank(-.195, x + .01, .21))
    f.board("bed", C, tray([(-.295, -.195), (.07, -.195), (.07, -.16), (-.22, -.16), (-.22, .105), (.01, .105), (.01, .195), (-.295, .195)]), -.13, .059, TE, FOAM, rank(-.195, .07, .209))
    f.board("compartment-floor", C, tray([(.07, -.195), (.295, -.195), (.295, -.125), (.07, -.125)]), -.13, -.01, MU, FOAM, rank(-.195, .295, .14))
    f.turned("oil-bottle", "oil-bottle", [(0, 0), (0, .015), (.058, .015), (.068, .008), (.088, .007), (.088, 0)], CR, PE, rank(-.183, .238, .17), role="detail")
    for i, m in enumerate([-1, 1]):
        f.slab(f"latch-{i + 1}", C, [(m * .2 - .022, .176), (m * .2 + .022, .176), (m * .2 + .022, .222), (m * .2 - .022, .222)], -.225, -.215, MU, STEEL, rank(-.225, m * .2 + .022, .222))
    for i, (mx, mz) in enumerate([(-1, -1), (1, -1), (-1, 1), (1, 1)]):
        f.stack(f"corner-{i + 1}", C, [(0, mx * .3, .018, .018, 8), (.034, mx * .3, .018, .018, 8)], MU, STEEL, rank(mz * .2 - .018, mx * .3 + .018, .034), zc=mz * .2)
    f.path("handle", C, [(-.07, .15, -.215, .01), (-.055, .15, -.243, .011), (.055, .15, -.243, .011), (.07, .15, -.215, .01)], BB, PVC, rank(-.254, .07, .161))
    f.slab("tolex-tear", C, [(.21, .03), (.285, .035), (.275, .085), (.225, .075)], -.219, -.215, CR, TORN, rank(-.219, .285, .085), role="detail")
    f.board("lid-top", L, [(0, -.43), (.63, -.43), (.63, 0), (0, 0)], .13, .15, TE, TOLEX, lid(.13, 0))
    for tag, w0, w1 in [("near", -.43, -.41), ("far", -.02, 0)]:
        f.board(f"lid-rim-{tag}", L, [(0, w0), (.63, w0), (.63, w1), (0, w1)], 0, .13, TE, TOLEX, lid(0, w1))
    for tag, u0, u1 in [("mouthpiece-end", 0, .02), ("bell-end", .61, .63)]:
        f.board(f"lid-rim-{tag}", L, [(u0, -.41), (u1, -.41), (u1, -.02), (u0, -.02)], 0, .13, TE, TOLEX, (lid(0, -.02)[0], u1 - .315, lid(0, -.41)[2]))
    f.board("lid-foam", L, [(.02, -.41), (.61, -.41), (.61, -.02), (.02, -.02)], .11, .13, MU, FOAM, lid(.11, -.02))
    for i, (u, w) in enumerate([(-.003, -.433), (.597, -.433), (-.003, -.003), (.597, -.003)]):
        f.board(f"lid-corner-{i + 1}", L, [(u, w), (u + .036, w), (u + .036, w + .036), (u, w + .036)], .118, .154, MU, STEEL, (lid(.118, w + .036)[0], u + .036 - .315, lid(.118, w)[2]))
    f.board("inventory-sticker", L, [(.16, -.33), (.26, -.33), (.26, -.26), (.16, -.26)], .15, .153, CR, TORN, lid(.15, -.26), role="detail")
    f.path("leadpipe-and-ring", H, [(-.289, .226, -.18, .01), (-.262, .226, -.078, .01)] + ring(.226, .141, 165, -100, 14, .01), MU, BRASS, rank(-.19, .056, .236))
    f.path("ring-inner", H, ring(.226, .119, 3, 357, 20, .01), OR, BRASS, rank(-.141, .034, .236))
    f.path("receiver", H, [(-.292, .226, -.19, .013), (-.283, .226, -.157, .013)], CR, NICKEL, rank(-.203, -.27, .239), role="detail")
    f.path("leadpipe-wear", H, [(-.274, .226, -.12, .0115), (-.25, .226, -.03, .0115)], OR, WORN, rank(-.1315, -.2385, .2375))
    f.path("main-crook", "main-slide", crook(-.08, -.055, .226, -.101, .012, .01), MU, BRASS, rank(-.123, -.033, .236))
    for tag, z, lz, skew in VALVES:
        f.turned(f"casing-{tag}", f"valve-{tag}", [(-.033, 0), (-.033, .016), (-.027, .02), (.027, .02), (.033, .016), (.033, 0)], CR, NICKEL, rank(z - .02, -.11, .259), role="detail")
        f.board(f"lever-{tag}", f"lever-{tag}", [(-.07, -.01), (-.02, -.01), (.046, skew - .002), (.046, skew + .008), (-.02, .01), (-.07, .01)], 0, .01, CR, NICKEL, rank(lz - .01, -.147, .272), role="detail")
    for tag, x1, y, z, ink in [("f1", -.038, .246, -.036, MU), ("b1", -.068, .206, -.036, OR), ("f2", -.073, .246, .006, MU), ("b2", -.089, .206, .006, OR), ("f3", -.008, .246, .048, MU), ("b3", -.051, .206, .048, OR)]:
        f.run(f"crook-{tag}", f"slide-{tag}", [(-.11, y, .008, .017, 4), (x1, y, .008, .017, 4), (x1 + .014, y, .006, .009, 4)], ink, BRASS, rank(z - .017, x1 + .014, y + .008), zc=z)
    f.path("bell-tail", B, [(-.163, .178, -.134, .01), (-.207, .178, -.06, .0115), (-.163, .178, .03, .014), (-.115, .178, .043, .015), (.02, .178, .043, .019)], MU, BRASS, rank(-.144, .02, .197))
    f.turned("bell", B, [(.115, 0), (.115, .019), (.2, .027), (.275, .044), (.33, .076), (.365, .118), (.388, .156), (.388, 0)], MU, BRASS, rank(-.113, .293, .334))
    f.turned("bell-mouth", B, [(.388, 0), (.388, .135), (.391, .135), (.391, 0)], OR, BRASS, rank(-.092, .296, .313), role="detail")
    f.turned("bell-wear", B, [(.322, .069), (.352, .1), (.352, .104), (.322, .073)], OR, WORN, rank(-.061, .257, .282))
    f.turned("mouthpiece", "mouthpiece", [(0, 0), (0, .006), (.04, .007), (.06, .013), (.065, .013), (.065, 0)], CR, SILVER, rank(-.193, .118, .1655), role="detail")
    drawn = decisions(
        ("The horn case as a poster, 6.3 mm long: a chunky burnt-orange tray with a teal bed, the teal lid with mustard lining, a mustard ring with the leadpipe round an orange ring, four cream drums with four cream levers, six slide tongues in mustard over orange and the mustard bell with its orange mouth.", "Der Hornkoffer als Plakat, 6,3 mm lang: eine kräftige gebranntorange Wanne mit petrolfarbenem Bett, der petrolfarbene Deckel mit senfgelbem Futter, ein senfgelber Ring mit dem Mundrohr um einen orangen Ring, vier cremefarbene Trommeln mit vier cremefarbenen Hebeln, sechs Zugzungen in Senf über Orange und das senfgelbe Schallstück mit seiner orangen Mündung."),
        ("Envelope kept. Thickened towards the inside so they print: tray and lid shell from 6 to 20 mm, all tubes from 12 to 20 mm (rings moved to radii of 141 and 119 mm), bell tail from 20 to 38 mm, levers to 20 mm wide and 10 mm thick, corner fittings to 36 mm; pen 0.1 mm.", "Hüllmass gehalten. Nach innen verstärkt, damit sie drucken: Wannen- und Deckelschale von 6 auf 20 mm, alle Rohre von 12 auf 20 mm (Ringe auf Radien von 141 und 119 mm verschoben), Schallstückbogen von 20 auf 38 mm, Hebel auf 20 mm Breite und 10 mm Stärke, Eckbeschläge auf 36 mm; Stift 0,1 mm."),
        ("Merged against 1:50: leadpipe and outer ring into one tube, bed pad into the bed block, bottle and cap, each slide crook into one tongue of 38 x 16 mm, the main slide stockings into its crook. Counted down: case traces 4 to 2 (tear and sticker, enlarged to 75 x 55 and 100 x 70 mm); both bare brass bands stay, 23 and 30 mm wide.", "Gegenüber 1:50 verschmolzen: Mundrohr und äusserer Ring zu einem Rohr, Bettauflage in den Bettblock, Flasche und Verschluss, jeder Zugbogen zu einer Zunge von 38 x 16 mm, die Hülsen des Hauptstimmzugs in seinen Bogen. Heruntergezählt: Kofferspuren 4 auf 2 (Riss und Kleber, vergrössert auf 75 x 55 und 100 x 70 mm); beide blanken Messingbänder bleiben, 23 und 30 mm breit."),
        ("Stop arms, lever rod, valve outlet, tail knuckle, hinges, cloth, scuffed edge, lid scuff and everything 1:50 already omits.", "Anschlagarme, Hebelstange, Ventilausgang, Bogenknie, Scharniere, Tuch, abgestossene Kante, Deckelschürfung und alles, was 1:50 schon weglässt."))
    modelled = decisions(
        ("51 unlit solids, one per drawn part, on the same bones as the drawing.", "51 unbeleuchtete Volumen, eines je gezeichnetem Teil, an denselben Knochen wie die Zeichnung."),
        ("Tubes are round lofts of 20 mm, slide tongues rounded lofts that narrow at the tip, valves, bell, bottle and mouthpiece lathe work, tray and lid plates of 20 mm.", "Rohre sind runde Lofts von 20 mm, die Zugzungen gerundete Lofts, die sich an der Spitze verjüngen, Ventile, Schallstück, Flasche und Mundstück Drehteile, Wanne und Deckel Platten von 20 mm."),
        ("The bell is solid with a 3 mm mouth disc; the wear bands are sleeves 1.5 to 4 mm proud; tear and sticker are plates 3 to 4 mm proud.", "Das Schallstück ist massiv mit einer 3-mm-Mündungsscheibe; die blanken Bänder sind Hülsen, 1,5 bis 4 mm vorstehend; Riss und Kleber sind Platten, 3 bis 4 mm vorstehend."),
        ("Stop arms, rod, outlet, knuckle, hinges, cloth and scuffs have no solid.", "Anschlagarme, Stange, Ausgang, Knie, Scharniere, Tuch und Schürfstellen haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.07)
    f.board("bottom", C, tray([(-.315, -.215), (.315, -.215), (.315, .215), (-.315, .215)]), -.15, -.114, OR, TOLEX, rank(-.215, .315, .036))
    for tag, z0, z1 in [("near", -.215, -.179), ("far", .179, .215)]:
        f.slab(f"wall-{tag}", C, [(-.315, .036), (.315, .036), (.315, .21), (-.315, .21)], z0, z1, OR, TOLEX, rank(z0, .315, .21))
    for tag, x in [("mouthpiece-end", -.297), ("bell-end", .297)]:
        f.stack(f"wall-{tag}", C, [(.036, x, .018, .179, 9), (.21, x, .018, .179, 9)], OR, TOLEX, rank(-.179, x + .018, .21))
    f.board("floor", C, tray([(-.279, -.179), (.279, -.179), (.279, .179), (-.279, .179)]), -.114, -.09, TE, FOAM, rank(-.179, .279, .06))
    f.board("bed", C, tray([(-.279, -.179), (-.2, -.179), (-.2, .105), (.01, .105), (.01, .179), (-.279, .179)]), -.09, .059, TE, FOAM, rank(-.179, .01, .209))
    f.board("compartment-floor", C, tray([(.07, -.179), (.279, -.179), (.279, -.125), (.07, -.125)]), -.09, -.01, MU, FOAM, rank(-.179, .279, .14))
    f.path("handle", C, [(-.075, .15, -.236, .018), (.075, .15, -.236, .018)], BB, PVC, rank(-.254, .075, .168))
    f.slab("tolex-tear", C, [(.2, .03), (.29, .04), (.275, .09), (.22, .085)], -.221, -.215, CR, TORN, rank(-.221, .29, .09), role="detail", pen=.1)
    f.board("lid-top", L, [(0, -.43), (.63, -.43), (.63, 0), (0, 0)], .114, .15, TE, TOLEX, lid(.114, 0))
    for tag, w0, w1 in [("near", -.43, -.394), ("far", -.036, 0)]:
        f.board(f"lid-rim-{tag}", L, [(0, w0), (.63, w0), (.63, w1), (0, w1)], 0, .114, TE, TOLEX, lid(0, w1))
    for tag, u0, u1 in [("mouthpiece-end", 0, .036), ("bell-end", .594, .63)]:
        f.board(f"lid-rim-{tag}", L, [(u0, -.394), (u1, -.394), (u1, -.036), (u0, -.036)], 0, .114, TE, TOLEX, (lid(0, -.036)[0], u1 - .315, lid(0, -.394)[2]))
    f.board("lid-lining", L, [(.036, -.394), (.594, -.394), (.594, -.036), (.036, -.036)], .094, .114, MU, FOAM, lid(.094, -.036))
    f.board("inventory-sticker", L, [(.15, -.34), (.27, -.34), (.27, -.25), (.15, -.25)], .15, .155, CR, TORN, lid(.15, -.25), role="detail", pen=.1)
    f.path("leadpipe-and-coil", H, [(-.285, .226, -.17, .018)] + ring(.226, .133, 165, -110, 9, .018), MU, BRASS, rank(-.188, .056, .244))
    f.stack("valve-block", H, [(.196, -.13, .021, .084, 5), (.256, -.13, .021, .084, 5)], CR, NICKEL, rank(-.099, -.109, .256), role="detail", zc=-.015, pen=.1)
    f.board("lever-plate", H, [(-.168, -.082), (-.1, -.082), (-.052, -.085), (-.052, .068), (-.1, .016), (-.168, .016)], .03, .045, CR, NICKEL, rank(-.097, -.147, .271), role="detail", pen=.1)
    f.board("slide-deck", H, [(-.016, -.054), (.066, -.054), (.08, -.036), (.066, -.012), (.031, -.012), (.031, .03), (.09, .03), (.104, .05), (.09, .07), (-.016, .07)], -.02, .02, OR, BRASS, rank(-.066, .009, .246))
    f.run("main-tongue", "main-slide", [(-.085, .226, .018, .02, 4), (-.045, .226, .018, .02, 4), (-.028, .226, .012, .01, 4)], OR, BRASS, rank(-.121, -.028, .244), zc=-.101)
    f.path("bell-tail", B, [(-.197, .178, -.099, .018), (-.197, .178, -.005, .018), (-.115, .178, .043, .018), (.02, .178, .043, .019)], MU, BRASS, rank(-.117, .02, .197))
    f.turned("bell", B, [(.115, 0), (.115, .019), (.24, .034), (.33, .076), (.376, .137), (.388, .156), (.388, 0)], MU, BRASS, rank(-.113, .293, .334))
    f.turned("bell-mouth", B, [(.388, 0), (.388, .13), (.393, .13), (.393, 0)], OR, BRASS, rank(-.087, .298, .308), role="detail", pen=.1)
    f.turned("bell-wear", B, [(.31, .058), (.36, .108), (.36, .114), (.31, .064)], OR, WORN, rank(-.071, .265, .292))
    f.turned("mouthpiece", "mouthpiece", [(0, 0), (0, .009), (.045, .01), (.065, .018), (.065, 0)], CR, SILVER, rank(-.198, .123, .1705), role="detail", pen=.1)
    drawn = decisions(
        ("The stencil, 3.2 mm long: an orange tray with a teal bed, the teal lid with a mustard lining, one mustard coil ring with its leadpipe, a cream valve block under a cream lever fan, an orange slide deck and the mustard bell with the orange mouth.", "Die Schablone, 3,2 mm lang: eine orange Wanne mit petrolfarbenem Bett, der petrolfarbene Deckel mit senfgelbem Futter, ein senfgelber Windungsring mit seinem Mundrohr, ein cremefarbener Ventilblock unter einem cremefarbenen Hebelfächer, eine orange Zuglage und das senfgelbe Schallstück mit der orangen Mündung."),
        ("Envelope kept. Thickened towards the inside: tray and lid shell 36 mm, coil, leadpipe and bell tail 36 mm, handle a bar of 36 mm, mouthpiece cup 36 mm; pen 0.07 mm.", "Hüllmass gehalten. Nach innen verstärkt: Wannen- und Deckelschale 36 mm, Windung, Mundrohr und Schallstückbogen 36 mm, Griff ein Stab von 36 mm, Mundstückkessel 36 mm; Stift 0,07 mm."),
        ("Merged against 1:100: the two rings into one coil of radius 133 mm, the four drums into one block of 42 x 168 mm, the four levers into one fan plate, the six tongues into one stepped deck of 40 mm, the main slide into one tongue, lid foam into a lining plate. The bare band outside the bell is widened to 50 mm, tear and sticker to 90 x 60 and 120 x 90 mm.", "Gegenüber 1:100 verschmolzen: die zwei Ringe zu einer Windung mit Radius 133 mm, die vier Trommeln zu einem Block von 42 x 168 mm, die vier Hebel zu einer Fächerplatte, die sechs Zungen zu einer gestuften Lage von 40 mm, der Hauptstimmzug zu einer Zunge, der Deckelschaum zu einer Futterplatte. Das blanke Band aussen am Schallstück ist auf 50 mm verbreitert, Riss und Kleber auf 90 x 60 und 120 x 90 mm."),
        ("Latches, corner fittings, oil bottle, receiver, leadpipe wear band, the near strip of the bed and everything 1:100 already omits.", "Schlösser, Eckbeschläge, Ölflasche, Mundrohrhülse, blankes Band am Mundrohr, der vordere Bettstreifen und alles, was 1:100 schon weglässt."))
    modelled = decisions(
        ("27 unlit solids, one per drawn part, on case, lid, horn, main slide, bell and mouthpiece.", "27 unbeleuchtete Volumen, eines je gezeichnetem Teil, an Koffer, Deckel, Horn, Hauptstimmzug, Schallstück und Mundstück."),
        ("The coil is one round loft of 36 mm, valve block and main tongue rounded lofts, lever fan and slide deck extruded plates, bell and mouthpiece lathe work.", "Die Windung ist ein runder Loft von 36 mm, Ventilblock und Hauptzunge gerundete Lofts, Hebelfächer und Zuglage extrudierte Platten, Schallstück und Mundstück Drehteile."),
        ("The bell is solid with a 5 mm mouth disc; the wear band is a sleeve 6 mm proud; tear and sticker are plates 5 to 6 mm proud.", "Das Schallstück ist massiv mit einer 5-mm-Mündungsscheibe; das blanke Band ist eine 6 mm vorstehende Hülse; Riss und Kleber sind Platten, 5 bis 6 mm vorstehend."),
        ("Latches, corners, bottle, receiver and the leadpipe band have no solid.", "Schlösser, Ecken, Flasche, Hülse und das Mundrohrband haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    f.stack("tray", C, [(0, 0, .295, .195, 9), (.03, 0, .315, .215, 9), (.21, 0, .315, .215, 9)], OR, TOLEX, rank(-.215, .315, .21))
    f.board("bed", C, tray([(-.235, -.135), (.235, -.135), (.235, .135), (-.235, .135)]), .06, .066, TE, FOAM, rank(-.135, .235, .216))
    f.stack("handle", C, [(.11, 0, .04, .02, 6), (.19, 0, .04, .02, 6)], OR, PVC, rank(-.255, .04, .19), zc=-.235)
    f.board("lid", L, [(0, -.43), (.63, -.43), (.63, 0), (0, 0)], 0, .15, TE, TOLEX, lid(0, 0))
    f.board("lid-lining", L, [(.08, -.35), (.55, -.35), (.55, -.08), (.08, -.08)], -.005, 0, MU, FOAM, (lid(0, 0)[0] + .01, .235, lid(-.005, -.35)[2]))
    f.path("leadpipe", H, [(-.275, .256, -.165, .04), (-.24, .256, -.03, .04)], MU, BRASS, rank(-.205, -.2, .296))
    f.stack("coil", H, [(.216, -.095, .12, .12, 2), (.24, -.095, .15, .15, 2), (.27, -.095, .13, .13, 2)], MU, BRASS, rank(-.162, .055, .27), zc=-.012)
    f.stack("valve-mass", H, [(.22, -.13, .05, .085, 6), (.3, -.13, .05, .085, 6)], OR, NICKEL, rank(-.1, -.08, .3), zc=-.015)
    f.turned("bell", B, [(-.02, 0), (-.02, .02), (.24, .034), (.33, .076), (.388, .156), (.388, 0)], MU, BRASS, rank(-.113, .293, .334))
    f.turned("bell-mouth", B, [(.388, 0), (.388, .125), (.394, .125), (.394, 0)], OR, BRASS, rank(-.082, .299, .303), role="detail", pen=.1)
    drawn = decisions(
        ("The pictogram, 1.3 mm long: an orange block with a teal field, a teal lid block with a mustard field, on the tray a mustard disc with an orange bar and the mustard bell cone with its orange mouth.", "Das Piktogramm, 1,3 mm lang: ein oranger Block mit einem petrolfarbenen Feld, ein petrolfarbener Deckelblock mit einem senfgelben Feld, auf der Wanne eine senfgelbe Scheibe mit einem orangen Balken und der senfgelbe Schallstückkegel mit seiner orangen Mündung."),
        ("Envelope kept. Widened for print: the coil of three 12 mm tubes becomes a filled disc of 300 mm, the leadpipe a bar of 80 mm, the handle a block of 80 mm, the valve group a bar of 100 x 170 mm; the tray foot is cut in by 20 mm; pen 0.07 mm.", "Hüllmass gehalten. Für den Druck verbreitert: die Windung aus drei 12-mm-Rohren wird eine gefüllte Scheibe von 300 mm, das Mundrohr ein Stab von 80 mm, der Griff ein Klotz von 80 mm, die Ventilgruppe ein Balken von 100 x 170 mm; der Wannenfuss ist um 20 mm eingezogen; Stift 0,07 mm."),
        ("Merged against 1:200: walls, bottom, floor and bed into one filled tray with a teal field, lid shell and lining into one block with a mustard field, coil into a disc, valve block, levers, slide deck and main slide into one orange bar, bell tail into the bell cone. Inks reduced to burnt orange, teal and mustard.", "Gegenüber 1:200 verschmolzen: Wände, Boden und Bett zu einer gefüllten Wanne mit petrolfarbenem Feld, Deckelschale und Futter zu einem Block mit senfgelbem Feld, die Windung zu einer Scheibe, Ventilblock, Hebel, Zuglage und Hauptstimmzug zu einem orangen Balken, der Schallstückbogen in den Schallstückkegel. Farben reduziert auf Gebranntorange, Petrol und Senf."),
        ("The hollow of tray and lid, compartment, mouthpiece, every trace of use, cream and brown-black.", "Der Hohlraum von Wanne und Deckel, Fach, Mundstück, jede Gebrauchsspur, Creme und Braunschwarz."))
    modelled = decisions(
        ("10 unlit solids, one per drawn part: tray, bed, handle, lid, lining, leadpipe, coil, valve mass, bell, bell mouth.", "10 unbeleuchtete Volumen, eines je gezeichnetem Teil: Wanne, Bett, Griff, Deckel, Futter, Mundrohr, Windung, Ventilmasse, Schallstück, Mündung."),
        ("Tray, handle and valve bar are boxy lofts, the coil a lens-shaped round loft, the bell a turned cone, lid and fields extruded plates.", "Wanne, Griff und Ventilbalken sind kantige Lofts, die Windung ein linsenförmiger runder Loft, das Schallstück ein gedrehter Kegel, Deckel und Felder extrudierte Platten."),
        ("Bed and lining are plates 5 to 6 mm proud of their block; the bell stands through the filled tray.", "Bett und Futter sind 5 bis 6 mm vorstehende Platten; das Schallstück steht durch die gefüllte Wanne."),
        ("Hollows, compartment, mouthpiece and traces of use have no solid.", "Hohlräume, Fach, Mundstück und Gebrauchsspuren haben kein Volumen."))
    f.write(drawn, modelled)


SCALES = {50: s50, 100: s100, 200: s200, 500: s500}
if __name__ == "__main__":
    for scale in SCALES.values():
        scale()
