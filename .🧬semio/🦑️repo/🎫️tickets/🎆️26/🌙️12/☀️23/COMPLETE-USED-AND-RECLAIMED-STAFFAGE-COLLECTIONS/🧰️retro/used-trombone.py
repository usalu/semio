"""🎺️ Retro: used tenor trombone hanging bell down on its tripod stand in front of its closed coffin case, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-trombone.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, X, Z, blob, cross, decisions, pts, r5, sub, unit
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-trombone", "🪑️objects/used-trombone"
S, PEG, C, L, I, O, N, TU, B = "stand", "stand-peg", "case", "case-lid", "slide", "outer-slide", "bell-section", "tuning-slide", "bell"
STEEL, RUBBER, TOLEX, TORN, FOAM, CLASP, ALU, PVC, BRASS, WORN, NICKEL, CHROME, SILVER = "steel-black", "rubber-felt", "case-ply-tolex", "tolex-torn", "foam-plush", "nickel-steel", "aluminium-dull", "handle-pvc", "brass-lacquer", "brass-worn", "nickel-silver", "chrome-nickel", "silver-plate"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used tenor trombone: a mustard bell with an orange mouth and a mustard neck, the long teal slide with a mustard bow, a dark tripod with orange feet, and behind it the coffin case with an orange tray, a teal bed and a mustard lid over a cream band.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Tenorposaune gezeichnet: ein senfgelbes Schallstück mit oranger Mündung und senfgelbem Hals, der lange petrolfarbene Zug mit senfgelbem Bogen, ein dunkles Dreibein mit orangen Füssen und dahinter der Sargkoffer mit oranger Wanne, petrolfarbenem Bett und senfgelbem Deckel über einem cremefarbenen Band."}


def rank(near, ahead, top):
    """🧭️ Paint order of a part: elevation by its near (lowest lateral) face, front by its forward face, plan by its top."""
    return (3 - near, ahead, top)


def pipe(f, id, bone, normal, stations, swatch, material, z, role="body"):
    """🪈️ A round tube through world points (x, y, z, radius) lying in the plane with the given normal, free of twist round its bow."""
    out = []
    for i, (*p, r) in enumerate(stations):
        along = unit(sub(stations[min(i + 1, len(stations) - 1)][:3], stations[max(i - 1, 0)][:3]))
        out.append(f.section(bone, p, r, r, 2, normal, cross(along, normal)))
    f._loft(id, bone, out, swatch, material, z, role, kit.VIEWS, True, {})


def slide_bow(y, r, stations):
    """🌉️ Stations of the bow under the slide about the height y, each (degrees below the mouthpiece tube, tube radius)."""
    return [(.125, y - r * math.sin(math.radians(a)), -.171 + r * math.cos(math.radians(a)), t) for a, t in stations]


def tuning_bow(y, stations):
    """🪝️ Stations of the tuning bow above the height y from the neck over to the bell, each (degrees, tube radius)."""
    return [(.0625 + .0625 * math.cos(math.radians(a)), y + .0625 * math.sin(math.radians(a)), -.22, t) for a, t in stations]


def tray(f, id, outline, inside, v0, v1, inks, material, lid=False, role="body", ring=False):
    """🧳️ The upright walls of the coffin between two plan outlines of the case (along, lateral), one mitred prism per side; `ring` makes them one hollow body, `lid` hangs them on the lid."""
    bone, du, dw, up = (L, -.025, -.14, .15) if lid else (C, 0, 0, 0)
    move = lambda points: [(u + du, w + dw) for u, w in points]
    m = len(outline)
    for i in range(m):
        quad = [outline[i], outline[(i + 1) % m], inside[(i + 1) % m], inside[i]]
        f.board(f"{id}-{i + 1}", bone, move(quad), v0, v1, inks[i % len(inks)], material, rank(.31 + min(w for _, w in quad), max(u for u, _ in quad) - .36, up + v1), role=role, d3=not ring)
    if ring:
        flip = lambda points: pts([(w, u) for u, w in move(points)])
        f.solid(id, "extrude", bone, inks[0], material, role, {"profile": flip(outline), "holes": [flip(inside)], "plane": "zx", "from": r5(v0), "to": r5(v1)})


def press(u, a, depth):
    """👊️ How far the dent, `depth` metres deep, pushes the bell wall in at the station u and the angle a in degrees round the bell."""
    turned = abs((a - 125 + 180) % 360 - 180)
    return depth * math.sin(math.pi * (u - .206) / .064) ** 2 * math.cos(math.pi * turned / 76) ** 2 if .206 < u < .27 and turned < 38 else 0


def spun(f, id, outer, inner, ink, material, n, depth):
    """🔔️ A thin spun skin of the bell between an outer and an inner row of (along, radius) with the dent, `depth` metres deep, pressed into both; n facets round."""
    rows = outer + inner[::-1]
    m = len(rows)
    vertices = [[r5(u), r5((r - press(u, 360 * k / n, depth)) * math.cos(math.tau * k / n)), r5((r - press(u, 360 * k / n, depth)) * math.sin(math.tau * k / n))] for u, r in rows for k in range(n)]
    at = lambda i, k: (i % m) * n + k % n
    quads = [(i < len(outer), at(i, k), at(i, k + 1), at(i + 1, k + 1), at(i + 1, k)) for i in range(m) for k in range(n)]
    f.solid(id, "polyhedron", B, ink, material, "body", {"vertices": vertices, "triangles": [t for near, a, b, c, d in quads for t in (([a, b, c], [a, c, d]) if near else ([a, b, d], [b, c, d]))]})


def bruise(f, skin, outline, n, depth, lift, sink):
    """🩹️ The orange bruise in the hollow of the dent: the facets of the pressed skin cut to a convex outline of (along, degrees round the bell), as a sheet `lift` metres outside the skin and `sink` metres into it."""
    edge = [(u, a * n / 360) for u, a in outline]
    side = lambda p, q, x: (q[0] - p[0]) * (x[1] - p[1]) - (q[1] - p[1]) * (x[0] - p[0])
    turn = 1 if sum(side(edge[0], p, q) for p, q in zip(edge[1:], edge[2:])) > 0 else -1
    index, vertices, top = {}, [], []

    def corner(i, k, off):
        r = skin[i][1] - press(skin[i][0], 360 * k / n, depth) + off
        return (skin[i][0], r * math.cos(math.tau * k / n), r * math.sin(math.tau * k / n))

    def vertex(x, tri):
        key = (round(x[0], 6), round(x[1], 6))
        if key not in index:
            a, b, c = [(skin[i][0], k) for i, k in tri]
            area = side(a, b, c)
            w = (side(b, c, x) / area, side(c, a, x) / area, side(a, b, x) / area)
            index[key] = len(vertices)
            vertices.append([[r5(sum(w[j] * corner(*tri[j], off)[axis] for j in range(3))) for axis in range(3)] for off in (lift, -sink)])
        return index[key]

    for i in range(len(skin) - 1):
        for k in range(n):
            for tri in ([(i, k), (i, k + 1), (i + 1, k + 1)], [(i, k), (i + 1, k + 1), (i + 1, k)]):
                piece = [(skin[j][0], q) for j, q in tri]
                for p, q in zip(edge, edge[1:] + edge[:1]):
                    cut = []
                    for x, y in zip(piece, piece[1:] + piece[:1]):
                        dx, dy = turn * side(p, q, x), turn * side(p, q, y)
                        if dx >= 0:
                            cut.append(x)
                        if dx * dy < 0:
                            cut.append(tuple(x[axis] + (y[axis] - x[axis]) * dx / (dx - dy) for axis in (0, 1)))
                    piece = cut
                found = [vertex(x, tri) for x in piece]
                ids = [id for j, id in enumerate(found) if id != found[j - 1]]
                top += [[ids[0], ids[j], ids[j + 1]] for j in range(1, len(ids) - 1)]
    m = len(vertices)
    drawn = {(t[j], t[(j + 1) % 3]) for t in top for j in range(3)}
    walls = [t for p, q in sorted(drawn) if (q, p) not in drawn for t in ([q, p, p + m], [q, p + m, q + m])]
    f.solid("dent", "polyhedron", B, OR, WORN, "body", {"vertices": [v[0] for v in vertices] + [v[1] for v in vertices], "triangles": top + [[a + m, c + m, b + m] for a, b, c in top] + walls})


def mouth(f, u, r, throat, plug):
    """👄️ The orange mouth and its dark throat, drawn as two discs on the rim plane; the body shows its own lining and a dark plug deep in the stem instead."""
    f.turned("bell-mouth", B, [(u, 0), (u, r), (u + .001, r), (u + .001, 0)], OR, BRASS, (3.3245, .1037, .58), d3=False)
    f.turned("bell-throat", B, [(u + .001, 0), (u + .001, throat), (u + .002, throat), (u + .002, 0)], BB, BRASS, (3.3246, .1038, .579), d3=False)
    f.turned("bell-throat", B, plug, BB, BRASS, 0, views=())


LEGS = [("1", rank(-.49, .013, .18)), ("2", rank(-.2, .25, .179)), ("3", rank(-.199, .01, .178))]


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    f.turned("mast", S, [(.19, 0), (.19, .0145), (.488, .0118), (.488, 0)], BB, STEEL, rank(-.2345, .0145, .488))
    f.turned("hub", S, [(.146, 0), (.146, .015), (.156, .0235), (.186, .0235), (.2, .0155), (.2, 0)], OR, STEEL, rank(-.2435, .0235, .2))
    f.turned("clamp", S, [(.482, 0), (.482, .014), (.49, .0195), (.511, .0195), (.518, .0125), (.518, 0)], MU, STEEL, rank(-.2395, .0195, .518))
    f.slab("clamp-wing", S, [(-.0185, .4945), (-.0185, .5055), (-.03, .5075), (-.046, .516), (-.046, .484), (-.03, .4925)], -.225, -.215, OR, STEEL, rank(-.225, -.0185, .516))
    f.turned("peg", PEG, [(-.12, 0), (-.12, .0098), (.145, .0098), (.145, 0)], TE, STEEL, rank(-.2298, .0098, .645))
    f.turned("bell-cone", PEG, [(.132, 0), (.132, .016), (.146, .035), (.16, .0355), (.186, .028), (.202, .0158), (.3, .0118), (.318, .0065), (.318, 0)], BB, RUBBER, rank(-.2555, .0355, .7))
    for tag, order in LEGS:
        f.turned(f"leg-{tag}", f"leg-{tag}", [(0, 0), (0, .0108), (.09, .0098), (.276, .0076), (.276, 0)], BB, STEEL, order)
        f.turned(f"foot-{tag}", f"leg-{tag}", [(.262, 0), (.262, .0098), (.281, .0136), (.299, .0104), (.299, 0)], OR, RUBBER, tuple(o + .001 for o in order))
    out, inn = [(0, -.11), (.03, -.14), (.6, -.14), (.9, -.099), (.9, .099), (.6, .14), (.03, .14), (0, .11)], [(.008, -.1067), (.0333, -.132), (.5995, -.132), (.892, -.092), (.892, .092), (.5995, .132), (.0333, .132), (.008, .1067)]
    f.board("case-bottom", C, out, .01, .018, OR, TOLEX, rank(.17, .54, .018))
    f.board("case-bed", C, inn, .018, .034, TE, FOAM, rank(.178, .532, .034))
    for tag, u0, u1, half, top in [("bell", .236, .272, .104, .086), ("slide", .654, .69, .082, .074)]:
        f.slab(f"rest-{tag}", C, [(u0 - .36, .034), (u1 - .36, .034), (u1 - .366, top), (u0 - .354, top)], .31 - half, .31 + half, MU, FOAM, rank(.31 - half, u1 - .36, top))
    tray(f, "case-wall", out, inn, .018, .146, [TE, OR, OR, OR, OR, OR, TE, OR], TOLEX)
    tray(f, "band", [(-.002, -.111), (.0292, -.142), (.6001, -.142), (.902, -.1007), (.902, .1007), (.6001, .142), (.0292, .142), (-.002, .111)], inn, .143, .157, [CR], ALU, role="detail", ring=True)
    for i, x in enumerate([-.25, .18]):
        f.slab(f"latch-{i + 1}", C, [(x - .024, .118), (x + .024, .118), (x + .018, .174), (x - .018, .174)], .16, .1685, TE, CLASP, rank(.16, x + .024, .174))
        f.path(f"hinge-{i + 1}", C, [(x - .024, .15, .453, .0065), (x + .036, .15, .453, .0065)], TE, CLASP, rank(.4465, x + .036, .1565))
    f.path("handle", C, [(-.036, .098, .17, .007), (-.024, .1, .15, .0105), (.03, .102, .147, .0125), (.084, .1, .15, .0105), (.096, .098, .17, .007)], BB, PVC, rank(.1345, .1, .1145))
    for i, (x, z) in enumerate([(-.3, .215), (-.3, .405), (.48, .235), (.48, .385)]):
        f.stack(f"case-foot-{i + 1}", C, [(0, x, .011, .011, 6), (.01, x, .015, .015, 6)], BB, RUBBER, rank(z - .015, x + .015, .01), zc=z)
    f.slab("wall-tear", C, [(.11, .036), (.172, .05), (.158, .068), (.17, .092), (.122, .08)], .1675, .17, CR, TORN, rank(.1675, .172, .092), role="detail")
    f.slab("end-scuff", C, [(-.322, .0105), (-.13, .0105), (-.158, .022), (-.215, .025), (-.25, .037), (-.322, .046)], .1675, .17, CR, TORN, rank(.1675, -.13, .046), role="detail")
    tray(f, "lid-wall", out, inn, 0, .092, [TE, MU, MU, MU, MU, MU, TE, MU], TOLEX, lid=True)
    f.board("lid-top", L, [(u - .025, w - .14) for u, w in out], .092, .1, MU, TOLEX, rank(.17, .54, .25))
    f.board("lid-foam", L, [(u - .025, w - .14) for u, w in inn], .07, .092, TE, FOAM, rank(.178, .532, .242))
    f.board("lid-sticker", L, [(.295, -.196), (.41, -.206), (.424, -.12), (.33, -.108), (.303, -.13)], .1, .1022, CR, TORN, rank(.244, .089, .2522), role="detail")
    f.board("lid-scuff", L, blob([(.6, -.236), (.7, -.238), (.806, -.208), (.83, -.15), (.72, -.142), (.63, -.176)], 4), .1, .102, OR, TORN, rank(.212, .495, .252))
    for tag, z, sleeve in [("a", -.122, .0115), ("b", -.22, .0135)]:
        f.path(f"inner-{tag}", I, [(.125, .79, z, .0072), (.125, .119, z, .0072)], MU, CHROME, rank(z - .0072, .1322, .775))
        f.path(f"sleeve-{tag}", I, [(.125, .863, z, sleeve - .001), (.125, .84, z, sleeve), (.125, .825, z, sleeve - .0015), (.125, .78, z, sleeve - .002)], OR, NICKEL, rank(z - sleeve, .125 + sleeve, .863))
        f.path(f"outer-{tag}", O, [(.125, .779, z, .0096), (.125, .75, z, .009), (.125, .11, z, .0078)], TE, NICKEL, rank(z - .0096, .1346, .779))
    f.path("inner-brace", I, [(.125, .807, -.213, .0088), (.125, .807, -.171, .006), (.125, .807, -.129, .0088)], OR, NICKEL, rank(-.213, .1338, .816))
    f.path("grip-brace", O, [(.125, .757, -.213, .0086), (.125, .757, -.171, .006), (.125, .757, -.129, .0086)], TE, NICKEL, rank(-.213, .1336, .766))
    pipe(f, "slide-bow", O, X, [(.125, .131, -.122, .0112), (.125, .108, -.122, .0112), (.125, .104, -.122, .0088)] + slide_bow(.1, .049, [(15, .0088), (32, .0088), (50, .0088), (70, .0088), (90, .0088), (110, .0088), (130, .0088), (148, .0088), (165, .0088)]) + [(.125, .104, -.22, .0088), (.125, .108, -.22, .0112), (.125, .131, -.22, .0112)], MU, BRASS, rank(-.2312, .1362, .131))
    f.path("slide-knob", O, [(.125, .05, -.171, .0062), (.125, .041, -.171, .0092), (.125, .0345, -.171, .007)], OR, BRASS, rank(-.1802, .1342, .05))
    f.limb("water-key", "water-key", [(-.02, .002, .0042, .0052, 4), (.004, .004, .0046, .0052, 4), (.02, .003, .0056, .0064, 4)], BB, NICKEL, rank(-.242, .1314, .1), role="detail")
    f.turned("mouthpiece", "mouthpiece", [(0, 0), (0, .006), (.032, .0074), (.046, .0092), (.06, .016), (.071, .0202), (.08, .0196), (.08, .0138), (.069, .0116), (.06, .007), (.058, 0)], TE, SILVER, rank(-.1422, .1452, .917))
    f.path("gooseneck", N, [(.125, .857, -.22, .0076), (.125, 1.06, -.22, .0076)], MU, BRASS, rank(-.2276, .1326, 1.06))
    f.path("bell-receiver", N, [(.125, .863, -.22, .0118), (.125, .88, -.22, .0118), (.125, .896, -.22, .0088)], TE, NICKEL, rank(-.2318, .1368, .896))
    f.path("neck-wear", N, [(.125, .917, -.22, .0092), (.125, .962, -.22, .0098), (.125, 1.007, -.22, .0092)], OR, WORN, rank(-.2298, .1348, 1.007))
    f.path("tuning-sleeve-neck", N, [(.125, 1.04, -.22, .0114), (.125, 1.05, -.22, .0102), (.125, 1.112, -.22, .0102)], TE, NICKEL, rank(-.2314, .1364, 1.112))
    f.path("tuning-sleeve-bell", N, [(0, 1.036, -.22, .0144), (0, 1.05, -.22, .0132), (0, 1.112, -.22, .0132)], TE, NICKEL, rank(-.2344, .0144, 1.05))
    pipe(f, "tuning-crook", TU, Z, [(.125, 1.075, -.22, .0084), (.125, 1.112, -.22, .0084)] + tuning_bow(1.112, [(18, .0086), (36, .0089), (54, .0091), (72, .0094), (90, .0097), (108, .0099), (126, .0101), (144, .0104), (162, .0106)]) + [(0, 1.112, -.22, .0108), (0, 1.075, -.22, .0108)], MU, BRASS, rank(-.2308, .1334, 1.1842))
    f.path("tuning-brace", TU, [(.117, 1.126, -.22, .0062), (.0625, 1.126, -.22, .0048), (.009, 1.126, -.22, .0062)], TE, NICKEL, rank(-.2262, .117, 1.132))
    for tag, y, x in [("front", .889, .013), ("rear", 1.022, .01)]:
        f.path(f"brace-{tag}", N, [(.119, y, -.22, .0082), (.066, y, -.22, .0058), (x, y, -.22, .0082)], TE, NICKEL, rank(-.2282, .119, y + .008))
    skin = [(-.2, .0112), (-.1, .0131), (0, .0162), (.075, .0205), (.13, .0276), (.172, .0372), (.202, .0482), (.216, .0547), (.23, .0624), (.243, .0718), (.254, .0818), (.263, .0918), (.27, .0996), (.273, .1034), (.277, .1034)]
    f.turned("bell", B, [(-.2, 0)] + skin + [(.277, 0)], MU, BRASS, rank(-.3234, .1034, 1.057), d3=False)
    spun(f, "bell", skin, [(-.2, .0092), (0, .0142), (.075, .0185), (.13, .0254), (.172, .035), (.202, .046), (.216, .0525), (.23, .0602), (.243, .0696), (.254, .0796), (.263, .0896), (.27, .0974), (.277, .1004)], MU, BRASS, 36, .011)
    spun(f, "bell-lining", [(.075, .0185), (.13, .0254), (.172, .035), (.202, .046), (.216, .0525), (.23, .0602), (.243, .0696), (.254, .0796), (.263, .0896), (.27, .0974), (.2745, .0995)], [(.075, .0165), (.13, .0234), (.172, .033), (.202, .044), (.216, .0505), (.23, .0582), (.243, .0676), (.254, .0776), (.263, .0876), (.27, .0954), (.2745, .0975)], OR, BRASS, 36, .011)
    mouth(f, .2772, .0995, .028, [(.02, 0), (.02, .0145), (.11, .0215), (.11, 0)])
    f.turned("stem-wear", B, [(-.076, 0), (-.076, .0152), (-.045, .0164), (-.014, .0174), (-.014, 0)], OR, WORN, rank(-.2374, .0174, .933))
    f.board("dent", "bell-dent", blob([(-.02, -.004), (-.012, -.019), (.006, -.022), (.017, -.008), (.015, .013), (-.002, .022), (-.015, .012)], 4), -.0105, -.0075, OR, WORN, (3.3238, -.05, .62), d3=False)
    bruise(f, skin, blob([(.214, 124), (.219, 110), (.231, 102), (.246, 103), (.258, 111), (.262, 124), (.258, 138), (.247, 147), (.233, 149), (.22, 140)], 3), 36, .011, .001, .001)
    drawn = decisions(
        ("The trombone on its stand cut from five inks, 24 mm high on paper: the mustard bell sits like a hat on the dark tripod, the mustard tuning bow hooks over the top, the teal slide hangs as one long U beside the mast down to its mustard bow, and behind it lies the coffin case with an orange tray, a cream band and a mustard lid.", "Die Posaune auf ihrem Ständer aus fünf Farben geschnitten, 24 mm hoch auf dem Papier: Das senfgelbe Schallstück sitzt wie ein Hut auf dem dunklen Dreibein, der senfgelbe Stimmbogen hakt sich oben über, der petrolfarbene Zug hängt als langes U neben dem Mast bis zu seinem senfgelben Bogen, und dahinter liegt der Sargkoffer mit oranger Wanne, cremefarbenem Band und senfgelbem Deckel."),
        ("Envelope of the realistic figure kept. The outer tubes taper from 19 to 16 mm, legs from 22 to 15 mm into flared 27 mm feet, braces have a waist, the tuning bow swells from 17 to 22 mm; the flare opens later and wider than the real one; latches are trapezoids, the band is 14 mm high; pen 0.13 mm.", "Hüllmass der realistischen Figur gehalten. Die Aussenrohre verjüngen sich von 19 auf 16 mm, die Beine von 22 auf 15 mm in ausgestellte Füsse von 27 mm, die Stützen haben eine Taille, der Stimmbogen schwillt von 17 auf 22 mm; der Trichter öffnet später und weiter als der echte; Verschlüsse sind Trapeze, das Band ist 14 mm hoch; Stift 0,13 mm."),
        ("Lock nut, receiver and cork barrel are one orange sleeve on each tube, ferrules are the thick ends of the bow, the water key one dark bar, clamp screw a wing. Traces of use: the dent as an orange bruise, bare orange bands on neck and stem, a cream tear and scuff on the case wall, a cream sticker ghost and an orange scuff on the lid.", "Überwurfmutter, Mundstückaufnahme und Korkhülse sind je Rohr eine orange Hülse, die Zwingen die dicken Enden des Bogens, die Wasserklappe ein dunkler Stab, die Klemmschraube ein Flügel. Gebrauchsspuren: die Beule als oranger Fleck, blanke orange Bänder an Hals und Stiel, ein cremefarbener Riss und eine Schürfstelle an der Kofferwand, ein cremefarbener Klebergeist und eine orange Schürfstelle am Deckel."),
        ("Key saddle, bell bead, handle posts and the wall thickness of the tubes.", "Klappensattel, Randwulst, Griffhalter und die Wandstärke der Rohre."))
    modelled = decisions(
        ("The same cut-out in the round, one unlit solid per drawn part, with a truly hollow bell: a mustard skin over an orange lining with a dark plug in the throat, the dent pressed into both.", "Derselbe Scherenschnitt als Körper, ein unbeleuchtetes Volumen je gezeichnetem Teil, mit wirklich hohlem Schallstück: eine senfgelbe Haut über oranger Auskleidung mit dunklem Pfropfen im Hals, die Beule in beide gedrückt."),
        ("Tubes are round lofts with the tapers of the drawing, stand, mouthpiece and wear bands lathe work, the case is a tray of 8 mm walls on a bottom with a bed, its lid the same shell upside down.", "Rohre sind runde Lofts mit den Verjüngungen der Zeichnung, Ständer, Mundstück und blanke Bänder Drehteile, der Koffer ist eine Wanne aus 8-mm-Wänden auf einem Boden mit Bett, sein Deckel dieselbe Schale umgekehrt."),
        ("The dent is 11 mm deep instead of 9 mm; the bell skin is 2 mm thick, its lining 2 mm; the mouthpiece has an open cup; tears, scuffs, sticker and dent ink are plates 2 to 3 mm thick.", "Die Beule ist 11 mm statt 9 mm tief; die Haut des Schallstücks ist 2 mm dick, ihre Auskleidung 2 mm; das Mundstück hat einen offenen Kessel; Risse, Schürfstellen, Kleber und Beulenfarbe sind 2 bis 3 mm dicke Platten."),
        ("Saddle, bead and handle posts have no solid; the tubes are solid bars.", "Sattel, Wulst und Griffhalter haben kein Volumen; die Rohre sind volle Stäbe."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    f.turned("mast", S, [(.146, 0), (.146, .02), (.158, .026), (.186, .026), (.2, .017), (.488, .0135), (.488, 0)], BB, STEEL, rank(-.246, .026, .488))
    f.turned("clamp", S, [(.478, 0), (.478, .0175), (.488, .022), (.51, .022), (.52, .015), (.52, 0)], MU, STEEL, rank(-.242, .022, .52))
    f.turned("peg", PEG, [(-.06, 0), (-.06, .0125), (.145, .0125), (.145, 0)], TE, STEEL, rank(-.2325, .0125, .645))
    f.turned("bell-cone", PEG, [(.13, 0), (.13, .018), (.146, .034), (.162, .034), (.19, .024), (.205, .0145), (.315, .01), (.315, 0)], BB, RUBBER, rank(-.254, .034, .7))
    for tag, order in LEGS:
        f.turned(f"leg-{tag}", f"leg-{tag}", [(0, 0), (0, .0128), (.27, .0102), (.27, 0)], BB, STEEL, order)
        f.turned(f"foot-{tag}", f"leg-{tag}", [(.256, 0), (.256, .0125), (.276, .0162), (.2965, .0122), (.2965, 0)], OR, RUBBER, tuple(o + .001 for o in order))
    out, inn = [(0, -.12), (.02, -.14), (.6, -.14), (.9, -.1), (.9, .1), (.6, .14), (.02, .14), (0, .12)], [(.015, -.114), (.0262, -.125), (.599, -.125), (.885, -.087), (.885, .087), (.599, .125), (.0262, .125), (.015, .114)]
    f.board("case-bottom", C, out, 0, .016, OR, TOLEX, rank(.17, .54, .016))
    f.board("case-bed", C, inn, .016, .036, TE, FOAM, rank(.185, .525, .036))
    tray(f, "case-wall", out, inn, .016, .14, [OR], TOLEX, ring=True)
    tray(f, "band", [(-.003, -.1212), (.0188, -.143), (.6002, -.143), (.903, -.1026), (.903, .1026), (.6002, .143), (.0188, .143), (-.003, .1212)], inn, .14, .162, [CR], ALU, role="detail", ring=True)
    for i, x in enumerate([-.25, .18]):
        f.slab(f"latch-{i + 1}", C, [(x - .028, .112), (x + .028, .112), (x + .021, .182), (x - .021, .182)], .156, .167, TE, CLASP, rank(.156, x + .028, .182))
    f.path("handle", C, [(-.042, .098, .17, .0105), (-.024, .1, .151, .0125), (.084, .1, .151, .0125), (.102, .098, .17, .0105)], BB, PVC, rank(.1385, .108, .1125))
    f.slab("wall-tear", C, [(.232, .034), (.31, .044), (.292, .066), (.306, .09), (.244, .078)], .1655, .17, CR, TORN, rank(.1655, .31, .09), role="detail")
    tray(f, "lid-wall", out, inn, .004, .084, [MU], TOLEX, lid=True, ring=True)
    f.board("lid-top", L, [(u - .025, w - .14) for u, w in out], .084, .1, MU, TOLEX, rank(.17, .54, .25))
    f.board("lid-foam", L, [(u - .025, w - .14) for u, w in inn], .062, .084, TE, FOAM, rank(.185, .525, .234))
    f.board("lid-sticker", L, [(.285, -.204), (.415, -.214), (.43, -.112), (.32, -.1), (.293, -.126)], .1, .103, CR, TORN, rank(.236, .095, .253), role="detail")
    f.board("lid-scuff", L, [(.61, -.226), (.72, -.236), (.82, -.19), (.8, -.14), (.66, -.15)], .1, .103, OR, TORN, rank(.214, .485, .253))
    for tag, z, sleeve in [("a", -.122, .0142), ("b", -.22, .016)]:
        f.path(f"inner-{tag}", I, [(.125, .79, z, .0092), (.125, .12, z, .0092)], MU, CHROME, rank(z - .0092, .1342, .775))
        f.path(f"sleeve-{tag}", I, [(.125, .863, z, sleeve), (.125, .781, z, sleeve - .002)], OR, NICKEL, rank(z - sleeve, .125 + sleeve, .863))
        f.path(f"outer-{tag}", O, [(.125, .779, z, .0122), (.125, .11, z, .0104)], TE, NICKEL, rank(z - .0122, .1372, .779))
    f.path("inner-brace", I, [(.125, .811, -.212, .0104), (.125, .811, -.13, .0104)], OR, NICKEL, rank(-.212, .1354, .821))
    f.path("grip-brace", O, [(.125, .752, -.212, .0102), (.125, .752, -.13, .0102)], TE, NICKEL, rank(-.212, .1352, .762))
    pipe(f, "slide-bow", O, X, [(.125, .142, -.122, .014), (.125, .11, -.122, .0136)] + slide_bow(.104, .049, [(14, .0118), (45, .0118), (68, .0118), (90, .0118), (112, .0118), (135, .0118), (166, .0118)]) + [(.125, .11, -.22, .0136), (.125, .142, -.22, .014)], MU, BRASS, rank(-.234, .139, .142))
    f.turned("mouthpiece", "mouthpiece", [(.01, 0), (.01, .0105), (.042, .0112), (.06, .0185), (.073, .0222), (.08, .0216), (.08, .0142), (.068, .0118), (.062, 0)], TE, SILVER, rank(-.1442, .1472, .917))
    f.path("gooseneck", N, [(.125, .857, -.22, .0104), (.125, 1.08, -.22, .0104)], MU, BRASS, rank(-.2304, .1354, 1.08))
    f.path("neck-wear", N, [(.125, .905, -.22, .0126), (.125, 1, -.22, .0126)], OR, WORN, rank(-.2326, .1376, 1))
    pipe(f, "tuning-crook", TU, Z, [(.125, 1.05, -.22, .0106), (.125, 1.112, -.22, .0106)] + tuning_bow(1.112, [(25, .0108), (50, .011), (72, .0112), (90, .0114), (108, .0117), (130, .0121), (155, .0126)]) + [(0, 1.112, -.22, .013), (0, 1.05, -.22, .013)], MU, BRASS, rank(-.233, .1356, 1.186))
    f.path("tuning-sleeve-neck", N, [(.125, 1.045, -.22, .0138), (.125, 1.103, -.22, .0128)], TE, NICKEL, rank(-.2338, .1388, 1.103))
    f.path("tuning-sleeve-bell", N, [(0, 1.045, -.22, .0164), (0, 1.103, -.22, .0154)], TE, NICKEL, rank(-.2364, .0164, 1.05))
    for tag, y, x in [("front", .876, .013), ("rear", 1.018, .01)]:
        f.path(f"brace-{tag}", N, [(.118, y, -.22, .0102), (x, y, -.22, .0102)], TE, NICKEL, rank(-.2302, .118, y + .01))
    skin = [(-.2, .013), (-.05, .0155), (.06, .0208), (.13, .029), (.178, .0405), (.21, .053), (.23, .0635), (.248, .077), (.262, .0915), (.271, .1032), (.277, .1032)]
    f.turned("bell", B, [(-.2, 0)] + skin + [(.277, 0)], MU, BRASS, rank(-.3232, .1032, 1.057), d3=False)
    spun(f, "bell", skin, [(-.2, .0105), (.06, .018), (.13, .026), (.178, .0375), (.21, .05), (.23, .0605), (.248, .074), (.262, .0885), (.277, .0995)], MU, BRASS, 28, .014)
    spun(f, "bell-lining", [(.06, .018), (.13, .026), (.178, .0375), (.21, .05), (.23, .0605), (.248, .074), (.262, .0885), (.274, .097)], [(.06, .0155), (.13, .0235), (.178, .035), (.21, .0475), (.23, .058), (.248, .0715), (.262, .086), (.274, .0945)], OR, BRASS, 28, .014)
    mouth(f, .2772, .098, .032, [(.02, 0), (.02, .0145), (.11, .022), (.11, 0)])
    f.turned("stem-wear", B, [(-.092, 0), (-.092, .0172), (-.004, .0198), (-.004, 0)], OR, WORN, rank(-.2398, .0198, .949))
    f.board("dent", "bell-dent", [(-.021, -.006), (-.01, -.023), (.01, -.022), (.019, 0), (.01, .023), (-.01, .022)], -.0125, -.0085, OR, WORN, (3.3235, -.05, .62), d3=False)
    bruise(f, skin, [(.211, 125), (.219, 108), (.238, 99), (.256, 106), (.264, 125), (.256, 144), (.238, 151), (.219, 142)], 28, .014, .0012, .0012)
    drawn = decisions(
        ("The same picture redrawn for 12 mm of height: the mustard bell with its orange bruise on a dark tripod, the teal slide as a wide open U with an orange head and a mustard bow, the mustard hook of the tuning bow, and the orange, cream and mustard layers of the case.", "Dasselbe Bild für 12 mm Höhe neu gezeichnet: das senfgelbe Schallstück mit seinem orangen Fleck auf dunklem Dreibein, der petrolfarbene Zug als weit offenes U mit orangem Kopf und senfgelbem Bogen, der senfgelbe Haken des Stimmbogens und die orange, cremefarbene und senfgelbe Schicht des Koffers."),
        ("Envelope kept. Slide tubes 24 to 21 mm instead of 15 mm, neck 21 mm, tuning bow 21 to 26 mm, sleeves 28 to 32 mm, legs 26 to 20 mm with 32 mm feet, braces 20 mm; the slide keeps its true spacing of 98 mm, so the gap stays open; band 22 mm, latches 56 x 70 mm; pen 0.1 mm.", "Hüllmass gehalten. Zugrohre 24 bis 21 mm statt 15 mm, Hals 21 mm, Stimmbogen 21 bis 26 mm, Hülsen 28 bis 32 mm, Beine 26 bis 20 mm mit Füssen von 32 mm, Stützen 20 mm; der Zug behält seinen wahren Abstand von 98 mm, die Lücke bleibt also offen; Band 22 mm, Verschlüsse 56 x 70 mm; Stift 0,1 mm."),
        ("Hub and mast are one post, ferrules belong to the bow. Kept traces, enlarged: the dent 40 x 46 mm, the bare bands on neck and stem 88 to 95 mm long, the tear 78 x 56 mm, sticker ghost and lid scuff.", "Nabe und Mast sind ein Pfosten, die Zwingen gehören zum Bogen. Bewahrte Spuren, vergrössert: die Beule 40 x 46 mm, die blanken Bänder an Hals und Stiel 88 bis 95 mm lang, der Riss 78 x 56 mm, Klebergeist und Schürfstelle am Deckel."),
        ("Clamp screw, slide knob, water key, bell receiver, tuning brace, hinges, foam rests, case feet and the scuff at the bell end.", "Klemmschraube, Zugknauf, Wasserklappe, Schallstückaufnahme, Stimmbogenstütze, Scharniere, Schaumauflagen, Kofferfüsse und die Schürfstelle am Schallstückende."))
    modelled = decisions(
        ("The coarser cut-out in the round: hollow bell with orange lining and pressed dent, open slide loop, tripod, and the case as a hollow tray under a hollow lid.", "Der gröbere Scherenschnitt als Körper: hohles Schallstück mit oranger Auskleidung und eingedrückter Beule, offene Zugschlaufe, Dreibein und der Koffer als hohle Wanne unter hohlem Deckel."),
        ("The thickenings of the drawing apply unchanged; case walls are 15 mm, bottom and lid top 16 mm.", "Die Verdickungen der Zeichnung gelten unverändert; Kofferwände 15 mm, Boden und Deckelplatte 16 mm."),
        ("Walls, band and lid rim are one hollow ring each; the dent is 14 mm deep, the skin 2.5 to 3 mm thick; the marks are plates 3 to 4.5 mm thick.", "Wände, Band und Deckelrand sind je ein hohler Ring; die Beule ist 14 mm tief, die Haut 2,5 bis 3 mm dick; die Spuren sind 3 bis 4,5 mm dicke Platten."),
        ("The parts left out of the drawing have no solid.", "Die in der Zeichnung weggelassenen Teile haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    f.turned("post", S, [(.14, 0), (.14, .022), (.16, .03), (.19, .03), (.215, .019), (.64, .017), (.64, 0)], BB, STEEL, rank(-.25, .03, .64))
    f.turned("bell-cone", PEG, [(.12, 0), (.12, .018), (.146, .033), (.165, .032), (.21, .0145), (.3, .0125), (.3, 0)], BB, RUBBER, rank(-.253, .033, .7))
    for tag, order in LEGS:
        f.turned(f"leg-{tag}", f"leg-{tag}", [(0, 0), (0, .019), (.288, .0165), (.288, 0)], BB, STEEL, order)
    out, inn = [(0, -.14), (.6, -.14), (.9, -.1), (.9, .1), (.6, .14), (0, .14)], [(.03, -.11), (.598, -.11), (.87, -.0738), (.87, .0738), (.598, .11), (.03, .11)]
    f.board("case-floor", C, inn, 0, .036, TE, FOAM, rank(.2, .51, .036))
    tray(f, "case-wall", out, inn, 0, .15, [OR], TOLEX, ring=True)
    f.slab("handle", C, [(-.045, .078), (.105, .078), (.09, .122), (-.03, .122)], .14, .171, BB, PVC, rank(.14, .105, .122))
    tray(f, "lid-wall", out, inn, 0, .07, [MU], TOLEX, lid=True, ring=True)
    f.board("lid-top", L, [(u - .025, w - .14) for u, w in out], .07, .1, MU, TOLEX, rank(.17, .54, .25))
    for tag, z in [("a", -.122), ("b", -.22)]:
        f.path(f"inner-{tag}", I, [(.125, .8, z, .0125), (.125, .14, z, .0125)], MU, CHROME, rank(z - .0125, .1375, .775))
        f.path(f"sleeve-{tag}", I, [(.125, .863, z, .0195), (.125, .78, z, .0185)], OR, NICKEL, rank(z - .0195, .1445, .863))
        f.path(f"outer-{tag}", O, [(.125, .779, z, .0165), (.125, .13, z, .015)], TE, NICKEL, rank(z - .0165, .1415, .779))
    f.path("inner-brace", I, [(.125, .822, -.208, .0165), (.125, .822, -.134, .0165)], OR, NICKEL, rank(-.208, .1415, .8385))
    pipe(f, "slide-bow", O, X, [(.125, .165, -.122, .0185), (.125, .115, -.122, .0175)] + slide_bow(.108, .049, [(30, .0165), (60, .0165), (90, .0165), (120, .0165), (150, .0165)]) + [(.125, .115, -.22, .0175), (.125, .165, -.22, .0185)], MU, BRASS, rank(-.2385, .1435, .165))
    f.turned("mouthpiece", "mouthpiece", [(.014, 0), (.014, .0165), (.045, .0165), (.066, .0255), (.08, .0255), (.08, 0)], TE, SILVER, rank(-.1475, .1505, .917))
    pipe(f, "neck-and-bow", N, Z, [(.125, .857, -.22, .0145), (.125, 1.108, -.22, .0145)] + tuning_bow(1.108, [(30, .0148), (60, .0152), (90, .0156), (120, .0162), (150, .0168)]) + [(0, 1.108, -.22, .0174), (0, 1.03, -.22, .0174)], MU, BRASS, rank(-.2374, .1395, 1.186))
    f.path("neck-wear", N, [(.125, .92, -.22, .0178), (.125, 1.02, -.22, .0178)], OR, WORN, rank(-.2378, .1428, 1.02))
    f.path("bell-brace", N, [(.12, .885, -.22, .0165), (.012, .885, -.22, .0165)], TE, NICKEL, rank(-.2365, .12, .9015))
    skin = [(-.18, .0178), (.02, .0212), (.12, .0295), (.185, .046), (.23, .067), (.262, .0935), (.27, .1036), (.278, .1036)]
    f.turned("bell", B, [(-.18, 0)] + skin + [(.278, 0)], MU, BRASS, rank(-.3236, .1036, 1.037), d3=False)
    f.turned("bell", B, skin + [(.278, .099), (.262, .0885), (.23, .062), (.185, .041), (.12, .0245), (.02, .0162), (-.18, .0128)], MU, BRASS, 0, views=())
    f.turned("bell-lining", B, [(.08, .02), (.12, .0245), (.185, .041), (.23, .062), (.262, .0885), (.274, .0965), (.274, .0915), (.262, .0835), (.23, .057), (.185, .036), (.12, .0195), (.08, .015)], OR, BRASS, 0, views=())
    mouth(f, .2782, .095, .036, [(.04, 0), (.04, .015), (.12, .021), (.12, 0)])
    drawn = decisions(
        ("Six millimetres of height: a dark tripod with a mustard bell for a hat, the mustard hook over it, the teal U of the slide with an orange head and a mustard bow, and the long case in two layers, orange under mustard.", "Sechs Millimeter Höhe: ein dunkles Dreibein mit senfgelbem Schallstück als Hut, darüber der senfgelbe Haken, das petrolfarbene U des Zugs mit orangem Kopf und senfgelbem Bogen und der lange Koffer in zwei Schichten, orange unter senfgelb."),
        ("Envelope kept. Slide tubes 33 to 30 mm, neck and tuning bow 29 to 35 mm, legs 38 to 33 mm and shortened by 11 mm so that they stand on the floor, brace 33 mm, mouthpiece 51 mm wide; the slide keeps its spacing of 98 mm and an open gap of 65 mm; pen 0.1 mm.", "Hüllmass gehalten. Zugrohre 33 bis 30 mm, Hals und Stimmbogen 29 bis 35 mm, Beine 38 bis 33 mm und um 11 mm gekürzt, damit sie auf dem Boden stehen, Stütze 33 mm, Mundstück 51 mm breit; der Zug behält seinen Abstand von 98 mm und eine offene Lücke von 65 mm; Stift 0,1 mm."),
        ("Hub, mast, clamp and peg are one post, neck and tuning bow one hook, one brace stands for two, the handle is one dark wedge of 150 mm. One trace of use stays: the bare band on the neck, 100 mm long.", "Nabe, Mast, Klemme und Zapfen sind ein Pfosten, Hals und Stimmbogen ein Haken, eine Stütze steht für zwei, der Griff ist ein dunkler Keil von 150 mm. Eine Gebrauchsspur bleibt: das blanke Band am Hals, 100 mm lang."),
        ("Dent, stem band, tear, sticker, scuffs, closure band, latches, feet, tuning sleeves, grip brace and lid foam.", "Beule, Stielband, Riss, Kleber, Schürfstellen, Verschlussband, Verschlüsse, Füsse, Stimmhülsen, Griffstütze und Deckelschaum."))
    modelled = decisions(
        ("A small coloured model of the same shapes: the bell is a spun shell open at the bottom with an orange inside, the slide an open loop, the case a tray with a teal floor under a hollow lid.", "Ein kleines farbiges Modell derselben Formen: Das Schallstück ist eine unten offene Drehschale mit orangem Innern, der Zug eine offene Schlaufe, der Koffer eine Wanne mit petrolfarbenem Boden unter hohlem Deckel."),
        ("The thickenings of the drawing apply unchanged; case walls and lid top 30 mm, floor 36 mm, bell wall 5 mm with 5 mm of lining.", "Die Verdickungen der Zeichnung gelten unverändert; Kofferwände und Deckelplatte 30 mm, Boden 36 mm, Wand des Schallstücks 5 mm mit 5 mm Auskleidung."),
        ("Case walls and lid rim are one hollow ring each; mouthpiece solid, without a cup.", "Kofferwände und Deckelrand sind je ein hohler Ring; Mundstück voll, ohne Kessel."),
        ("The parts left out of the drawing have no solid.", "Die in der Zeichnung weggelassenen Teile haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    f.turned("post", S, [(.13, 0), (.13, .036), (.2, .03), (.62, .026), (.65, .036), (.7, .03), (.78, .018), (.78, 0)], BB, STEEL, rank(-.256, .036, .7))
    for tag, order in LEGS:
        f.turned(f"leg-{tag}", f"leg-{tag}", [(0, 0), (0, .03), (.274, .027), (.274, 0)], BB, STEEL, order)
    out = [(0, -.14), (.58, -.14), (.9, -.095), (.9, .095), (.58, .14), (0, .14)]
    f.board("case-tray", C, out, 0, .13, OR, TOLEX, rank(.17, .54, .13))
    f.board("case-lid", L, [(u - .025, w - .14) for u, w in out], -.02, .1, MU, TOLEX, rank(.17, .54, .25))
    for tag, z, top in [("a", -.122, .917), ("b", -.22, .863)]:
        f.path(f"inner-{tag}", I, [(.125, top, z, .026), (.125, .8, z, .023), (.125, .16, z, .02)], OR, CHROME, rank(z - .02, .1495, .775))
    pipe(f, "outer-slide", O, X, [(.125, .779, -.122, .0255), (.125, .11, -.122, .0245)] + slide_bow(.11, .049, [(35, .0245), (90, .0245), (145, .0245)]) + [(.125, .11, -.22, .0245), (.125, .779, -.22, .0255)], TE, NICKEL, rank(-.2455, .1505, .779))
    pipe(f, "neck-and-bow", N, Z, [(.125, .85, -.22, .025), (.125, 1.1, -.22, .025)] + tuning_bow(1.1, [(35, .025), (90, .025), (145, .025)]) + [(0, 1.1, -.22, .025), (0, 1, -.22, .026)], MU, BRASS, rank(-.246, .15, 1.1875))
    f.turned("bell", B, [(-.15, 0), (-.15, .0265), (.06, .032), (.16, .046), (.225, .073), (.262, .1036), (.277, .1036), (.277, 0)], MU, BRASS, rank(-.3236, .1036, 1.007))
    f.turned("bell-mouth", B, [(.277, 0), (.277, .086), (.283, .086), (.283, 0)], OR, BRASS, (3.32, .1, .58))
    drawn = decisions(
        ("A sign of 2.4 mm height in four inks: dark tripod, mustard bell and hook, the teal slide with its orange head beside them, and the case as an orange bar under a mustard one.", "Ein Zeichen von 2,4 mm Höhe in vier Farben: dunkles Dreibein, senfgelbes Schallstück mit Haken, daneben der petrolfarbene Zug mit orangem Kopf und der Koffer als oranger Balken unter einem senfgelben."),
        ("Envelope kept. Slide tubes widened from 15 to 50 mm, neck and tuning bow to 50 mm, legs to 60 to 54 mm and shortened by 25 mm, post to 52 to 72 mm; the slide keeps its spacing of 98 mm, so a gap of 48 mm stays open; pen 0.1 mm.", "Hüllmass gehalten. Zugrohre von 15 auf 50 mm verbreitert, Hals und Stimmbogen auf 50 mm, Beine auf 60 bis 54 mm und um 25 mm gekürzt, Pfosten auf 52 bis 72 mm; der Zug behält seinen Abstand von 98 mm, eine Lücke von 48 mm bleibt also offen; Stift 0,1 mm."),
        ("Post and bell cone are one part, each inner tube carries its sleeve, the higher one also the mouthpiece; tray and lid are plain blocks with the coffin outline.", "Pfosten und Schallstückkegel sind ein Teil, jedes Innenrohr trägt seine Hülse, das höhere auch das Mundstück; Wanne und Deckel sind schlichte Blöcke mit dem Sargumriss."),
        ("All braces, bands, sleeves, handle, fittings and traces of use.", "Alle Stützen, Bänder, Hülsen, Griff, Beschläge und Gebrauchsspuren."))
    modelled = decisions(
        ("Twelve solids that repeat the drawing: post, three legs, two case blocks, two inner tubes, slide loop, hook, bell and its orange mouth.", "Zwölf Volumen, die die Zeichnung wiederholen: Pfosten, drei Beine, zwei Kofferblöcke, zwei Innenrohre, Zugschlaufe, Haken, Schallstück und seine orange Mündung."),
        ("The widenings of the drawing apply unchanged.", "Die Verbreiterungen der Zeichnung gelten unverändert."),
        ("Bell and case are filled; the mouth is a disc 6 mm proud of the rim plane.", "Schallstück und Koffer sind voll; die Mündung ist eine Scheibe, 6 mm vor der Randebene."),
        ("The parts left out of the drawing have no solid.", "Die in der Zeichnung weggelassenen Teile haben kein Volumen."))
    f.write(drawn, modelled)


for scale in (s50, s100, s200, s500):
    scale()
