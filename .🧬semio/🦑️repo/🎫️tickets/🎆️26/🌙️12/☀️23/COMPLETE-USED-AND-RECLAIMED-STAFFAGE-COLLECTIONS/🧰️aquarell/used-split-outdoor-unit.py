"""❄️ Used outdoor unit of a split air conditioner on a one-way pallet in aquarell at 1:50, 1:100, 1:200 and 1:500: the sun-bleached casing left as bare paper with a neutral shade low on the right, one round opening with three dark sickle strokes under a pencil spider, the coil a pale ribbed field with a cool wedge and a flattened patch, two ochre valves as the accent, and the two white brackets upside down beside it as paper strokes with a grey strut and sienna rust at their bends. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, text, ring, stroke, lathe, cut
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/used-split-outdoor-unit", "yard"
SW, GS, BL, AF, GW, FP, CP, BR, BS, AS = "spruce-weathered", "galvanised-steel", "bleached-paint", "fins-aluminium", "guard-wire", "fan-plastic", "cover-plastic", "brass", "bracket-steel", "anchor-steel"
INK = {"grey": (SW, "neutral-tint-pale", .85), "grey2": (SW, "neutral-tint", .55), "warm": (SW, "burnt-sienna-pale", .88), "warm2": (SW, "burnt-sienna", .66), "moss": (SW, "sap-green", .65),
       "sheet": (BL, "paper", .95), "shade": (BL, "neutral-tint-pale", .8), "core": (BL, "neutral-tint", .62), "cool": (BL, "shadow-blue", .78), "rust": (BL, "burnt-sienna", .66),
       "zinc": (GS, "ultramarine-pale", .85), "zinc2": (GS, "neutral-tint", .6),
       "fins": (AF, "neutral-tint-pale", .82), "fins2": (AF, "shadow-blue", .75), "dent": (AF, "neutral-tint", .6), "dent2": (AF, "sepia", .5),
       "wire": (GW, "neutral-tint-pale", .8), "blade": (FP, "neutral-tint", .6), "hub": (FP, "sepia", .5),
       "cover": (CP, "yellow-ochre-pale", .85), "brass": (BR, "yellow-ochre", .7), "brass2": (BR, "burnt-sienna", .66),
       "steel": (BS, "paper", .95), "steel2": (BS, "neutral-tint-pale", .8), "steel3": (BS, "neutral-tint", .6), "steelrust": (BS, "burnt-sienna", .66), "bolt": (AS, "sepia", .5)}
NOTES = text("Used outdoor unit of a split air conditioner stored on a one-way pallet, painted wet: the sun-bleached casing stays bare paper inside a swaying pencil contour with a neutral shade low on the right and the cool ghost of a label, the round opening holds three dark sickle strokes under a pencil spider, the coil end is a pale grey field with a cool blue wedge and a flattened patch, the two capped valves are ochre dots, and the two chipped white brackets lie upside down beside it as paper strokes with a grey strut and sienna rust at their ends and bends.",
             "Gebrauchtes Außengerät einer Split-Klimaanlage auf einer Einwegpalette, nass gemalt: das ausgebleichte Gehäuse bleibt blankes Papier in einer schwankenden Bleistiftkontur"
             " mit einem neutralen Schatten unten rechts und dem kühlen Schattenbild eines Etiketts, die runde Öffnung hält drei dunkle Sichelstriche unter einer Bleistiftspinne,"
             " das Registerende ist ein hellgraues Feld mit einem kühlen blauen Keil und einer flachgedrückten Stelle, die zwei Ventile mit Kappen sind Ockertupfer,"
             " und die zwei abgeplatzten weißen Konsolen liegen kopfüber daneben als Papierstriche mit grauer Strebe und Rost in Siena an Enden und Kanten.")
SEEN = {"E": E_, "F": F_, "P": P_}
FY, FZ = .4, -.03
BRACKETS = (("near", -.45), ("far", -.38))


def keep(p, id, seen, wash=False):
    """🙈 Leaves a body only in the views that show it; `wash` makes it a second wash without a line."""
    for key, view in SEEN.items():
        if key not in seen: p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] != id]
    if wash: pool(p, {id})


def mass(p, id, bone, ink, z, seen, *rings, wash=False):
    """☁️ A soft body of stacked hand-placed rings, drawn in the views named in `seen`."""
    p.cloud(id, bone, ink, z, *rings)
    keep(p, id, seen, wash)


def line(p, id, bone, ink, z, seen, *points, wash=True):
    """🖌️ One brush line through world points."""
    p.branch(id, bone, ink, z, *points)
    keep(p, id, seen, wash)


def ghost(p, id):
    """👻 An underlay that only the drawing has."""
    p.solids[:] = [solid for solid in p.solids if solid["id"] != id]


def block(x0, x1, y0, y1, z0, z1, e, sx=0.0, sz=0.0):
    """🧱 Three rings of a pillow between hand-chosen faces, the middle one wandering by (sx, sz)."""
    x, z, a, b = (x0 + x1) / 2, (z0 + z1) / 2, (x1 - x0) / 2, (z1 - z0) / 2
    return (x, y0, z, a, b, e), (x + sx, (y0 + y1) / 2, z + sz, a + .001, b + .001, e), (x, y1, z, a, b, e)


def lay(p, view, id, bone, ink, outline, lo, hi, role="texture", holes=()):
    """🌘 A thin body cut from a hand-drawn outline of one view, between the world depths lo and hi; the brackets rest upside down, so their two axes point back."""
    frame = p.s.bones[bone]["frame"]
    o, a_, b_ = frame["o"], frame["u"][0], frame["v"][1]
    material, swatch, tone = INK[ink]
    k, plane, turned = {E_: (2, "xy", lambda a, b: ((a - o[0]) * a_, (b - o[1]) * b_)), F_: (0, "yz", lambda a, b: (b - o[1], a - o[2])), P_: (1, "zx", lambda a, b: (b - o[2], a - o[0]))}[view]
    extra = {"holes": [[list(turned(a, b)) for a, b, *_ in hole] for hole in holes]} if holes else {}
    p.add(cut(id, bone, material, swatch, [turned(a, b) for a, b, *_ in outline], plane, min(lo, hi) - o[k], max(lo, hi) - o[k], role=role, tone=tone, **extra))


def touch(p, view, id, bone, ink, outline, z, lo, hi):
    """💧 A second wash on a flat face, the same outline in the drawing and as a proud body in the model."""
    p.s.glaze(view, id, bone, outline, INK[ink][1], INK[ink][2], z)
    lay(p, view, id, bone, ink, outline, lo, hi)


def flat(p, view, id, bone, ink, outline, z, lo, hi, holes=(), curve=False, role="body"):
    """📄 A first wash on a flat face and the plate of the same outline in the model."""
    p.s.wash(view, id, bone, outline, INK[ink][1], INK[ink][2], z, curve=curve, holes=holes, role=role)
    lay(p, view, id, bone, ink, outline, lo, hi, role=role, holes=holes)


def plate(p, id, bone, ink, z, seen, y0, y1, plan, side, front, role="body", solid=True):
    """🪵 A sheet or board with its corners kept: a hand-drawn outline in plan, its two edge strips by hand, and the body cut from the plan outline."""
    material, swatch, tone = INK[ink]
    for key, view, outline, order in (("E", E_, side, z[0]), ("F", F_, front, z[1]), ("P", P_, plan, z[2])):
        if key in seen: p.s.wash(view, id, bone, outline, swatch, tone, order, role=role)
    if solid: lay(p, P_, id, bone, ink, plan, y0, y1, role=role)


def glimpse(p, tag, *gaps):
    """🕳️ The shaded wood of one bearer seen from above only between the deck boards: one hand-placed wash without a line per gap (x0, x1, z0, z1)."""
    for k, (x0, x1, z0, z1) in enumerate(gaps, 1):
        p.s.glaze(P_, f"bearer-{tag}-gap-{k}", "pallet", [(x0, z0, K), (x1, z0, K), (x1, z1, K), (x0, z1, K)], INK["warm2"][1], INK["warm2"][2], 1)


def twin(p, id, bone, x, y):
    """🫥 A paper speck in the elevation that gives a flat plan shape of the same id its true height in the poses."""
    p.s.glaze(E_, id, bone, [(x - .008, y - .004), (x + .008, y - .004), (x + .008, y + .004), (x - .008, y + .004)], "paper", .95, .1)


def wire(p, id, bone, material, a, b, r):
    """✏️ A graphite line of the model from the world point a to b."""
    p.add(stroke(id, bone, material, "graphite", p.local(bone, a), p.local(bone, b), r, r, role="detail", tone=.35))


def trace(p, view, id, bone, material, points, z, depth, r):
    """✍️ A pencil stroke in the drawing and the same line as graphite wires on the face of the model."""
    p.s.pencil(view, id, bone, points, z)
    at = {E_: lambda a, b: (a, b, depth), F_: lambda a, b: (depth, b, a), P_: lambda a, b: (a, depth, b)}[view]
    for k in range(len(points) - 1): wire(p, f"{id}-{k + 1}", bone, material, at(*points[k][:2]), at(*points[k + 1][:2]), r)


def polar(*spots):
    """🧭 Hand-chosen (radius, degrees) spots of the front view round the fan shaft, 0 to the right and 90 up."""
    return [(FZ + q * math.cos(math.radians(a)), FY + q * math.sin(math.radians(a)), *hard) for q, a, *hard in spots]


def disc(p, id, bone, ink, x0, x1, r, z=None, role="texture"):
    """🔘 A turned disc on the fan shaft, with its freehand ring in the front view."""
    material, swatch, tone = INK[ink]
    p.add(lathe(id, bone, material, swatch, [[x0, 0.0], [x0, r], [(x0 + x1) / 2, r * 1.03], [x1, r * .94], [x1, 0.0]], [1, 0, 0], p.local(bone, (0.0, FY, FZ)), role=role, tone=tone))
    if z is not None: p.s.glaze(F_, id, bone, ring(FZ, FY, [r, r * .97, r * 1.02, r * .99, r * 1.01, r * .98, r * 1.02]), swatch, tone, z)


def hoop(p, id, x, radii, r, z=9):
    """⭕ One wire hoop of the fan guard: a freehand pencil ring in front, a turned graphite ring in the model."""
    q = radii[0]
    p.s.pencil(F_, id, "unit", ring(FZ, FY, radii), z, closed=True)
    p.add(lathe(id, "unit", GW, "graphite", [[x - r, q - r], [x + r, q - r], [x + r, q + r], [x - r, q + r], [x - r, q - r]], [1, 0, 0], p.local("unit", (0.0, FY, FZ)), role="detail", tone=.35))


def spoke(p, id, a, r0, x0, r1, x1, r, z=9):
    """🕸️ One guard wire from the cap to the rim at `a` degrees."""
    c, d = math.cos(math.radians(a)), math.sin(math.radians(a))
    p.s.pencil(F_, id, "unit", [(FZ + r0 * c, FY + r0 * d), (FZ + (r0 + r1) / 2 * c - .003 * d, FY + (r0 + r1) / 2 * d + .003 * c), (FZ + r1 * c, FY + r1 * d)], z)
    wire(p, id, "unit", GW, (x0, FY + r0 * d, FZ + r0 * c), (x1, FY + r1 * d, FZ + r1 * c), r)


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.06, 0.0), (.2, .006), (.5, 0.0), (.68, .005), (.73, -.022), (.3, -.03), (-.04, -.026)])
    s.ground(F_, "ground", ROOT, [(-.56, 0.0), (-.2, .007), (.25, 0.0), (.57, .006), (.63, -.022), (.1, -.03), (-.54, -.026)])
    s.ground(P_, "ground", ROOT, [(.08, -.508), (.35, -.516), (.606, -.506), (.612, -.1), (.606, .3), (.648, .1), (.662, -.53), (.5, -.565), (.12, -.55)])

    for tag, z0, z1, sx in (("near", -.5, -.42, .002), ("mid", -.04, .04, -.002), ("far", .42, .5, .001)):
        mass(p, f"bearer-{tag}", "pallet", "warm", (1, 1, 1), "EF" if tag == "near" else "F", *block(0.0, .6, 0.0, .08, z0, z1, 10, sx, .002))
    glimpse(p, "near", (.104, .121, -.499, -.421), (.227, .249, -.498, -.42), (.354, .371, -.5, -.422), (.476, .499, -.499, -.42))
    glimpse(p, "mid", (.104, .121, -.039, .041), (.226, .25, -.041, .04), (.353, .371, -.04, .042), (.475, .5, -.038, .04))
    glimpse(p, "far", (.103, .122, .42, .498), (.227, .25, .421, .499), (.353, .372, .419, .499), (.476, .499, .42, .498))
    touch(p, E_, "bearer-near-shade", "pallet", "warm2", [(.592, .006, K), (.595, .045), (.591, .074, K), (.47, .046), (.24, .024), (.04, .006, K)], 1.1, -.5, -.506)
    touch(p, F_, "bearer-near-end", "pallet", "warm2", [(-.427, .007, K), (-.425, .045), (-.43, .073, K), (-.444, .04), (-.478, .016), (-.492, .007, K)], 1.1, .6, .606)
    touch(p, F_, "bearer-mid-end", "pallet", "warm2", [(.034, .007, K), (.035, .05), (.026, .072, K), (.012, .035), (-.026, .008, K)], 1.1, .6, .606)
    touch(p, F_, "bearer-far-end", "pallet", "warm2", [(.493, .007, K), (.495, .06), (.482, .07, K), (.476, .038), (.44, .02), (.43, .007, K)], 1.1, .6, .606)
    boards = [[(0.0, -.5, K), (.1, -.499, K), (.103, -.1), (.1, .5, K), (0.0, .498, K), (-.001, .1)],
              [(.126, -.498, K), (.225, -.5, K), (.223, .1), (.226, .499, K), (.125, .5, K), (.122, -.1)],
              [(.25, -.5, K), (.35, -.497, K), (.353, .05), (.349, .5, K), (.251, .499, K), (.253, .0)],
              [(.376, -.499, K), (.475, -.5, K), (.472, -.05), (.475, .5, K), (.374, .498, K), (.372, .1)],
              [(.5, -.5, K), (.6, -.499, K), (.602, .0), (.6, .5, K), (.501, .5, K), (.503, -.1)]]
    for k, plan in enumerate(boards, 1):
        x0, x1 = plan[0][0], plan[1][0]
        plate(p, f"deck-board-{k}", "pallet", "grey", (2, 2, 2), "EFP" if k == 5 else "EP", .08, .1, plan,
              [(x0, .08, K), (x1, .081, K), (x1, .1, K), (x0, .099, K)], [(-.5, .08, K), (.0, .082), (.5, .08, K), (.5, .1, K), (.1, .0985), (-.5, .1, K)])
    touch(p, P_, "deck-board-5-shade", "pallet", "grey2", [(.594, -.49, K), (.596, -.12), (.592, .36, K), (.58, .02), (.566, -.27), (.515, -.488, K)], 2.1, .1, .105)
    touch(p, P_, "deck-board-4-warm", "pallet", "warm", [(.469, -.35, K), (.471, .02), (.465, .3), (.446, .05), (.43, -.18), (.41, -.345, K)], 2.1, .1, .105)
    touch(p, P_, "deck-board-3-warm", "pallet", "warm", [(.344, .1), (.346, .3), (.34, .47), (.318, .4), (.322, .2)], 2.1, .1, .105)
    touch(p, P_, "deck-moss", "pallet", "moss", [(.379, .492, K), (.452, .494, K), (.444, .479), (.426, .474), (.415, .458), (.398, .462), (.386, .45), (.378, .466)], 2.2, .1, .106)
    s.pencil(E_, "bearer-split", "pallet", [(.44, .05), (.52, .058), (.592, .052)], 1.2)
    trace(p, P_, "board-grain-1", "pallet", SW, [(.54, .08), (.546, .26), (.538, .45)], 2.3, .102, .003)
    trace(p, P_, "board-grain-2", "pallet", SW, [(.41, -.02), (.404, .15), (.411, .36)], 2.3, .102, .003)

    mass(p, "foot-near", "unit", "zinc2", (3, 3, 0), "EF", *block(.03, .31, .1, .12, -.215, -.165, 8), wash=True)
    mass(p, "foot-far", "unit", "zinc2", (3, 3, 0), "F", *block(.03, .31, .1, .12, .325, .375, 8), wash=True)
    mass(p, "base-pan", "unit", "zinc", (3.1, 3.1, 0), "EF", *block(.03, .295, .12, .152, -.3, .46, 14, .001, .001))
    touch(p, F_, "base-pan-shade", "unit", "zinc2", [(.453, .124, K), (.455, .146, K), (.33, .141), (.12, .131), (-.05, .124, K)], 6.05, .295, .3)

    coil = [(.03, .15, K), (.13, .152), (.236, .15, K), (.238, .4), (.236, .641, K), (.12, .643), (.03, .641, K), (.028, .38)]
    flat(p, E_, "coil-side", "unit", "fins", coil, 4, -.3, -.278)
    touch(p, E_, "coil-side-shade", "unit", "fins2", [(.231, .157, K), (.233, .42), (.227, .585, K), (.196, .4), (.13, .245), (.045, .157, K)], 4.1, -.3, -.305)
    for k, (x, y0, y1) in enumerate(((.055, .17, .625), (.086, .165, .63), (.116, .56, .628), (.117, .168, .35), (.147, .17, .624), (.178, .163, .63), (.208, .172, .62)), 1):
        trace(p, E_, f"fin-{k}", "unit", AF, [(x, y0), (x + .002, (y0 + y1) / 2), (x - .001, y1)], 4.2, -.304, .0026)
    touch(p, E_, "flattened-fins", "unit", "dent", [(.083, .41), (.103, .392), (.142, .402), (.162, .447), (.152, .5), (.142, .462), (.118, .434), (.092, .432)], 4.3, -.303, -.31)
    touch(p, E_, "flattened-fins-core", "unit", "dent2", [(.122, .408), (.145, .413), (.155, .45), (.143, .438), (.126, .42)], 4.4, -.308, -.313)
    s.pencil(E_, "flattened-fins-edge", "unit", [(.078, .425), (.082, .492), (.112, .522), (.146, .512)], 4.5)
    flat(p, E_, "corner-strip", "unit", "sheet", [(.236, .15, K), (.295, .15, K), (.2965, .4), (.295, .641, K), (.236, .641, K), (.2375, .38)], 4.6, -.3, -.288)
    touch(p, E_, "corner-strip-shade", "unit", "shade", [(.291, .157, K), (.292, .4), (.289, .61, K), (.279, .42), (.268, .27), (.246, .157, K)], 4.7, -.3, -.305)
    touch(p, E_, "corner-strip-rust", "unit", "rust", [(.258, .235), (.272, .238), (.27, .19), (.266, .155, K), (.256, .155, K), (.259, .195)], 4.8, -.304, -.309)
    lay(p, F_, "coil-back", "unit", "fins", [(-.3, .15), (.22, .15), (.22, .641), (-.3, .641)], .03, .055, role="body")
    lay(p, F_, "coil-back-shade", "unit", "fins2", [(-.294, .157), (-.296, .42), (-.288, .57), (-.21, .36), (-.05, .235), (.17, .157)], .03, .025)
    lay(p, F_, "flattened-fins-back", "unit", "dent", [(-.215, .305), (-.18, .272), (-.1, .28), (-.045, .345), (-.055, .405), (-.085, .35), (-.14, .318), (-.19, .33)], .027, .02)
    lay(p, F_, "flattened-fins-back-core", "unit", "dent2", [(-.15, .284), (-.1, .288), (-.06, .345), (-.09, .325), (-.13, .3)], .022, .016)
    for k, (z, y0, y1) in enumerate(((-.23, .18, .62), (-.15, .43, .625), (-.07, .44, .62), (.01, .175, .625), (.09, .17, .615), (.165, .18, .62)), 1):
        wire(p, f"back-fin-{k}", "unit", AF, (.026, y0, z), (.026, y1, z + .002), .0026)
    lay(p, F_, "back-panel", "unit", "sheet", [(.22, .15), (.46, .15), (.46, .641), (.22, .641)], .03, .042, role="body")
    lay(p, E_, "side-panel", "unit", "sheet", [(.042, .15), (.284, .15), (.284, .641), (.042, .641)], .448, .46, role="body")
    lay(p, E_, "side-panel-shade", "unit", "shade", [(.046, .157), (.045, .4), (.052, .59), (.074, .36), (.14, .24), (.272, .157)], .46, .465)
    lay(p, E_, "partition", "unit", "zinc", [(.055, .15), (.283, .15), (.283, .641), (.055, .641)], .22, .23, role="body")

    radii = [.215, .213, .214, .216, .215, .213, .212, .214, .216, .215, .214, .213, .215, .216, .214, .213, .214, .215, .216, .214, .213, .214, .216, .215]
    s.glaze(F_, "fan-well", "unit", ring(FZ, FY, [.222, .22, .221, .222, .22, .221, .222, .22]), "neutral-tint-pale", .8, 3.2)
    touch(p, F_, "fan-well-cool", "unit", "fins2", polar((.2, 40, K), (.21, 75), (.208, 115), (.211, 155), (.206, 195), (.2, 220, K), (.165, 185), (.15, 140), (.158, 95), (.175, 60)), 3.3, .055, .06)
    for k, z in ((1, -.066), (2, .006)):
        line(p, f"motor-rail-{k}", "unit", "zinc2", (0, 3.4, 0), "F", (.13, .152, z, .008), (.131, .4, z + .002, .0085), (.13, .64, z, .008))
    line(p, "fan-motor", "unit", "zinc2", 0, "", (.12, FY, FZ, .045), (.16, FY, FZ, .046), (.2, FY, FZ, .045))
    touch(p, F_, "fan-blade-1", "fan", "blade", polar((.045, 60, K), (.1, 62), (.16, 70), (.2, 76, K), (.206, 96), (.2, 113, K), (.15, 118), (.095, 116), (.045, 125, K)), 4, .216, .234)
    touch(p, F_, "fan-blade-2", "fan", "blade", polar((.045, 178, K), (.098, 183), (.158, 189), (.202, 195, K), (.205, 214), (.198, 232, K), (.152, 239), (.098, 236), (.045, 244, K)), 4, .216, .234)
    touch(p, F_, "fan-blade-3", "fan", "blade", polar((.045, 300, K), (.102, 303), (.162, 309), (.199, 316, K), (.205, 336), (.201, 354, K), (.148, 358), (.096, 357), (.045, 365, K)), 4, .216, .234)
    touch(p, F_, "fan-blade-1-edge", "fan", "hub", polar((.06, 66), (.11, 64), (.16, 71), (.192, 78), (.15, 80), (.1, 76)), 4.1, .234, .24)
    touch(p, F_, "fan-blade-2-edge", "fan", "hub", polar((.06, 186), (.108, 185), (.158, 191), (.194, 197), (.152, 200), (.1, 197)), 4.1, .234, .24)
    touch(p, F_, "fan-blade-3-edge", "fan", "hub", polar((.06, 306), (.112, 305), (.162, 311), (.19, 318), (.15, 320), (.1, 317)), 4.1, .234, .24)
    disc(p, "fan-hub", "fan", "hub", .204, .258, .05, 4.5)
    flat(p, F_, "front-panel", "unit", "sheet", [(-.3, .15, K), (.1, .1515), (.46, .15, K), (.4615, .4), (.46, .641, K), (.05, .6425), (-.3, .641, K), (-.3015, .4)], 6, .283, .295, holes=[ring(FZ, FY, radii)], curve=True)
    touch(p, F_, "front-panel-shade", "unit", "shade", [(.453, .157, K), (.456, .42), (.45, .605, K), (.432, .43), (.375, .29), (.262, .2), (.12, .157, K)], 6.1, .295, .299)
    touch(p, F_, "front-panel-core", "unit", "core", [(.4545, .157, K), (.456, .345), (.443, .255), (.405, .192), (.325, .157, K)], 6.2, .298, .303)
    touch(p, F_, "front-panel-coil-corner", "unit", "shade", [(-.13, .158, K), (-.2, .185), (-.252, .24), (-.29, .33), (-.293, .158, K)], 6.1, .295, .298)
    touch(p, F_, "label-ghost", "unit", "cool", [(.27, .5, K), (.335, .4975), (.4, .501, K), (.4015, .55), (.4, .6, K), (.33, .603), (.271, .599, K), (.2685, .55)], 6.3, .295, .3)
    trace(p, F_, "service-seam", "unit", BL, [(.224, .158), (.2255, .4), (.2235, .636)], 6.4, .2965, .0026)
    trace(p, F_, "bleach-line", "unit", BL, [(.236, .624), (.3, .617), (.38, .627), (.452, .612)], 6.4, .2965, .0026)
    touch(p, F_, "corner-rust", "unit", "rust", [(.418, .268), (.436, .262), (.438, .21), (.434, .156, K), (.42, .156, K), (.424, .205)], 6.5, .3, .305)
    touch(p, F_, "guard-rust", "unit", "rust", [(-.078, .178), (-.052, .172), (-.028, .177), (-.04, .162), (-.047, .153, K), (-.06, .153, K)], 6.5, .295, .3)
    hoop(p, "guard-rim", .2985, [.225, .223, .226, .224, .227, .224, .222, .225], .0042)
    hoop(p, "guard-ring-1", .3035, [.17, .168, .171, .169, .172, .169], .003)
    hoop(p, "guard-ring-2", .308, [.115, .117, .114, .116, .113, .115], .003)
    hoop(p, "guard-ring-3", .312, [.06, .061, .059, .061, .06, .059], .003)
    for k, a in enumerate((2, 46, 91, 134, 181, 224, 271, 316), 1): spoke(p, f"guard-spoke-{k}", a, .03, .314, .225, .299, .0026)
    disc(p, "guard-cap", "unit", "wire", .31, .319, .031, 9.5)
    s.wash(E_, "guard-bulge", "unit", [(.295, .172, K), (.301, .173), (.3125, .29), (.319, .37), (.3192, .43), (.3118, .52), (.3, .627), (.295, .628, K)], "neutral-tint-pale", .8, 4.9, role="texture")
    s.wash(P_, "guard-bulge", "unit", [(.295, -.258, K), (.301, -.257), (.3125, -.14), (.319, -.06), (.3192, .0), (.3118, .09), (.3, .197), (.295, .198, K)], "neutral-tint-pale", .8, 5, role="texture")

    lid = [(.03, -.3, K), (.16, -.302), (.295, -.3, K), (.2968, .1), (.295, .46, K), (.17, .4615), (.03, .46, K), (.0285, .06)]
    side, front = [(.03, .637, K), (.17, .6385), (.295, .637, K), (.295, .65, K), (.15, .6515), (.03, .65, K)], [(-.3, .637, K), (.1, .639), (.46, .637, K), (.46, .65, K), (.05, .6515), (-.3, .65, K)]
    for k in (1, 2):
        twin(p, f"lid-under-{k}", "unit", .1, .64)
        s.glaze(P_, f"lid-under-{k}", "unit", lid, "paper", .95, 6 + k / 10)
    plate(p, "lid", "unit", "sheet", (5, 7, 7), "EFP", .637, .65, lid, side, front)
    twin(p, "lid-shade", "unit", .16, .644)
    touch(p, P_, "lid-shade", "unit", "shade", [(.289, -.29, K), (.2915, .1), (.288, .44, K), (.272, .22), (.256, -.06), (.205, -.225), (.05, -.292, K)], 7.1, .65, .654)
    for id, points in (("lid-rib-1", [(.1, -.27), (.102, .0), (.099, .2)]), ("lid-rib-2", [(.225, -.18), (.222, .02), (.226, .2)]), ("lid-seam", [(.036, .224), (.16, .2265), (.289, .223)])):
        trace(p, P_, id, "unit", BL, points, 7.2, .651, .0028)
    mass(p, "side-cover", "unit", "cover", (0, 5, 5), "FP", *block(.09, .24, .31, .55, .456, .48, 8, .001, .001))
    for tag, y, r in (("liquid", .2, .0105), ("gas", .255, .0125)):
        line(p, f"{tag}-valve", "unit", "brass", (0, 5.2, 4.8), "FP", (.19, y, .452, r), (.1905, y + .001, .475, r), (.19, y, .492, r))
        line(p, f"{tag}-cap", "unit", "brass2", (0, 5.3, 4.9), "FP", (.19, y, .486, r + .003), (.19, y, .5, r + .002))

    for tag, z in BRACKETS:
        bone, seen = f"bracket-{tag}", "EFP" if tag == "near" else "FP"
        mass(p, f"arm-{tag}", bone, "steel", (8, 8, 3), seen, *block(.13, .55, .1, .13, z - .02, z + .02, 12, .001, .001))
        mass(p, f"leg-{tag}", bone, "steel", (8.1, 8.2, 3.2), seen, (.535, .13, z, .015, .02, 8), (.536, .27, z + .001, .0155, .0205, 8), (.535, .4, z, .015, .02, 8))
        line(p, f"strut-{tag}", bone, "steel2", (8.2, 7.9, 3.15), seen, (.222, .141, z, .0105), (.365, .254, z + .001, .0115), (.512, .374, z, .0105), wash=False)
        line(p, f"arm-{tag}-groove", bone, "steel3", (0, 0, 3.1), "P", (.16, .123, z, .0095), (.33, .124, z + .001, .0105), (.505, .123, z, .0095))
        for k, y in ((1, .16), (2, .3)): line(p, f"anchor-{tag}-{k}", bone, "bolt", (8.6, 8.6, 0), seen.replace("P", ""), (.543, y, z, .009), (.558, y, z, .008))
    touch(p, E_, "arm-near-shade", "bracket-near", "steel3", [(.515, .103, K), (.514, .121), (.4, .114), (.26, .108), (.2, .103, K)], 8.3, -.47, -.474)
    touch(p, E_, "leg-near-shade", "bracket-near", "steel3", [(.5475, .134, K), (.549, .27), (.547, .36, K), (.54, .28), (.536, .2), (.53, .134, K)], 8.3, -.47, -.474)
    touch(p, E_, "arm-near-rust", "bracket-near", "steelrust", [(.133, .103, K), (.178, .102), (.19, .113), (.164, .126), (.133, .127, K)], 8.4, -.47, -.476)
    touch(p, E_, "bend-near-rust", "bracket-near", "steelrust", [(.522, .128, K), (.547, .126, K), (.546, .16), (.536, .178), (.525, .158)], 8.4, -.47, -.476)
    touch(p, E_, "leg-near-rust", "bracket-near", "steelrust", [(.522, .397, K), (.548, .397, K), (.547, .366), (.536, .35), (.524, .372)], 8.4, -.47, -.476)


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.08, 0.0), (.25, .01), (.6, 0.0), (.7, .008), (.75, -.036), (.3, -.05), (-.05, -.042)])
    s.ground(F_, "ground", ROOT, [(-.58, 0.0), (-.1, .01), (.4, 0.0), (.6, .008), (.66, -.036), (.1, -.05), (-.55, -.042)])
    s.ground(P_, "ground", ROOT, [(.1, -.512), (.4, -.522), (.61, -.51), (.616, -.1), (.61, .25), (.666, .05), (.68, -.55), (.45, -.59), (.14, -.57)])
    for tag, z0, z1 in (("near", -.5, -.42), ("mid", -.04, .04), ("far", .42, .5)):
        mass(p, f"bearer-{tag}", "pallet", "warm", (1, 1, 1), "EF" if tag == "near" else "F", *block(0.0, .6, 0.0, .08, z0, z1, 8, .002, .002))
    glimpse(p, "near", (.166, .219, -.498, -.42), (.383, .435, -.5, -.422))
    glimpse(p, "mid", (.165, .22, -.04, .042), (.382, .436, -.042, .04))
    glimpse(p, "far", (.166, .22, .42, .498), (.382, .435, .421, .5))
    touch(p, E_, "bearer-near-shade", "pallet", "warm2", [(.588, .01, K), (.592, .066, K), (.42, .04), (.1, .011, K)], 1.1, -.5, -.51)
    touch(p, F_, "bearer-near-end", "pallet", "warm2", [(-.43, .01, K), (-.428, .068, K), (-.455, .036), (-.486, .01, K)], 1.1, .6, .61)
    touch(p, F_, "bearer-far-end", "pallet", "warm2", [(.49, .01, K), (.492, .068, K), (.468, .034), (.436, .01, K)], 1.1, .6, .61)
    boards = [[(0.0, -.5, K), (.16, -.498, K), (.164, .0), (.16, .5, K), (0.0, .5, K), (-.003, .1)],
              [(.22, -.5, K), (.38, -.5, K), (.377, .1), (.381, .498, K), (.221, .5, K), (.224, -.1)],
              [(.44, -.498, K), (.6, -.5, K), (.603, .05), (.6, .5, K), (.439, .5, K), (.436, .0)]]
    for k, plan in enumerate(boards, 1):
        x0, x1 = plan[0][0], plan[1][0]
        plate(p, f"deck-board-{k}", "pallet", "grey", (2, 2, 2), "EFP" if k == 3 else "EP", .078, .1, plan,
              [(x0, .078, K), (x1, .079, K), (x1, .1, K), (x0, .1, K)], [(-.5, .078, K), (.0, .081), (.5, .078, K), (.5, .1, K), (.1, .098), (-.5, .1, K)])
    touch(p, P_, "deck-board-3-shade", "pallet", "grey2", [(.588, -.485, K), (.592, .0), (.586, .34, K), (.568, -.02), (.54, -.3), (.47, -.483, K)], 2.1, .1, .108)
    touch(p, P_, "deck-board-2-warm", "pallet", "warm", [(.37, -.32, K), (.373, .05), (.366, .38), (.335, .15), (.33, -.1)], 2.1, .1, .108)
    touch(p, P_, "deck-moss", "pallet", "moss", [(.446, .49, K), (.553, .491, K), (.54, .468), (.513, .462), (.496, .436), (.47, .441), (.448, .42)], 2.2, .1, .109)

    mass(p, "foot-near", "unit", "zinc2", (3, 3, 0), "EF", *block(.03, .31, .1, .122, -.22, -.16, 6), wash=True)
    mass(p, "foot-far", "unit", "zinc2", (3, 3, 0), "F", *block(.03, .31, .1, .122, .32, .38, 6), wash=True)
    mass(p, "base-pan", "unit", "zinc", (3.1, 3.1, 0), "EF", *block(.03, .295, .118, .154, -.3, .46, 12, .002, .002))
    flat(p, E_, "coil-side", "unit", "fins", [(.03, .15, K), (.24, .151, K), (.243, .4), (.24, .636, K), (.13, .639), (.03, .636, K), (.027, .4)], 4, -.3, -.27)
    touch(p, E_, "coil-side-shade", "unit", "fins2", [(.231, .162, K), (.234, .42), (.226, .57, K), (.185, .37), (.06, .162, K)], 4.1, -.3, -.31)
    for k, (x, y0, y1) in enumerate(((.07, .18, .61), (.13, .54, .615), (.19, .175, .605)), 1):
        trace(p, E_, f"fin-{k}", "unit", AF, [(x, y0), (x + .002, y1)], 4.2, -.309, .0042)
    touch(p, E_, "flattened-fins", "unit", "dent", [(.076, .418), (.105, .388), (.15, .402), (.168, .465), (.146, .512), (.132, .455), (.1, .44)], 4.3, -.308, -.318)
    flat(p, E_, "corner-strip", "unit", "sheet", [(.24, .15, K), (.295, .15, K), (.297, .4), (.295, .636, K), (.24, .636, K)], 4.6, -.3, -.28)
    touch(p, E_, "corner-strip-shade", "unit", "shade", [(.289, .16, K), (.291, .55, K), (.27, .34), (.252, .16, K)], 4.7, -.3, -.31)
    lay(p, F_, "coil-back", "unit", "fins", [(-.3, .15), (.22, .15), (.22, .636), (-.3, .636)], .03, .058, role="body")
    lay(p, F_, "coil-back-shade", "unit", "fins2", [(-.29, .162), (-.293, .4), (-.283, .55), (-.18, .32), (.1, .162)], .03, .02)
    lay(p, F_, "flattened-fins-back", "unit", "dent", [(-.21, .31), (-.17, .27), (-.09, .28), (-.045, .36), (-.075, .4), (-.12, .335)], .024, .012)
    lay(p, F_, "back-panel", "unit", "sheet", [(.22, .15), (.46, .15), (.46, .636), (.22, .636)], .03, .05, role="body")
    lay(p, E_, "side-panel", "unit", "sheet", [(.05, .15), (.276, .15), (.276, .636), (.05, .636)], .44, .46, role="body")
    lay(p, E_, "side-panel-shade", "unit", "shade", [(.054, .162), (.053, .4), (.062, .56), (.095, .33), (.25, .162)], .46, .469)
    lay(p, E_, "partition", "unit", "zinc", [(.058, .15), (.275, .15), (.275, .636), (.058, .636)], .22, .236, role="body")

    s.glaze(F_, "fan-well", "unit", ring(FZ, FY, [.222, .219, .221, .222, .22, .222]), "neutral-tint-pale", .8, 3.2)
    touch(p, F_, "fan-well-cool", "unit", "fins2", polar((.205, 55, K), (.208, 100), (.21, 150), (.204, 205, K), (.15, 165), (.145, 105)), 3.3, .058, .066)
    line(p, "fan-motor", "unit", "zinc2", 0, "", (.12, FY, FZ, .046), (.2, FY, FZ, .045))
    touch(p, F_, "fan-blade-1", "fan", "blade", polar((.04, 58, K), (.12, 62), (.2, 74, K), (.206, 95), (.196, 116, K), (.11, 120), (.04, 128, K)), 4, .212, .238)
    touch(p, F_, "fan-blade-2", "fan", "blade", polar((.04, 176, K), (.118, 184), (.202, 193, K), (.204, 215), (.198, 235, K), (.112, 239), (.04, 248, K)), 4, .212, .238)
    touch(p, F_, "fan-blade-3", "fan", "blade", polar((.04, 298, K), (.122, 303), (.198, 314, K), (.206, 334), (.2, 356, K), (.108, 360), (.04, 368, K)), 4, .212, .238)
    disc(p, "fan-hub", "fan", "hub", .2, .26, .055, 4.5)
    radii = [.214, .212, .215, .216, .213, .212, .214, .216, .215, .213, .214, .216, .212, .214, .215, .213, .216, .214, .212, .215]
    flat(p, F_, "front-panel", "unit", "sheet", [(-.3, .15, K), (.1, .153), (.46, .15, K), (.463, .4), (.46, .636, K), (.05, .639), (-.3, .636, K), (-.303, .4)], 6, .275, .295, holes=[ring(FZ, FY, radii)], curve=True)
    touch(p, F_, "front-panel-shade", "unit", "shade", [(.449, .162, K), (.453, .4), (.446, .58, K), (.41, .36), (.29, .22), (.14, .162, K)], 6.1, .295, .303)
    touch(p, F_, "front-panel-core", "unit", "core", [(.451, .162, K), (.453, .32), (.42, .22), (.34, .162, K)], 6.2, .302, .31)
    touch(p, F_, "label-ghost", "unit", "cool", [(.27, .498, K), (.4, .501, K), (.402, .6, K), (.271, .598, K)], 6.3, .295, .303)
    touch(p, F_, "corner-rust", "unit", "rust", [(.4, .275), (.43, .268), (.43, .162, K), (.405, .162, K), (.41, .21)], 6.5, .306, .314)
    trace(p, F_, "service-seam", "unit", BL, [(.227, .165), (.2285, .625)], 6.4, .299, .004)
    hoop(p, "guard-rim", .301, [.225, .222, .227, .224, .226, .223], .006)
    hoop(p, "guard-ring", .31, [.13, .132, .129, .131, .128, .13], .005)
    for k, a in enumerate((47, 133, 226, 314), 1): spoke(p, f"guard-spoke-{k}", a, .02, .314, .225, .302, .0045)
    disc(p, "guard-cap", "unit", "wire", .306, .319, .035, 9.5)
    s.wash(E_, "guard-bulge", "unit", [(.295, .172, K), (.302, .175), (.319, .37), (.319, .43), (.302, .625), (.295, .628, K)], "neutral-tint-pale", .8, 4.9, role="texture")
    s.wash(P_, "guard-bulge", "unit", [(.295, -.258, K), (.302, -.255), (.319, -.06), (.319, .0), (.302, .195), (.295, .198, K)], "neutral-tint-pale", .8, 5, role="texture")

    lid = [(.03, -.3, K), (.17, -.303), (.295, -.3, K), (.298, .05), (.295, .46, K), (.15, .463), (.03, .46, K), (.027, .1)]
    side, front = [(.03, .632, K), (.16, .635), (.295, .632, K), (.295, .65, K), (.15, .653), (.03, .65, K)], [(-.3, .632, K), (.1, .635), (.46, .632, K), (.46, .65, K), (.0, .653), (-.3, .65, K)]
    for k in (1, 2):
        twin(p, f"lid-under-{k}", "unit", .1, .64)
        s.glaze(P_, f"lid-under-{k}", "unit", lid, "paper", .95, 6 + k / 10)
    plate(p, "lid", "unit", "sheet", (5, 7, 7), "EFP", .632, .65, lid, side, front)
    twin(p, "lid-shade", "unit", .16, .64)
    touch(p, P_, "lid-shade", "unit", "shade", [(.285, -.285, K), (.289, .1), (.283, .43, K), (.262, .12), (.225, -.17), (.07, -.288, K)], 7.1, .65, .657)
    trace(p, P_, "lid-rib", "unit", BL, [(.13, -.25), (.133, .19)], 7.2, .651, .0045)
    trace(p, P_, "lid-seam", "unit", BL, [(.04, .228), (.255, .2255)], 7.2, .651, .0045)
    mass(p, "side-cover", "unit", "cover", (0, 5, 5), "FP", *block(.09, .24, .31, .55, .452, .485, 6, .002, .002))
    for tag, y, r in (("liquid", .198, .015), ("gas", .258, .017)):
        line(p, f"{tag}-valve", "unit", "brass", (0, 5.2, 4.8), "FP", (.19, y, .452, r), (.191, y + .001, .478, r), (.19, y, .5, r - .001))

    for tag, z in BRACKETS:
        bone, seen = f"bracket-{tag}", "EFP" if tag == "near" else "FP"
        mass(p, f"arm-{tag}", bone, "steel", (8, 8, 3), seen, *block(.13, .55, .1, .132, z - .021, z + .021, 10, .002, .001))
        mass(p, f"leg-{tag}", bone, "steel", (8.1, 8.2, 3.2), seen, (.534, .13, z, .016, .021, 6), (.5355, .27, z + .001, .0165, .0215, 6), (.534, .4, z, .016, .021, 6))
        line(p, f"strut-{tag}", bone, "steel2", (8.2, 7.9, 3.15), seen, (.222, .143, z, .0145), (.365, .256, z + .001, .0155), (.508, .37, z, .0145), wash=False)
    touch(p, E_, "leg-near-shade", "bracket-near", "steel3", [(.5465, .136, K), (.5475, .34, K), (.538, .25), (.526, .136, K)], 8.3, -.471, -.48)
    touch(p, E_, "arm-near-rust", "bracket-near", "steelrust", [(.134, .104, K), (.19, .103), (.2, .118), (.134, .128, K)], 8.4, -.471, -.481)
    touch(p, E_, "leg-near-rust", "bracket-near", "steelrust", [(.522, .396, K), (.547, .396, K), (.545, .36), (.528, .35)], 8.4, -.471, -.481)


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.1, 0.0), (.3, .02), (.68, 0.0), (.76, -.07), (.3, -.1), (-.06, -.085)])
    s.ground(F_, "ground", ROOT, [(-.6, 0.0), (.0, .02), (.6, 0.0), (.68, -.07), (.1, -.1), (-.56, -.085)])
    s.ground(P_, "ground", ROOT, [(.15, -.52), (.6, -.53), (.625, -.1), (.625, .2), (.71, -.05), (.72, -.6), (.4, -.64), (.18, -.6)])
    for tag, z0, z1 in (("near", -.5, -.42), ("mid", -.04, .04), ("far", .42, .5)):
        mass(p, f"bearer-{tag}", "pallet", "warm2", (1, 1, 1), "EF" if tag == "near" else "F", *block(0.0, .6, 0.0, .066, z0, z1, 6, .003, .003), wash=True)
    plate(p, "deck", "pallet", "grey", (2, 2, 2), "EFP", .058, .1, [(0.0, -.5, K), (.3, -.506), (.6, -.5, K), (.606, .1), (.6, .5, K), (.25, .504), (0.0, .5, K), (-.005, -.1)],
          [(0.0, .058, K), (.3, .063), (.6, .058, K), (.6, .1, K), (.25, .097), (0.0, .1, K)], [(-.5, .058, K), (.0, .063), (.5, .058, K), (.5, .1, K), (.1, .096), (-.5, .1, K)])
    touch(p, P_, "deck-warm", "pallet", "warm", [(.575, -.47, K), (.578, .08), (.548, .34), (.478, .14), (.43, -.12), (.33, -.33), (.12, -.485, K)], 2.1, .1, .118)

    mass(p, "base-pan", "unit", "zinc", (3, 3, 0), "EF", *block(.03, .295, .1, .156, -.3, .46, 10, .003, .003), wash=True)
    s.wash(E_, "casing-side", "unit", [(.03, .15, K), (.16, .154), (.295, .15, K), (.298, .4), (.295, .65, K), (.15, .654), (.03, .65, K), (.026, .4)], "paper", .95, 4)
    lay(p, E_, "casing-side", "unit", "sheet", [(.03, .15), (.295, .15), (.295, .62), (.03, .62)], -.3, -.27, role="body")
    touch(p, E_, "coil-side", "unit", "fins", [(.05, .168, K), (.225, .17, K), (.23, .4), (.224, .61, K), (.052, .607, K), (.046, .38)], 4.1, -.3, -.315)
    touch(p, E_, "flattened-fins", "unit", "dent", [(.075, .4), (.14, .385), (.172, .45), (.15, .52), (.095, .5)], 4.2, -.314, -.334)
    lay(p, F_, "coil-back", "unit", "fins", [(-.3, .15), (.22, .15), (.22, .62), (-.3, .62)], .03, .06, role="body")
    lay(p, F_, "coil-back-shade", "unit", "fins2", [(-.28, .175), (-.284, .4), (-.27, .56), (-.14, .33), (.12, .175)], .03, .012)
    lay(p, F_, "back-panel", "unit", "sheet", [(.22, .15), (.46, .15), (.46, .62), (.22, .62)], .03, .06, role="body")
    lay(p, E_, "side-panel", "unit", "sheet", [(.06, .15), (.265, .15), (.265, .62), (.06, .62)], .43, .46, role="body")
    lay(p, E_, "side-panel-shade", "unit", "shade", [(.045, .17), (.044, .4), (.055, .57), (.11, .33), (.26, .17)], .46, .476)
    lay(p, E_, "partition", "unit", "zinc", [(.06, .15), (.265, .15), (.265, .62), (.06, .62)], .22, .25, role="body")

    s.glaze(F_, "fan-well", "unit", ring(FZ, FY, [.221, .217, .222, .219, .221]), "neutral-tint-pale", .8, 3.2)
    lay(p, F_, "fan-well", "unit", "fins2", polar((.2, 0), (.2, 45), (.2, 90), (.2, 135), (.2, 180), (.2, 225), (.2, 270), (.2, 315)), .06, .075)
    touch(p, F_, "fan-blade-1", "fan", "blade", polar((.03, 60, K), (.12, 58), (.2, 72, K), (.205, 96), (.19, 120, K), (.1, 125), (.03, 130, K)), 4, .205, .24)
    touch(p, F_, "fan-blade-2", "fan", "blade", polar((.03, 178, K), (.12, 179), (.2, 192, K), (.204, 215), (.192, 239, K), (.1, 244), (.03, 250, K)), 4, .205, .24)
    touch(p, F_, "fan-blade-3", "fan", "blade", polar((.03, 298, K), (.12, 299), (.2, 311, K), (.205, 336), (.191, 360, K), (.1, 364), (.03, 370, K)), 4, .205, .24)
    disc(p, "fan-hub", "fan", "hub", .2, .262, .06, 4.5)
    radii = [.21, .208, .212, .211, .209, .212, .21, .208, .211, .212, .209, .21, .212, .208, .21, .211]
    s.wash(F_, "front-panel", "unit", [(-.3, .15, K), (.1, .154), (.46, .15, K), (.464, .4), (.46, .65, K), (.05, .655), (-.3, .65, K), (-.304, .4)], "paper", .95, 6, holes=[ring(FZ, FY, radii)])
    lay(p, F_, "front-panel", "unit", "sheet", [(-.3, .15), (.46, .15), (.46, .62), (-.3, .62)], .265, .295, role="body", holes=[ring(FZ, FY, radii)])
    touch(p, F_, "front-panel-shade", "unit", "shade", [(.442, .175, K), (.448, .42), (.438, .59, K), (.38, .34), (.17, .175, K)], 6.1, .295, .312)
    p.add(lathe("guard-rim", "unit", GW, "graphite", [[.297, .216], [.311, .216], [.311, .23], [.297, .23], [.297, .216]], [1, 0, 0], p.local("unit", (0.0, FY, FZ)), role="detail", tone=.35))
    lid = [(.03, -.3, K), (.18, -.305), (.295, -.3, K), (.3, .08), (.295, .46, K), (.14, .465), (.03, .46, K), (.026, .05)]
    for k in (1, 2):
        twin(p, f"lid-under-{k}", "unit", .265, .54)
        s.glaze(P_, f"lid-under-{k}", "unit", lid, "paper", .95, 6 + k / 10)
    twin(p, "lid", "unit", .265, .56)
    plate(p, "lid", "unit", "sheet", (0, 0, 7), "P", .612, .65, lid, (), ())
    twin(p, "lid-shade", "unit", .265, .58)
    touch(p, P_, "lid-shade", "unit", "shade", [(.275, -.27, K), (.281, .1), (.27, .4, K), (.235, .05), (.08, -.275, K)], 7.1, .65, .665)
    mass(p, "valve-block", "unit", "brass", (0, 5, 5), "FP", (.19, .175, .468, .032, .032, 4), (.192, .225, .469, .033, .031, 4), (.19, .28, .468, .032, .032, 4), wash=True)

    for tag, z in BRACKETS:
        bone, seen = f"bracket-{tag}", "EFP" if tag == "near" else "FP"
        mass(p, f"arm-{tag}", bone, "steel3", (8, 8, 3), seen, *block(.13, .55, .1, .142, z - .023, z + .023, 8, .003, .001), wash=True)
        mass(p, f"leg-{tag}", bone, "steel2", (8.1, 8.2, 3.2), seen, (.525, .13, z, .025, .023, 5), (.527, .27, z + .001, .0255, .0235, 5), (.525, .4, z, .025, .023, 5), wash=True)
    touch(p, E_, "leg-near-rust", "bracket-near", "steelrust", [(.505, .392, K), (.546, .392, K), (.545, .32), (.515, .335)], 8.4, -.473, -.49)


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.14, 0.0), (.3, .04), (.76, 0.0), (.68, -.2), (-.06, -.18)])
    s.ground(F_, "ground", ROOT, [(-.62, 0.0), (.0, .04), (.66, 0.0), (.58, -.2), (-.52, -.18)])
    s.ground(P_, "ground", ROOT, [(.2, -.54), (.62, -.53), (.64, .1), (.8, -.3), (.62, -.72)])
    plate(p, "pallet", "pallet", "warm", (1, 1, 1), "EFP", 0.0, .1, [(0.0, -.5, K), (.6, -.5, K), (.612, .1), (.6, .5, K), (0.0, .5, K), (-.01, -.1)],
          [(0.0, 0.0, K), (.6, 0.0, K), (.6, .1, K), (.3, .108), (0.0, .1, K)], [(-.5, 0.0, K), (.5, 0.0, K), (.5, .1, K), (.0, .108), (-.5, .1, K)], role="texture")
    plan = [(.03, -.3, K), (.295, -.3, K), (.306, .1), (.295, .46, K), (.03, .46, K), (.02, .06)]
    for k in (1, 2):
        twin(p, f"unit-under-{k}", "unit", .05, .5)
        s.glaze(P_, f"unit-under-{k}", "unit", plan, "paper", .95, 5 + k / 10)
    plate(p, "unit", "unit", "sheet", (3, 3, 6), "EFP", .1, .65, plan, [(.03, .1, K), (.295, .1, K), (.305, .4), (.295, .65, K), (.16, .66), (.03, .65, K), (.022, .35)],
          [(-.3, .1, K), (.46, .1, K), (.47, .4), (.46, .65, K), (.05, .66), (-.3, .65, K), (-.308, .4)])
    touch(p, E_, "coil-side", "unit", "fins2", [(.07, .17), (.225, .16), (.24, .4), (.215, .59), (.12, .5), (.07, .35)], 3.1, -.3, -.335)
    lay(p, F_, "coil-back", "unit", "fins2", [(-.26, .17), (-.265, .42), (-.24, .58), (-.02, .42), (.18, .2)], .03, -.0)
    disc(p, "fan-disc", "fan", "blade", .285, .322, .18, 4)
    touch(p, F_, "fan-core", "fan", "hub", polar((.15, 262, K), (.158, 300), (.155, 345), (.145, 28, K), (.105, 350), (.095, 305)), 4.1, .32, .34)
    touch(p, F_, "front-drop", "unit", "shade", [(.43, .17, K), (.44, .42), (.42, .55), (.33, .32), (.2, .17, K)], 3.2, .295, .325)
    twin(p, "lid-drop", "unit", .05, .54)
    touch(p, P_, "lid-drop", "unit", "shade", [(.265, -.25, K), (.27, .15), (.25, .33), (.18, -.05), (.06, -.26, K)], 6.1, .65, .67)
    mass(p, "bracket-arm", "bracket-near", "steel3", (8, 8, 3), "EFP", *block(.13, .55, .1, .18, -.4725, -.3575, 6, .004, .003), wash=True)
    mass(p, "bracket-leg", "bracket-near", "steel2", (8, 8, 3), "EF", *block(.465, .55, .17, .4, -.4725, -.3575, 6, .003, .003), wash=True)


SHEETS = [
    (50, s50,
     [("From the front the bleached panel is bare paper round one big opening: three dark sickle strokes with sepia edges over a pale well with a cool crescent, under a pencil spider of four rings and eight spokes; a neutral shade with a dark pool runs down the valve end, the label left a cool ghost, two sienna runs mark the rust. From the side the coil is a pale grey field with a blue wedge, pencil fins and a flattened patch; beside it stands the bracket, upside down, in bare paper with a grey strut and rusty ends.",
       "Von vorn ist die ausgebleichte Front blankes Papier um eine große Öffnung: drei dunkle Sichelstriche mit Sepiakanten über einem hellen Schacht mit kühler Mondsichel, unter einer Bleistiftspinne aus vier Ringen und acht Speichen;"
       " am Ventilende läuft ein neutraler Schatten mit dunkler Lache herab, das Etikett hinterließ ein kühles Schattenbild, zwei Sienaläufe zeigen den Rost."
       " Von der Seite ist das Register ein hellgraues Feld mit blauem Keil, Bleistiftlamellen und einer flachgedrückten Stelle; daneben steht die Konsole kopfüber in blankem Papier mit grauer Strebe und rostigen Enden."),
      ("Unit, pallet and brackets keep their true sizes; the strut is painted 22 mm round, the anchor stubs 17 mm, the valve caps 5 mm wider than built.",
       "Gerät, Palette und Konsolen behalten ihre Maße; die Strebe ist 22 mm rund gemalt, die Ankerstummel 17 mm, die Ventilkappen 5 mm breiter als gebaut."),
      ("Seven pencil strokes stand for the fins, a pale bulge for the guard seen edge-on; the bearers keep the warm wood under the greyed boards.",
       "Sieben Bleistiftstriche stehen für die Lamellen, eine helle Wölbung für das Gitter von der Kante; die Kufen behalten warmes Holz unter den vergrauten Brettern."),
      ("Screws, nails, stem caps, anchor nuts, the far bracket and left foot in the side view.",
       "Schrauben, Nägel, Spindelkappen, Ankermuttern, die ferne Konsole und der linke Fuß in der Seitenansicht.")],
     [("A hollow casing of thin plates with swayed edges: front panel with a real round opening, coil at the back and on the right side, partition, lid; behind the opening the motor on two rails, a hub and three sickle blades on the fan bone; second touches are thin sheets cut from the painted outlines, 4 to 6 mm proud.",
       "Ein hohles Gehäuse aus dünnen Blechen mit schwankenden Kanten: Front mit echter runder Öffnung, Register hinten und rechts, Trennwand, Deckel;"
       " hinter der Öffnung der Motor auf zwei Schienen, Nabe und drei Sichelflügel auf dem Lüfterknochen; zweite Lavierungen sind dünne Blätter aus den gemalten Umrissen, 4 bis 6 mm vorstehend."),
      ("Plates 12 mm, coil 22 to 25 mm, guard wires 5 to 8 mm, blades 18 mm thick.", "Bleche 12 mm, Register 22 bis 25 mm, Gitterdrähte 5 bis 8 mm, Flügel 18 mm dick."),
      ("The blades are flat; a sepia edge stands for their pitch. The bracket channels are soft bars with a dark line where they are open.",
       "Die Flügel sind eben; eine Sepiakante steht für ihre Schränkung. Die Konsolenprofile sind weiche Stäbe mit einem dunklen Strich an der offenen Seite."),
      ("Ground wash, compressor, accumulator and control box behind the partition.", "Bodenlavierung, Verdichter, Abscheider und Schaltkasten hinter der Trennwand.")]),
    (100, s100,
     [("Paper front with three dark blades under a spider of two rings and four spokes, one shade with a small dark pool, the cool label ghost and one rust run; the coil a grey field with a blue wedge, three fin strokes and the flattened patch as one mark; the brackets bare paper with a grey strut and two rust touches; two ochre valves.",
       "Papierfront mit drei dunklen Flügeln unter einer Spinne aus zwei Ringen und vier Speichen, ein Schatten mit kleiner dunkler Lache, das kühle Schattenbild des Etiketts und ein Rostlauf;"
       " das Register ein graues Feld mit blauem Keil, drei Lamellenstrichen und der flachgedrückten Stelle als einem Fleck; die Konsolen blankes Papier mit grauer Strebe und zwei Rosttupfern; zwei Ventile in Ocker."),
      ("Valves painted 30 and 34 mm thick, strut 30 mm, cover 33 mm deep, foot rails 60 mm wide.", "Ventile 30 und 34 mm dick gemalt, Strebe 30 mm, Abdeckung 33 mm tief, Fußschienen 60 mm breit."),
      ("The deck is three wide boards; valve and cap are one touch; the lid has one rib and its seam.", "Das Deck sind drei breite Bretter; Ventil und Kappe sind ein Tupfer; der Deckel hat eine Sicke und seine Naht."),
      ("Anchors, motor rails, bleach line, blade edges, wood grain, the rust under the guard.", "Anker, Motorschienen, Bleichlinie, Flügelkanten, Holzmaserung, der Rost unter dem Gitter.")],
     [("Hollow casing of 20 mm plates with a real opening, coil L, partition and lid; motor, hub and three broad blades; guard of a rim, one ring and four spokes; touches 8 to 10 mm proud.",
       "Hohles Gehäuse aus 20-mm-Blechen mit echter Öffnung, Registerwinkel, Trennwand und Deckel; Motor, Nabe und drei breite Flügel; Gitter aus Rand, einem Ring und vier Speichen; Tupfer 8 bis 10 mm vorstehend."),
      ("Guard wires 9 to 12 mm, blades 26 mm thick.", "Gitterdrähte 9 bis 12 mm, Flügel 26 mm dick."),
      ("The brackets are soft bars without their channel; valves are round stubs.", "Die Konsolen sind weiche Stäbe ohne ihr Profil; die Ventile sind runde Stummel."),
      ("Ground wash, compressor, control box, motor rails, fins at the back.", "Bodenlavierung, Verdichter, Schaltkasten, Motorschienen, Lamellen an der Rückseite.")]),
    (200, s200,
     [("One wash per mass: paper casing with one neutral touch, a round opening with three dark strokes and a sepia hub, a grey coil field with one dark patch, a blue base band, the grey deck with a warm glaze on sienna bearers, two bracket angles, one ochre dot.",
       "Eine Lavierung je Masse: Papiergehäuse mit einem neutralen Tupfer, eine runde Öffnung mit drei dunklen Strichen und Sepianabe, ein graues Registerfeld mit einem dunklen Fleck, ein blaues Sockelband,"
       " das graue Deck mit warmer Lasur auf Kufen in Siena, zwei Konsolenwinkel, ein Ockerpunkt."),
      ("Bracket legs painted 50 mm (0.25 mm on paper) instead of 30 mm, arms 42 mm, deck 42 mm, valve dot 64 by 105 mm.",
       "Konsolenschenkel 50 mm (0,25 mm auf dem Papier) statt 30 mm gemalt, Arme 42 mm, Deck 42 mm, Ventilpunkt 64 mal 105 mm."),
      ("Feet and pan are one band, both valves one dot, the boards one slab; the pencil edge of the opening is the guard rim.", "Füße und Wanne sind ein Band, beide Ventile ein Punkt, die Bretter eine Platte; die Bleistiftkante der Öffnung ist der Gitterrand."),
      ("Struts, guard wires, side cover, label ghost, fins, seams, all rust but the one at the leg end.", "Streben, Gitterdrähte, Abdeckung, Schattenbild des Etiketts, Lamellen, Nähte, aller Rost bis auf den am Schenkelende.")],
     [("Hollow box of 30 mm walls with the round opening, a blue floor inside, hub and three blades on the fan bone, the guard as its rim; deck on three bearers, two plain angles; touches 15 to 20 mm proud.",
       "Hohler Kasten aus 30-mm-Wänden mit der runden Öffnung, innen ein blauer Grund, Nabe und drei Flügel auf dem Lüfterknochen, das Gitter als sein Rand; Deck auf drei Kufen, zwei schlichte Winkel; Tupfer 15 bis 20 mm vorstehend."),
      ("Guard rim 14 mm, blades 35 mm thick, lid 38 mm.", "Gitterrand 14 mm, Flügel 35 mm dick, Deckel 38 mm."),
      ("The motor is hidden behind the blue floor and left out.", "Der Motor läge hinter dem blauen Grund und fehlt."),
      ("Ground wash, compressor, control box, motor.", "Bodenlavierung, Verdichter, Schaltkasten, Motor.")]),
    (500, s500,
     [("One pencil contour: the paper block of the unit. Without a line one dark fan disc with a sepia comma, the blue coil end, a grey drop, the warm pallet slab and one dark bracket angle.",
       "Eine Bleistiftkontur: der Papierblock des Geräts. Ohne Linie eine dunkle Lüfterscheibe mit Sepiakomma, das blaue Registerende, ein grauer Tropfen, die warme Palette und ein dunkler Konsolenwinkel."),
      ("Both brackets are one angle 115 mm wide, its arm 80 mm and its leg 85 mm thick; the fan disc is 360 mm across.", "Beide Konsolen sind ein Winkel von 115 mm Breite, der Arm 80 mm und der Schenkel 85 mm dick; die Lüfterscheibe misst 360 mm."),
      ("Fan, guard and opening are one disc; pan, casing and lid one block; boards and bearers one slab.", "Lüfter, Gitter und Öffnung sind eine Scheibe; Wanne, Gehäuse und Deckel ein Block; Bretter und Kufen eine Platte."),
      ("Valves (under 0.3 mm on paper), cover, dents, rust, label ghost and all pencil details.", "Ventile (unter 0,3 mm auf dem Papier), Abdeckung, Dellen, Rost, Schattenbild und alle Bleistiftdetails.")],
     [("One soft block with a turned dark disc and a sepia comma that turn on the fan bone, blue sheets on the coil end and the back, grey sheets on front and lid, the pallet slab and one bracket angle on its own bone.",
       "Ein weicher Block mit gedrehter dunkler Scheibe und Sepiakomma, die sich auf dem Lüfterknochen drehen, blaue Blätter am Registerende und hinten, graue Blätter auf Front und Deckel, die Palette und ein Konsolenwinkel auf eigenem Knochen."),
      ("Touches 20 to 35 mm proud, disc 27 mm in front of the panel.", "Tupfer 20 bis 35 mm vorstehend, Scheibe 27 mm vor der Front."),
      ("The casing is not hollow at this scale.", "Das Gehäuse ist in diesem Maßstab nicht hohl."),
      ("Ground wash, valves, guard wires.", "Bodenlavierung, Ventile, Gitterdrähte.")]),
]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
