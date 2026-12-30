"""🐘️ Retro: used sousaphone laid on the floor, a mustard ring with an orange inner turn, a teal valve cluster and a hollow bell at its side, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-sousaphone.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, add, cross, decisions, dot, mul, pts, sub, turn, unit
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-sousaphone", "🪑️objects/used-sousaphone"
H, N, B, M = "body", "neck", "bell", "mouthpiece"
BRASS, WORN, PATCH, NICKEL, SILVER = "brass-lacquer", "brass-worn", "brass-patch", "nickel-plate", "silver-plate"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
RING = .36
Z = {}
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used sousaphone: the large turn, the neck and the bell in mustard, the inner turn and the main slide in burnt orange, cream ferrules, collar, valve drums and mouthpiece, teal hairpin slides, and a hollow bell with an orange inside and a dark throat; the dent, the patch and the worn bands are parts of their own.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Sousaphons gezeichnet: grosse Windung, Hals und Schallbecher senfgelb, innere Windung und Hauptzug gebranntorange, Zwingen, Halsring, Ventiltrommeln und Mundstück cremefarben, Haarnadelzüge petrol und ein hohler Schallbecher mit orangem Inneren und dunkler Kehle; Delle, Flicken und blanke Bänder sind eigene Teile."}


def world(f, frame, p):
    """🌍️ A point of a bone frame (along, normal, lateral) in rest metres."""
    r = f.rest[frame]
    return [r["o"][i] + r["u"][i] * p[0] + r["v"][i] * p[1] + r["w"][i] * p[2] for i in range(3)]


def rank(points, bias=(0, 0, 0)):
    """🧭️ Paint order of a part from its rest points (x, y, z, radius): elevation by its near face, front by its forward face, plan by its top."""
    return (3 - min(p[2] - p[3] for p in points) + bias[0], max(p[0] + p[3] for p in points) + bias[1], max(p[1] + p[3] for p in points) + bias[2])


def above(f, id, z, over=(), only=kit.VIEWS):
    """🥞️ The paint order of a part lifted over the parts it wraps or lies on, in the views where it is seen from the side, and remembered for the parts that follow."""
    z = tuple(max([z[i]] + [Z[f.scale, o][i] + .001 for o in over if view in only]) for i, view in enumerate(kit.VIEWS))
    Z[f.scale, id] = z
    return z


def pipe(f, id, bone, frame, stations, ink, material, role="body", ref=None, bias=(0, 0, 0), views=kit.VIEWS, d3=True, over=(), only=kit.VIEWS, far=None, **kw):
    """🪈️ A tube through hand-set stations (along, normal, lateral, radius[, second radius]) of a bone frame, its sections carried along without twist; `far` names the stations that give its place in the front view."""
    centres = [world(f, frame, s[:3]) for s in stations]
    xa, out = None, []
    for i, p in enumerate(centres):
        along = unit(sub(centres[min(i + 1, len(centres) - 1)], centres[max(i - 1, 0)]))
        seed = xa or (sub(world(f, frame, ref), world(f, frame, (0, 0, 0))) if ref else ((0, 1, 0) if abs(along[1]) < .9 else (1, 0, 0)))
        xa = unit(sub(seed, mul(along, dot(seed, along))))
        out.append(f.section(bone, p, stations[i][3], stations[i][-1], 2, xa, cross(along, xa)))
    z = rank([(*p, s[3]) for p, s in zip(centres, stations)], bias)
    if far:
        z = (z[0], rank([(*world(f, frame, s[:3]), s[3]) for s in far], bias)[1], z[2])
    f._loft(id, bone, out, ink, material, above(f, id, z, over, only), role, views, d3, kw)


def ring(stations):
    """🌀️ Stations of the coil in the body frame: (degrees from the small end, height over the large turn, tube radius[, pulled in by the dent])."""
    return [((RING - (s[3] if len(s) > 3 else 0)) * math.cos(math.radians(s[0])), s[1], -(RING - (s[3] if len(s) > 3 else 0)) * math.sin(math.radians(s[0])), s[2]) for s in stations]


def coil(f, id, stations, ink):
    """➰️ A stretch of the coil: one tube that takes its place in the front view from its back bow, and its front bow drawn once more over whatever stands in the ring."""
    ahead = [math.cos(math.radians(s[0])) > -1e-9 for s in stations]
    pipe(f, id, H, H, ring(stations), ink, BRASS, ref=(0, 1, 0), far=ring([s for s in stations if math.cos(math.radians(s[0])) < 1e-9]))
    runs, run = [], []
    for s, near in zip(stations + [None], ahead + [False]):
        if near:
            run.append(s)
        else:
            runs += [run] if len(run) > 1 else []
            run = []
    for n, run in enumerate(runs, 1):
        pipe(f, f"{id}-near" + (f"-{n}" if len(runs) > 1 else ""), H, H, ring(run), ink, BRASS, ref=(0, 1, 0), views=("front",), d3=False)


def lathe(f, id, bone, profile, ink, material, role="body", bias=(0, 0, 0), over=(), **kw):
    """🏺️ A part turned about its own bone, ranked by its rest place."""
    f.turned(id, bone, profile, ink, material, above(f, id, rank([(*world(f, bone, (a, 0, 0)), r) for a, r in profile], bias), over), role=role, **kw)


def horn(f, outer, inner, skin, throat, wear, mouth, dark):
    """🔔️ The hollow bell on its bone: the flare with its own inside wall, an orange skin behind the rim and a dark throat; drawn as the filled flare, from ahead with mouth and throat as discs."""
    lathe(f, "bell", B, [(outer[0][0], 0)] + outer + [(outer[-1][0], 0)], MU, BRASS, d3=False)
    f.turned("bell", B, outer + inner, MU, BRASS, 0, views=())
    edge = outer[-1][0]
    lathe(f, "bell-mouth", B, [(edge + .0005, 0), (edge + .0005, mouth), (edge + .002, mouth), (edge + .002, 0)], OR, BRASS, bias=(0, .05, 0), views=("front",), d3=False)
    f.turned("bell-mouth", B, skin, OR, BRASS, 0, views=())
    if throat:
        lathe(f, "bell-throat", B, [(edge + .003, 0), (edge + .003, dark), (edge + .004, dark), (edge + .004, 0)], BB, WORN, bias=(0, .4, 0), views=("front",), d3=False)
        f.turned("bell-throat", B, throat, BB, WORN, 0, views=())
    if wear:
        lathe(f, "wear-bell-rim", B, wear, OR, WORN, bias=(.002, 0, .002))


def spigot(f, loop, r0, r1):
    """🕳️ The hollow stem of the bell elbow that slides into the collar: a tube with a bore in the round, its outer skin in the drawing."""
    pipe(f, "bell-spigot", B, B, [(-.19, loop[0][0], 0, r0), (-.19, loop[1][0], 0, r1)], MU, BRASS, d3=False)
    f.solid("bell-spigot", "revolve", B, MU, BRASS, "body", {"profile": pts(loop + [loop[0]]), "axis": [0, 1, 0], "origin": [-.19, 0, 0]})


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    coil(f, "branch-small", [(0, .129, .013), (15, .129, .015), (30, .13, .017), (45, .132, .019), (60, .133, .0205), (75, .132, .022), (90, .130, .024), (105, .128, .0255), (120, .125, .027), (135, .122, .029), (150, .119, .0305), (165, .116, .032), (180, .112, .034)], OR)
    coil(f, "branch-middle", [(180, .112, .034), (195, .109, .0357), (210, .106, .0373), (225, .103, .039), (240, .099, .0407), (255, .095, .0423), (270, .0915, .044), (285, .088, .0457), (300, .084, .0473), (315, .080, .049), (330, .076, .0507), (345, .071, .0523), (360, .066, .054)], OR)
    coil(f, "branch-large", [(360, .066, .054), (375, .061, .0557), (390, .056, .0573), (396, .054, .056, .003), (402, .052, .050, .012), (408, .051, .057, .003), (420, .046, .0607), (435, .041, .0623), (450, .035, .064), (465, .030, .0657), (480, .024, .0673), (495, .018, .069), (510, .012, .0707), (525, .006, .0723), (540, 0, .074)], MU)
    f.orb("dent", H, world(f, H, (.297, .052, -.268)), (.007, .024, .034), OR, WORN, above(f, "dent", (3.44, .34, .13), ("branch-large", "branch-large-near"), ("front",)), rotation=turn("y", 42))
    pipe(f, "ferrule-small", H, H, [(-.36, .112, -.015, .035), (-.36, .112, -.008, .038), (-.36, .112, .008, .038), (-.36, .112, .015, .035)], CR, NICKEL, role="detail", views=("front", "plan"), over=("branch-small", "branch-middle"))
    pipe(f, "ferrule-middle", H, H, [(.36, .066, .015, .055), (.36, .066, .008, .058), (.36, .066, -.008, .058), (.36, .066, -.015, .055)], CR, NICKEL, role="detail", views=("front", "plan"), over=("branch-middle", "branch-middle-near", "branch-large", "branch-large-near"))
    pipe(f, "neck", H, H, [(-.36, 0, 0, .074), (-.36, 0, .03, .0742), (-.36, .003, .07, .0747), (-.359, .012, .106, .075), (-.358, .026, .146, .0755), (-.356, .047, .183, .076), (-.354, .07, .215, .0765), (-.339, .272, .474, .08)], MU, BRASS)
    pipe(f, "ferrule-neck", H, H, [(-.36, 0, -.022, .075), (-.36, 0, -.012, .078), (-.36, 0, .004, .078), (-.36, 0, .012, .075)], CR, NICKEL, role="detail", views=("front", "plan"), over=("branch-large", "neck"))
    pipe(f, "patch", H, H, ring([(472, .027, .0694), (481, .0236, .0704), (490, .020, .0714)]), CR, PATCH, role="detail", ref=(0, 1, 0), views=("elevation", "plan"), over=("branch-large",))
    pipe(f, "wear-shoulder", H, H, ring([(252, .096, .044), (261, .0938, .045), (270, .0915, .046), (279, .0895, .047), (288, .0872, .048)]), MU, WORN, ref=(0, 1, 0), over=("branch-middle",))
    pipe(f, "wear-hand", H, H, ring([(366, .0645, .0567), (376, .0612, .0578), (386, .0575, .0589)]), OR, WORN, ref=(0, 1, 0), over=("branch-large", "branch-large-near"), only=("front", "plan"))
    spigot(f, [(-.35, .0788), (-.19, .083), (-.19, .071), (-.35, .067)], .0788, .083)
    lathe(f, "collar", N, [(-.006, .068), (-.006, .082), (0, .088), (.01, .089), (.018, .086), (.028, .089), (.038, .088), (.044, .082), (.044, .068)], CR, NICKEL, role="detail", views=("front", "plan"), over=("neck", "bell-spigot"))
    for n, side in [(1, 1), (2, -1)]:
        pipe(f, f"collar-screw-{n}", N, N, [(.018, 0, side * .08, .005), (.018, 0, side * .095, .005), (.018, 0, side * .097, .01), (.018, 0, side * .103, .01)], BB, NICKEL)
    pipe(f, "bell-elbow", B, B, [(-.19, -.19, 0, .083), (-.1835, -.1408, 0, .086), (-.1645, -.095, 0, .089), (-.1344, -.0556, 0, .0925), (-.095, -.0255, 0, .096), (-.0492, -.0065, 0, .1005), (0, 0, 0, .105)], MU, BRASS, ref=(0, 0, 1))
    horn(f, [(-.004, .105), (.05, .111), (.11, .126), (.165, .149), (.215, .181), (.255, .219), (.29, .26), (.318, .297), (.338, .322), (.347, .333), (.354, .333)],
         [(.354, .322), (.336, .309), (.314, .282), (.286, .246), (.25, .206), (.21, .169), (.16, .138), (.105, .116), (.05, .102), (-.004, .096)],
         [(.354, .321), (.336, .308), (.314, .281), (.286, .245), (.25, .205), (.21, .168), (.16, .137), (.105, .115), (.105, .111), (.16, .133), (.21, .164), (.25, .201), (.286, .241), (.314, .277), (.336, .304), (.354, .317)],
         [(.105, .1105), (.05, .101), (0, .095), (-.002, 0), (.004, 0), (.006, .09), (.05, .097), (.105, .1065)],
         [(.292, .2645), (.318, .2995), (.338, .3245), (.346, .3345), (.346, .326), (.338, .318), (.318, .293), (.292, .258)], .321, .111)
    for n, drop in [(1, .07), (2, .04), (3, .085)]:
        v = f"valve-{n}"
        lathe(f, f"casing-{n}", v, [(-.076, 0), (-.076, .009), (-.07, .016), (-.062, .0185), (.05, .02), (.056, .0205), (.056, 0)], CR, NICKEL, role="detail")
        lathe(f, f"cap-{n}", v, [(.056, 0), (.056, .0225), (.064, .0225), (.068, .017), (.068, 0)], MU, NICKEL, bias=(.003, .003, .003))
        lathe(f, f"stem-{n}", f"piston-{n}", [(-.004, 0), (-.004, .0055), (.027, .005), (.027, 0)], BB, NICKEL)
        lathe(f, f"button-{n}", f"piston-{n}", [(.025, 0), (.025, .013), (.031, .014), (.0345, .009), (.0345, 0)], CR, NICKEL, role="detail", bias=(.003, .003, .003))
        pipe(f, f"slide-{n}", H, v, [(.03, .008, -.0125, .0075), (.03, .026, -.0125, .0075), (.02, .036, -.0125, .0075), (-drop, .036, -.0125, .0075), (-drop - .009, .036, -.009, .0075), (-drop - .0125, .036, 0, .0075), (-drop - .009, .036, .009, .0075), (-drop, .036, .0125, .0075), (-.03, .036, .0125, .0075), (-.02, .026, .0125, .0075), (-.02, .008, .0125, .0075)], TE, NICKEL)
    pipe(f, "knuckles", H, "valve-2", [(-.02, 0, -.046, .009), (-.02, 0, .046, .009)], TE, NICKEL)
    pipe(f, "leadpipe", H, H, [(.165, .254, .228, .0075), (.2, .244, .216, .0077), (.228, .235, .207, .008), (.241, .221, .198, .0082), (.244, .204, .19, .0084), (.237, .186, .183, .0086), (.222, .172, .18, .0088), (.19, .154, .177, .009), (.163, .14, .174, .0092), (.147, .122, .164, .0094), (.139, .102, .146, .0096), (.146, .07, .108, .0098), (.153, .043, .074, .01), (.156, .037, .054, .0102), (.155, .047, .035, .0104), (.152, .071, .015, .0105)], MU, BRASS)
    pipe(f, "tuning-bit-1", H, H, [(.183, .249, .222, .0115), (.202, .244, .216, .0115)], CR, NICKEL, role="detail")
    pipe(f, "tuning-bit-2", H, H, [(.206, .242, .215, .0115), (.225, .237, .209, .0115)], CR, NICKEL, role="detail")
    pipe(f, "main-slide", H, H, [(.202, .142, -.062, .0095), (.209, .156, -.071, .0097), (.217, .168, -.079, .0098), (.227, .175, -.084, .01), (.239, .178, -.085, .0101), (.252, .177, -.082, .0102), (.28, .167, -.071, .0105), (.301, .159, -.063, .0107), (.31, .156, -.053, .0108), (.313, .155, -.04, .011), (.313, .155, .111, .0124), (.318, .153, .121, .0125), (.326, .15, .128, .0126), (.336, .146, .13, .0127), (.348, .142, .127, .0128), (.357, .138, .117, .0129), (.36, .134, .105, .013), (.36, .129, 0, .013)], OR, BRASS)
    pipe(f, "brace-upper", H, H, [(.184, .127, .014, .006), (.311, .084, .027, .005)], BB, NICKEL, views=("elevation", "plan"))
    pipe(f, "brace-lower", H, H, [(.2, .071, -.055, .006), (.297, .065, -.08, .005)], BB, NICKEL, views=("elevation", "plan"))
    lathe(f, "mouthpiece", M, [(0, 0), (0, .007), (.03, .008), (.05, .012), (.066, .021), (.078, .0235), (.085, .022), (.085, 0)], CR, SILVER, role="detail")
    drawn = decisions(
        ("The sousaphone laid on the floor as a cut-out of 31 mm on paper: a mustard ring that swells over its last half turn, the orange inner turn lying on it, the fat mustard neck rising at the side into a bell whose orange mouth with a dark throat looks ahead; in the ring three cream valve drums with mustard caps, dark stems and cream buttons, three teal hairpins and the thin mustard leadpipe curling up to a cream mouthpiece.", "Das auf dem Boden liegende Sousaphon als Scherenschnitt von 31 mm auf dem Papier: ein senfgelber Ring, der über seine letzte halbe Windung anschwillt, darauf die orange innere Windung, seitlich der dicke senfgelbe Hals, der in einen Schallbecher mündet, dessen orange Mündung mit dunkler Kehle nach vorn blickt; im Ring drei cremefarbene Ventiltrommeln mit senfgelben Deckeln, dunklen Stangen und cremefarbenen Knöpfen, drei petrolfarbene Haarnadeln und das dünne senfgelbe Mundrohr, das sich zum cremefarbenen Mundstück hochringelt."),
        ("Envelope kept at 0.854 x 1.56 x 0.684 m. The coil is a circle of 0.36 m radius whose tube grows from 26 to 148 mm over one and a half turns; neck 148 to 160 mm, elbow 166 to 210 mm, bell 666 mm across with a wall of 9 to 11 mm; leadpipe 15 to 21 mm, slides 15 mm, stems 10 mm; pen 0.13 mm.", "Hüllmass 0,854 x 1,56 x 0,684 m gehalten. Die Windung ist ein Kreis von 0,36 m Radius, dessen Rohr über anderthalb Umgänge von 26 auf 148 mm wächst; Hals 148 bis 160 mm, Bogen 166 bis 210 mm, Schallbecher 666 mm weit mit 9 bis 11 mm Wand; Mundrohr 15 bis 21 mm, Züge 15 mm, Stangen 10 mm; Stift 0,13 mm."),
        ("Each valve slide is one narrow hairpin hanging in front of its drum, the two knuckles are one teal tube through the three drums, the bead is rolled into the rim of the bell. Traces of use: the dent pulls the lower front bow in by 12 mm and carries an orange kidney, the soldered patch is a cream sleeve on the lower back bow, bare brass is a mustard band on the orange top bow, an orange band under the left hand and an orange band round the bell rim, the tarnish is the dark throat.", "Jeder Ventilzug ist eine schmale Haarnadel vor seiner Trommel, die zwei Stutzen sind ein petrolfarbenes Rohr durch die drei Trommeln, der Wulst ist in den Becherrand gerollt. Gebrauchsspuren: die Delle zieht den unteren vorderen Bogen um 12 mm ein und trägt eine orange Niere, der gelötete Flicken ist eine cremefarbene Hülse am unteren hinteren Bogen, blankes Messing ist ein senfgelbes Band am orangen oberen Bogen, ein oranges Band unter der linken Hand und ein oranges Band um den Becherrand, der Anlauf ist die dunkle Kehle."),
        ("Piston springs and ports, water key, lyre holder, guard plates, the doubled wraps of the valve slides and the bore of the mouthpiece.", "Pumpenfedern und Durchgänge, Wasserklappe, Marschgabelhalter, Schutzbleche, die doppelten Wicklungen der Ventilzüge und die Bohrung des Mundstücks."))
    modelled = decisions(
        ("The same cut-out in the round: 43 unlit solids on body, neck, bell, three valves, three pistons and mouthpiece.", "Derselbe Scherenschnitt als Körper: 43 unbeleuchtete Volumen an Korpus, Hals, Schallbecher, drei Ventilen, drei Pumpen und Mundstück."),
        ("Tubes are round lofts through the stations of the drawing, 15 degrees apart on the coil; bell, collar, drums, stems, buttons and mouthpiece are lathe work, the dent kidney an ellipsoid.", "Rohre sind runde Lofts durch die Stationen der Zeichnung, auf der Windung 15 Grad auseinander; Schallbecher, Halsring, Trommeln, Stangen, Knöpfe und Mundstück sind Drehteile, die Dellenniere ein Ellipsoid."),
        ("The bell is a hollow shell with an orange skin behind the rim and a dark throat that ends on a floor at the root of the flare; the stem of the elbow is a tube with a 142 mm bore, the collar a ring 50 mm deep over the end of the neck, so both ends are open when the bell is drawn off; worn bands and patch are sleeves 2 to 3 mm proud.", "Der Schallbecher ist eine hohle Schale mit oranger Haut hinter dem Rand und dunkler Kehle, die am Fuss des Trichters auf einem Boden endet; der Schaft des Bogens ist ein Rohr mit 142 mm Bohrung, der Halsring ein 50 mm tiefer Ring über dem Halsende, so dass beide Enden offen sind, wenn der Becher abgezogen ist; blanke Bänder und Flicken sind 2 bis 3 mm vorstehende Hülsen."),
        ("The coil, the bend of the elbow and all small tubes are closed bars; springs, water key and guard plates have no solid.", "Die Windung, die Biegung des Bogens und alle kleinen Rohre sind geschlossene Stäbe; Federn, Wasserklappe und Schutzbleche haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    coil(f, "branch-small", [(0, .129, .014), (22.5, .13, .0165), (45, .132, .019), (67.5, .132, .0215), (90, .13, .024), (112.5, .127, .0265), (135, .123, .029), (157.5, .118, .0315), (180, .112, .034)], OR)
    coil(f, "branch-middle", [(180, .112, .034), (202.5, .1075, .0365), (225, .103, .039), (247.5, .097, .0415), (270, .0915, .044), (292.5, .086, .0465), (315, .08, .049), (337.5, .073, .0515), (360, .066, .054)], OR)
    coil(f, "branch-large", [(360, .066, .054), (382.5, .058, .0565), (394, .054, .057, .003), (405, .05, .049, .015), (416, .047, .059, .003), (427.5, .042, .0615), (450, .035, .064), (472.5, .0265, .0665), (495, .018, .069), (517.5, .009, .0715), (540, 0, .074)], MU)
    f.orb("dent", H, world(f, H, (.277, .05, -.277)), (.008, .028, .042), OR, WORN, above(f, "dent", (3.44, .34, .13), ("branch-large", "branch-large-near"), ("front",)), rotation=turn("y", 45))
    pipe(f, "ferrule-middle", H, H, [(.36, .066, .017, .055), (.36, .066, .008, .059), (.36, .066, -.008, .059), (.36, .066, -.017, .055)], CR, NICKEL, role="detail", views=("front", "plan"), over=("branch-middle", "branch-middle-near", "branch-large", "branch-large-near"))
    pipe(f, "neck", H, H, [(-.36, 0, 0, .074), (-.36, .002, .06, .0745), (-.359, .014, .112, .0752), (-.357, .04, .172, .076), (-.354, .07, .215, .0765), (-.339, .272, .474, .08)], MU, BRASS)
    pipe(f, "ferrule-neck", H, H, [(-.36, 0, -.024, .075), (-.36, 0, -.012, .079), (-.36, 0, .004, .079), (-.36, 0, .014, .075)], CR, NICKEL, role="detail", views=("front", "plan"), over=("branch-large", "neck"))
    pipe(f, "patch", H, H, ring([(468, .028, .07), (481, .0236, .0712), (494, .0185, .0725)]), CR, PATCH, role="detail", ref=(0, 1, 0), views=("elevation", "plan"), over=("branch-large",))
    pipe(f, "wear-shoulder", H, H, ring([(250, .0965, .0445), (270, .0915, .0465), (290, .0868, .0485)]), MU, WORN, ref=(0, 1, 0), over=("branch-middle",))
    pipe(f, "wear-hand", H, H, ring([(364, .065, .057), (376, .0612, .0583), (388, .057, .0596)]), OR, WORN, ref=(0, 1, 0), over=("branch-large", "branch-large-near"), only=("front", "plan"))
    spigot(f, [(-.35, .0788), (-.19, .083), (-.19, .069), (-.35, .065)], .0788, .083)
    lathe(f, "collar", N, [(-.008, .066), (-.008, .084), (.004, .09), (.034, .09), (.046, .084), (.046, .066)], CR, NICKEL, role="detail", views=("front", "plan"), over=("neck", "bell-spigot"))
    pipe(f, "bell-elbow", B, B, [(-.19, -.19, 0, .083), (-.1755, -.1173, 0, .0875), (-.1344, -.0556, 0, .0925), (-.0727, -.0145, 0, .0985), (0, 0, 0, .105)], MU, BRASS, ref=(0, 0, 1))
    horn(f, [(-.004, .105), (.07, .115), (.14, .137), (.2, .17), (.25, .213), (.292, .262), (.325, .307), (.345, .332), (.354, .332)],
         [(.354, .318), (.33, .296), (.298, .252), (.258, .204), (.21, .163), (.15, .13), (.075, .104), (-.004, .093)],
         [(.354, .317), (.33, .295), (.298, .251), (.258, .203), (.21, .162), (.15, .129), (.105, .1125), (.105, .1065), (.15, .123), (.21, .156), (.258, .197), (.298, .245), (.33, .289), (.354, .311)],
         [(.105, .106), (.05, .0955), (0, .092), (-.002, 0), (.006, 0), (.008, .086), (.05, .0895), (.105, .1)],
         [(.285, .255), (.325, .309), (.347, .334), (.347, .322), (.325, .298), (.285, .246)], .317, .106)
    for n, drop in [(1, .07), (2, .04), (3, .085)]:
        v = f"valve-{n}"
        lathe(f, f"casing-{n}", v, [(-.076, 0), (-.076, .012), (-.066, .02), (.06, .022), (.068, .018), (.068, 0)], CR, NICKEL, role="detail")
        lathe(f, f"piston-{n}", f"piston-{n}", [(-.004, 0), (-.004, .01), (.02, .01), (.022, .016), (.0345, .014), (.0345, 0)], BB, NICKEL, bias=(.003, .003, .003))
        pipe(f, f"slide-{n}", H, v, [(.03, .008, 0, .018, .01), (.03, .03, 0, .018, .01), (.02, .037, 0, .018, .01), (-drop, .037, 0, .019, .01), (-drop - .014, .037, 0, .015, .01)], TE, NICKEL, ref=(0, 0, 1))
    pipe(f, "leadpipe", H, H, [(.165, .254, .228, .01), (.228, .235, .207, .01), (.243, .212, .194, .01), (.232, .18, .182, .01), (.19, .154, .177, .0105), (.155, .132, .17, .0105), (.139, .102, .146, .011), (.15, .055, .09, .011), (.156, .038, .054, .0115), (.152, .071, .015, .0115)], MU, BRASS)
    pipe(f, "main-slide", H, H, [(.202, .142, -.062, .0105), (.217, .168, -.079, .0105), (.239, .178, -.085, .011), (.27, .171, -.075, .011), (.306, .157, -.058, .0115), (.313, .155, -.04, .0115), (.313, .155, .108, .0125), (.322, .151, .126, .013), (.34, .145, .13, .013), (.357, .139, .117, .0135), (.36, .134, .09, .014), (.36, .129, 0, .014)], OR, BRASS)
    lathe(f, "mouthpiece", M, [(0, 0), (0, .011), (.045, .012), (.066, .022), (.085, .0235), (.085, 0)], CR, SILVER, role="detail")
    drawn = decisions(
        ("The lying sousaphone at 16 mm on paper: the mustard ring with the orange inner turn, neck and bell at its side with the orange mouth and the dark throat seen from ahead, three cream drums with dark studs, three teal tongues and the leadpipe to the cream mouthpiece.", "Das liegende Sousaphon mit 16 mm auf dem Papier: der senfgelbe Ring mit der orangen inneren Windung, Hals und Schallbecher daneben, von vorn mit oranger Mündung und dunkler Kehle, drei cremefarbene Trommeln mit dunklen Bolzen, drei petrolfarbene Zungen und das Mundrohr zum cremefarbenen Mundstück."),
        ("Envelope kept. Coil stations 22.5 degrees apart, tube 28 to 148 mm; leadpipe and main slide thickened to 20 to 28 mm, studs 20 mm with a head of 32 mm, slide tongues 38 mm wide and 20 mm thick, collar a band of 54 mm; bell wall 14 mm; pen 0.1 mm.", "Hüllmass gehalten. Stationen der Windung 22,5 Grad auseinander, Rohr 28 bis 148 mm; Mundrohr und Hauptzug auf 20 bis 28 mm verstärkt, Bolzen 20 mm mit einem Kopf von 32 mm, Zugzungen 38 mm breit und 20 mm stark, Halsring ein Band von 54 mm; Becherwand 14 mm; Stift 0,1 mm."),
        ("Merged: cap into the drum, stem and button into one stud, the two legs of a slide into one flat tongue, tuning bits into the leadpipe, the small ferrule into the tubes, thumb screws into the collar. Traces kept, enlarged to 30 mm and more: the dent pulls the bow in by 15 mm under a kidney of 84 mm, the cream patch sleeve is 160 mm long, the three worn bands are one mustard and two orange.", "Verschmolzen: Deckel in die Trommel, Stange und Knopf zu einem Bolzen, die zwei Schenkel eines Zugs zu einer flachen Zunge, Stimmbögen ins Mundrohr, die kleine Zwinge in die Rohre, Flügelschrauben in den Halsring. Spuren bleiben, auf 30 mm und mehr vergrössert: die Delle zieht den Bogen um 15 mm ein unter einer Niere von 84 mm, die cremefarbene Flickenhülse ist 160 mm lang, die drei blanken Bänder sind ein senfgelbes und zwei orange."),
        ("Knuckles, braces, thumb screws, tuning bits and the rim bead as parts of their own.", "Stutzen, Stützen, Flügelschrauben, Stimmbögen und der Randwulst als eigene Teile."))
    modelled = decisions(
        ("29 unlit solids on body, neck, bell, valves, pistons and mouthpiece, the same parts as the drawing.", "29 unbeleuchtete Volumen an Korpus, Hals, Schallbecher, Ventilen, Pumpen und Mundstück, dieselben Teile wie in der Zeichnung."),
        ("Round lofts for the tubes, flat lofts of 38 x 20 mm for the slide tongues, lathe work for bell, collar, drums, studs and mouthpiece.", "Runde Lofts für die Rohre, flache Lofts von 38 x 20 mm für die Zugzungen, Drehteile für Schallbecher, Halsring, Trommeln, Bolzen und Mundstück."),
        ("The bell stays a hollow shell of 14 mm with orange skin and dark throat on a floor at the root; the elbow stem keeps its bore of 138 mm and the collar is an open ring.", "Der Schallbecher bleibt eine hohle Schale von 14 mm mit oranger Haut und dunkler Kehle auf einem Boden am Fuss; der Bogenschaft behält seine Bohrung von 138 mm und der Halsring ist ein offener Ring."),
        ("All other tubes are closed bars; braces and knuckles have no solid.", "Alle anderen Rohre sind geschlossene Stäbe; Stützen und Stutzen haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    coil(f, "branch-small", [(0, .132, .018), (30, .131, .019), (60, .133, .021), (90, .13, .024), (120, .125, .027), (150, .119, .031), (180, .112, .034), (210, .106, .037), (240, .099, .041), (270, .0915, .044), (300, .084, .047), (330, .076, .051), (360, .066, .054)], OR)
    coil(f, "branch-large", [(360, .066, .054), (385, .058, .0565), (405, .051, .046, .022), (425, .044, .061), (450, .035, .064), (480, .024, .0675), (510, .012, .071), (540, 0, .074)], MU)
    pipe(f, "patch", H, H, ring([(466, .029, .0705), (481, .0236, .0725), (496, .018, .074)]), CR, PATCH, role="detail", ref=(0, 1, 0), views=("elevation", "plan"), over=("branch-large",))
    pipe(f, "neck", H, H, [(-.36, 0, 0, .074), (-.36, .004, .075, .0748), (-.357, .034, .16, .0758), (-.354, .07, .215, .0765), (-.339, .272, .474, .08)], MU, BRASS)
    spigot(f, [(-.35, .0788), (-.19, .083), (-.19, .063), (-.35, .059)], .0788, .083)
    lathe(f, "collar", N, [(-.012, .064), (-.012, .086), (0, .092), (.038, .092), (.05, .086), (.05, .064)], CR, NICKEL, role="detail", views=("front", "plan"), over=("neck", "bell-spigot"))
    pipe(f, "bell-elbow", B, B, [(-.19, -.19, 0, .083), (-.1645, -.095, 0, .089), (-.095, -.0255, 0, .096), (0, 0, 0, .105)], MU, BRASS, ref=(0, 0, 1))
    horn(f, [(-.004, .105), (.1, .122), (.19, .164), (.26, .225), (.315, .294), (.344, .331), (.354, .331)],
         [(.354, .311), (.31, .262), (.25, .192), (.18, .14), (.095, .104), (-.004, .087)],
         [(.354, .31), (.31, .261), (.25, .191), (.18, .139), (.12, .1125), (.12, .1045), (.18, .131), (.25, .183), (.31, .253), (.354, .302)],
         [(.12, .104), (.06, .092), (0, .086), (-.002, 0), (.01, 0), (.012, .078), (.06, .084), (.12, .096)],
         [(.3, .276), (.325, .31), (.347, .334), (.347, .318), (.325, .294), (.3, .26)], .31, .104)
    block = world(f, "valve-2", (0, -.02, 0))
    f.board("valve-block", "valve-2", [(-.076, -.056), (-.066, -.066), (.058, -.066), (.068, -.056), (.068, .056), (.058, .066), (-.066, .066), (-.076, .056)], -.02, .02, CR, NICKEL, rank([(*block, .07)]), role="detail")
    f.board("button-bar", "piston-2", [(-.004, -.05), (.0345, -.058), (.0345, .058), (-.004, .05)], -.018, .018, BB, NICKEL, rank([(*world(f, "piston-2", (.02, 0, 0)), .075)]))
    f.board("slide-deck", "valve-2", [(.03, -.062), (.03, .062), (-.099, .062), (-.099, .02), (-.054, .02), (-.054, -.02), (-.084, -.02), (-.084, -.062)], .022, .058, TE, NICKEL, rank([(*world(f, "valve-2", (-.03, .04, 0)), .08)]))
    pipe(f, "leadpipe", H, H, [(.165, .254, .228, .018), (.228, .235, .207, .018), (.243, .208, .192, .018), (.2, .158, .178, .018), (.148, .122, .164, .018), (.146, .07, .108, .018), (.155, .045, .04, .018)], MU, BRASS)
    lathe(f, "mouthpiece", M, [(0, 0), (0, .019), (.05, .02), (.068, .026), (.085, .025), (.085, 0)], CR, SILVER, role="detail")
    drawn = decisions(
        ("A ring with a horn at its side, 8 mm on paper: the mustard large turn with the orange inner turn on it, the mustard neck with a cream collar, the bell with its orange mouth, a cream valve block with a dark button bar and a teal slide deck, the leadpipe rising to a cream mouthpiece.", "Ein Ring mit einem Trichter an seiner Seite, 8 mm auf dem Papier: die senfgelbe grosse Windung mit der orangen inneren darauf, der senfgelbe Hals mit cremefarbenem Halsring, der Schallbecher mit oranger Mündung, ein cremefarbener Ventilblock mit dunkler Knopfleiste und petrolfarbenem Zugdeck, das Mundrohr steigt zum cremefarbenen Mundstück."),
        ("Envelope kept. Coil stations 30 degrees apart; the small end of the coil, the leadpipe and the mouthpiece shank are thickened to 36 mm, the button bar is 36 mm thick, the slide deck 36 mm, the collar a band of 62 mm, the bell wall 20 mm; pen 0.1 mm.", "Hüllmass gehalten. Stationen der Windung 30 Grad auseinander; das kleine Ende der Windung, das Mundrohr und der Schaft des Mundstücks sind auf 36 mm verstärkt, die Knopfleiste ist 36 mm stark, das Zugdeck 36 mm, der Halsring ein Band von 62 mm, die Becherwand 20 mm; Stift 0,1 mm."),
        ("Merged: small and middle branch into one orange turn that takes the main slide, the three valves into one block with cut corners, the three pistons into one bar, the three slides into one stepped deck, ferrules into the tubes. Traces kept: the dent as a bow pulled in by 22 mm over 40 degrees, the patch as a cream sleeve of 190 mm, the worn bell rim as an orange band of 50 mm.", "Verschmolzen: kleiner und mittlerer Abschnitt zu einer orangen Windung, die den Hauptzug aufnimmt, die drei Ventile zu einem Block mit gekappten Ecken, die drei Pumpen zu einer Leiste, die drei Züge zu einem gestuften Deck, Zwingen in die Rohre. Spuren bleiben: die Delle als um 22 mm eingezogener Bogen über 40 Grad, der Flicken als cremefarbene Hülse von 190 mm, der blanke Becherrand als oranges Band von 50 mm."),
        ("Main slide, knuckles, braces, tuning bits, ferrules, the dent kidney and the worn bands on the coil.", "Hauptzug, Stutzen, Stützen, Stimmbögen, Zwingen, die Dellenniere und die blanken Bänder an der Windung."))
    modelled = decisions(
        ("16 unlit solids: two turns, patch, neck, collar, elbow stem and bend, bell with skin, throat and rim band, valve block, button bar, slide deck, leadpipe and mouthpiece.", "16 unbeleuchtete Volumen: zwei Windungen, Flicken, Hals, Halsring, Bogenschaft und Biegung, Schallbecher mit Haut, Kehle und Randband, Ventilblock, Knopfleiste, Zugdeck, Mundrohr und Mundstück."),
        ("Round lofts for the tubes, extruded plates for block, bar and deck in the frame of the middle valve, lathe work for bell, collar and mouthpiece.", "Runde Lofts für die Rohre, extrudierte Platten für Block, Leiste und Deck im Rahmen des mittleren Ventils, Drehteile für Schallbecher, Halsring und Mundstück."),
        ("The bell is still a hollow shell of 20 mm with orange skin and dark throat on a floor; the elbow stem keeps a bore of 126 mm, the collar is an open ring.", "Der Schallbecher ist weiterhin eine hohle Schale von 20 mm mit oranger Haut und dunkler Kehle auf einem Boden; der Bogenschaft behält eine Bohrung von 126 mm, der Halsring ist ein offener Ring."),
        ("The valve block is solid and the tubes are closed bars; nothing under 36 mm has a solid.", "Der Ventilblock ist massiv und die Rohre sind geschlossene Stäbe; nichts unter 36 mm hat ein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    coil(f, "coil", [(180, .112, .045), (225, .103, .045), (270, .0915, .046), (315, .082, .049), (360, .068, .054), (405, .05, .059), (450, .035, .064), (495, .018, .069), (540, 0, .074)], MU)
    pipe(f, "neck", H, H, [(-.36, 0, 0, .074), (-.359, .01, .1, .075), (-.354, .07, .215, .0765), (-.338, .29, .497, .08)], MU, BRASS)
    pipe(f, "bell-elbow", B, B, [(-.19, -.35, 0, .08), (-.19, -.19, 0, .083), (-.1344, -.0556, 0, .0925), (-.0492, -.0065, 0, .1), (0, 0, 0, .105)], MU, BRASS, ref=(0, 0, 1))
    horn(f, [(-.004, .105), (.13, .135), (.24, .208), (.33, .318), (.354, .332)],
         [(.354, .306), (.3, .246), (.21, .158), (.1, .1), (-.004, .08)],
         [(.354, .305), (.3, .245), (.21, .157), (.1, .099), (.09, 0), (.1, 0), (.11, .09), (.21, .147), (.3, .235), (.354, .295)],
         None, None, .305, 0)
    f.board("valve-mass", "valve-2", [(-.075, -.05), (-.065, -.06), (.09, -.06), (.1, -.05), (.1, .05), (.09, .06), (-.065, .06), (-.075, .05)], -.02, .058, CR, NICKEL, rank([(*world(f, "valve-2", (0, .02, 0)), .1)]), role="detail")
    pipe(f, "leadpipe", H, H, [(.115, .268, .243, .04), (.228, .232, .204, .04), (.205, .155, .178, .04), (.15, .08, .07, .04)], OR, BRASS)
    drawn = decisions(
        ("The sign of a sousaphone laid down, 3 mm on paper: a mustard ring of one turn, a mustard horn at its side with an orange mouth seen from ahead, a cream valve mass in the ring and an orange stroke for the leadpipe.", "Das Zeichen eines abgelegten Sousaphons, 3 mm auf dem Papier: ein senfgelber Ring von einem Umgang, ein senfgelber Trichter an seiner Seite, von vorn mit oranger Mündung, eine cremefarbene Ventilmasse im Ring und ein oranger Strich für das Mundrohr."),
        ("Envelope kept. The ring is one turn of 90 to 148 mm with stations 45 degrees apart; the leadpipe is widened from 17 to 80 mm, the valve mass is 175 x 120 x 78 mm, the bell wall 26 mm; three inks; pen 0.1 mm.", "Hüllmass gehalten. Der Ring ist ein Umgang von 90 bis 148 mm mit Stationen alle 45 Grad; das Mundrohr ist von 17 auf 80 mm verbreitert, die Ventilmasse misst 175 x 120 x 78 mm, die Becherwand 26 mm; drei Farben; Stift 0,1 mm."),
        ("Merged: the one and a half turns into a single ring, the stem into the elbow, valves, pistons and slides into one mass, the mouthpiece into the leadpipe, the collar into the neck.", "Verschmolzen: die anderthalb Windungen zu einem Ring, der Schaft in den Bogen, Ventile, Pumpen und Züge zu einer Masse, das Mundstück ins Mundrohr, der Halsring in den Hals."),
        ("The inner turn, main slide, collar, the dark throat and every trace of use: dent, patch and worn bands are under 100 mm.", "Die innere Windung, Hauptzug, Halsring, die dunkle Kehle und alle Gebrauchsspuren: Delle, Flicken und blanke Bänder liegen unter 100 mm."))
    modelled = decisions(
        ("Seven unlit solids: ring, neck, elbow, bell with its orange skin, valve mass and leadpipe.", "Sieben unbeleuchtete Volumen: Ring, Hals, Bogen, Schallbecher mit oranger Haut, Ventilmasse und Mundrohr."),
        ("Four round lofts, one extruded plate in the frame of the middle valve and the lathe work of the bell.", "Vier runde Lofts, eine extrudierte Platte im Rahmen des mittleren Ventils und das Drehteil des Schallbechers."),
        ("The bell is a shell of 26 mm, open at the mouth, whose orange skin closes on a floor 250 mm deep.", "Der Schallbecher ist eine Schale von 26 mm, an der Mündung offen, deren orange Haut 250 mm tief auf einem Boden schliesst."),
        ("The elbow is a closed bar from the neck to the flare; nothing under 80 mm has a solid.", "Der Bogen ist ein geschlossener Stab vom Hals bis zum Trichter; nichts unter 80 mm hat ein Volumen."))
    f.write(drawn, modelled)


for scale in (s50, s100, s200, s500):
    scale()
