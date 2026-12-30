"""🌬️ Used residential heat recovery unit on a Euro pallet in aquarell at 1:50, 1:100, 1:200 and 1:500: the casing left as bare paper inside a swaying pencil contour, its open front a wet neutral pool that dissolves toward the light round the paper hexagon of the exchanger, four sawn duct stubs in pale ultramarine with a sienna bloom at the cut, the dusty filter pulled out, the cover leaning behind, ochre pallet and two sienna bearers. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, text, ring, stroke, lathe, cut
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/used-mvhr-wall-unit", "pallet"
PINE, SPR, PSA, EPP, HX, PPB, PPW, MED, DUCT, GALV, EPDM, LAB, GLASS = "pallet-pine", "spruce", "painted-steel-aged", "epp-foam", "ps-plate", "pp-black", "pp-white", "filter-media-dusty", "galv-duct", "galv", "epdm", "paper-label", "display-glass"
INK = {"pine": (PINE, "yellow-ochre-pale", .88), "pine2": (PINE, "yellow-ochre", .66),
       "wood": (SPR, "burnt-sienna-pale", .88), "wood2": (SPR, "burnt-sienna", .64),
       "sheet": (PSA, "paper", .95), "shade": (PSA, "neutral-tint-pale", .8), "core": (PSA, "neutral-tint", .6), "cool": (PSA, "shadow-blue", .75), "dust": (PSA, "yellow-ochre-pale", .7),
       "foam": (EPP, "neutral-tint-pale", .85), "foam2": (EPP, "neutral-tint", .62), "pit": (EPP, "sepia", .5), "lime": (EPP, "paper", .95),
       "hex": (HX, "paper", .95), "hex2": (HX, "shadow-blue", .75),
       "black": (PPB, "neutral-tint", .6), "black2": (PPB, "sepia", .5), "gleam": (PPB, "shadow-blue", .8),
       "media": (MED, "neutral-tint-pale", .85), "media2": (MED, "neutral-tint", .6),
       "zinc": (DUCT, "ultramarine-pale", .85), "zinc2": (DUCT, "neutral-tint", .6), "rust": (DUCT, "burnt-sienna", .64),
       "rail": (GALV, "ultramarine-pale", .85), "pad": (EPDM, "neutral-tint", .55), "trap": (PPW, "paper", .95), "trap2": (PPW, "shadow-blue", .75),
       "label": (LAB, "shadow-blue", .7), "glass": (GLASS, "neutral-tint", .6)}
NOTES = text("Used heat recovery unit stored on a Euro pallet, painted wet: the casing stays bare paper in a swaying pencil contour, the open front is a neutral pool that thins out toward the light round the paper hexagon of the exchanger, the sawn duct stubs are pale ultramarine with a sienna bloom at the cut, the dusty filter stands out of the fascia, the cover leans behind, pallet and bearers are ochre and sienna.",
             "Gebrauchtes Lüftungsgerät mit Wärmerückgewinnung auf einer Europalette, nass gemalt: das Gehäuse bleibt blankes Papier in einer schwankenden Bleistiftkontur, die offene Front ist eine neutrale Lache,"
             " die zum Licht hin um das Papiersechseck des Übertragers ausläuft, die gesägten Rohrstücke sind helles Ultramarin mit einer Rostblüte in Siena am Schnitt, der staubige Filter steht aus der Blende,"
             " die Abdeckung lehnt dahinter, Palette und Kanthölzer sind Ocker und Siena.")
SEEN = {"E": E_, "F": F_, "P": P_}


def keep(p, id, seen, wash=False):
    """🙈 Leaves a body only in the views that show it; `wash` makes it a second wash without a line."""
    for key, view in SEEN.items():
        if key not in seen: p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] != id]
    if wash: pool(p, {id})


def mass(p, id, bone, ink, z, seen, *rings, wash=False):
    """☁️ A soft body of stacked hand-placed rings, drawn in the views named in `seen` (none: a body only the model has)."""
    kept = {view: shapes[:] for view, shapes in p.s.views.items()}
    for view in p.s.views: p.s.views[view] = []
    p.cloud(id, bone, ink, z, *rings)
    fresh = p.s.views
    p.s.views = kept
    for key in seen:
        for shape in fresh[SEEN[key]]: p.s._add(SEEN[key], shape)
    if wash: pool(p, {id})


def veil(p, id, bone, ink, z, seen, *rings):
    """🫥 A paper underlay that only the drawing has."""
    mass(p, id, bone, ink, z, seen, *rings, wash=True)
    p.solids[:] = [solid for solid in p.solids if solid["id"] != id]


def block(x0, x1, y0, y1, z0, z1, e, sx=0.0, sz=0.0):
    """🧱 Three rings of a pillow between hand-chosen faces, the middle one wandering by (sx, sz)."""
    x, z, a, b = (x0 + x1) / 2, (z0 + z1) / 2, (x1 - x0) / 2, (z1 - z0) / 2
    return (x, y0, z, a, b, e), (x + sx, (y0 + y1) / 2, z + sz, a + .001, b + .001, e), (x, y1, z, a, b, e)


def lay(p, view, id, bone, ink, outline, lo, hi, role="texture", holes=()):
    """🌘 A body cut from a hand-drawn outline of one view, between the world depths lo and hi."""
    o = p.s.bones[bone]["frame"]["o"]
    material, swatch, tone = INK[ink]
    k, plane, turn = {E_: (2, "xy", lambda a, b: (a - o[0], b - o[1])), F_: (0, "yz", lambda a, b: (b - o[1], a - o[2])), P_: (1, "zx", lambda a, b: (b - o[2], a - o[0]))}[view]
    extra = {"holes": [[list(turn(a, b)) for a, b, *_ in hole] for hole in holes]} if holes else {}
    p.add(cut(id, bone, material, swatch, [turn(a, b) for a, b, *_ in outline], plane, min(lo, hi) - o[k], max(lo, hi) - o[k], role=role, tone=tone, **extra))


def paint(p, view, id, bone, ink, outline, z, role="texture", holes=(), curve=True):
    """💧 A wash that only the drawing has."""
    p.s.wash(view, id, bone, outline, INK[ink][1], INK[ink][2], z, role=role, curve=curve, holes=holes)


def touch(p, view, id, bone, ink, outline, z, lo, hi, role="texture", holes=(), curve=True):
    """💧 One hand-drawn outline as a wash in the drawing and as a proud body in the model."""
    paint(p, view, id, bone, ink, outline, z, role, holes, curve)
    lay(p, view, id, bone, ink, outline, lo, hi, role, holes)


def line(p, view, id, bone, points, z):
    """✏️ A pencil stroke of the drawing."""
    p.s.pencil(view, id, bone, points, z)


def wire(p, id, bone, material, a, b, r):
    """✏️ A graphite stroke of the model from the world point a to b."""
    p.add(stroke(id, bone, material, "graphite", p.local(bone, a), p.local(bone, b), r, r, role="detail", tone=.35))


def pipe(p, id, ink, x, z, y0, y1, outer, inner, foot=None):
    """🛢️ An upright open duct of the model with a rim, an inside and a dark floor."""
    material, swatch, tone = INK[ink]
    h = y1 - y0
    p.add(lathe(id, "unit", material, swatch, [[0, inner], [0, outer], [h, outer], [h, inner], [0, inner]], [0, 1, 0], p.local("unit", (x, y0, z)), tone=tone))
    if foot:
        p.add(lathe(f"{id}-throat", "unit", PPB, "neutral-tint", [[0, 0], [0, inner], [foot, inner], [foot, 0]], [0, 1, 0], p.local("unit", (x, y0, z)), role="texture", tone=.6))


def lee(p, id, x, z, y0, y1, outer, *swell):
    """🌗 The second touch of a duct in the model: a lens round its shadow side that swells by the hand-chosen steps and thins out to nothing at both ends, from 12 degrees off ahead round to the right side."""
    step = 88 / (len(swell) - 1)
    at = lambda q, k: (x + q * math.cos(math.radians(12 + k * step)), z - q * math.sin(math.radians(12 + k * step)))
    lay(p, P_, id, "unit", "zinc2", [at(outer + q, k) for k, q in enumerate(swell)] + [at(outer - .009, k) for k in reversed(range(len(swell)))], y0, y1)


def crescent(cx, cz, r0, r1, a0, a1, n=7):
    """🌙 The plan outline of a shell round a duct at (cx, cz): from a0 to a1 degrees, 0 pointing ahead and 90 to the right side."""
    arc = lambda r, a: (cx + r * math.cos(math.radians(a)), cz - r * math.sin(math.radians(a)))
    outer = [arc(r1, a0 + (a1 - a0) * i / (n - 1)) for i in range(n)]
    inner = [arc(r0, a1 - (a1 - a0) * i / (n - 1)) for i in range(n)]
    return [(*outer[0], K), *outer[1:-1], (*outer[-1], K), (*inner[0], K), *inner[1:-1], (*inner[-1], K)]


def leaf(p, id, ink, z, views, sections, line=True, solid=True):
    """🚪 The cover plate in the frame of its own leaning bone: sections (up the plate, depth, sideways, half depth, half width, exponent)."""
    material, swatch, tone = INK[ink]
    p.soft(id, "cover", sections, swatch, material, tone, z, line=line, views=views, cap=(0, 0), flow=0 if line else 2, solid=solid)


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.61, 0.0), (-.2, .006), (.25, 0.0), (.62, .004), (.68, -.02), (.1, -.029), (-.58, -.025)])
    s.ground(F_, "ground", ROOT, [(-.41, 0.0), (-.1, .006), (.2, 0.0), (.42, .004), (.47, -.02), (.05, -.029), (-.39, -.025)])
    s.ground(P_, "ground", ROOT, [(-.45, -.41), (.1, -.42), (.61, -.405), (.615, -.1), (.61, .2), (.65, .05), (.66, -.44), (.5, -.465), (-.2, -.45)])

    lay(p, E_, "skid-near", ROOT, "pine", [(-.6, 0), (-.1, .001), (.6, 0), (.599, .021), (.1, .023), (-.6, .022)], -.4, -.3, "body")
    lay(p, E_, "skid-mid", ROOT, "pine", [(-.6, 0), (.6, 0), (.6, .022), (-.6, .022)], -.0725, .0725, "body")
    lay(p, E_, "skid-far", ROOT, "pine", [(-.6, 0), (.6, 0), (.6, .022), (-.6, .022)], .3, .4, "body")
    paint(p, E_, "skid-near", ROOT, "pine", [(-.6, 0, K), (-.1, .001), (.6, 0, K), (.599, .021, K), (.1, .023), (-.6, .022, K)], 1, "body")
    for tag, z0, z1 in (("near", -.4, -.302), ("mid", -.071, .072), ("far", .301, .4)):
        paint(p, F_, f"skid-{tag}", ROOT, "pine", [(z0, 0, K), (z1, .001, K), (z1 - .001, .022, K), (z0, .021, K)], 8)
        for k, x0, x1, lean in ((0, -.6, -.457, .003), (1, -.071, .073, -.002), (2, .456, .6, .002)):
            mass(p, f"block-{tag}-{k}", ROOT, "pine", (1.2, 8.2, 0), ("E" if tag == "near" else "") + ("F" if k == 2 else ""), *block(x0, x1, .021, .101, z0, z1, 10, lean, lean / 2))
    for k, x0, x1 in ((0, -.6, -.456), (1, -.072, .071), (2, .455, .6)):
        lay(p, P_, f"stringer-{k}", ROOT, "pine2", [(x0, -.398), (x1, -.4), (x1 - .002, .1), (x1, .4), (x0 + .001, .399), (x0 + .002, 0)], .1, .122)
    for k, x0, x1, z0, z1 in ((0, -.598, -.457, -.254, -.217), (1, -.597, -.455, -.112, -.076), (2, -.598, -.457, .075, .111), (3, -.597, -.456, .217, .252), (4, .456, .597, -.254, -.216), (5, .455, .598, -.111, -.076), (6, .457, .597, .074, .112), (7, .455, .597, .217, .253)):
        paint(p, P_, f"gap-{k}", ROOT, "pine2", [(x0, z0, K), (x1, z0 + .001, K), (x1 - .001, z1, K), (x0 + .001, z1 - .001, K)], .5, curve=False)
    boards = ((0, [(-.6, -.4, K), (0, -.397), (.6, -.4, K), (.598, -.33), (.6, -.257, K), (.1, -.254), (-.6, -.256, K)]),
              (1, [(-.598, -.214, K), (.1, -.217), (.6, -.213, K), (.599, -.115, K), (-.1, -.112), (-.6, -.115, K)]),
              (2, [(-.6, -.071, K), (-.1, -.075), (.597, -.072, K), (.6, .074, K), (.1, .071), (-.6, .073, K)]),
              (3, [(-.6, .115, K), (.1, .112), (.6, .115, K), (.597, .213, K), (-.1, .216), (-.598, .212, K)]),
              (4, [(-.6, .256, K), (0, .253), (.6, .257, K), (.6, .4, K), (.1, .397), (-.597, .4, K)]))
    for k, outline in boards:
        touch(p, P_, f"deck-{k}", ROOT, "pine", outline, 1, .122, .144, "body")
    paint(p, E_, "deck-edge", ROOT, "pine", [(-.6, .1, K), (-.2, .102), (.6, .1, K), (.6, .143, K), (.1, .145), (-.6, .144, K)], 1.4, "body")
    paint(p, F_, "deck-edge", ROOT, "pine", [(-.4, .1, K), (.1, .102), (.4, .1, K), (.4, .143, K), (.05, .145), (-.4, .144, K)], 8.4, "body")
    paint(p, E_, "deck-underside", ROOT, "pine2", [(-.592, .104, K), (0, .106), (.594, .104, K), (.596, .136, K), (.42, .122), (.1, .117), (-.4, .114)], 1.5)
    paint(p, F_, "deck-underside", ROOT, "pine2", [(-.39, .104, K), (0, .106), (.394, .104, K), (.396, .138, K), (.25, .123), (0, .117), (-.3, .113)], 8.5)
    touch(p, E_, "block-touch-0", ROOT, "pine2", [(-.464, .026, K), (-.462, .092, K), (-.49, .07), (-.53, .04), (-.585, .026, K)], 1.3, -.4, -.405)
    touch(p, E_, "block-touch-1", ROOT, "pine2", [(.066, .026, K), (.068, .094, K), (.035, .075), (.02, .04), (-.05, .026, K)], 1.3, -.4, -.405)
    touch(p, E_, "block-touch-2", ROOT, "pine2", [(.594, .026, K), (.595, .09, K), (.56, .062), (.53, .045), (.475, .026, K)], 1.3, -.4, -.405)
    touch(p, F_, "block-side-near", ROOT, "pine2", [(-.309, .026, K), (-.308, .09, K), (-.335, .06), (-.385, .026, K)], 8.3, .6, .605)
    touch(p, F_, "block-side-mid", ROOT, "pine2", [(.066, .026, K), (.067, .093, K), (.03, .07), (.01, .04), (-.055, .026, K)], 8.3, .6, .605)
    touch(p, F_, "block-side-far", ROOT, "pine2", [(.394, .026, K), (.395, .088, K), (.365, .06), (.315, .026, K)], 8.3, .6, .605)
    touch(p, P_, "deck-touch-0", ROOT, "pine2", [(.594, -.394, K), (.592, -.29), (.5, -.35), (.36, -.375), (.29, -.394, K)], 1.1, .144, .149)
    touch(p, P_, "deck-touch-2", ROOT, "pine2", [(.592, -.066, K), (.594, .03), (.53, -.015), (.4, -.045), (.32, -.066, K)], 1.1, .144, .149)
    touch(p, P_, "deck-touch-4", ROOT, "pine2", [(.594, .264, K), (.594, .35), (.52, .3), (.42, .282), (.33, .264, K)], 1.1, .144, .149)
    line(p, E_, "stamp", ROOT, [(-.045, .06), (-.025, .078), (.015, .077), (.03, .06), (.01, .046), (-.03, .047), (-.045, .06)], 1.4)
    for k, a in enumerate(([(-.58, -.33), (-.5, -.322), (-.44, -.328)], [(.31, -.165), (.42, -.158), (.56, -.166)], [(-.57, .015), (-.5, .02), (-.44, .012)], [(.33, .33), (.45, .338), (.57, .33)])):
        line(p, P_, f"grain-{k}", ROOT, a, 1.2)

    mass(p, "bearer-back", ROOT, "wood", (2, .8, .8), "E", *block(-.25, -.19, .144, .224, -.38, .38, 10, .002, .001))
    veil(p, "bearer-front-under", ROOT, "sheet", (0, 6.9, 0), "F", *block(.16, .22, .144, .224, -.38, .38, 10, -.002, .001))
    mass(p, "bearer-front", ROOT, "wood", (2, 7, .8), "EF", *block(.16, .22, .144, .224, -.38, .38, 10, -.002, .001))
    touch(p, E_, "bearer-back-touch", ROOT, "wood2", [(-.195, .15, K), (-.194, .215, K), (-.212, .19), (-.222, .165), (-.244, .15, K)], 2.1, -.38, -.385)
    touch(p, E_, "bearer-front-touch", ROOT, "wood2", [(.215, .15, K), (.216, .21, K), (.2, .195), (.19, .162), (.167, .15, K)], 2.1, -.38, -.385)
    touch(p, F_, "bearer-front-side", ROOT, "wood2", [(.374, .15, K), (.375, .216, K), (.3, .19), (.1, .172), (-.15, .166), (-.34, .15, K)], 7.1, .22, .225)
    line(p, E_, "ring-back", ROOT, [(-.242, .195), (-.228, .206), (-.212, .208)], 2.2)
    line(p, E_, "ring-front", ROOT, [(.168, .192), (.18, .204), (.196, .207)], 2.2)
    line(p, F_, "bearer-check", ROOT, [(-.33, .2), (-.2, .204), (-.08, .198)], 7.2)

    plate = ((0.0, .014, 0.0, .014, .375, 14), (.36, .0145, .001, .0145, .3765, 14), (.7, .014, 0.0, .014, .375, 14))
    for k in (1, 2, 3):
        leaf(p, f"cover-under-{k}", "sheet", (0, .1 + k / 10, 0), (F_,), plate, line=False, solid=False)
    leaf(p, "cover", "sheet", (2, .5, 2), (E_, F_, P_), plate)
    leaf(p, "cover-shade", "shade", (0, .6, 0), (F_,), ((.01, -.002, .16, .003, .20, 3), (.12, -.002, .215, .003, .15, 3), (.35, -.002, .30, .003, .066, 3), (.6, -.002, .345, .003, .02, 3)), line=False)
    leaf(p, "cover-scuff", "core", (0, .7, 0), (F_,), ((.1, -.004, .255, .004, .012, 2), (.125, -.004, .28, .004, .045, 2), (.15, -.004, .3, .004, .015, 2)), line=False)
    leaf(p, "cover-lining", "shade", (2.1, 0, 2.1), (E_, P_), ((.02, .03, -.16, .004, .19, 3), (.2, .031, -.22, .004, .14, 3), (.45, .031, -.29, .004, .07, 3), (.66, .03, -.33, .004, .03, 3)), line=False)

    mass(p, "rail", "bracket", "rail", (2.5, 0, 3), "EP", *block(-.297, -.28, .999, 1.046, -.3, .3, 10, 0, .001))
    for k, z in ((0, -.27), (1, .27)):
        mass(p, f"spacer-{k}", "unit", "pad", (2.5, 0, 0), "E" if k == 0 else "", *block(-.297, -.28, .252, .296, z - .02, z + .02, 6), wash=True)

    p.branch("trap", "unit", "trap", (2.4, 3, 0), (.1, .23, .15, .021), (.101, .195, .15, .021), (.1, .174, .151, .018), (.103, .152, .15, .0135))
    keep(p, "trap", "EF")
    p.branch("trap-shade", "unit", "trap2", (2.5, 3.1, 0), (.111, .222, .143, .011), (.112, .19, .143, .011), (.109, .165, .145, .008))
    keep(p, "trap-shade", "EF", True)

    mass(p, "filter-media", "filter", "media", (2.2, 0, 2.4), "EP", *block(.08, .42, .981, 1.027, .07, .31, 10, 0, .001))
    touch(p, P_, "filter-soil", "filter", "media2", [(.41, .078, K), (.412, .29), (.375, .23), (.35, .13), (.15, .1), (.1, .078, K)], 2.5, 1.027, 1.031)
    for k, z in enumerate((.108, .148, .189, .232, .274)):
        line(p, P_, f"pleat-{k}", "filter", [(.1, z), (.24, z + .003), (.41, z - .002)], 2.6)
        if k % 2 == 0: wire(p, f"pleat-wire-{k}", "filter", MED, (.1, 1.031, z), (.41, 1.031, z), .003)
    line(p, E_, "filter-frame", "filter", [(.1, 1.003), (.3, 1.005), (.412, 1.003)], 2.3)
    mass(p, "filter-cap", "filter", "black", (2.6, 9, 2.8), "EFP", *block(.418, .436, .973, 1.035, .06, .321, 10))
    touch(p, F_, "filter-cap-core", "filter", "black2", [(.312, .979, K), (.314, 1.022), (.28, 1.0), (.2, .991), (.1, .979, K)], 9.1, .436, .44)
    touch(p, F_, "filter-cap-gleam", "filter", "gleam", [(.075, 1.026), (.13, 1.029), (.19, 1.026), (.13, 1.018), (.08, 1.016)], 9.1, .436, .439)

    side = [(-.28, .224, K), (-.05, .2225), (.25, .225, K), (.2515, .55), (.25, .923, K), (.27, .925, K), (.269, 1.0), (.27, 1.074, K), (.05, 1.0755), (-.28, 1.073, K), (-.2785, .7), (-.281, .45)]
    for k in (1, 2):
        paint(p, E_, f"casing-under-{k}", "unit", "sheet", side, 3 + k / 10)
    paint(p, E_, "casing", "unit", "sheet", side, 3.5, "body")
    face = [(-.375, .224, K), (0, .2225), (.375, .225, K), (.3765, .6), (.375, 1.074, K), (.05, 1.0755), (-.375, 1.073, K), (-.3735, .7)]
    for k in (1, 2):
        paint(p, F_, f"casing-under-{k}", "unit", "sheet", face, 3.2 + k / 10)
    paint(p, F_, "casing", "unit", "sheet", face, 3.5, "body")
    roof = [(-.28, -.375, K), (0, -.3765), (.27, -.374, K), (.2715, 0), (.27, .375, K), (0, .3735), (-.28, .375, K), (-.279, .1)]
    for k in (1, 2, 3):
        paint(p, P_, f"casing-under-{k}", "unit", "sheet", roof, 4 + k / 10)
    paint(p, P_, "casing", "unit", "sheet", roof, 4.5, "body")
    well = [(-.352, .247), (.352, .246), (.351, .7), (.352, 1.056), (-.351, 1.057), (-.352, .6)]
    lay(p, F_, "shell", "unit", "sheet", face, -.262, .25, "body", holes=[well])
    mass(p, "shell-back", "unit", "sheet", 0, "", *block(-.28, -.262, .224, 1.074, -.375, .375, 20))
    band = [(-.375, .924), (0, .9225), (.375, .925), (.375, 1.074), (-.375, 1.073)]
    lay(p, F_, "fascia", "unit", "sheet", band, .25, .27, "body", holes=[[(.063, .978), (.317, .979), (.316, 1.031), (.064, 1.03)], [(-.317, .979), (-.063, .978), (-.064, 1.03), (-.316, 1.031)]])

    touch(p, E_, "side-shade", "unit", "shade", [(.243, .232, K), (.245, .6), (.243, .87), (.19, .72), (.12, .55), (0, .41), (-.13, .3), (-.24, .232, K)], 3.6, -.374, -.38)
    touch(p, E_, "side-core", "unit", "core", [(.242, .233, K), (.243, .53), (.222, .42), (.18, .31), (.08, .258), (-.02, .233, K)], 3.7, -.38, -.384)
    touch(p, E_, "side-cool", "unit", "cool", [(.262, .93, K), (.263, 1.066, K), (.252, 1.04), (.25, .96)], 3.7, -.374, -.379)
    lay(p, E_, "far-shade", "unit", "shade", [(.243, .232), (.245, .6), (.243, .85), (.2, .7), (.1, .5), (-.04, .37), (-.24, .232)], .374, .38)
    lay(p, F_, "back-shade", "unit", "shade", [(-.365, .232), (-.1, .24), (.365, .232), (.2, .3), (-.1, .36), (-.3, .52), (-.366, .62)], -.279, -.285)
    touch(p, E_, "type-plate", "unit", "label", [(-.202, .335, K), (-.1, .337, K), (-.101, .397, K), (-.201, .396, K)], 3.8, -.374, -.378, curve=False)
    touch(p, E_, "label-ghost", "unit", "dust", [(-.2, .278, K), (-.112, .28, K), (-.115, .318), (-.16, .314), (-.2, .32, K)], 3.75, -.374, -.379)
    line(p, E_, "plate-frame", "unit", [(-.203, .334, K), (-.099, .336, K), (-.1, .398, K), (-.202, .397, K), (-.203, .334, K)], 3.9)
    line(p, E_, "scratch", "unit", [(-.19, .86), (-.1, .8), (.02, .755), (.07, .75)], 3.9)
    line(p, E_, "scratch-short", "unit", [(-.12, .83), (-.05, .785)], 3.9)
    line(p, E_, "hem", "unit", [(.248, .93), (.249, 1.0), (.248, 1.066)], 3.9)
    touch(p, E_, "scuff", "unit", "core", [(.02, .665), (.07, .682), (.13, .672), (.1, .655), (.05, .65)], 3.85, -.379, -.383)
    wire(p, "scratch-wire", "unit", PSA, (-.19, .86, -.375), (.05, .752, -.375), .003)

    opening = [(-.352, .247, K), (0, .2455), (.352, .247, K), (.3505, .6), (.352, .922, K), (0, .9235), (-.352, .921, K), (-.351, .6)]
    paint(p, F_, "foam", "unit", "foam", opening, 4, "body")
    mass(p, "foam", "unit", "foam", 0, "", *block(-.262, .212, .2465, .955, -.352, .352, 20))
    comb = [(0, .771, K), (.17, .664, K), (.1715, .456, K), (.001, .35, K), (-.1705, .455, K), (-.169, .666, K)]
    touch(p, F_, "foam-pool", "unit", "foam2", [(-.342, .255, K), (.05, .253), (.344, .256, K), (.343, .6), (.344, .913, K), (.2, .905), (.05, .86), (-.08, .838), (-.2, .76), (-.235, .62), (-.25, .47), (-.31, .37)], 4.1, .211, .217, holes=[comb])
    touch(p, F_, "foam-core", "unit", "pit", [(.012, .348, K), (.09, .397), (.177, .45, K), (.1765, .55), (.176, .655, K), (.203, .59), (.209, .48), (.2, .43), (.15, .39), (.08, .357)], 4.2, .216, .22)
    touch(p, F_, "lime-run", "unit", "lime", [(-.158, .43), (-.142, .428), (-.139, .36), (-.145, .3), (-.13, .262), (-.172, .26), (-.166, .32), (-.168, .37)], 4.3, .216, .221)
    line(p, F_, "channel-left", "unit", [(-.175, .672), (-.24, .76), (-.27, .9)], 4.3)
    line(p, F_, "channel-low", "unit", [(-.176, .45), (-.24, .43), (-.33, .44)], 4.3)
    touch(p, F_, "exchanger", "unit", "hex", comb, 4.5, .212, .244, "body", curve=False)
    touch(p, F_, "exchanger-shade", "unit", "hex2", [(.162, .659, K), (.163, .461, K), (.001, .36, K), (-.09, .417, K), (.03, .46), (.09, .53), (.12, .6)], 4.6, .244, .248)
    for k, (a, y, b) in enumerate(((-.05, .727, .055), (-.115, .686, .118), (-.158, .643, .158), (-.16, .6, .16), (-.158, .558, .162), (-.161, .516, .16), (-.157, .474, .158), (-.125, .434, .12), (-.055, .392, .06))):
        line(p, F_, f"plate-{k}", "unit", [(a, y), (0, y + .004), (b, y - .002)], 4.7)
        if k % 2 == 0: wire(p, f"plate-wire-{k}", "unit", HX, (.248, y, a), (.248, y, b), .003)
    for tag, z, radii in (("near", -.265, (.075, .073, .076, .074, .075, .073, .076, .074)), ("far", .265, (.074, .076, .073, .075, .074, .076, .075, .073))):
        paint(p, F_, f"fan-{tag}", "unit", "black", ring(z, .335, radii), 4.6, "body")
        p.add(lathe(f"fan-{tag}", "unit", PPB, "neutral-tint", [[0, 0], [0, .075], [.024, .072], [.03, .06], [.03, 0]], [1, 0, 0], p.local("unit", (.212, .335, z)), tone=.6))
        touch(p, F_, f"fan-core-{tag}", "unit", "black2", [(z + .062, .355), (z + .056, .3), (z + .01, .272), (z - .035, .28), (z + .01, .296), (z + .04, .32)], 4.7, .24, .246)
        touch(p, F_, f"fan-gleam-{tag}", "unit", "gleam", [(z - .058, .335), (z - .046, .37), (z - .012, .394), (z - .03, .366), (z - .042, .338)], 4.7, .24, .245)
        line(p, F_, f"fan-hub-{tag}", "unit", [(z - .014, .335), (z, .349), (z + .014, .335), (z, .322), (z - .014, .335)], 4.8)

    line(p, F_, "fascia-edge", "unit", [(-.372, .924), (0, .926), (.373, .924)], 4.6)
    touch(p, F_, "fascia-shade", "unit", "shade", [(.368, .931, K), (.369, 1.065, K), (.345, 1.045), (.32, .965), (.18, .955), (.02, .945), (-.05, .931, K)], 4.4, .27, .275)
    paint(p, F_, "rim-shade", "unit", "shade", [(.369, .232, K), (.368, .6), (.369, .92, K), (.357, .915, K), (.356, .5), (.356, .242, K), (.0, .24), (-.2, .232, K)], 4.4)
    touch(p, F_, "display", "unit", "glass", [(-.041, .99, K), (.04, .989, K), (.041, 1.02, K), (-.04, 1.021, K)], 4.7, .27, .274, curve=False)
    mass(p, "filter-fixed-cap", "unit", "black", (3.9, 4.8, 3.9), "EFP", *block(.27, .287, .973, 1.035, -.321, -.06, 10))
    mass(p, "filter-fixed-media", "unit", "media", 0, "", *block(-.07, .27, .981, 1.027, -.31, -.07, 10))
    touch(p, F_, "filter-fixed-core", "unit", "black2", [(-.068, .979, K), (-.066, 1.02), (-.1, 1.0), (-.18, .99), (-.28, .979, K)], 4.9, .287, .291)

    touch(p, P_, "roof-shade", "unit", "shade", [(.264, -.368, K), (.265, .0), (.263, .3), (.245, .1), (.225, -.15), (.215, -.29), (.05, -.33), (-.12, -.345), (-.25, -.368, K)], 4.6, 1.074, 1.079)
    touch(p, P_, "roof-dust", "unit", "dust", [(-.273, .368, K), (-.274, .1), (-.262, -.1), (-.252, .15), (-.246, .29), (-.1, .32), (.08, .345), (.2, .368, K)], 4.6, 1.074, 1.078)
    for tag, x, z, top, seen_e, seen_f in (("exhaust", -.145, .19, 1.264, 1.214, 1.234), ("outdoor", -.145, -.19, 1.214, None, 1.194), ("extract", .115, .19, 1.234, 1.194, None), ("supply", .115, -.19, 1.194, None, None)):
        pipe(p, f"collar-{tag}", "black", x, z, 1.074, 1.1, .088, .07, .008)
        pipe(p, f"duct-{tag}", "zinc", x, z, 1.094, top, .0815, .071)
        paint(p, P_, f"duct-throat-{tag}", "unit", "black", ring(x, z, (.073, .072, .074, .073, .072, .074, .073, .074)), 5)
        paint(p, P_, f"duct-depth-{tag}", "unit", "black2", [(x - .064, z - .02), (x - .062, z + .03), (x - .02, z + .063), (x + .035, z + .055), (x - .01, z + .04), (x - .04, z + .012)], 5.1)
        paint(p, P_, f"duct-cast-{tag}", "unit", "cool", crescent(x, z, .078, .102, 5, 85), 4.8)
        paint(p, P_, f"duct-{tag}", "unit", "zinc", ring(x, z, (.0815, .083, .081, .082, .0805, .0825, .081, .0825)), 5.2, "body", holes=[ring(x, z, (.066, .068, .066, .067, .066, .068, .067, .066))])
        for view, c, hidden in ((E_, x, seen_e), (F_, z, seen_f)):
            low = hidden - .004 if hidden else 1.096
            paint(p, view, f"duct-{tag}", "unit", "zinc", [(c - .0815, low, K), (c - .083, (low + top) / 2), (c - .081, top - .002, K), (c, top + .001), (c + .0815, top - .001, K), (c + .0805, (low + top) / 2), (c + .0815, low, K)], 5 if hidden else 5.4, "body")
            if not hidden:
                paint(p, view, f"collar-{tag}", "unit", "black", [(c - .088, 1.074, K), (c + .088, 1.074, K), (c + .086, 1.1, K), (c - .087, 1.099, K)], 5.6)
                paint(p, view, f"duct-shade-{tag}", "unit", "zinc2", [(c + .075, 1.103, K), (c + .076, top - .012), (c + .055, top - .03), (c + .043, 1.135), (c + .02, 1.103, K)], 5.5)
                line(p, view, f"duct-seam-{tag}", "unit", [(c - .078, 1.13), (c - .02, 1.142), (c + .05, 1.17)], 5.7)
        lee(p, f"duct-shade-{tag}", x, z, 1.1, top - .014, .0815, -.001, .003, .005, .006, .006, .0055, .004, .002, -.001)
    touch(p, P_, "rust-exhaust", "unit", "rust", crescent(-.145, .19, .066, .086, -40, 12), 5.4, 1.236, 1.268)
    touch(p, P_, "rust-supply", "unit", "rust", crescent(.115, -.19, .066, .087, 60, 122), 5.4, 1.168, 1.198)
    paint(p, E_, "rust-supply", "unit", "rust", [(.09, 1.194, K), (.165, 1.193, K), (.15, 1.176), (.135, 1.16), (.12, 1.172), (.1, 1.18)], 5.8)
    paint(p, E_, "rust-exhaust", "unit", "rust", [(-.135, 1.264, K), (-.068, 1.262, K), (-.07, 1.238), (-.095, 1.246), (-.115, 1.25)], 5.2)
    paint(p, F_, "rust-exhaust", "unit", "rust", [(.13, 1.262, K), (.21, 1.264, K), (.2, 1.246), (.165, 1.24), (.145, 1.25)], 5.2)


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.62, 0.0), (-.1, .01), (.63, 0.0), (.7, -.036), (.1, -.05), (-.58, -.042)])
    s.ground(F_, "ground", ROOT, [(-.42, 0.0), (0, .01), (.43, 0.0), (.49, -.036), (.05, -.05), (-.39, -.042)])
    s.ground(P_, "ground", ROOT, [(-.38, -.415), (.61, -.41), (.615, .12), (.675, -.05), (.67, -.46), (.4, -.485), (-.2, -.465)])

    runner = [(-.6, 0, K), (.6, 0, K), (.6, .102, K), (.452, .1, K), (.455, .03, K), (.075, .032, K), (.074, .1, K), (-.076, .102, K), (-.073, .031, K), (-.454, .03, K), (-.456, .101, K), (-.6, .1, K)]
    for tag, z0, z1 in (("near", -.4, -.298), ("mid", -.074, .076), ("far", .3, .4)):
        lay(p, E_, f"runner-{tag}", ROOT, "pine", runner, z0, z1, "body")
    paint(p, E_, "pallet", ROOT, "pine", [(-.6, 0, K), (.6, 0, K), (.601, .143, K), (0, .146), (-.6, .144, K)], 1, "body", holes=[[(-.455, .031, K), (-.074, .033, K), (-.077, .1, K), (-.453, .098, K)], [(.076, .032, K), (.453, .031, K), (.452, .099, K), (.074, .1, K)]])
    paint(p, F_, "pallet", ROOT, "pine", [(-.4, 0, K), (-.299, 0, K), (-.301, .1, K), (-.075, .102, K), (-.073, 0, K), (.075, 0, K), (.073, .1, K), (.3, .101, K), (.299, 0, K), (.4, 0, K), (.4, .144, K), (0, .146), (-.4, .143, K)], 8, "body")
    for k, x0, x1 in ((0, -.6, -.455), (1, -.07, .075), (2, .455, .6)):
        lay(p, P_, f"stringer-{k}", ROOT, "pine2", [(x0, -.397), (x1, -.397), (x1, .397), (x0, .397)], .098, .12)
    for k, outline in enumerate(([(-.6, -.4), (0, -.397), (.6, -.4), (.6, -.256), (0, -.259), (-.6, -.254)], [(-.6, -.212), (.6, -.216), (.6, -.112), (-.6, -.116)], [(-.6, -.072), (0, -.069), (.6, -.074), (.6, .073), (-.6, .071)], [(-.6, .114), (.6, .112), (.6, .214), (0, .211), (-.6, .215)], [(-.6, .257), (.6, .254), (.6, .4), (0, .397), (-.6, .4)])):
        lay(p, P_, f"deck-{k}", ROOT, "pine", outline, .116, .144, "body")
    paint(p, P_, "pallet", ROOT, "pine", [(-.6, -.4, K), (0, -.396), (.6, -.4, K), (.597, 0), (.6, .4, K), (0, .397), (-.6, .4, K), (-.597, 0)], 1, "body")
    for k, (a, b) in enumerate(((-.235, .005), (-.093, -.004), (.093, .004), (.234, -.005))):
        paint(p, P_, f"deck-gap-{k}", ROOT, "pine2", [(-.594, a - .017, K), (0, a - .015 + b), (.594, a - .018, K), (.594, a + .017, K), (0, a + .017 + b), (-.594, a + .016, K)], 1.2)
    touch(p, E_, "pallet-touch", ROOT, "pine2", [(.592, .012, K), (.594, .13, K), (.54, .09), (.51, .05), (.47, .012, K)], 1.2, -.4, -.41)
    touch(p, E_, "pallet-touch-mid", ROOT, "pine2", [(.066, .012, K), (.068, .105, K), (.03, .08), (-.02, .035), (-.06, .012, K)], 1.2, -.4, -.41)
    touch(p, F_, "pallet-front-touch", ROOT, "pine2", [(.392, .012, K), (.394, .13, K), (.34, .1), (.31, .012, K)], 8.2, .6, .61)
    touch(p, F_, "pallet-mid-touch", ROOT, "pine2", [(.066, .012, K), (.067, .1, K), (.03, .075), (-.04, .012, K)], 8.2, .6, .61)
    touch(p, P_, "deck-touch", ROOT, "pine2", [(.59, -.39, K), (.592, -.28), (.5, -.33), (.33, -.39, K)], 1.4, .144, .153)

    mass(p, "bearer-back", ROOT, "wood", (2, .8, .8), "E", *block(-.252, -.19, .144, .224, -.38, .38, 8, .003, .001))
    veil(p, "bearer-front-under", ROOT, "sheet", (0, 6.9, 0), "F", *block(.16, .222, .144, .224, -.38, .38, 8, -.003, .001))
    mass(p, "bearer-front", ROOT, "wood", (2, 7, .8), "EF", *block(.16, .222, .144, .224, -.38, .38, 8, -.003, .001))
    touch(p, E_, "bearer-front-touch", ROOT, "wood2", [(.214, .152, K), (.215, .212, K), (.19, .185), (.17, .152, K)], 2.1, -.38, -.389)
    touch(p, E_, "bearer-back-touch", ROOT, "wood2", [(-.198, .152, K), (-.197, .214, K), (-.222, .182), (-.243, .152, K)], 2.1, -.38, -.389)
    touch(p, F_, "bearer-front-side", ROOT, "wood2", [(.37, .152, K), (.37, .214, K), (.2, .184), (-.05, .17), (-.25, .152, K)], 7.1, .22, .23)

    plate = ((0.0, .015, 0.0, .015, .375, 12), (.34, .0155, .002, .0155, .377, 12), (.7, .015, 0.0, .015, .375, 12))
    for k in (1, 2, 3):
        leaf(p, f"cover-under-{k}", "sheet", (0, .1 + k / 10, 0), (F_,), plate, line=False, solid=False)
    leaf(p, "cover", "sheet", (2, .5, 2), (E_, F_, P_), plate)
    leaf(p, "cover-shade", "shade", (0, .6, 0), (F_,), ((.015, -.003, .14, .006, .21, 3), (.17, -.003, .23, .006, .13, 3), (.55, -.003, .33, .006, .03, 3)), line=False)
    leaf(p, "cover-lining", "shade", (2.1, 0, 2.1), (E_, P_), ((.03, .033, -.15, .006, .2, 3), (.25, .034, -.24, .006, .11, 3), (.62, .033, -.32, .006, .035, 3)), line=False)
    mass(p, "rail", "bracket", "rail", (2.5, 0, 3), "EP", *block(-.306, -.28, .996, 1.048, -.3, .3, 8), wash=True)
    p.branch("trap", "unit", "trap2", (2.4, 3, 0), (.1, .23, .15, .021), (.103, .19, .15, .02), (.1, .153, .15, .017))
    keep(p, "trap", "EF", True)

    mass(p, "filter-media", "filter", "media", (2.2, 0, 2.4), "EP", *block(.08, .412, .976, 1.032, .066, .314, 8, 0, .002))
    touch(p, P_, "filter-soil", "filter", "media2", [(.4, .078, K), (.402, .29), (.365, .2), (.33, .12), (.12, .078, K)], 2.5, 1.032, 1.04)
    for k, z in enumerate((.125, .19, .255)):
        line(p, P_, f"pleat-{k}", "filter", [(.1, z), (.25, z + .005), (.4, z - .003)], 2.6)
    mass(p, "filter-cap", "filter", "black", (2.6, 9, 2.8), "EFP", *block(.406, .436, .97, 1.038, .058, .322, 8))
    touch(p, F_, "filter-cap-core", "filter", "black2", [(.31, .978, K), (.312, 1.022), (.24, .998), (.12, .978, K)], 9.1, .436, .445)
    paint(p, E_, "filter-cap-core", "filter", "black2", [(.417, .974, K), (.443, .975, K), (.442, 1.02), (.434, .996)], 2.7)

    side = [(-.28, .224, K), (0, .221), (.25, .226, K), (.253, .6), (.25, .922, K), (.27, .926, K), (.27, 1.074, K), (0, 1.077), (-.28, 1.072, K), (-.277, .6)]
    face = [(-.375, .224, K), (0, .221), (.375, .226, K), (.378, .65), (.375, 1.074, K), (0, 1.077), (-.375, 1.072, K), (-.372, .6)]
    roof = [(-.28, -.375, K), (0, -.378), (.27, -.373, K), (.273, 0), (.27, .375, K), (0, .372), (-.28, .375, K), (-.278, 0)]
    for k in (1, 2):
        paint(p, E_, f"casing-under-{k}", "unit", "sheet", side, 3 + k / 10)
        paint(p, F_, f"casing-under-{k}", "unit", "sheet", face, 3.2 + k / 10)
    for k in (1, 2, 3):
        paint(p, P_, f"casing-under-{k}", "unit", "sheet", roof, 4 + k / 10)
    paint(p, E_, "casing", "unit", "sheet", side, 3.5, "body")
    paint(p, F_, "casing", "unit", "sheet", face, 3.5, "body")
    paint(p, P_, "casing", "unit", "sheet", roof, 4.5, "body")
    lay(p, F_, "shell", "unit", "sheet", face, -.25, .25, "body", holes=[[(-.344, .256), (.344, .254), (.344, 1.044), (-.344, 1.046)]])
    mass(p, "shell-back", "unit", "sheet", 0, "", *block(-.28, -.25, .224, 1.074, -.375, .375, 20))
    lay(p, F_, "fascia", "unit", "sheet", [(-.375, .922), (.375, .926), (.375, 1.074), (-.375, 1.072)], .24, .27, "body", holes=[[(.055, .967), (.325, .967), (.325, 1.041), (.055, 1.041)]])
    touch(p, E_, "side-shade", "unit", "shade", [(.242, .235, K), (.244, .86), (.17, .64), (.03, .44), (-.22, .235, K)], 3.6, -.374, -.385)
    touch(p, E_, "side-core", "unit", "core", [(.24, .236, K), (.242, .5), (.19, .34), (.06, .236, K)], 3.7, -.384, -.392)
    lay(p, E_, "far-shade", "unit", "shade", [(.242, .235), (.244, .82), (.15, .58), (0, .4), (-.23, .235)], .374, .385)
    lay(p, F_, "back-shade", "unit", "shade", [(-.362, .238), (.36, .238), (.0, .32), (-.25, .48), (-.364, .64)], -.279, -.288)
    touch(p, E_, "type-plate", "unit", "label", [(-.205, .325, K), (-.1, .328, K), (-.102, .39, K), (-.204, .388, K)], 3.8, -.374, -.383, curve=False)
    line(p, E_, "scratch", "unit", [(-.19, .86), (-.06, .785), (.07, .75)], 3.9)

    opening = [(-.344, .255, K), (0, .252), (.344, .256, K), (.341, .6), (.344, .921, K), (0, .924), (-.344, .92, K), (-.341, .55)]
    paint(p, F_, "foam", "unit", "foam", opening, 4, "body")
    mass(p, "foam", "unit", "foam", 0, "", *block(-.25, .2, .254, .95, -.344, .344, 20))
    comb = [(0, .775, K), (.172, .665, K), (.17, .455, K), (-.002, .347, K), (-.173, .456, K), (-.17, .667, K)]
    touch(p, F_, "foam-pool", "unit", "foam2", [(-.326, .268, K), (.33, .27, K), (.327, .6), (.33, .905, K), (.12, .88), (-.12, .835), (-.23, .68), (-.255, .46), (-.32, .36)], 4.1, .199, .209, holes=[comb])
    touch(p, F_, "foam-core", "unit", "pit", [(.015, .342, K), (.178, .446, K), (.179, .65, K), (.214, .56), (.216, .44), (.17, .385), (.09, .345)], 4.2, .208, .215)
    touch(p, F_, "exchanger", "unit", "hex", comb, 4.5, .2, .242, "body", curve=False)
    touch(p, F_, "exchanger-shade", "unit", "hex2", [(.156, .652, K), (.156, .464, K), (0, .366, K), (-.07, .41, K), (.06, .49), (.11, .58)], 4.6, .242, .25)
    for k, (a, y, b) in enumerate(((-.11, .69, .11), (-.155, .6, .155), (-.155, .51, .155))):
        line(p, F_, f"plate-{k}", "unit", [(a, y), (0, y + .006), (b, y - .004)], 4.7)
        wire(p, f"plate-wire-{k}", "unit", HX, (.249, y, a), (.249, y, b), .005)
    for tag, z, radii in (("near", -.262, (.076, .073, .077, .074, .076, .073)), ("far", .262, (.074, .077, .073, .076, .074, .076))):
        paint(p, F_, f"fan-{tag}", "unit", "black", ring(z, .338, radii), 4.6, "body")
        p.add(lathe(f"fan-{tag}", "unit", PPB, "neutral-tint", [[0, 0], [0, .075], [.034, .068], [.034, 0]], [1, 0, 0], p.local("unit", (.2, .338, z)), tone=.6))
        touch(p, F_, f"fan-core-{tag}", "unit", "black2", [(z + .06, .355), (z + .045, .29), (z - .02, .277), (z + .015, .31)], 4.7, .233, .242)
    line(p, F_, "fascia-edge", "unit", [(-.37, .923), (0, .926), (.371, .924)], 4.6)
    touch(p, F_, "fascia-shade", "unit", "shade", [(.365, .934, K), (.366, 1.06, K), (.335, 1.0), (.32, .955), (.03, .934, K)], 4.4, .27, .28)
    mass(p, "filter-fixed-cap", "unit", "black", (3.9, 4.8, 3.9), "EFP", *block(.268, .29, .97, 1.038, -.322, -.058, 8), wash=True)

    touch(p, P_, "roof-shade", "unit", "shade", [(.26, -.362, K), (.262, .28), (.235, -.05), (.21, -.27), (0, -.33), (-.24, -.362, K)], 4.6, 1.074, 1.084)
    for tag, x, z, top, seen_e, seen_f in (("exhaust", -.145, .19, 1.264, 1.214, 1.234), ("outdoor", -.145, -.19, 1.214, None, None), ("extract", .115, .19, 1.234, 1.194, None), ("supply", .115, -.19, 1.194, None, None)):
        pipe(p, f"duct-{tag}", "zinc", x, z, 1.07, top, .083, .058, .02)
        paint(p, P_, f"duct-throat-{tag}", "unit", "black", ring(x, z, (.062, .06, .063, .061, .06, .063)), 5)
        paint(p, P_, f"duct-cast-{tag}", "unit", "cool", crescent(x, z, .078, .112, 10, 80), 4.8)
        paint(p, P_, f"duct-{tag}", "unit", "zinc", ring(x, z, (.083, .081, .084, .082, .081, .084, .082, .083)), 5.2, "body", holes=[ring(x, z, (.054, .056, .053, .055, .054, .056))])
        lee(p, f"duct-shade-{tag}", x, z, 1.08, top - .026, .083, -.001, .005, .009, .01, .009, .006, -.001)
        for view, c, hidden in ((E_, x, seen_e), (F_, z, seen_f)):
            if view == F_ and tag == "outdoor": continue
            low = hidden - .006 if hidden else 1.074
            paint(p, view, f"duct-{tag}", "unit", "zinc", [(c - .083, low, K), (c - .081, top - .003, K), (c, top + .001), (c + .083, top - .002, K), (c + .082, low, K)], 5 if hidden else 5.4, "body")
            if not hidden:
                paint(p, view, f"duct-shade-{tag}", "unit", "zinc2", [(c + .073, 1.082, K), (c + .074, top - .02), (c + .042, top - .05), (c + .02, 1.082, K)], 5.5)
    touch(p, P_, "rust-exhaust", "unit", "rust", crescent(-.145, .19, .056, .091, -45, 15), 5.4, 1.232, 1.268)
    paint(p, E_, "rust-exhaust", "unit", "rust", [(-.14, 1.263, K), (-.067, 1.261, K), (-.069, 1.226), (-.1, 1.236)], 5.2)
    paint(p, F_, "rust-exhaust", "unit", "rust", [(.13, 1.262, K), (.225, 1.263, K), (.21, 1.236), (.16, 1.234)], 5.2)


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.64, 0.0), (0, .018), (.66, 0.0), (.72, -.07), (0, -.1), (-.58, -.08)])
    s.ground(F_, "ground", ROOT, [(-.44, 0.0), (0, .018), (.46, 0.0), (.52, -.07), (0, -.1), (-.38, -.08)])
    s.ground(P_, "ground", ROOT, [(-.25, -.41), (.605, -.41), (.61, .05), (.71, -.15), (.66, -.5), (.1, -.5)])
    for tag, z0, z1 in (("near", -.4, -.29), ("mid", -.078, .078), ("far", .29, .4)):
        lay(p, E_, f"runner-{tag}", ROOT, "pine", [(-.6, 0), (.6, 0), (.6, .098), (.445, .098), (.45, .034), (.08, .034), (.084, .098), (-.083, .098), (-.08, .034), (-.45, .034), (-.445, .098), (-.6, .098)], z0, z1, "body")
    lay(p, P_, "deck", ROOT, "pine", [(-.6, -.4), (0, -.395), (.6, -.4), (.596, 0), (.6, .4), (0, .396), (-.6, .4), (-.595, 0)], .096, .144, "body")
    paint(p, E_, "pallet", ROOT, "pine", [(-.6, 0, K), (.6, 0, K), (.6, .142, K), (0, .147), (-.6, .144, K)], 1, "body", holes=[[(-.45, .035, K), (-.08, .037, K), (-.083, .1, K), (-.446, .097, K)], [(.082, .036, K), (.45, .035, K), (.446, .098, K), (.085, .1, K)]])
    paint(p, F_, "pallet", ROOT, "pine", [(-.4, 0, K), (-.29, 0, K), (-.292, .098, K), (-.08, .1, K), (-.078, 0, K), (.08, 0, K), (.078, .098, K), (.291, .1, K), (.29, 0, K), (.4, 0, K), (.4, .143, K), (0, .147), (-.4, .143, K)], 8, "body")
    paint(p, P_, "pallet", ROOT, "pine", [(-.6, -.4, K), (0, -.395), (.6, -.4, K), (.596, 0), (.6, .4, K), (0, .396), (-.6, .4, K), (-.595, 0)], 1, "body")
    touch(p, E_, "pallet-touch", ROOT, "pine2", [(.585, .02, K), (.588, .125, K), (.51, .085), (.465, .02, K)], 1.2, -.4, -.418)
    touch(p, F_, "pallet-front-touch", ROOT, "pine2", [(.386, .02, K), (.388, .125, K), (.33, .08), (.31, .02, K)], 8.2, .6, .618)
    touch(p, P_, "deck-touch", ROOT, "pine2", [(.582, -.385, K), (.585, -.05), (.48, -.25), (.32, -.34), (.28, -.385, K)], 1.2, .144, .16)
    mass(p, "bearer-back", ROOT, "wood", (2, .8, .8), "E", *block(-.255, -.185, .144, .226, -.36, .36, 6, .004, .002), wash=True)
    veil(p, "bearer-front-under", ROOT, "sheet", (0, 6.9, 0), "F", *block(.155, .225, .144, .226, -.36, .36, 6, -.004, .002))
    mass(p, "bearer-front", ROOT, "wood", (2, 7, .8), "EF", *block(.155, .225, .144, .226, -.36, .36, 6, -.004, .002), wash=True)
    touch(p, F_, "bearer-front-side", ROOT, "wood2", [(.345, .155, K), (.346, .215, K), (.15, .19), (-.1, .155, K)], 7.1, .22, .24)

    plate = ((0.0, .028, 0.0, .028, .372, 8), (.35, .03, .004, .03, .376, 8), (.7, .028, 0.0, .028, .372, 8))
    for k in (1, 2, 3):
        leaf(p, f"cover-under-{k}", "sheet", (0, .1 + k / 10, 0), (F_,), plate, line=False, solid=False)
    leaf(p, "cover", "sheet", (2, .5, 2), (E_, F_, P_), plate)
    leaf(p, "cover-shade", "shade", (0, .6, 0), (F_,), ((.03, -.006, .13, .012, .2, 3), (.22, -.006, .25, .012, .1, 3), (.52, -.006, .325, .012, .032, 3)), line=False)
    leaf(p, "cover-lining", "shade", (0, 0, 2.1), (P_,), ((.05, .06, -.13, .012, .2, 3), (.28, .063, -.24, .012, .1, 3), (.6, .06, -.32, .012, .034, 3)), line=False)

    mass(p, "filter", "filter", "media", (2.2, 0, 2.4), "EP", *block(.08, .39, .97, 1.036, .06, .32, 6, 0, .003), wash=True)
    mass(p, "filter-cap", "filter", "black", (2.6, 9, 2.8), "EFP", *block(.38, .44, .965, 1.04, .055, .325, 6), wash=True)
    side = [(-.28, .224, K), (0, .219), (.26, .226, K), (.268, .65), (.268, 1.074, K), (0, 1.079), (-.28, 1.071, K), (-.275, .6)]
    face = [(-.375, .224, K), (0, .219), (.375, .227, K), (.38, .65), (.375, 1.074, K), (0, 1.079), (-.375, 1.071, K), (-.37, .6)]
    roof = [(-.28, -.375, K), (0, -.38), (.268, -.372, K), (.273, 0), (.268, .375, K), (0, .37), (-.28, .375, K), (-.276, 0)]
    for k in (1, 2):
        paint(p, E_, f"casing-under-{k}", "unit", "sheet", side, 3 + k / 10)
        paint(p, F_, f"casing-under-{k}", "unit", "sheet", face, 3.2 + k / 10)
        paint(p, P_, f"casing-under-{k}", "unit", "sheet", roof, 4 + k / 10)
    paint(p, E_, "casing", "unit", "sheet", side, 3.5, "body")
    paint(p, F_, "casing", "unit", "sheet", face, 3.5, "body")
    paint(p, P_, "casing", "unit", "sheet", roof, 4.5, "body")
    mass(p, "casing", "unit", "sheet", 0, "", (-.055, .224, 0, .225, .375, 14), (-.053, .65, .003, .227, .378, 14), (-.055, 1.074, 0, .225, .375, 14))
    well = [(-.32, .285), (0, .28), (.322, .284), (.318, .6), (.32, .905), (0, .91), (-.32, .902), (-.316, .6)]
    lay(p, F_, "frame", "unit", "sheet", face, .165, .262, "body", holes=[well])
    touch(p, E_, "side-shade", "unit", "shade", [(.245, .245, K), (.25, .85), (.14, .54), (-.03, .35), (-.2, .245, K)], 3.6, -.374, -.396)
    touch(p, E_, "side-core", "unit", "core", [(.242, .246, K), (.246, .5), (.17, .33), (.06, .246, K)], 3.7, -.39, -.41)
    lay(p, E_, "far-shade", "unit", "shade", [(.245, .245), (.25, .8), (.12, .5), (-.04, .34), (-.2, .245)], .374, .396)
    lay(p, F_, "back-shade", "unit", "shade", [(-.35, .25), (.33, .25), (0, .35), (-.25, .5), (-.352, .7)], -.279, -.296)
    paint(p, F_, "foam", "unit", "foam", [(*q, K) if k in (0, 2, 4, 6) else q for k, q in enumerate(well)], 4)
    lay(p, F_, "foam", "unit", "foam", well, .16, .19)
    comb = [(0, .778, K), (.172, .668, K), (.17, .455, K), (-.002, .345, K), (-.174, .456, K), (-.17, .668, K)]
    touch(p, F_, "foam-pool", "unit", "foam2", [(-.3, .305, K), (.305, .305, K), (.302, .6), (.305, .885, K), (.1, .855), (-.14, .82), (-.225, .65), (-.24, .45)], 4.1, .188, .206, holes=[comb])
    touch(p, F_, "exchanger", "unit", "hex", comb, 4.5, .19, .24, curve=False)
    touch(p, F_, "exchanger-shade", "unit", "hex2", [(.14, .64, K), (.14, .474, K), (0, .385, K), (.04, .5)], 4.6, .24, .256)
    mass(p, "filter-fixed-cap", "unit", "black", (3.9, 4.8, 3.9), "FP", *block(.262, .3, .965, 1.04, -.325, -.055, 6), wash=True)
    touch(p, P_, "roof-shade", "unit", "shade", [(.25, -.355, K), (.252, .2), (.215, -.2), (0, -.31), (-.2, -.355, K)], 4.6, 1.074, 1.092)
    for tag, x, z, top in (("exhaust", -.145, .19, 1.264), ("outdoor", -.145, -.19, 1.214), ("extract", .115, .19, 1.234), ("supply", .115, -.19, 1.194)):
        pipe(p, f"duct-{tag}", "zinc", x, z, 1.066, top, .085, .05, .03)
        lee(p, f"duct-shade-{tag}", x, z, 1.082, top - .04, .085, -.001, .012, .018, .017, .01, -.001)
        paint(p, P_, f"duct-{tag}", "unit", "zinc", ring(x, z, (.087, .083, .086, .084, .087, .083)), 5)
        paint(p, P_, f"duct-throat-{tag}", "unit", "black", ring(x, z, (.052, .049, .051, .053, .05)), 5.2)
    for view, a, b, ya, yb in ((E_, -.145, .115, 1.264, 1.234), (F_, -.19, .19, 1.206, 1.264)):
        for tag, c, top in (("left", a, ya), ("right", b, yb)):
            paint(p, view, f"duct-{tag}", "unit", "zinc", [(c - .085, 1.074, K), (c - .083, top - .004, K), (c, top + .002), (c + .085, top - .002, K), (c + .083, 1.074, K)], 5, "body")
            paint(p, view, f"duct-shade-{tag}", "unit", "zinc2", [(c + .072, 1.085, K), (c + .074, top - .035), (c + .03, 1.14), (c + .01, 1.085, K)], 5.2)
    touch(p, P_, "rust-exhaust", "unit", "rust", crescent(-.145, .19, .05, .1, -50, 20, 5), 5.4, 1.21, 1.27)
    paint(p, E_, "rust-exhaust", "unit", "rust", [(-.14, 1.262, K), (-.068, 1.26, K), (-.07, 1.2), (-.11, 1.215)], 5.4)
    paint(p, F_, "rust-exhaust", "unit", "rust", [(.17, 1.262, K), (.255, 1.26, K), (.25, 1.205), (.2, 1.215)], 5.4)


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.66, 0.0), (0, .04), (.7, 0.0), (.6, -.19), (-.5, -.17)])
    s.ground(F_, "ground", ROOT, [(-.45, 0.0), (0, .04), (.52, 0.0), (.42, -.19), (-.34, -.17)])
    s.ground(P_, "ground", ROOT, [(-.05, -.41), (.605, -.41), (.61, -.02), (.79, -.25), (.6, -.6)])
    step = [(-.6, 0, K), (.6, 0, K), (.6, .15, K), (.24, .15, K), (.23, .228, K), (-.26, .228, K), (-.27, .15, K), (-.6, .15, K)]
    touch(p, E_, "pallet", ROOT, "pine", step, 1, -.4, .4, curve=False)
    paint(p, F_, "pallet", ROOT, "pine", [(-.4, 0, K), (.4, 0, K), (.4, .15, K), (.37, .152, K), (.365, .228, K), (-.365, .228, K), (-.37, .152, K), (-.4, .15, K)], 8, curve=False)
    paint(p, P_, "pallet", ROOT, "pine", [(-.6, -.4, K), (.6, -.4, K), (.592, 0), (.6, .4, K), (-.6, .4, K), (-.592, 0)], 1)
    lay(p, P_, "pallet-touch", ROOT, "pine2", [(.58, -.38), (.585, .1), (.46, -.15), (.33, -.38)], .148, .185)
    paint(p, P_, "pallet-touch", ROOT, "pine2", [(.58, -.38, K), (.585, .1), (.46, -.15), (.33, -.38, K)], 1.2)
    plate = ((0.0, .055, 0.0, .055, .37, 12), (.35, .058, .004, .058, .374, 12), (.7, .055, 0.0, .055, .37, 12))
    for k in (1, 2):
        leaf(p, f"cover-under-{k}", "sheet", (0, .1 + k / 10, 0), (F_,), plate, line=False, solid=False)
    leaf(p, "cover", "sheet", (0, .5, 0), (F_,), plate, line=False)
    leaf(p, "cover-drop", "shade", (0, .6, 0), (F_,), ((.06, -.004, .1, .012, .22, 3), (.25, -.004, .2, .012, .12, 3), (.52, -.004, .27, .012, .05, 3)), line=False)
    leaf(p, "cover-lining", "shade", (2, 0, 2), (E_, P_), plate, line=False, solid=False)
    leaf(p, "cover-lining-body", "shade", 0, (), ((.07, .1, -.05, .03, .27, 3), (.3, .102, -.14, .03, .17, 3), (.6, .1, -.24, .03, .07, 3)), line=False)
    mass(p, "filter", "filter", "black", (2.2, 9, 2.4), "EFP", *block(.08, .43, .95, 1.06, .05, .33, 5, 0, .005), wash=True)
    side = [(-.28, .224, K), (0, .215), (.27, .228, K), (.278, .65), (.27, 1.074, K), (0, 1.083), (-.28, 1.07, K), (-.272, .65)]
    face = [(-.375, .224, K), (0, .215), (.375, .228, K), (.384, .65), (.375, 1.074, K), (0, 1.083), (-.375, 1.07, K), (-.366, .65)]
    roof = [(-.28, -.375, K), (.27, -.37, K), (.279, 0), (.27, .375, K), (-.28, .372, K), (-.272, 0)]
    for view, outline in ((E_, side), (F_, face), (P_, roof)):
        for k in (1, 2):
            paint(p, view, f"unit-under-{k}", "unit", "sheet", outline, 3 + k / 10)
        paint(p, view, "unit", "unit", "sheet", outline, 3.5, "body")
    mass(p, "unit", "unit", "sheet", 0, "", (-.009, .224, 0, .272, .372, 10), (-.01, .65, .006, .275, .38, 10), (-.009, 1.074, 0, .272, .372, 10))
    touch(p, E_, "side-drop", "unit", "core", [(.235, .27, K), (.245, .75), (.12, .47), (-.12, .27, K)], 3.7, -.365, -.41)
    touch(p, F_, "front-drop", "unit", "core", [(.335, .27, K), (.345, .86), (.16, .56), (-.18, .4), (-.24, .27, K)], 3.7, .25, .2755)
    touch(p, P_, "roof-drop", "unit", "shade", [(.235, -.34, K), (.24, .15), (.16, -.2), (-.15, -.34, K)], 3.7, 1.074, 1.11)
    lay(p, E_, "far-drop", "unit", "core", [(.235, .27), (.245, .7), (.1, .44), (-.12, .27)], .365, .41)
    for tag, x, z in (("exhaust", -.145, .19), ("outdoor", -.145, -.19), ("extract", .115, .19), ("supply", .115, -.19)):
        p.add(lathe(f"duct-{tag}", "unit", DUCT, "ultramarine-pale", [[0, 0], [0, .09], [.19, .088], [.19, 0]], [0, 1, 0], p.local("unit", (x, 1.074, z)), role="texture", tone=.85))
        if tag == "supply": paint(p, P_, "duct-supply-under", "unit", "sheet", ring(x, z, (.09, .086, .091, .087, .09)), 4.9)
        paint(p, P_, f"duct-{tag}", "unit", "zinc", ring(x, z, (.09, .086, .091, .087, .09)), 5)
    paint(p, E_, "ducts", "unit", "zinc", [(-.235, 1.074, K), (.205, 1.074, K), (.203, 1.262, K), (.027, 1.264, K), (.025, 1.13, K), (-.055, 1.13, K), (-.057, 1.264, K), (-.233, 1.262, K)], 5, curve=False)
    paint(p, F_, "ducts", "unit", "zinc", [(-.28, 1.074, K), (-.1, 1.076, K), (-.102, 1.264, K), (-.278, 1.262, K)], 5, curve=False)
    paint(p, F_, "ducts-far", "unit", "zinc", [(.1, 1.076, K), (.28, 1.074, K), (.278, 1.264, K), (.102, 1.262, K)], 5, curve=False)


SHEETS = [
    (50, s50,
     [("The casing is bare paper in a swaying pencil contour with a neutral shade over the lower right; the open front is a pale neutral wash whose dark pool dissolves toward the upper left round the paper hexagon with nine pencil plates and a blue shade; two black fan covers with a blue gleam, two black filter caps, four ultramarine duct stubs of unequal height with a sienna bloom at the saw cut, the grey pleated filter pulled out, the cover leaning behind.",
       "Das Gehäuse ist blankes Papier in einer schwankenden Bleistiftkontur mit neutralem Schatten unten rechts; die offene Front ist eine helle neutrale Lavierung, deren dunkle Lache nach oben links um das Papiersechseck"
       " mit neun Bleistiftplatten und blauem Schatten ausläuft; zwei schwarze Ventilatordeckel mit blauem Glanz, zwei schwarze Filterkappen, vier Rohrstücke in Ultramarin von ungleicher Höhe mit einer Sienablüte am Sägeschnitt,"
       " der graue Faltenfilter herausgezogen, die Abdeckung dahinter angelehnt."),
      ("Sizes are true; filter caps are 18 mm thick, collars 176 mm wide, the rail 17 mm deep, so that no wash falls below 0.3 mm on paper.",
       "Die Maße sind wahr; Filterkappen sind 18 mm dick, Kragen 176 mm breit, die Schiene 17 mm tief, damit keine Lavierung unter 0,3 mm auf dem Papier fällt."),
      ("Deck edge and stringers are one band in the two elevations; nine pencil strokes stand for the exchanger plates and five for the filter pleats; of the rear ducts only the part above the front ones is painted.",
       "Deckkante und Querbretter sind in den zwei Ansichten ein Band; neun Bleistiftstriche stehen für die Übertragerplatten und fünf für die Filterfalten; von den hinteren Rohren ist nur der Teil über den vorderen gemalt."),
      ("Nails, grips, hidden bearers in the plan, the rail behind the casing in the front view.",
       "Nägel, Griffe, die verdeckten Kanthölzer im Grundriss, die Schiene hinter dem Gehäuse in der Vorderansicht.")],
     [("The casing is a real shell cut from the painted front contour with a back and a slotted fascia; the foam body lies 38 mm behind its rim with the exchanger prism and two turned fan covers on it; collars and duct stubs are open tubes with a dark floor; both filters are cartridges in their slots; pallet board by board.",
       "Das Gehäuse ist eine echte Schale aus der gemalten Frontkontur mit Rückwand und geschlitzter Blende; der Schaumkörper liegt 38 mm hinter ihrem Rand mit dem Übertragerprisma und zwei gedrehten Ventilatordeckeln darauf;"
       " Kragen und Rohrstücke sind offene Rohre mit dunklem Boden; beide Filter sind Kassetten in ihren Schächten; die Palette Brett für Brett."),
      ("Shades are cut from the painted outlines and stand 4 to 6 mm proud, pencil strokes are graphite wires of 6 mm, duct walls 10 mm.",
       "Schatten sind aus den gemalten Umrissen geschnitten und stehen 4 bis 6 mm vor, Bleistiftstriche sind Graphitdrähte von 6 mm, Rohrwände 10 mm."),
      ("Five of the nine plate strokes; each duct shade is a lens round the shadow side of the tube.", "Fünf der neun Plattenstriche; jeder Rohrschatten ist eine Linse um die Schattenseite des Rohrs."),
      ("Ground wash, pallet stamp, wood grain, air channel strokes, spiral seams.", "Bodenlavierung, Palettenstempel, Holzmaserung, Striche der Luftkanäle, Wickelfalze.")]),
    (100, s100,
     [("Paper casing with one neutral shade and a small dark pool; the open front as a dark pool round the paper hexagon with three pencil plates, two black fan covers; ultramarine ducts with one sienna bloom on the tallest; the grey filter with three pleats; pallet as one ochre wash with paper openings.",
       "Papiergehäuse mit einem neutralen Schatten und einer kleinen dunklen Lache; die offene Front als dunkle Lache um das Papiersechseck mit drei Bleistiftplatten, zwei schwarze Ventilatordeckel;"
       " Rohre in Ultramarin mit einer Sienablüte am höchsten; der graue Filter mit drei Falten; die Palette als eine Ockerlavierung mit Papieröffnungen."),
      ("Cover and pulled filter cap 30 mm thick (0.3 mm on paper), duct wall 25 mm, casing walls 30 mm; the rail is 26 mm and the fixed filter cap 22 mm deep.",
       "Abdeckung und gezogene Filterkappe 30 mm dick (0,3 mm auf dem Papier), Rohrwand 25 mm, Gehäusewände 30 mm; die Schiene ist 26 mm und die feste Filterkappe 22 mm tief."),
      ("The deck is one wash with four ochre joints; collar and stub are one pipe; trap and hose are one blue stroke.",
       "Das Deck ist eine Lavierung mit vier Ockerfugen; Kragen und Rohrstück sind ein Rohr; Siphon und Schlauch sind ein blauer Strich."),
      ("Display, limescale run, label ghost, scuffs, spacers, seams, grain, stamp, the 20 mm sliver of the rear right duct in the front view.",
       "Display, Kalkspur, Etikettenschatten, Schrammen, Abstandshalter, Falze, Maserung, Stempel, der 20 mm schmale Streifen des hinteren rechten Rohrs in der Vorderansicht.")],
     [("A shell with a back and a fascia open for the pulled filter, the foam 50 mm behind the rim, exchanger prism and two fan covers on it, four open pipes with a dark floor, three notched runners under five deck boards.",
       "Eine Schale mit Rückwand und einer für den gezogenen Filter offenen Blende, der Schaum 50 mm hinter dem Rand, Übertragerprisma und zwei Ventilatordeckel darauf, vier offene Rohre mit dunklem Boden, drei gekerbte Läufer unter fünf Deckbrettern."),
      ("Shades 7 to 11 mm proud, walls 30 mm, graphite wires 10 mm.", "Schatten 7 bis 11 mm vorstehend, Wände 30 mm, Graphitdrähte 10 mm."),
      ("Bottom board and three blocks are one runner; the pushed-in filter is only its cap.", "Bodenbrett und drei Klötze sind ein Läufer; der eingeschobene Filter ist nur seine Kappe."),
      ("Ground wash, pleats, scratch.", "Bodenlavierung, Falten, Kratzer.")]),
    (200, s200,
     [("One wash per mass: ochre pallet with paper openings, two sienna bearers, paper casing with one shade and one dark touch, the dark front round the paper hexagon, two ducts per elevation with one sienna bloom, the filter as a grey bar with a black tip, the leaning cover.",
       "Eine Lavierung je Masse: Ockerpalette mit Papieröffnungen, zwei Kanthölzer in Siena, Papiergehäuse mit einem Schatten und einem dunklen Tupfer, die dunkle Front um das Papiersechseck,"
       " zwei Rohre je Ansicht mit einer Sienablüte, der Filter als grauer Balken mit schwarzer Spitze, die angelehnte Abdeckung."),
      ("Cover painted 60 mm thick (0.3 mm on paper), filter cap 60 mm, the rim of the open front 55 mm.", "Abdeckung 60 mm dick gemalt (0,3 mm auf dem Papier), Filterkappe 60 mm, der Rand der offenen Front 55 mm."),
      ("Each pair of ducts behind each other is one wash of the taller height; the front bearer carries one sienna touch, the rear one none.",
       "Jedes hintereinander stehende Rohrpaar ist eine Lavierung in der größeren Höhe; das vordere Kantholz trägt einen Tupfer in Siena, das hintere keinen."),
      ("Rail, trap (0.2 mm on paper), fan covers, plate strokes, every pencil detail.", "Schiene, Siphon (0,2 mm auf dem Papier), Ventilatordeckel, Plattenstriche, jedes Bleistiftdetail.")],
     [("A soft casing with a deep frame round the recessed dark front, the hexagon standing in it, four open pipes of true height, filter and cap, cover on its own bone, deck on three notched runners.",
       "Ein weiches Gehäuse mit einem tiefen Rahmen um die zurückliegende dunkle Front, darin das Sechseck, vier offene Rohre in wahrer Höhe, Filter und Kappe, die Abdeckung auf ihrem eigenen Knochen, das Deck auf drei gekerbten Läufern."),
      ("Frame 55 mm wide and 72 mm deep, duct wall 35 mm, touches 16 to 22 mm proud.", "Rahmen 55 mm breit und 72 mm tief, Rohrwand 35 mm, Tupfer 16 bis 22 mm vorstehend."),
      ("Behind the open front the casing is solid.", "Hinter der offenen Front ist das Gehäuse massiv."),
      ("Ground wash, rail, trap, fan covers.", "Bodenlavierung, Schiene, Siphon, Ventilatordeckel.")]),
    (500, s500,
     [("One pencil contour: the paper casing with a dark drop low on the right; without a line the ochre pallet with its step, the pale ultramarine ducts, the dark filter bar and the leaning cover with its shaded back, over a blue dash.",
       "Eine Bleistiftkontur: das Papiergehäuse mit einem dunklen Tropfen unten rechts; ohne Linie die Ockerpalette mit ihrer Stufe, die Rohre in hellem Ultramarin, der dunkle Filterbalken und die angelehnte Abdeckung mit ihrem verschatteten Rücken, über einem blauen Strich."),
      ("Cover painted 115 mm thick (0.23 mm on paper), filter bar 110 mm high, ducts 180 mm wide and of one height.", "Abdeckung 115 mm dick gemalt (0,23 mm auf dem Papier), Filterbalken 110 mm hoch, Rohre 180 mm breit und von einer Höhe."),
      ("Pallet and bearers are one stepped wash; the two ducts of the side view are one wash with a notch.", "Palette und Kanthölzer sind eine gestufte Lavierung; die zwei Rohre der Seitenansicht sind eine Lavierung mit einer Kerbe."),
      ("The open front, the exchanger, the duct openings, the rust, all pencil details.", "Die offene Front, der Übertrager, die Rohröffnungen, der Rost, alle Bleistiftdetails.")],
     [("A soft casing with a dark drop on the front and on both sides, four ultramarine drums, the filter bar and the cover on their own bones, the stepped pallet block.",
       "Ein weiches Gehäuse mit einem dunklen Tropfen auf der Front und beiden Seiten, vier Trommeln in Ultramarin, Filterbalken und Abdeckung auf ihren eigenen Knochen, der gestufte Palettenblock."),
      ("Drops 45 mm proud on the sides, 10 mm on the front so that the reinstalled cover hides it, cover 115 mm.", "Tropfen an den Seiten 45 mm vorstehend, an der Front 10 mm, damit die wieder montierte Abdeckung ihn verdeckt, Abdeckung 115 mm."),
      ("Nothing is hollow at this scale.", "In diesem Maßstab ist nichts hohl."),
      ("Ground wash, open front, pallet openings.", "Bodenlavierung, offene Front, Palettenöffnungen.")]),
]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
