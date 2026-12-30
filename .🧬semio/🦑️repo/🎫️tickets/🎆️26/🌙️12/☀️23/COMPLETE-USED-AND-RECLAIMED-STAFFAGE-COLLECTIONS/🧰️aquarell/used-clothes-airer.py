"""🧺 Used folding clothes airer beside its laundry basket, in aquarell at 1:50, 1:100, 1:200 and 1:500: the white tubes as pale neutral brush lines, the rails as loose blue strokes without a line, the yellowed hinges as ochre knuckles, the basket as a pale green tub with the full green pooled low on the shadow side, and the linen in alizarin, ultramarine and ochre. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, text, soft, cut, flowing
from garden import Garden, orient

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT, B = "🪑️objects/used-clothes-airer", "ground", "basket"
ST, WI, PL, PB = "steel-coated", "wire-pvc", "pp-yellowed", "pp-basket"
EP, FP = (E_, P_), (F_, P_)
T1, T2, T3, G1, G2, PC = "tea-towel-1", "tea-towel-2", "tea-towel-3", "guest-towel-1", "guest-towel-2", "pillowcase"
INK = {"tube": (ST, "neutral-tint-pale", .9), "tube2": (ST, "neutral-tint", .6), "leg": (ST, "neutral-tint", .42), "rail": (WI, "shadow-blue", .85), "fit": (PL, "yellow-ochre-pale", .92), "fit2": (PL, "yellow-ochre", .7),
       "tub": (PB, "sap-green-pale", .88), "tub2": (PB, "sap-green", .66), "core": (PB, "sepia", .5), "paper": (PB, "paper", .95), "tape": ("cloth-tape", "neutral-tint", .55), "rivet": ("zinc-steel", "neutral-tint", .6),
       "peg": ("beech-peg", "burnt-sienna", .7), "rust": ("rust", "burnt-sienna", .7),
       "tea": ("cotton-woven", "alizarin-pale", .88), "tea2": ("cotton-woven", "alizarin", .62), "terry": ("cotton-terry", "ultramarine-pale", .9), "terry2": ("cotton-terry", "ultramarine", .58), "pillow": ("cotton-percale", "yellow-ochre-pale", .9), "pillow2": ("cotton-percale", "yellow-ochre", .62)}
ORDER = {G1: (1.0, 1.0, 16.1), PC: (1.2, 1.2, 16.4), T1: (1.4, 1.4, 16.0), T2: (1.6, 1.8, 16.2), T3: (1.8, 1.6, 16.6), G2: (2.0, 2.0, 16.8)}
NOTES = text("Used folding clothes airer, folded and leaning on the laundry basket it came with, painted wet: white tubes as pale neutral brush lines, the rails as loose blue strokes, yellowed hinges as ochre knuckles, the basket as a pale green tub with full green pooled low on the shadow side, tea towels in alizarin, terry towels in ultramarine, the pillowcase in ochre. The colours of basket and linen are chosen by the hand; the realistic asset names none.",
             "Gebrauchter Wäscheständer, zusammengeklappt an den Wäschekorb gelehnt, mit dem er kam, nass gemalt: weisse Rohre als helle neutrale Pinsellinien, die Drähte als lockere blaue Striche, vergilbte Gelenke als Ockerknöchel, der Korb als helle grüne Wanne mit vollem Grün unten auf der Schattenseite, Geschirrtücher in Alizarin, Frotteetücher in Ultramarin, der Kissenbezug in Ocker. "
             "Die Farben von Korb und Wäsche hat die Hand gewählt; das realistische Modell nennt keine.")


def pipe(p, id, bone, ink, r, *points, role="body", closed=False):
    """🚿 The model of a bent tube through points (along, off, across) of its bone: 18 facets round, mitred at every point, so it neither twists nor shows a crease along its length, and one body for a whole bent frame, so no joint is drawn."""
    material, swatch, tone = p.palette[ink]
    minus, plus, times = lambda a, b: [i - j for i, j in zip(a, b)], lambda a, b: [i + j for i, j in zip(a, b)], lambda a, k: [i * k for i in a]
    dot, cross = lambda a, b: sum(i * j for i, j in zip(a, b)), lambda a, b: [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    unit = lambda a: times(a, 1 / math.sqrt(dot(a, a)))
    count, around = len(points), 18
    ways = [unit(minus(points[(i + 1) % count], points[i])) for i in range(count if closed else count - 1)]
    up = [0, 1, 0] if max(abs(way[1]) for way in ways) < .8 else [0, 0, 1]
    vertices, triangles = [], []
    for i, at in enumerate(points):
        ahead = ways[i] if closed or i < count - 1 else ways[-1]
        behind = ways[i - 1] if closed or i else ways[0]
        plane = unit(plus(ahead, behind))
        across = unit(cross(up, plane))
        deep = unit(cross(plane, across))
        mitre = 1 / dot(plane, ahead)
        vertices += [plus(at, plus(times(across, r * mitre * math.cos(2 * math.pi * k / around)), times(deep, r * math.sin(2 * math.pi * k / around)))) for k in range(around)]
    for row in range(count if closed else count - 1):
        a, b = row * around, (row + 1) % count * around
        for k in range(around):
            n = (k + 1) % around
            triangles += [[a + k, a + n, b + n], [a + k, b + n, b + k]]
    if not closed:
        first, last = len(vertices), len(vertices) + 1
        vertices += [list(points[0]), list(points[-1])]
        for k in range(around):
            n = (k + 1) % around
            triangles += [[first, n, k], [last, (count - 1) * around + k, (count - 1) * around + n]]
    p.add({"id": id, "kind": "polyhedron", "bone": bone, "material": material, "role": role, "tone": tone, "swatch": swatch, "vertices": [[round(c, 6) for c in q] for q in vertices], "triangles": triangles})


def line(p, id, bone, ink, r, *points, role="body", over=0.0, views=ALL, tips=False, solid=True):
    """🖌️ One brush line through points (along, off, across) of its bone, `r` half as wide, painted in the order of its nearest point; `over` lifts a touch above the line it lies on, `solid=False` leaves the model to the one `pipe` of the bent frame."""
    material, swatch, tone = p.palette[ink]
    spots = [p.world(bone, q) for q in points]
    z = (20 + 10 * max(-q[2] for q in spots) + over, 20 + 10 * max(q[0] for q in spots) + over, 20 + 10 * max(q[1] for q in spots) + over)
    p.tube(id, bone, [(*q, r, r) for q in points], swatch, material, tone, z, views=views, solid=False, role=role, tips=tips)
    if solid: pipe(p, id, bone, ink, r, *points, role=role)


def cloth(p, bone, ink, rows, name=None, role="body", over=0.0, views=ALL, solid=True):
    """👕 A piece of linen lying in the basket: rows (z, middle x, height, half length, half thickness) from the lower hem to the rail, so the hems sway and the piece hangs with them after its quarter turn."""
    material, swatch, tone = p.palette[ink]
    f = p.s.bones[bone]["frame"]
    turned = orient([[f[a][0], f[a][1], f[a][2]] for a in "uvw"])
    name = name or bone
    if len(rows) > 2: rows = flowing(rows, 3)
    sections = [(*p.local(bone, (x, y, z)), half, thick, 9 if role == "body" or len(rows) < 4 or name == bone or "paper" in name else 3) for z, x, y, half, thick in rows]
    p._loft(name, bone, sections, turned, swatch, tone, tuple(o + over for o in ORDER[bone]), role, views)
    if solid:
        p.add(soft(name, bone, material, swatch, sections, rot=turned, role=role, tone=tone))


def linen(p, bone, ink, rows, touches=(), role="body"):
    """🧦 One piece with bare paper under it, so nothing behind shines through, and its second touches."""
    for k in (1, 2):
        cloth(p, bone, "paper", rows, f"{bone}-paper-{k}", "texture", -0.02 + 0.005 * k, solid=False)
    cloth(p, bone, ink, rows, role=role)
    for k, touch in enumerate(touches, 1):
        cloth(p, bone, ink + "2", touch, f"{bone}-touch-{k}", "texture", 0.02 * k, views=EP)


def skin(p, id, ink, rows, role="texture"):
    """🌊 A thin shade body that follows a leaning wall of the basket: level rows (x, y, z, half x, half z), only in the model."""
    material, swatch, tone = p.palette[ink]
    f = p.s.bones[B]["frame"]
    turned = orient([[f[a][0], -f[a][2], f[a][1]] for a in "uvw"])
    p.add(soft(id, B, material, swatch, [(*p.local(B, q[:3]), *q[3:], 3) for q in rows], rot=turned, role=role, tone=tone))


def tub(p, id, ink, outline, lo, hi, wall=None, taper=None, role="body"):
    """🧺 A slice of the basket: the outline (left, ahead) pushed up from lo to hi, hollow where `wall` gives the inner outline as factors."""
    material, swatch, tone = p.palette[ink]
    more = {"holes": [[[round(w * wall[0], 5), round(u * wall[1], 5)] for w, u in outline]]} if wall else {}
    p.add(cut(id, B, material, swatch, outline, "zx", lo, hi, role=role, tone=tone, **more, **({"taperTo": taper} if taper else {})))


def corners(*placed):
    """🫓 The outline (left, ahead) of a tub through four placed corners (left, ahead, radius), each bent in five soft steps, so that its wall turns without a crease."""
    out = []
    for i, (w, u, r) in enumerate(placed):
        sw, su = (1 if w > 0 else -1), (1 if u > 0 else -1)
        steps = [math.radians(22.5 * k) for k in range(5)]
        bend = [(round(w - sw * r * (1 - math.cos(a)), 5), round(u - su * r * (1 - math.sin(a)), 5)) for a in steps]
        out += bend if sw * su > 0 else bend[::-1]
    return out


def bottom(p, points, thick):
    """🟢 The full green pooled on the floor of the basket under the lit wall: one outline (ahead, left) for the plan and the model."""
    paint(p, P_, "basket-pool", "tub2", points, 15.1, "texture")
    tub(p, "basket-pool", "tub2", [(round(z - .0665, 5), round(x + .16, 5)) for x, z in reversed(points)], .0005, thick, role="texture")


def paint(p, view, id, ink, points, z, role="body", bone=B, **more):
    """💧 A flat wash in the ink of the palette."""
    _, swatch, tone = p.palette[ink]
    p.s.wash(view, id, bone, points, swatch, tone, z, role=role, **more)


def shut(p, view, points, z):
    """📄 Three layers of bare paper under the basket wall, which hides the linen inside."""
    for k in (1, 2, 3):
        paint(p, view, f"basket-paper-{k}", "paper", points, z + 0.01 * k, "texture")


def grounds(s, e, f, pl):
    s.ground(E_, "ground", ROOT, e)
    s.ground(F_, "ground", ROOT, f)
    s.ground(P_, "ground", ROOT, pl)


def s50(p):
    s = p.s
    wall = [(-.478, .27, K), (-.3, .268), (-.03, .271), (.158, .27, K), (.157, .257, K), (.149, .255, K), (.135, .13), (.117, .001, K), (-.05, .003), (-.28, 0), (-.437, .001, K), (-.453, .13), (-.469, .255, K), (-.477, .257, K)]
    shut(p, E_, wall, 3)
    paint(p, E_, "basket", "tub", wall, 4)
    paint(p, E_, "basket-shade", "tub2", [(.139, .205), (.125, .1), (.109, .012), (.0, .01), (-.17, .013), (-.27, .012), (-.15, .035), (-.02, .056), (.06, .1), (.108, .17)], 4.1, "texture")
    paint(p, E_, "basket-lip", "tub2", [(-.462, .254), (-.2, .25), (.143, .254), (.141, .242), (.02, .24), (-.2, .243), (-.4, .246)], 4.2, "texture")
    for k, (x, lo, hi) in enumerate(((-.36, .07, .2), (-.27, .062, .205), (-.17, .068, .2), (-.075, .064, .206), (.02, .07, .2))):
        s.pencil(E_, f"slot-{k + 1}", B, [(x, hi), (x + .003 * (1 if x > -.17 else -1), (lo + hi) / 2), (x - .004 * (1 if x > -.17 else -1), lo)], 4.3)
    side = [(-.1515, .27, K), (.06, .267), (.2845, .27, K), (.283, .257, K), (.274, .255, K), (.265, .13), (.2545, .001, K), (.07, .003), (-.1215, .001, K), (-.132, .13), (-.142, .255, K), (-.15, .257, K)]
    shut(p, F_, side, 22)
    paint(p, F_, "basket", "tub", side, 22.1)
    paint(p, F_, "basket-shade", "tub2", [(.267, .2), (.258, .1), (.247, .012), (.14, .01), (.01, .013), (.1, .035), (.17, .07), (.215, .13), (.24, .185)], 22.2, "texture")
    paint(p, F_, "basket-lip", "tub2", [(-.136, .254), (.06, .25), (.27, .254), (.268, .243), (.15, .241), (-.05, .244)], 22.25, "texture")
    paint(p, F_, "grip", "core", [(.005, .222), (.012, .232), (.066, .234), (.121, .231), (.128, .221), (.12, .211), (.065, .209), (.013, .211)], 22.3, "texture")
    for k, (x, lo, hi) in enumerate(((-.04, .062, .185), (.03, .07, .18), (.1, .064, .186))):
        s.pencil(F_, f"slot-{k + 1}", B, [(x, hi), (x + .002, (lo + hi) / 2), (x + .003, lo)], 22.35)
    brim = [(-.478, -.09), (-.476, .22), (-.462, .264), (-.42, .283), (-.3, .2845), (-.06, .283, K), (-.056, .278, K), (-.014, .2775, K), (-.01, .283, K), (.1, .2835), (.14, .266), (.157, .222), (.158, .06), (.156, -.09), (.142, -.132), (.1, -.15), (-.16, -.1515), (-.42, -.15), (-.462, -.131)]
    well = [(-.462, -.08), (-.461, .215), (-.448, .252), (-.41, .267), (-.16, .2685), (.09, .267), (.127, .252), (.142, .213), (.142, .065), (.14, -.08), (.127, -.119), (.09, -.134), (-.16, -.1355), (-.41, -.134), (-.448, -.118)]
    paint(p, P_, "basket-well", "tub", well, 15, "texture")
    s.pencil(P_, "basket-floor", B, [(-.43, -.07), (-.432, .2), (-.42, .232), (-.38, .244), (-.16, .247), (.06, .243), (.1, .23), (.112, .19), (.11, .06), (.111, -.06), (.1, -.097), (.06, -.11), (-.16, -.112), (-.38, -.109), (-.42, -.096)], 15.2, closed=True)
    bottom(p, [(-.43, -.05), (-.432, .2), (-.42, .232), (-.38, .244), (-.16, .247), (.05, .243), (.085, .23), (.03, .212), (-.12, .2), (-.25, .188), (-.335, .16), (-.372, .09), (-.392, .01)], .005)
    paint(p, P_, "basket", "tub", brim, 18, holes=(well,))
    s.pencil(P_, "cable-tie", B, [(-.33, .291), (-.327, .275), (-.331, .26)], 18.2)
    outer = [(.21, .25), (.206, .277), (.192, .297), (.17, .309), (.14, .311), (-.14, .31), (-.171, .308), (-.193, .296), (-.206, .276), (-.21, .248), (-.209, -.249), (-.205, -.277), (-.192, -.297), (-.17, -.309), (-.14, -.31), (.14, -.311), (.171, -.308), (.192, -.296), (.206, -.276), (.211, -.249)]
    tub(p, "basket-wall", "tub", outer, 0, .258, (.965, .977), [.894, 1])
    tub(p, "basket-floor", "tub", [(w * .87, u * .875) for w, u in outer], 0, .003)
    tub(p, "basket-lip", "tub2", [(w * 1.014, u * 1.01) for w, u in outer], .242, .254, (.955, .967), role="texture")
    tub(p, "basket-rim", "tub", [(.218, .1), (.213, .104), (.2125, .146), (.218, .15), (.218, .252), (.212, .283), (.196, .306), (.172, .317), (.14, .318), (-.14, .318), (-.173, .316), (-.197, .305), (-.212, .282), (-.218, .25), (-.217, -.25), (-.212, -.283), (-.196, -.306), (-.171, -.317), (-.14, -.318), (.14, -.318), (.173, -.316), (.197, -.305), (.213, -.282), (.218, -.25)], .254, .27, (.93, .95))
    skin(p, "shade-side", "tub2", [(-.04, .012, -.1225, .14, .004), (.0, .04, -.1255, .1, .004), (.05, .09, -.131, .062, .004), (.085, .14, -.1365, .034, .004), (.112, .19, -.142, .012, .003)])
    skin(p, "shade-front", "tub2", [(.118, .012, .14, .004, .1), (.1225, .045, .165, .004, .078), (.13, .09, .203, .004, .045), (.137, .14, .23, .004, .024), (.1445, .185, .247, .003, .009)])
    skin(p, "grip", "core", [(.1495, .21, .0665, .003, .05), (.1505, .216, .0665, .004, .06), (.152, .226, .0665, .004, .06), (.153, .232, .0665, .003, .05)])
    linen(p, T1, "tea", [(-.108, -.161, .007, .244, .0035), (-.1, -.16, .008, .249, .0045), (.0, -.158, .006, .246, .004), (.1, -.161, .008, .25, .0045), (.24, -.16, .007, .247, .004)],
          [[(-.075, -.16, .007, .245, .0065), (-.063, -.158, .007, .246, .0065)], [(-.052, .012, .007, .02, .005), (-.03, .008, .007, .036, .006), (.05, .036, .007, .024, .0065), (.14, .03, .007, .012, .006), (.225, .05, .007, .003, .005)]])
    linen(p, G1, "terry", [(-.027, -.241, .015, .146, .005), (-.02, -.24, .015, .15, .0065), (.09, -.238, .014, .147, .006), (.17, -.241, .016, .15, .0065), (.221, -.24, .015, .148, .006)],
          [[(-.014, -.15, .015, .012, .007), (.01, -.14, .015, .026, .0085), (.07, -.136, .015, .019, .009), (.14, -.146, .015, .01, .008), (.2, -.138, .015, .003, .007)]])
    linen(p, T2, "tea", [(-.108, -.159, .024, .247, .0035), (-.1, -.16, .023, .25, .0045), (.02, -.162, .025, .246, .004), (.12, -.159, .023, .249, .0045), (.24, -.16, .024, .248, .004)],
          [[(-.078, -.16, .024, .246, .0065), (-.067, -.161, .024, .245, .0065)], [(-.052, -.159, .024, .246, .006), (-.046, -.16, .024, .245, .006)], [(-.034, -.02, .024, .012, .005), (-.01, -.012, .024, .03, .006), (.07, .022, .024, .021, .0065), (.15, .056, .024, .01, .006), (.215, .064, .024, .003, .005)]])
    linen(p, PC, "pillow", [(-.063, -.189, .031, .195, .004), (-.055, -.19, .031, .2, .0055), (.06, -.192, .03, .197, .005), (.15, -.189, .032, .2, .0055), (.236, -.19, .031, .198, .005)],
          [[(-.05, -.1, .031, .03, .006), (-.03, -.07, .031, .052, .0075), (.02, -.034, .031, .036, .008), (.1, -.026, .031, .016, .0075), (.19, -.034, .031, .004, .006)]])
    linen(p, T3, "tea", [(-.108, -.16, .038, .246, .0035), (-.1, -.161, .038, .25, .0045), (.01, -.158, .037, .247, .004), (.13, -.16, .039, .249, .0045), (.241, -.159, .038, .246, .004)],
          [[(-.072, -.16, .038, .245, .0065), (-.058, -.159, .038, .246, .0065)], [(-.044, .02, .038, .016, .005), (-.02, .018, .038, .034, .006), (.05, .046, .038, .026, .0065), (.14, .05, .038, .011, .006), (.22, .036, .038, .003, .005)]])
    linen(p, G2, "terry", [(-.087, -.089, .047, .147, .005), (-.08, -.09, .047, .15, .0065), (.02, -.092, .046, .146, .006), (.11, -.089, .048, .149, .0065), (.161, -.09, .047, .148, .006)],
          [[(-.072, .005, .047, .014, .007), (-.05, .01, .047, .03, .0085), (.01, .026, .047, .021, .009), (.08, .024, .047, .01, .008), (.142, .036, .047, .003, .007)]])
    for side, w in (("l", 1), ("r", -1)):
        line(p, f"leg-b-side-{side}", "leg-b", "tube", .01, (-.529, 0, .221 * w), (-.2, .002, .223 * w), (.2, -.002, .219 * w), (.529, 0, .221 * w), solid=False)
        line(p, f"leg-a-side-{side}", "leg-a", "tube", .01, (-.015, 0, .243 * w), (.35, .002, .245 * w), (.75, -.002, .241 * w), (1.088, 0, .243 * w), solid=False)
        line(p, f"frame-side-{side}", "airer", "tube", .01, (-.48, 0, .265 * w), (-.15, .002, .267 * w), (.2, -.002, .2635 * w), (.48, 0, .265 * w), solid=False)
        line(p, f"wing-a-arm-{side}", "wing-a", "tube", .008, (0, .01, .257 * w), (.18, .011, .259 * w), (.345, .01, .257 * w), solid=False)
        line(p, f"wing-b-arm-{side}", "wing-b", "tube", .008, (0, -.01, .257 * w), (.17, -.011, .255 * w), (.345, -.01, .257 * w), solid=False)
        line(p, f"hinge-a-{side}", "wing-a", "fit", .019, (0, 0, .247 * w), (.001, 0, .265 * w), (0, 0, .283 * w), over=.2)
        line(p, f"hinge-b-{side}", "wing-b", "fit", .019, (0, 0, .247 * w), (-.001, 0, .265 * w), (0, 0, .283 * w), over=.2)
        line(p, f"hinge-a-touch-{side}", "wing-a", "fit2", .0075, (.009, .011, .252 * w), (.01, .012, .279 * w), role="texture", over=.3)
        line(p, f"hinge-b-touch-{side}", "wing-b", "fit2", .0075, (-.009, -.011, .252 * w), (-.01, -.012, .279 * w), role="texture", over=.3)
        line(p, f"saddle-{side}", "airer", "fit", .017, (-.36, -.03, .254 * w), (-.359, -.008, .256 * w), (-.36, .012, .254 * w), over=.15)
        line(p, f"catch-{side}", "leg-b", "fit", .0085, (.515, .002, .221 * w), (.545, .015, .222 * w), (.55, .018, .235 * w), (.55, .0185, .27 * w), over=.1)
        line(p, f"rivet-{side}", "leg-a", "rivet", .0075, (.559, 0, .212 * w), (.559, 0, .254 * w), role="texture", over=.12)
        line(p, f"sleeve-b-{side}", "leg-b", "fit", .013, (-.559, 0, .095 * w), (-.56, 0, .135 * w), (-.559, 0, .175 * w), over=.1)
    line(p, "leg-b-floor", "leg-b", "tube", .01, (-.529, 0, -.221), (-.55, 0, -.212), (-.559, 0, -.19), (-.56, 0, 0), (-.559, 0, .19), (-.55, 0, .212), (-.529, 0, .221), solid=False)
    line(p, "leg-a-floor", "leg-a", "tube", .01, (1.088, 0, -.243), (1.109, 0, -.234), (1.118, 0, -.212), (1.119, 0, 0), (1.118, 0, .212), (1.109, 0, .234), (1.088, 0, .243), solid=False)
    line(p, "sleeve-a-l", "leg-a", "fit", .013, (1.118, 0, .115), (1.119, 0, .155), (1.118, 0, .195), over=.1)
    line(p, "sleeve-a-tape", "leg-a", "tape", .013, (1.118, 0, -.195), (1.119, 0, -.155), (1.118, 0, -.115), role="texture", over=.1)
    line(p, "tape-wrap", "leg-a", "tape", .0125, (.3, 0, -.244), (.33, 0, -.244), (.362, 0, -.244), role="texture", over=.1)
    line(p, "leg-a-shade", "leg-a", "tube2", .006, (1.124, -.004, -.09), (1.126, -.004, .0), (1.124, -.004, .09), role="texture", over=.1, tips=True)
    line(p, "leg-a-side-shade", "leg-a", "tube2", .0055, (.86, -.005, -.248), (.96, -.006, -.249), (1.07, -.005, -.248), role="texture", over=.1, tips=True)
    line(p, "frame-shade", "airer", "tube2", .0055, (.08, -.005, -.271), (.25, -.006, -.27), (.44, -.005, -.271), role="texture", over=.05, tips=True)
    line(p, "frame-end-a", "airer", "tube", .01, (-.48, 0, -.265), (-.501, 0, -.256), (-.51, 0, -.235), (-.512, 0, 0), (-.51, 0, .235), (-.501, 0, .256), (-.48, 0, .265), solid=False)
    line(p, "frame-end-b", "airer", "tube", .01, (.48, 0, -.265), (.501, 0, -.256), (.51, 0, -.235), (.511, 0, 0), (.51, 0, .235), (.501, 0, .256), (.48, 0, .265), solid=False)
    line(p, "wing-a-outer", "wing-a", "tube", .008, (.345, .01, -.257), (.363, .01, -.249), (.37, .01, -.232), (.371, .01, 0), (.37, .01, .232), (.363, .01, .249), (.345, .01, .257), solid=False)
    line(p, "wing-b-outer", "wing-b", "tube", .008, (.345, -.01, -.257), (.363, -.01, -.249), (.37, -.01, -.232), (.369, -.01, 0), (.37, -.01, .232), (.363, -.01, .249), (.345, -.01, .257), solid=False)
    line(p, "wing-a-rod", "wing-a", "tube2", .004, (.018, .01, -.254), (.019, .01, 0), (.018, .01, .254), role="texture")
    line(p, "wing-b-rod", "wing-b", "tube2", .004, (.018, -.01, -.254), (.017, -.01, 0), (.018, -.01, .254), role="texture")
    for k, (w, a, b, bow) in enumerate(((-.22, -.505, .503, -.014), (-.176, -.503, .505, .001), (-.132, -.506, .504, -.002), (-.088, -.504, .506, .001), (-.044, -.505, .504, -.001), (.0, -.503, .505, .002), (.044, -.506, .503, -.001), (.088, -.504, .505, .001), (.132, -.505, .504, -.002), (.176, -.504, .506, .001), (.22, -.506, .505, -.001))):
        line(p, f"rail-{k + 1}", "airer", "rail", .0045, (a, 0, w), (-.02, bow, w + .001), (b, 0, w), role="texture", views=EP)
    for k, (w, end) in enumerate(((-.198, .366), (-.154, .368), (-.11, .365), (-.066, .367), (-.022, .366), (.022, .368), (.066, .366), (.11, .367), (.198, .366))):
        line(p, f"wing-a-rail-{k + 1}", "wing-a", "rail", .0045, (.02, .01, w), (.19, .009, w - .001), (end, .01, w), role="texture", views=(P_,))
    for k, (w, end) in enumerate(((-.198, .367), (-.154, .366), (-.11, .368), (-.066, .366), (-.022, .367), (.022, .365), (.066, .368), (.11, .366), (.154, .367), (.198, .366))):
        line(p, f"wing-b-rail-{k + 1}", "wing-b", "rail", .0045, (.02, -.01, w), (.2, -.009, w + .001), (end, -.01, w), role="texture", views=FP)
    for k, (w, a) in enumerate(((.088, .462), (.176, .468), (.22, .455), (-.088, .465))):
        line(p, f"rust-{k + 1}", "airer", "rust", .0068, (a, 0, w), (.484, .001, w), (.503, 0, w), role="texture", views=EP, over=.1)
    for k, (u, w) in enumerate(((.3, .176), (.338, .177), (-.1, -.132))):
        line(p, f"peg-{k + 1}", "airer", "peg", .0065, (u, .008, w), (u + .002, -.03, w), (u - .001, -.064, w), role="texture", over=.1)
    pipe(p, "leg-b-frame", "leg-b", "tube", .01, (.529, 0, .221), (.2, -.002, .219), (-.2, .002, .223), (-.529, 0, .221), (-.55, 0, .212), (-.559, 0, .19), (-.56, 0, 0), (-.559, 0, -.19), (-.55, 0, -.212), (-.529, 0, -.221), (-.2, .002, -.223), (.2, -.002, -.219), (.529, 0, -.221))
    pipe(p, "leg-a-frame", "leg-a", "tube", .01, (-.015, 0, .243), (.35, .002, .245), (.75, -.002, .241), (1.088, 0, .243), (1.109, 0, .234), (1.118, 0, .212), (1.119, 0, 0), (1.118, 0, -.212), (1.109, 0, -.234), (1.088, 0, -.243), (.75, -.002, -.241), (.35, .002, -.245), (-.015, 0, -.243))
    pipe(p, "frame", "airer", "tube", .01, (-.48, 0, .265), (-.15, .002, .267), (.2, -.002, .2635), (.48, 0, .265), (.501, 0, .256), (.51, 0, .235), (.511, 0, 0), (.51, 0, -.235), (.501, 0, -.256), (.48, 0, -.265), (.2, -.002, -.2635), (-.15, .002, -.267), (-.48, 0, -.265), (-.501, 0, -.256), (-.51, 0, -.235), (-.512, 0, 0), (-.51, 0, .235), (-.501, 0, .256), closed=True)
    pipe(p, "wing-a-frame", "wing-a", "tube", .008, (0, .01, .257), (.18, .011, .259), (.345, .01, .257), (.363, .01, .249), (.37, .01, .232), (.371, .01, 0), (.37, .01, -.232), (.363, .01, -.249), (.345, .01, -.257), (.18, .011, -.259), (0, .01, -.257))
    pipe(p, "wing-b-frame", "wing-b", "tube", .008, (0, -.01, .257), (.17, -.011, .255), (.345, -.01, .257), (.363, -.01, .249), (.37, -.01, .232), (.369, -.01, 0), (.37, -.01, -.232), (.363, -.01, -.249), (.345, -.01, -.257), (.17, -.011, -.255), (0, -.01, -.257))
    grounds(s, [(-.6, 0), (-.2, .006), (.3, .002), (.8, 0), (.93, -.013), (.5, -.03), (-.1, -.025), (-.55, -.018)],
            [(-.33, 0), (.0, .006), (.3, 0), (.42, -.012), (.2, -.029), (-.15, -.026), (-.31, -.016)],
            [(-.5, -.3), (.1, -.31), (.6, -.3), (.79, -.235), (.87, -.2), (.86, -.29), (.72, -.35), (.4, -.375), (-.1, -.36)])


def s100(p):
    s = p.s
    wall = [(-.478, .27, K), (-.15, .266), (.158, .27, K), (.151, .25, K), (.136, .12), (.118, .001, K), (-.17, .004), (-.438, .001, K), (-.455, .13), (-.47, .25, K)]
    shut(p, E_, wall, 3)
    paint(p, E_, "basket", "tub", wall, 4)
    paint(p, E_, "basket-shade", "tub2", [(.13, .19), (.115, .06), (.1, .017), (-.08, .016), (-.25, .018), (-.1, .06), (.05, .11)], 4.1, "texture")
    s.pencil(E_, "lip", B, [(-.455, .243), (-.2, .24), (.02, .243)], 4.3)
    s.pencil(E_, "slot", B, [(-.31, .2), (-.314, .13), (-.306, .07)], 4.3)
    s.pencil(E_, "slot-2", B, [(-.13, .2), (-.131, .14), (-.127, .08)], 4.3)
    side = [(-.1515, .27, K), (.07, .266), (.2845, .27, K), (.276, .25, K), (.265, .12), (.254, .001, K), (.07, .004), (-.121, .001, K), (-.133, .13), (-.143, .25, K)]
    shut(p, F_, side, 22)
    paint(p, F_, "basket", "tub", side, 22.1)
    paint(p, F_, "basket-shade", "tub2", [(.257, .18), (.248, .07), (.236, .017), (.1, .016), (.0, .02), (.12, .06), (.21, .12)], 22.2, "texture")
    paint(p, F_, "grip", "core", [(-.0, .218), (.065, .235), (.133, .217), (.066, .202)], 22.3, "texture")
    s.pencil(F_, "slot", B, [(.0, .17), (.003, .12), (.005, .07)], 22.3)
    brim = [(-.478, -.08), (-.474, .22), (-.42, .283), (-.16, .2845), (.1, .282), (.156, .22), (.158, .06), (.154, -.09), (.1, -.15), (-.16, -.1515), (-.42, -.149)]
    well = [(-.452, -.07), (-.45, .205), (-.41, .258), (-.16, .26), (.09, .257), (.131, .205), (.132, .06), (.13, -.075), (.09, -.124), (-.16, -.127), (-.41, -.123)]
    paint(p, P_, "basket-well", "tub", well, 15, "texture")
    bottom(p, [(-.422, -.03), (-.425, .19), (-.38, .236), (-.16, .24), (.03, .236), (.07, .222), (-.06, .196), (-.23, .18), (-.33, .14), (-.375, .06)], .007)
    paint(p, P_, "basket", "tub", brim, 18, holes=(well,))
    outer = corners((.217, .316, .062), (-.217, .317, .058), (-.218, -.317, .064), (.218, -.316, .06))
    tub(p, "basket-wall", "tub", outer, 0, .27, (.935, .955), [.88, 1])
    tub(p, "basket-floor", "tub", [(w * .84, u * .85) for w, u in outer], 0, .003)
    skin(p, "shade-side", "tub2", [(-.06, .017, -.123, .15, .008), (.01, .06, -.128, .1, .009), (.07, .11, -.134, .055, .009), (.108, .17, -.141, .02, .007)])
    skin(p, "shade-front", "tub2", [(.118, .017, .13, .008, .105), (.125, .06, .175, .009, .07), (.133, .11, .218, .009, .036), (.142, .165, .243, .007, .014)])
    skin(p, "grip", "core", [(.147, .204, .0665, .006, .035), (.15, .215, .0665, .008, .062), (.153, .226, .0665, .008, .058), (.155, .234, .0665, .006, .03)])
    linen(p, T1, "tea", [(-.108, -.162, .01, .244, .005), (-.09, -.16, .01, .25, .008), (.08, -.157, .01, .246, .008), (.24, -.161, .01, .249, .007)],
          [[(-.075, -.16, .01, .243, .012), (-.052, -.158, .01, .244, .012)], [(-.034, .01, .01, .018, .01), (-.005, .016, .01, .036, .011), (.09, .04, .01, .02, .012), (.2, .044, .01, .005, .01)]])
    linen(p, G1, "terry", [(-.027, -.242, .016, .145, .006), (-.01, -.24, .016, .15, .009), (.1, -.237, .016, .146, .009), (.221, -.241, .016, .149, .008)],
          [[(-.01, -.15, .016, .016, .011), (.02, -.14, .016, .03, .013), (.09, -.14, .016, .018, .014), (.19, -.132, .016, .005, .011)]])
    linen(p, T2, "tea", [(-.108, -.158, .024, .246, .005), (-.09, -.16, .024, .25, .008), (.07, -.163, .024, .245, .008), (.24, -.159, .024, .249, .007)],
          [[(-.075, -.16, .024, .244, .012), (-.052, -.161, .024, .243, .012)], [(-.034, -.02, .024, .018, .01), (.0, -.004, .024, .034, .011), (.1, .036, .024, .018, .012), (.2, .058, .024, .005, .01)]])
    linen(p, PC, "pillow", [(-.063, -.188, .031, .194, .006), (-.045, -.19, .031, .2, .009), (.09, -.193, .031, .196, .009), (.236, -.189, .031, .199, .008)],
          [[(-.046, -.09, .031, .03, .011), (-.01, -.064, .031, .052, .013), (.07, -.036, .031, .028, .014), (.18, -.032, .031, .006, .011)]])
    linen(p, T3, "tea", [(-.108, -.161, .038, .245, .005), (-.09, -.16, .038, .25, .008), (.09, -.157, .038, .246, .008), (.241, -.16, .038, .248, .007)],
          [[(-.075, -.16, .038, .243, .012), (-.052, -.159, .038, .244, .012)], [(-.034, .02, .038, .02, .01), (.0, .024, .038, .038, .011), (.09, .046, .038, .022, .012), (.2, .036, .038, .005, .01)]])
    linen(p, G2, "terry", [(-.087, -.088, .048, .146, .006), (-.07, -.09, .048, .15, .009), (.05, -.093, .048, .145, .009), (.161, -.089, .048, .149, .008)],
          [[(-.07, .0, .048, .018, .011), (-.04, .01, .048, .034, .013), (.03, .022, .048, .02, .014), (.13, .032, .048, .005, .011)]])
    for side, w in (("l", 1), ("r", -1)):
        line(p, f"leg-b-side-{side}", "leg-b", "tube", .0145, (-.52, 0, .221 * w), (.0, .003, .224 * w), (.53, 0, .221 * w), solid=False)
        line(p, f"leg-a-side-{side}", "leg-a", "tube", .0145, (-.01, 0, .243 * w), (.5, .003, .246 * w), (1.08, 0, .242 * w), solid=False)
        line(p, f"frame-side-{side}", "airer", "tube", .0145, (-.475, 0, .263 * w), (.05, .003, .266 * w), (.475, 0, .263 * w), solid=False)
        line(p, f"wing-a-arm-{side}", "wing-a", "tube", .013, (0, .012, .255 * w), (.16, .013, .258 * w), (.34, .012, .255 * w), solid=False)
        line(p, f"wing-b-arm-{side}", "wing-b", "tube", .013, (0, -.012, .255 * w), (.18, -.013, .252 * w), (.34, -.012, .255 * w), solid=False)
        line(p, f"hinge-a-{side}", "wing-a", "fit", .021, (0, 0, .24 * w), (0, 0, .282 * w), over=.2)
        line(p, f"hinge-b-{side}", "wing-b", "fit", .021, (0, 0, .24 * w), (0, 0, .282 * w), over=.2)
        line(p, f"hinge-b-touch-{side}", "wing-b", "fit2", .011, (-.011, -.013, .243 * w), (-.011, -.013, .28 * w), role="texture", over=.3)
        line(p, f"saddle-{side}", "airer", "fit2", .017, (-.36, -.028, .252 * w), (-.36, .008, .252 * w), role="texture", over=.15)
        line(p, f"catch-{side}", "leg-b", "fit2", .012, (.53, .008, .222 * w), (.548, .016, .232 * w), (.55, .0165, .268 * w), role="texture", over=.1)
        line(p, f"sleeve-b-{side}", "leg-b", "fit2", .0145, (-.558, 0, .09 * w), (-.558, 0, .18 * w), role="texture", over=.1)
    line(p, "leg-b-floor", "leg-b", "tube", .0145, (-.52, 0, -.221), (-.55, 0, -.21), (-.558, 0, -.18), (-.56, 0, 0), (-.558, 0, .18), (-.55, 0, .21), (-.52, 0, .221), solid=False)
    line(p, "leg-a-floor", "leg-a", "tube", .0145, (1.08, 0, -.242), (1.108, 0, -.232), (1.117, 0, -.2), (1.118, 0, 0), (1.117, 0, .2), (1.108, 0, .232), (1.08, 0, .242), solid=False)
    line(p, "sleeve-a-l", "leg-a", "fit2", .0145, (1.117, 0, .11), (1.117, 0, .2), role="texture", over=.1)
    line(p, "sleeve-a-tape", "leg-a", "tape", .0145, (1.117, 0, -.2), (1.117, 0, -.11), role="texture", over=.1)
    line(p, "leg-a-side-shade", "leg-a", "tube2", .009, (.85, -.006, -.247), (.96, -.007, -.248), (1.07, -.006, -.246), role="texture", over=.1, tips=True, solid=False)
    line(p, "frame-shade", "airer", "tube2", .009, (.12, -.006, -.269), (.28, -.007, -.27), (.44, -.006, -.268), role="texture", over=.05, tips=True, solid=False)
    line(p, "frame-end-a", "airer", "tube", .0145, (-.475, 0, -.263), (-.503, 0, -.25), (-.51, 0, -.22), (-.513, 0, 0), (-.51, 0, .22), (-.503, 0, .25), (-.475, 0, .263), solid=False)
    line(p, "frame-end-b", "airer", "tube", .0145, (.475, 0, -.263), (.503, 0, -.25), (.51, 0, -.22), (.512, 0, 0), (.51, 0, .22), (.503, 0, .25), (.475, 0, .263), solid=False)
    line(p, "wing-a-outer", "wing-a", "tube", .013, (.34, .012, -.255), (.363, .012, -.244), (.369, .012, -.22), (.371, .012, 0), (.369, .012, .22), (.363, .012, .244), (.34, .012, .255), solid=False)
    line(p, "wing-b-outer", "wing-b", "tube", .013, (.34, -.012, -.255), (.363, -.012, -.244), (.369, -.012, -.22), (.368, -.012, 0), (.369, -.012, .22), (.363, -.012, .244), (.34, -.012, .255), solid=False)
    for k, (w, bow) in enumerate(((-.22, -.012), (-.132, .002), (-.044, -.002), (.022, .001), (.088, -.002), (.176, .002))):
        line(p, f"rail-{k + 1}", "airer", "rail", .012, (-.504, 0, w), (.0, bow, w + .002), (.504, 0, w), role="texture", views=EP)
    for k, w in enumerate((-.198, -.11, -.022, .066)):
        line(p, f"wing-a-rail-{k + 1}", "wing-a", "rail", .012, (.012, .012, w), (.19, .011, w - .002), (.365, .012, w), role="texture", views=(P_,))
    for k, w in enumerate((-.198, -.11, -.022, .066, .154)):
        line(p, f"wing-b-rail-{k + 1}", "wing-b", "rail", .012, (.012, -.012, w), (.18, -.011, w + .002), (.365, -.012, w), role="texture", views=FP)
    line(p, "rust", "airer", "rust", .0145, (.43, 0, .176), (.47, .001, .177), (.5, 0, .176), role="texture", views=EP, over=.1)
    pipe(p, "leg-b-frame", "leg-b", "tube", .0145, (.53, 0, .221), (.0, .003, .224), (-.52, 0, .221), (-.55, 0, .21), (-.558, 0, .18), (-.56, 0, 0), (-.558, 0, -.18), (-.55, 0, -.21), (-.52, 0, -.221), (.0, .003, -.224), (.53, 0, -.221))
    pipe(p, "leg-a-frame", "leg-a", "tube", .0145, (-.01, 0, .243), (.5, .003, .246), (1.08, 0, .242), (1.108, 0, .232), (1.117, 0, .2), (1.118, 0, 0), (1.117, 0, -.2), (1.108, 0, -.232), (1.08, 0, -.242), (.5, .003, -.246), (-.01, 0, -.243))
    pipe(p, "frame", "airer", "tube", .0145, (-.475, 0, .263), (.05, .003, .266), (.475, 0, .263), (.503, 0, .25), (.51, 0, .22), (.512, 0, 0), (.51, 0, -.22), (.503, 0, -.25), (.475, 0, -.263), (.05, .003, -.266), (-.475, 0, -.263), (-.503, 0, -.25), (-.51, 0, -.22), (-.513, 0, 0), (-.51, 0, .22), (-.503, 0, .25), closed=True)
    pipe(p, "wing-a-frame", "wing-a", "tube", .013, (0, .012, .255), (.16, .013, .258), (.34, .012, .255), (.363, .012, .244), (.369, .012, .22), (.371, .012, 0), (.369, .012, -.22), (.363, .012, -.244), (.34, .012, -.255), (.16, .013, -.258), (0, .012, -.255))
    pipe(p, "wing-b-frame", "wing-b", "tube", .013, (0, -.012, .255), (.18, -.013, .252), (.34, -.012, .255), (.363, -.012, .244), (.369, -.012, .22), (.368, -.012, 0), (.369, -.012, -.22), (.363, -.012, -.244), (.34, -.012, -.255), (.18, -.013, -.252), (0, -.012, -.255))
    grounds(s, [(-.62, 0), (-.1, .01), (.4, .002), (.8, 0), (.98, -.022), (.4, -.05), (-.2, -.042), (-.58, -.03)],
            [(-.35, 0), (.0, .01), (.3, 0), (.46, -.022), (.1, -.05), (-.31, -.03)],
            [(-.48, -.31), (.1, -.32), (.62, -.31), (.81, -.24), (.92, -.2), (.89, -.32), (.72, -.4), (.3, -.43), (-.2, -.39)])


def s200(p):
    s = p.s
    wall = [(-.478, .268, K), (-.16, .272), (.158, .268, K), (.118, .002, K), (-.16, .006), (-.438, .002, K)]
    shut(p, E_, wall, 3)
    paint(p, E_, "basket", "tub", wall, 4)
    paint(p, E_, "basket-shade", "tub2", [(.128, .2), (.1, .032), (-.1, .031), (-.24, .04), (-.05, .1)], 4.1, "texture")
    side = [(-.15, .268, K), (.067, .272), (.283, .268, K), (.254, .002, K), (.067, .006), (-.121, .002, K)]
    shut(p, F_, side, 22)
    paint(p, F_, "basket", "tub", side, 22.1)
    paint(p, F_, "basket-shade", "tub2", [(.25, .2), (.228, .032), (.09, .031), (.0, .045), (.13, .1)], 22.2, "texture")
    brim = [(-.476, .07), (-.474, .21), (-.44, .272), (-.36, .283), (-.16, .284), (.04, .282), (.12, .27), (.154, .21), (.158, .07), (.155, -.08), (.12, -.138), (.04, -.15), (-.16, -.151), (-.36, -.149), (-.44, -.139), (-.473, -.08)]
    well = [(-.43, .066), (-.428, .18), (-.4, .226), (-.33, .235), (-.16, .236), (.01, .234), (.08, .225), (.107, .18), (.11, .07), (.108, -.05), (.08, -.094), (.01, -.102), (-.16, -.104), (-.33, -.102), (-.4, -.093), (-.427, -.05)]
    paint(p, P_, "basket-well", "tub", well, 15, "texture")
    paint(p, P_, "basket", "tub", brim, 18, holes=(well,))
    outer = corners((.218, .316, .07), (-.217, .318, .075), (-.218, -.317, .068), (.217, -.318, .073))
    tub(p, "basket-wall", "tub", outer, 0, .27, (.9, .93), [.88, 1])
    tub(p, "basket-floor", "tub", [(w * .81, u * .83) for w, u in outer], 0, .004)
    bottom(p, [(-.405, -.02), (-.402, .17), (-.37, .212), (-.16, .218), (.02, .21), (-.12, .165), (-.28, .13), (-.345, .06)], .012)
    skin(p, "shade-side", "tub2", [(-.06, .034, -.126, .15, .012), (.01, .09, -.134, .08, .013), (.055, .19, -.141, .024, .01)])
    skin(p, "shade-front", "tub2", [(.121, .034, .125, .012, .1), (.132, .09, .162, .013, .055), (.141, .19, .2, .01, .016)])
    linen(p, T1, "tea", [(-.105, -.162, .014, .243, .01), (.05, -.157, .014, .25, .012), (.24, -.161, .014, .246, .011)], [[(-.085, -.05, .014, .05, .015), (-.05, -.02, .014, .085, .017), (.04, .02, .014, .045, .018), (.13, .03, .014, .015, .015)]])
    linen(p, G1, "terry", [(-.025, -.242, .018, .144, .011), (.08, -.238, .018, .15, .014), (.221, -.241, .018, .147, .012)], [[(-.005, -.17, .018, .03, .017), (.02, -.155, .018, .05, .019), (.08, -.145, .018, .032, .02), (.15, -.14, .018, .012, .017)]])
    linen(p, T2, "tea", [(-.105, -.158, .025, .245, .01), (.07, -.163, .025, .25, .012), (.24, -.159, .025, .246, .011)], [[(-.085, -.08, .025, .05, .015), (-.05, -.05, .025, .08, .017), (.05, .015, .025, .05, .018), (.15, .05, .025, .015, .015)]])
    linen(p, PC, "pillow", [(-.06, -.188, .031, .193, .01), (.08, -.193, .031, .2, .013), (.236, -.189, .031, .196, .011)], [[(-.04, -.12, .031, .045, .016), (-.01, -.085, .031, .075, .018), (.06, -.05, .031, .042, .019), (.16, -.035, .031, .014, .016)]])
    linen(p, T3, "tea", [(-.105, -.162, .038, .244, .01), (.05, -.158, .038, .25, .012), (.241, -.161, .038, .245, .011)], [[(-.085, -.02, .038, .05, .015), (-.04, .0, .038, .075, .017), (.05, .03, .038, .045, .018), (.14, .03, .038, .015, .015)]])
    linen(p, G2, "terry", [(-.085, -.088, .047, .145, .011), (.03, -.093, .047, .15, .014), (.161, -.089, .047, .146, .012)], [[(-.065, -.02, .047, .03, .017), (-.035, -.005, .047, .05, .019), (.03, .01, .047, .03, .02), (.1, .02, .047, .012, .017)]])
    for side, w in (("l", 1), ("r", -1)):
        line(p, f"leg-b-side-{side}", "leg-b", "tube", .02, (-.555, 0, .216 * w), (.0, .005, .222 * w), (.54, .005, .216 * w), role="texture", solid=False)
        line(p, f"leg-a-side-{side}", "leg-a", "tube", .02, (0, 0, .24 * w), (.5, .005, .246 * w), (1.11, 0, .24 * w), views=EP, solid=False)
        line(p, f"leg-a-side-{side}", "leg-a", "tube", .02, (0, 0, .24 * w), (.5, .005, .246 * w), (1.11, 0, .24 * w), role="texture", views=(F_,), solid=False)
        line(p, f"wing-a-arm-{side}", "wing-a", "tube", .02, (0, .014, .25 * w), (.18, .016, .254 * w), (.365, .014, .25 * w), role="texture", solid=False)
        line(p, f"wing-b-arm-{side}", "wing-b", "tube", .02, (0, -.014, .25 * w), (.18, -.016, .247 * w), (.365, -.014, .25 * w), role="texture", solid=False)
        line(p, f"frame-side-{side}", "airer", "tube", .022, (-.508, 0, .259 * w), (.03, .004, .263 * w), (.508, 0, .259 * w), solid=False)
        line(p, f"hinge-a-{side}", "wing-a", "fit2", .027, (0, 0, .234 * w), (0, 0, .281 * w), role="texture", over=.2)
        line(p, f"hinge-b-{side}", "wing-b", "fit2", .027, (0, 0, .234 * w), (0, 0, .281 * w), role="texture", over=.2)
    line(p, "leg-b-floor", "leg-b", "tube", .02, (-.549, 0, -.22), (-.552, 0, 0), (-.549, 0, .22), role="texture", solid=False)
    line(p, "leg-a-floor", "leg-a", "tube", .02, (1.108, 0, -.245), (1.111, 0, 0), (1.108, 0, .245), views=EP, solid=False)
    line(p, "leg-a-floor", "leg-a", "tube", .02, (1.108, 0, -.245), (1.111, 0, 0), (1.108, 0, .245), role="texture", views=(F_,), solid=False)
    line(p, "leg-a-shade", "leg-a", "tube2", .015, (.8, -.008, -.244), (.95, -.009, -.246), (1.1, -.008, -.243), role="texture", over=.1, tips=True, solid=False)
    line(p, "leg-a-foot-tape", "leg-a", "tape", .023, (1.105, 0, -.215), (1.106, 0, -.1), role="texture", over=.1)
    line(p, "frame-end-a", "airer", "tube", .022, (-.509, 0, -.264), (-.513, 0, 0), (-.509, 0, .264), solid=False)
    line(p, "frame-end-b", "airer", "tube", .022, (.509, 0, -.264), (.512, 0, 0), (.509, 0, .264), solid=False)
    line(p, "wing-a-outer", "wing-a", "tube", .02, (.367, .014, -.255), (.37, .014, 0), (.367, .014, .255), role="texture", solid=False)
    line(p, "wing-b-outer", "wing-b", "tube", .02, (.367, -.014, -.255), (.369, -.014, 0), (.367, -.014, .255), role="texture", solid=False)
    for k, (w, bow) in enumerate(((-.132, .003), (-.044, -.003), (.088, .003), (.176, -.003))):
        line(p, f"rail-{k + 1}", "airer", "rail", .02, (-.5, 0, w), (.0, bow, w + .003), (.5, 0, w), role="texture", views=EP)
    for k, w in enumerate((-.132, .066)):
        line(p, f"wing-a-rail-{k + 1}", "wing-a", "rail", .02, (.015, .014, w), (.19, .013, w - .003), (.362, .014, w), role="texture", views=(P_,))
    for k, w in enumerate((-.115, .088)):
        line(p, f"wing-b-rail-{k + 1}", "wing-b", "rail", .02, (.015, -.014, w), (.18, -.013, w + .003), (.362, -.014, w), role="texture", views=FP)
    pipe(p, "leg-b-frame", "leg-b", "tube", .02, (.54, .005, .216), (.0, .005, .222), (-.522, 0, .219), (-.549, 0, .198), (-.552, 0, 0), (-.549, 0, -.198), (-.522, 0, -.219), (.0, .005, -.222), (.54, .005, -.216))
    pipe(p, "leg-a-frame", "leg-a", "tube", .02, (0, 0, .24), (.5, .005, .246), (1.080, 0, .243), (1.108, 0, .22), (1.111, 0, 0), (1.108, 0, -.22), (1.080, 0, -.243), (.5, .005, -.246), (0, 0, -.24))
    pipe(p, "frame", "airer", "tube", .022, (-.48, 0, .262), (.03, .004, .264), (.48, 0, .262), (.509, 0, .236), (.512, 0, 0), (.509, 0, -.236), (.48, 0, -.262), (.03, .004, -.264), (-.48, 0, -.262), (-.509, 0, -.236), (-.513, 0, 0), (-.509, 0, .236), closed=True)
    pipe(p, "wing-a-frame", "wing-a", "tube", .02, (0, .014, .25), (.18, .016, .254), (.34, .014, .252), (.367, .014, .228), (.37, .014, 0), (.367, .014, -.228), (.34, .014, -.252), (.18, .016, -.254), (0, .014, -.25))
    pipe(p, "wing-b-frame", "wing-b", "tube", .02, (0, -.014, .25), (.18, -.016, .247), (.34, -.014, .25), (.367, -.014, .228), (.369, -.014, 0), (.367, -.014, -.228), (.34, -.014, -.25), (.18, -.016, -.247), (0, -.014, -.25))
    grounds(s, [(-.66, 0), (.0, .016), (.8, 0), (1.05, -.045), (.3, -.1), (-.6, -.06)],
            [(-.38, 0), (.0, .016), (.32, 0), (.54, -.045), (.1, -.1), (-.34, -.06)],
            [(-.45, -.33), (.2, -.34), (.7, -.32), (.98, -.22), (.93, -.38), (.68, -.47), (.1, -.47)])


def s500(p):
    s = p.s
    paint(p, E_, "basket", "tub", [(-.478, .268, K), (.158, .268, K), (.12, .004, K), (-.44, .004, K)], 4, "texture")
    paint(p, E_, "basket-shade", "tub2", [(.125, .2), (.09, .035), (-.2, .035), (-.03, .13)], 4.1, "texture")
    side = [(-.15, .268, K), (.07, .272), (.276, .268, K), (.25, .004, K), (.07, .008), (-.118, .004, K)]
    shut(p, F_, side, 22)
    paint(p, F_, "basket", "tub", side, 22.1)
    paint(p, F_, "basket-shade", "tub2", [(.24, .21), (.21, .035), (.0, .035), (.12, .13)], 22.2, "texture")
    brim = [(-.476, .066), (-.47, .22), (-.41, .272), (-.16, .276), (.09, .272), (.152, .22), (.158, .066), (.151, -.09), (.09, -.143), (-.16, -.148), (-.41, -.142), (-.47, -.09)]
    well = [(-.4, .066), (-.395, .17), (-.35, .206), (-.16, .208), (.03, .206), (.075, .17), (.08, .066), (.074, -.04), (.03, -.074), (-.16, -.076), (-.35, -.074), (-.394, -.04)]
    paint(p, P_, "basket-well", "tub", well, 15, "texture")
    paint(p, P_, "basket", "tub", brim, 18, "texture", holes=(well,))
    outer = corners((.21, .317, .08), (-.212, .318, .085), (-.211, -.318, .078), (.21, -.317, .083))
    tub(p, "basket-wall", "tub", outer, 0, .27, (.82, .88), [.88, 1])
    tub(p, "basket-floor", "tub", [(w * .76, u * .81) for w, u in outer], 0, .004)
    bottom(p, [(-.385, .0), (-.38, .15), (-.33, .196), (-.02, .194), (-.16, .13), (-.29, .08)], .02)
    skin(p, "shade-side", "tub2", [(-.05, .036, -.12, .15, .026), (.0, .1, -.128, .09, .028), (.04, .2, -.136, .032, .018)])
    skin(p, "shade-front", "tub2", [(.116, .036, .11, .026, .1), (.13, .1, .15, .028, .06), (.137, .2, .182, .018, .022)])
    for bone, ink, rows in ((T1, "tea", [(-.1, -.16, .024, .235, .018), (.05, -.157, .024, .25, .021), (.24, -.16, .024, .24, .019)]), (G1, "terry2", [(-.02, -.24, .026, .14, .02), (.1, -.238, .026, .15, .023), (.22, -.24, .026, .143, .021)]),
                            (T2, "tea2", [(-.1, -.16, .03, .235, .018), (.07, -.163, .03, .25, .021), (.24, -.16, .03, .24, .019)]), (PC, "pillow", [(-.055, -.19, .034, .19, .018), (.08, -.193, .034, .2, .021), (.236, -.19, .034, .193, .019)]),
                            (T3, "tea", [(-.1, -.16, .04, .235, .018), (.06, -.158, .04, .25, .021), (.24, -.16, .04, .24, .019)]), (G2, "terry", [(-.08, -.09, .05, .14, .02), (.03, -.092, .05, .15, .023), (.16, -.09, .05, .143, .021)])):
        cloth(p, bone, "paper", rows, f"{bone}-paper", "texture", -.01, solid=False)
        cloth(p, bone, ink, rows, role="texture")
    cloth(p, T3, "tea2", [(-.07, -.03, .04, .12, .032), (.02, .01, .04, .08, .036), (.12, .04, .04, .035, .03)], "tea-towel-3-touch", "texture", .02, views=EP)
    cloth(p, G2, "terry2", [(-.055, -.03, .05, .07, .034), (.0, -.01, .05, .05, .038), (.07, .01, .05, .025, .032)], "guest-towel-2-touch", "texture", .02, views=EP)
    for side, w in (("l", 1), ("r", -1)):
        line(p, f"leg-b-side-{side}", "leg-b", "tube", .017, (-.54, 0, .205 * w), (.0, .004, .212 * w), (.54, .004, .205 * w), role="texture", solid=False)
        line(p, f"leg-a-side-{side}", "leg-a", "leg", .017, (0, 0, .235 * w), (.55, .004, .241 * w), (1.09, 0, .235 * w), role="texture", solid=False)
    line(p, "leg-b-floor", "leg-b", "tube", .017, (-.54, 0, -.215), (-.545, 0, 0), (-.54, 0, .215), role="texture", solid=False)
    line(p, "leg-a-floor", "leg-a", "leg", .02, (1.103, 0, -.24), (1.107, 0, 0), (1.103, 0, .24), role="texture", solid=False)
    plate = lambda id, bone, ink, z, rows, line, views=ALL, solid=True: p.soft(id, bone, rows, p.palette[ink][1], p.palette[ink][0], p.palette[ink][2], z, line=line, flow=0, cap=(.004, .004), views=views, solid=solid)
    sheet = [(-.522, .004, 0, .017, .262, 8), (-.25, .005, .002, .02, .277, 8), (.2, .003, -.002, .02, .274, 8), (.522, .004, 0, .017, .264, 8)]
    plate("rack", "airer", "tube", (22, 25.2, 25.3), sheet, True, EP, True)
    plate("rack", "airer", "tube", 25.2, sheet, False, (F_,), False)
    plate("wing-a", "wing-a", "rail", (22.3, 16, 25.4), [(-.004, .028, 0, .015, .235, 8), (.18, .029, .002, .018, .247, 8), (.37, .028, 0, .015, .236, 8)], False)
    plate("wing-b", "wing-b", "rail", (22.3, 21.5, 25.4), [(-.004, -.028, 0, .015, .237, 8), (.18, -.029, -.002, .018, .246, 8), (.37, -.028, 0, .015, .234, 8)], False)
    pipe(p, "leg-b-frame", "leg-b", "tube", .02, (.54, .004, .205), (.0, .004, .212), (-.512, 0, .21), (-.542, 0, .182), (-.545, 0, 0), (-.542, 0, -.182), (-.512, 0, -.21), (.0, .004, -.212), (.54, .004, -.205), role="texture")
    pipe(p, "leg-a-frame", "leg-a", "leg", .022, (0, 0, .235), (.55, .004, .241), (1.072, 0, .238), (1.103, 0, .208), (1.107, 0, 0), (1.103, 0, -.208), (1.072, 0, -.238), (.55, .004, -.241), (0, 0, -.235), role="texture")
    grounds(s, [(-.72, 0), (.1, .02), (.95, -.03), (.4, -.2), (-.6, -.13)],
            [(-.42, 0), (.05, .02), (.5, -.03), (.1, -.2), (-.36, -.13)],
            [(-.35, -.36), (.45, -.35), (1.0, -.3), (.8, -.5), (.05, -.52)])


SHEETS = [
    (50, s50,
     [("A sheaf of pale tubes and loose blue rails leaning on a green basket: tubes in pencil, rails as brush strokes without a line, linen with alizarin stripes and a fold in full pigment.", "Ein Bündel heller Rohre und lockerer blauer Drähte an einem grünen Korb: Rohre in Bleistift, Drähte als Pinselstriche ohne Linie, Wäsche mit Alizarinstreifen und einer Falte in vollem Pigment."),
      ("True dimensions; rails painted 9 mm wide, linen 7 to 13 mm thick.", "Wahre Masse; Drähte 9 mm breit gemalt, Wäsche 7 bis 13 mm dick."),
      ("The ventilation slots are five and three pencil strokes; the wing rails are left out in the side elevation, where they would fill the gaps of the rack.", "Die Lüftungsschlitze sind fünf und drei Bleistiftstriche; die Flügeldrähte fehlen in der Seitenansicht, wo sie die Lücken des Gitters füllen würden."),
      ("Terry loops, seams, the hollow of the tubes.", "Frotteeschlingen, Nähte, das Innere der Rohre.")],
     [("Every tube a brush line with soft bends, all rails with the sagging one and the gap in the wing, hinges with an ochre touch, tape, rust, pegs, a hollow basket with a notch in its rim and green shades on its walls.", "Jedes Rohr eine Pinsellinie mit weichen Bögen, alle Drähte mit dem durchhängenden und der Lücke im Flügel, Gelenke mit Ockertupfer, Klebeband, Rost, Klammern, ein hohler Korb mit Kerbe im Rand und grünen Schatten auf den Wänden."),
      ("Rails 9 mm, basket wall 7 mm, shades 3 to 4 mm proud.", "Drähte 9 mm, Korbwand 7 mm, Schatten 3 bis 4 mm vorstehend."),
      ("The grip is a dark lens on the front wall, not a hole.", "Der Griff ist eine dunkle Linse auf der Vorderwand, kein Loch."),
      ("Slots, cable tie, ground wash.", "Schlitze, Kabelbinder, Bodenlavierung.")]),
    (100, s100,
     [("The same pack with fewer, broader strokes: six rails on the rack, four and five on the wings, so that the gap of the missing rail stays.", "Dasselbe Paket mit weniger, breiteren Strichen: sechs Drähte im Gitter, vier und fünf in den Flügeln, sodass die Lücke des fehlenden Drahts bleibt."),
      ("Tubes 26 to 29 mm, rails 24 mm, linen up to 18 mm thick.", "Rohre 26 bis 29 mm, Drähte 24 mm, Wäsche bis 18 mm dick."),
      ("Saddles, catches and sleeves are ochre touches without a line; one stripe per tea towel.", "Sättel, Rasten und Hülsen sind Ockertupfer ohne Linie; ein Streifen je Geschirrtuch."),
      ("Pegs, rivets, tape winding, rods, notch and cable tie.", "Klammern, Nieten, Bandwicklung, Stangen, Kerbe und Kabelbinder.")],
     [("Tubes with one soft bend per corner, typified rails under every piece of linen, a hollow basket with two green shades, linen with a stripe and a fold.", "Rohre mit einem weichen Bogen je Ecke, typisierte Drähte unter jedem Wäschestück, ein hohler Korb mit zwei grünen Schatten, Wäsche mit Streifen und Falte."),
      ("Basket wall 14 mm, shades up to 9 mm proud, sleeves 29 mm.", "Korbwand 14 mm, Schatten bis 9 mm vorstehend, Hülsen 29 mm."),
      ("Wall and rim of the basket are one body; one rust touch stands for four.", "Wand und Rand des Korbs sind ein Körper; ein Rosttupfer steht für vier."),
      ("Pegs, rivets, tape winding, ground wash.", "Klammern, Nieten, Bandwicklung, Bodenlavierung.")]),
    (200, s200,
     [("Frame and outer legs in pencilled lines (seen from ahead only the frame), the inner legs and the wings loose without a line, four blue strokes for the rails, the basket with one green touch.", "Rahmen und äussere Beine in Bleistiftlinien (von vorn nur der Rahmen), die inneren Beine und die Flügel locker ohne Linie, vier blaue Striche für die Drähte, der Korb mit einem grünen Tupfer."),
      ("Tubes 40 to 44 mm, rails 40 mm, linen up to 28 mm thick.", "Rohre 40 bis 44 mm, Drähte 40 mm, Wäsche bis 28 mm dick."),
      ("Corners meet square; the rails stay only where linen hangs or a wing needs its grid.", "Ecken stossen gerade zusammen; Drähte bleiben nur, wo Wäsche hängt oder ein Flügel sein Gitter braucht."),
      ("Saddles, catches, sleeves, stripes, grip, rust, pencil details.", "Sättel, Rasten, Hülsen, Streifen, Griff, Rost, Bleistiftdetails.")],
     [("Bent tubes, ochre knuckles at the four corners, the taped foot as a dark touch, a hollow basket with two green shades, linen with one broad fold.", "Gebogene Rohre, Ockerknöchel an den vier Ecken, der umwickelte Fuss als dunkler Tupfer, ein hohler Korb mit zwei grünen Schatten, Wäsche mit einer breiten Falte."),
      ("Knuckles 54 mm, basket wall 22 mm, shades up to 13 mm proud.", "Knöchel 54 mm, Korbwand 22 mm, Schatten bis 13 mm vorstehend."),
      ("Every frame is one bent tube with cut corners; two rails stand for each wing, the free one in line with the rack.", "Jeder Rahmen ist ein gebogenes Rohr mit abgeschrägten Ecken; zwei Drähte stehen für jeden Flügel, der freie in einer Flucht mit dem Gitter."),
      ("Fittings except the knuckles, ground wash.", "Beschläge ausser den Knöcheln, Bodenlavierung.")]),
    (500, s500,
     [("The sign of the airer: one pale pencilled sheet with two blue wings, the dark ends of the outer legs standing out at one side, a green tub with one drop behind it.", "Das Zeichen des Wäscheständers: ein helles Blatt in Bleistift mit zwei blauen Flügeln, die dunklen Enden der äusseren Beine, die auf einer Seite vorstehen, eine grüne Wanne mit einem Tropfen dahinter."),
      ("Rack 40 mm thick, legs 34 to 40 mm, linen 42 to 46 mm.", "Gitter 40 mm dick, Beine 34 bis 40 mm, Wäsche 42 bis 46 mm."),
      ("Rack and wings are closed washes; each piece of linen is one touch so that it still hangs alone.", "Gitter und Flügel sind geschlossene Lavierungen; jedes Wäschestück ist ein Tupfer, damit es weiterhin einzeln hängt."),
      ("Rails, fittings, traces of use, pencil on everything but the main mass.", "Drähte, Beschläge, Gebrauchsspuren, Bleistift auf allem ausser der Hauptmasse.")],
     [("Three soft plates for rack and wings on their bones, one dark and one pale bent leg frame, an open tub with two green shades, six pieces of linen, two of them with a dark fold.", "Drei weiche Platten für Gitter und Flügel an ihren Knochen, ein dunkler und ein heller gebogener Beinrahmen, eine offene Wanne mit zwei grünen Schatten, sechs Wäschestücke, zwei davon mit dunkler Falte."),
      ("Plates 36 to 40 mm, legs 40 to 44 mm, tub wall 38 mm, shades up to 30 mm proud.", "Platten 36 bis 40 mm, Beine 40 bis 44 mm, Wannenwand 38 mm, Schatten bis 30 mm vorstehend."),
      ("The wings lie 28 mm in front of the rack so that their blue stays visible.", "Die Flügel liegen 28 mm vor dem Gitter, damit ihr Blau sichtbar bleibt."),
      ("Rails, hinges, ground wash.", "Drähte, Gelenke, Bodenlavierung.")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
