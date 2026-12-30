"""❄️ Used air-cooled scroll chiller on two bearers in aquarell at 1:50, 1:100, 1:200 and 1:500: the faded casing left as bare paper inside a swaying pencil contour with a neutral shade low on the right, the coil a pale ribbed field under seven pencil wires with a cool wedge and a sepia dent, the galvanised rails a pale ultramarine band with two paper lifting holes, the open bay a dark window with two round-shouldered shells and a black box, two red caps as the accent. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, text, ring, stroke, lathe, cut
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/used-air-cooled-chiller", "yard"
BW, GS, PC, AF, CW, PS, CO, EF, SP, CAP, RC = "bearer-softwood", "galvanised-steel", "powder-coat-faded", "aluminium-fins", "coated-wire", "painted-steel", "copper-oxidised", "elastomer-foam", "steel-pipe", "pe-cap", "rubber-cable"
INK = {"wood": (BW, "burnt-sienna-pale", .88), "wood2": (BW, "burnt-sienna", .66),
       "sheet": (PC, "paper", .95), "shade": (PC, "neutral-tint-pale", .8), "core": (PC, "neutral-tint", .62), "cool": (PC, "shadow-blue", .78),
       "zinc": (GS, "ultramarine-pale", .85), "zinc2": (GS, "neutral-tint", .6),
       "fins": (AF, "neutral-tint-pale", .82), "fins2": (AF, "shadow-blue", .75), "dent": (AF, "sepia", .5), "plate": (AF, "shadow-blue", .8), "well": (AF, "neutral-tint-pale", .8),
       "back": (PS, "neutral-tint-pale", .8), "dark": (PS, "neutral-tint", .6), "pit": (PS, "sepia", .5),
       "foam": (EF, "neutral-tint", .55), "foam2": (EF, "sepia", .5), "copper": (CO, "burnt-sienna", .66),
       "pipe": (SP, "neutral-tint", .62), "cap": (CAP, "alizarin", .68), "cable": (RC, "sepia", .5)}
NOTES = text("Used air-cooled scroll chiller stored on two squared timbers, painted wet: the sun-faded casing stays bare paper inside a swaying pencil contour with a neutral shade low on the right, the coil is a pale grey field under pencil guard wires with a cool blue wedge and one sepia dent, the galvanised rails are a pale ultramarine band with two paper lifting holes, the open service bay is a dark window with two round-shouldered compressor shells and the black evaporator, the loose panel lies as a pale sheet on the floor and the two capped stubs are red dots.",
             "Gebrauchter luftgekühlter Scroll-Kaltwassersatz auf zwei Kanthölzern, nass gemalt: das verblasste Gehäuse bleibt blankes Papier in einer schwankenden Bleistiftkontur mit einem neutralen Schatten unten rechts,"
             " das Register ist ein hellgraues Feld unter Bleistiftdrähten mit einem kühlen blauen Keil und einer Delle in Sepia, die verzinkten Holme sind ein helles Ultramarinband mit zwei Anschlaglöchern aus Papier,"
             " das offene Wartungsfach ist ein dunkles Fenster mit zwei rundschultrigen Verdichtern und dem schwarzen Verdampfer, die lose Klappe liegt als helles Blatt am Boden, die zwei verschlossenen Stutzen sind rote Tupfer.")
SEEN = {"E": E_, "F": F_, "P": P_}


def keep(p, id, seen, wash=False):
    """🙈 Leaves a body only in the views that show it; `wash` makes it a second wash without a line."""
    for key, view in SEEN.items():
        if key not in seen: p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] != id]
    if wash: pool(p, {id})


def mass(p, id, bone, ink, z, seen, *rings, wash=False):
    """☁️ A soft body of stacked hand-placed rings, drawn in the views named in `seen` (none: a wall only the model has)."""
    p.cloud(id, bone, ink, z, *rings)
    keep(p, id, seen, wash)


def drop(p, id, bone, ink, z, seen, at, radii, wash=True):
    """💧 A round touch of the brush."""
    p.dab(id, bone, ink, z, at, radii)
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
    """🌘 A thin body cut from a hand-drawn outline of one view, between the world depths lo and hi."""
    o = p.s.bones[bone]["frame"]["o"]
    material, swatch, tone = INK[ink]
    k, plane, turn = {E_: (2, "xy", lambda a, b: (a - o[0], b - o[1])), F_: (0, "yz", lambda a, b: (b - o[1], a - o[2])), P_: (1, "zx", lambda a, b: (b - o[2], a - o[0]))}[view]
    extra = {"holes": [[list(turn(a, b)) for a, b, *_ in hole] for hole in holes]} if holes else {}
    p.add(cut(id, bone, material, swatch, [turn(a, b) for a, b, *_ in outline], plane, min(lo, hi) - o[k], max(lo, hi) - o[k], role=role, tone=tone, **extra))


def touch(p, view, id, bone, ink, outline, z, lo, hi):
    """💧 A second wash on a flat face, the same outline in the drawing and as a proud body in the model."""
    p.s.glaze(view, id, bone, outline, INK[ink][1], INK[ink][2], z)
    lay(p, view, id, bone, ink, outline, lo, hi)


def flat(p, view, id, bone, ink, outline, z, lo, hi, holes=(), curve=False):
    """📄 A first wash with its pencil on a flat face and the plate of the same outline in the model."""
    p.s.wash(view, id, bone, outline, INK[ink][1], INK[ink][2], z, curve=curve, holes=holes)
    lay(p, view, id, bone, ink, outline, lo, hi, role="body", holes=holes)


def twin(p, id, bone, x, y):
    """🫥 A paper speck in the elevation that gives a flat front or plan shape of the same id its true depth in the poses."""
    p.s.glaze(E_, id, bone, [(x - .008, y - .008), (x + .008, y - .008), (x + .008, y + .008), (x - .008, y + .008)], "paper", .95, .1)


def crescent(cx, r0, r1, a0, a1, n=7):
    """🌙 The plan outline of a shell round a drum centred on (cx, 0): from a0 to a1 degrees, 0 pointing ahead and 90 to the right side."""
    arc = lambda r, a: (cx + r * math.cos(math.radians(a)), -r * math.sin(math.radians(a)))
    outer = [arc(r1, a0 + (a1 - a0) * i / (n - 1)) for i in range(n)]
    inner = [arc(r0, a1 - (a1 - a0) * i / (n - 1)) for i in range(n)]
    return [(*outer[0], K), *outer[1:-1], (*outer[-1], K), (*inner[0], K), *inner[1:-1], (*inner[-1], K)]


def blade(p, id, bone, cx, *spine):
    """🌀 One swept brush stroke of an impeller through (radius, angle, half width) round the shaft at (cx, 0)."""
    line(p, id, bone, "dark", (0, 0, 5), "P", *((cx + r * math.cos(math.radians(a)), 1.705, r * math.sin(math.radians(a)), w) for r, a, w in spine))


def wire(p, id, a, b, r):
    """✏️ A graphite wire of the model from the world point a to b."""
    p.add(stroke(id, "unit", CW, "graphite", p.local("unit", a), p.local("unit", b), r, r, role="detail", tone=.35))


def hoop(p, id, cx, y, radius, r):
    """⭕ One turned wire hoop of a fan guard in the model."""
    p.add(lathe(id, "unit", CW, "graphite", [[-r, radius - r], [r, radius - r], [r, radius + r], [-r, radius + r], [-r, radius - r]], [0, 1, 0], p.local("unit", (cx, y, 0)), role="detail", tone=.35))


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-1.17, 0.0), (-.4, .008), (.4, 0.0), (1.06, .006), (1.12, -.022), (.2, -.03), (-1.13, -.026)])
    s.ground(F_, "ground", ROOT, [(-.66, 0.0), (-.2, .008), (.3, 0.0), (.66, .006), (.71, -.022), (.1, -.03), (-.64, -.026)])
    s.ground(P_, "ground", ROOT, [(-.6, -.63), (.3, -.645), (1.035, -.62), (1.04, -.1), (1.035, .42), (1.085, .2), (1.1, -.66), (.9, -.71), (-.3, -.69)])
    mass(p, "bearer-rear", "bearers", "wood", 1, "EP", *block(-.67, -.53, 0.0, .14, -.6, .6, 8, .002, .003))
    mass(p, "bearer-front", "bearers", "wood", (1, 9, 1), "EFP", *block(.53, .67, 0.0, .14, -.6, .6, 8, -.002, -.003))
    touch(p, E_, "bearer-rear-shade", "bearers", "wood2", [(-.536, .007, K), (-.534, .08), (-.538, .132, K), (-.575, .07), (-.63, .022), (-.662, .007, K)], 1.1, -.6, -.606)
    touch(p, E_, "bearer-front-shade", "bearers", "wood2", [(.664, .007, K), (.666, .09), (.662, .13, K), (.62, .06), (.57, .024), (.538, .007, K)], 1.1, -.6, -.606)
    touch(p, F_, "bearer-front-side", "bearers", "wood2", [(.59, .008, K), (.593, .07), (.588, .128, K), (.5, .07), (.2, .035), (-.2, .02), (-.55, .008, K)], 9.1, .67, .676)
    s.pencil(E_, "bearer-front-check", "bearers", [(.555, .05), (.6, .078), (.635, .07)], 1.2)
    s.pencil(E_, "bearer-rear-check", "bearers", [(-.645, .09), (-.605, .062), (-.565, .075)], 1.2)

    panel = ((0.0, 0.0, 0.0, .31, .46, 8), (.003, .0125, .002, .311, .461, 8), (0.0, .025, 0.0, .31, .46, 8))
    for k in (1, 2):
        mass(p, f"service-panel-under-{k}", "service-panel", "sheet", (1, 2 + k / 10, 1), "F", *panel, wash=True)
        ghost(p, f"service-panel-under-{k}")
    mass(p, "service-panel", "service-panel", "sheet", (1.5, 2.3, 1.5), "EFP", *panel)
    mass(p, "service-panel-shade", "service-panel", "shade", (1.6, 2.4, 1.6), "FP", (.236, .024, .07, .054, .36, 2.6), (.238, .027, .074, .052, .355, 2.6), (.24, .03, .08, .045, .32, 2.6), wash=True)

    for tag, x, z, seen in (("rear-r", -.85, -.47, "E"), ("front-r", .85, -.47, "EF"), ("rear-l", -.85, .47, ""), ("front-l", .85, .47, "F")):
        mass(p, f"iso-plate-{tag}", "isolators", "zinc", (2, 10, 0), seen, *block(x - .08, x + .08, .02, .035, z - .05, z + .05, 8), wash=True)
        mass(p, f"iso-spring-{tag}", "isolators", "dark", (2.1, 10.1, 0), seen, (x, .035, z, .034, .034), (x + .002, .08, z, .037, .036), (x, .125, z, .034, .034), wash=True)
        mass(p, f"iso-cap-{tag}", "isolators", "zinc", (2.2, 10.2, 0), seen, *block(x - .06, x + .06, .125, .14, z - .05, z + .05, 8), wash=True)

    rail = [(-1.0, .14, K), (-.3, .137), (.4, .142), (1.0, .14, K), (1.002, .28, K), (.2, .283), (-.5, .279), (-1.0, .28, K)]
    holes = [ring(-.75, .21, [.026, .024, .025, .027, .025, .024, .026, .025]), ring(.75, .21, [.025, .027, .024, .026, .025, .024, .027, .025])]
    flat(p, E_, "rail-r", "unit", "zinc", rail, 3, -.5, -.44, holes=holes)
    lay(p, E_, "rail-l", "unit", "zinc", rail, .44, .5, role="body", holes=holes)
    s.wash(F_, "rail-r", "unit", [(-.5, .14, K), (-.44, .141, K), (-.441, .28, K), (-.5, .279, K)], "ultramarine-pale", .85, 3, curve=False)
    s.wash(F_, "rail-l", "unit", [(.44, .141, K), (.5, .14, K), (.5, .28, K), (.441, .279, K)], "ultramarine-pale", .85, 3, curve=False)
    mass(p, "cross-rail-front", "unit", "zinc", (0, 3, 0), "F", *block(.94, 1.0, .14, .28, -.44, .44, 10, 0.0, .003))
    mass(p, "cross-rail-rear", "unit", "zinc", 0, "", *block(-1.0, -.94, .14, .28, -.44, .44, 10))
    touch(p, E_, "rail-shade", "unit", "zinc2", [(.992, .146, K), (.994, .2), (.99, .268, K), (.93, .2), (.86, .172), (.5, .16), (0.0, .153), (-.4, .147), (.3, .144)], 3.1, -.5, -.505)
    touch(p, F_, "cross-rail-shade", "unit", "zinc2", [(.43, .146, K), (.435, .21), (.43, .272, K), (.3, .2), (0.0, .16), (-.3, .148)], 3.1, 1.0, 1.005)

    mass(p, "rear-casing", "unit", "sheet", 0, "", *block(-1.0, .4, .28, .94, -.5, .5, 10, .002, .002))
    mass(p, "bay-floor", "unit", "zinc", 0, "", *block(.4, 1.0, .28, .3, -.5, .5, 10))
    mass(p, "bay-roof", "unit", "sheet", 0, "", *block(.4, 1.0, .92, .94, -.5, .5, 10))
    mass(p, "bay-wall-r", "unit", "sheet", 0, "", *block(.4, 1.0, .3, .92, -.5, -.48, 10))
    mass(p, "bay-wall-l", "unit", "sheet", 0, "", *block(.4, 1.0, .3, .92, .48, .5, 10))
    mass(p, "bay-post-r", "unit", "sheet", 0, "", *block(.96, 1.0, .3, .92, -.48, -.44, 8))
    mass(p, "bay-post-l", "unit", "sheet", 0, "", *block(.96, 1.0, .3, .92, .44, .48, 8))
    s.wash(E_, "casing-side", "unit", [(-1.0, .28, K), (-.2, .283), (.5, .279), (1.0, .28, K), (1.002, .6), (1.0, .94, K), (.3, .943), (-.4, .938), (-1.0, .94, K), (-1.003, .62)], "paper", .95, 4)
    touch(p, E_, "casing-shade", "unit", "shade", [(.99, .29, K), (.992, .6), (.988, .925, K), (.8, .86), (.55, .7), (.2, .52), (-.3, .4), (-.75, .33), (-.97, .292, K), (0.0, .288)], 4.1, -.5, -.504)
    touch(p, E_, "casing-core", "unit", "core", [(.985, .292, K), (.984, .45), (.982, .68, K), (.945, .5), (.85, .385), (.56, .318), (.1, .296, K)], 4.2, -.504, -.508)
    flat(p, E_, "type-plate", "unit", "plate", [(-.3, .7, K), (-.14, .702, K), (-.141, .8, K), (-.3, .798, K)], 4.3, -.5, -.503)

    for id, x in (("bay-back", .41), ("bay-dark", .42), ("bay-pit", .43), ("bay-frame", .985), ("frame-shade", .99), ("evaporator-core", .82), ("compressor-1-seam", .84), ("compressor-2-seam", .84)):
        twin(p, id, "unit", x, .6)
    s.glaze(F_, "bay-back", "unit", [(-.45, .295, K), (.45, .296, K), (.451, .925, K), (-.45, .924, K)], "neutral-tint-pale", .8, 3)
    lay(p, F_, "bay-back", "unit", "back", [(-.48, .3), (.48, .3), (.48, .92), (-.48, .92)], .4, .405)
    touch(p, F_, "bay-dark", "unit", "dark", [(-.43, .91, K), (.44, .912, K), (.442, .31, K), (.3, .32), (.1, .5), (-.05, .7), (-.3, .82), (-.42, .86)], 3.1, .405, .41)
    touch(p, F_, "bay-pit", "unit", "pit", [(.44, .31, K), (.441, .6), (.42, .45), (.3, .34), (.05, .312)], 3.2, .41, .414)
    for k, z in ((1, -.3), (2, -.02)):
        mass(p, f"comp-feet-{k}", "unit", "dark", (0, 4, 0), "F", *block(.6, .84, .3, .34, z - .12, z + .12, 6), wash=True)
        mass(p, f"compressor-{k}", "unit", "back", (0, 4.1, 0), "F", (.72, .34, z, .118, .118), (.722, .5, z + .002, .121, .12), (.72, .78, z - .001, .12, .12), (.72, .84, z, .105, .105), (.72, .872, z, .062, .062), (.72, .882, z, .02, .02))
        mass(p, f"compressor-{k}-shade", "unit", "dark", (0, 4.2, 0), "F", (.76, .36, z + .05, .075, .07), (.765, .6, z + .055, .08, .075), (.76, .8, z + .05, .06, .055), wash=True)
        drop(p, f"compressor-{k}-core", "unit", "pit", (0, 4.3, 0), "F", (.775, .385, z + .06), (.05, .035, .045))
        mass(p, f"terminal-box-{k}", "unit", "back", (0, 4.4, 0), "F", *block(.83, .9, .55, .65, z - .05, z + .05, 6))
        s.pencil(F_, f"compressor-{k}-seam", "unit", [(z - .118, .765), (z - .04, .752), (z + .05, .755), (z + .118, .768)], 4.5)
    line(p, "suction-header", "unit", "copper", (0, 4.6, 0), "F", (.855, .76, -.31, .017), (.857, .765, -.16, .018), (.855, .76, -.01, .017))
    mass(p, "hx-bracket", "unit", "zinc", (0, 4, 0), "F", *block(.62, .81, .3, .34, .14, .42, 6), wash=True)
    mass(p, "evaporator", "unit", "foam", (0, 4.1, 0), "F", *block(.62, .81, .34, .9, .14, .42, 6, .002, .003))
    touch(p, F_, "evaporator-core", "unit", "foam2", [(.412, .35, K), (.414, .6), (.41, .88, K), (.36, .6), (.28, .42), (.16, .352)], 4.2, .81, .815)
    s.wash(F_, "bay-frame", "unit", [(-.5, .28, K), (0.0, .283), (.5, .28, K), (.503, .6), (.5, .94, K), (0.0, .937), (-.5, .94, K), (-.502, .62)], "paper", .95, 6,
           holes=[[(-.44, .3, K), (0.0, .303), (.44, .301, K), (.442, .6), (.44, .92, K), (0.0, .917), (-.44, .919, K), (-.441, .6)]])
    touch(p, F_, "frame-shade", "unit", "shade", [(.447, .286, K), (.496, .287, K), (.497, .93, K), (.449, .925, K), (.452, .6)], 6.1, 1.0, 1.004)

    for id, x, seen, sx in (("end-panel-rear", -.95, "E", -.001), ("end-panel-front", .95, "EF", .001)):
        mass(p, id, "unit", "sheet", (5, 7, 0), seen, (x, .94, 0.0, .03, .21, 10), (x + sx, 1.3, .002, .03, .346, 10), (x, 1.68, 0.0, .03, .49, 10))
    touch(p, F_, "end-panel-shade", "unit", "shade", [(-.19, .952, K), (.2, .95, K), (.475, 1.66, K), (.36, 1.52), (.2, 1.25), (.02, 1.06)], 7.1, .98, .985)
    touch(p, F_, "deck-cast-front", "unit", "cool", [(-.47, 1.673, K), (0.0, 1.675), (.47, 1.673, K), (.45, 1.63), (0.0, 1.648), (-.44, 1.64)], 7.2, .985, .988)
    mass(p, "coil-r", "unit", "fins", 5, "E", (0.0, .94, -.1575, .92, .0525, 10), (.002, 1.31, -.2975, .92, .0525, 10), (0.0, 1.68, -.4375, .92, .0525, 10))
    mass(p, "coil-l", "unit", "fins", 0, "", (0.0, .94, .1575, .92, .0525, 10), (-.002, 1.31, .2975, .92, .0525, 10), (0.0, 1.68, .4375, .92, .0525, 10))
    mass(p, "coil-shade", "unit", "fins2", 5.1, "E", (.05, .96, -.2216, .85, .012), (.32, 1.15, -.2935, .58, .012), (.62, 1.4, -.388, .29, .012), (.8, 1.62, -.471, .1, .012), wash=True)
    mass(p, "dented-fins", "unit", "dent", 5.2, "E", (0.478, 1.172, -0.31, 0.014, 0.012, 3), (0.47, 1.18, -0.313, 0.05, 0.012, 3), (0.452, 1.198, -0.32, 0.096, 0.012, 3), (0.43, 1.226, -0.33, 0.13, 0.012, 3), (0.408, 1.258, -0.342, 0.143, 0.012, 3), (0.386, 1.29, -0.354, 0.127, 0.012, 3), (0.362, 1.318, -0.365, 0.09, 0.012, 3), (0.345, 1.338, -0.373, 0.05, 0.012, 3), (0.335, 1.348, -0.376, 0.014, 0.012, 3), wash=True)
    s.pencil(E_, "dent-edge", "unit", [(.27, 1.345), (.38, 1.385), (.5, 1.372), (.555, 1.31)], 5.5)
    wire(p, "dent-edge", (.27, 1.345, -.366), (.555, 1.31, -.353), .003)
    for k, (y, z) in enumerate(((1.032, -.249), (1.1245, -.284), (1.217, -.319), (1.3095, -.354), (1.402, -.389), (1.4945, -.424), (1.587, -.459))):
        s.pencil(E_, f"guard-wire-{k}", "unit", [(-.915, y + .002), (-.3, y - .004), (.35, y + .003), (.915, y - .001)], 5.4)
        wire(p, f"guard-wire-{k}", (-.915, y, z), (.915, y, z), .003)
    for k, x in enumerate((-.62, -.08, .64)):
        s.pencil(E_, f"fin-{k}", "unit", [(x, .975), (x + .006, 1.3), (x - .002, 1.645)], 5.3)
        wire(p, f"fin-{k}", (x, .975, -.226), (x, 1.645, -.48), .0025)
    touch(p, E_, "deck-cast", "unit", "cool", [(-.9, 1.673, K), (0.0, 1.676), (.91, 1.673, K), (.9, 1.628), (.3, 1.65), (-.5, 1.655)], 5.6, -.492, -.497)

    deck = [(-1.0, -.5, K), (0.0, -.503), (1.0, -.5, K), (1.003, 0.0), (1.0, .5, K), (0.0, .502), (-1.0, .5, K), (-1.002, 0.0)]
    for k in (1, 2):
        twin(p, f"deck-under-{k}", "unit", 0.0, 1.7)
        s.glaze(P_, f"deck-under-{k}", "unit", deck, "paper", .95, 3 + k / 10)
    openings = [ring(.5, 0.0, [.372, .369, .371, .368, .372, .37, .368, .371, .37, .372, .369, .371, .368, .37, .372, .369]), ring(-.5, 0.0, [.369, .372, .37, .368, .371, .37, .372, .368, .371, .369, .37, .372, .368, .371, .37, .369])]
    flat(p, P_, "fan-deck", "unit", "sheet", deck, 7, 1.68, 1.72, holes=openings, curve=True)
    s.wash(E_, "fan-deck", "unit", [(-1.0, 1.68, K), (0.0, 1.683), (1.0, 1.68, K), (1.002, 1.72, K), (0.0, 1.722), (-1.0, 1.72, K)], "paper", .95, 6, curve=False)
    s.wash(F_, "fan-deck", "unit", [(-.5, 1.68, K), (0.0, 1.682), (.5, 1.68, K), (.501, 1.72, K), (0.0, 1.722), (-.5, 1.72, K)], "paper", .95, 8, curve=False)
    touch(p, P_, "deck-shade", "unit", "shade", [(.99, -.49, K), (.992, 0.0), (.988, .46), (.94, .2), (.925, -.3), (.8, -.428), (0.0, -.437), (-.9, -.45), (-.985, -.492, K), (0.0, -.494)], 7.1, 1.72, 1.724)
    for tag, cx, radii in (("front", .5, (.4, .398, .401, .399, .4, .402, .399, .4)), ("rear", -.5, (.399, .401, .4, .398, .402, .4, .399, .401))):
        p.add(lathe(f"cowl-{tag}", "unit", PC, "paper", [[0.0, .366], [0.0, .4], [.06, .399], [.12, .393], [.12, .362], [0.0, .366]], [0, 1, 0], p.local("unit", (cx, 1.72, 0.0)), tone=.95))
        s.wash(E_, f"cowl-{tag}", "unit", [(cx - .4, 1.72, K), (cx, 1.723), (cx + .4, 1.72, K), (cx + .393, 1.84, K), (cx, 1.842), (cx - .392, 1.84, K)], "paper", .95, 7)
        s.wash(P_, f"cowl-{tag}", "unit", ring(cx, 0.0, radii), "paper", .95, 8, holes=[ring(cx, 0.0, [.364, .362, .365, .363, .364, .366, .362, .365])])
        s.glaze(E_, f"cowl-{tag}-shade", "unit", [(cx + .235, 1.728, K), (cx + .398, 1.728, K), (cx + .392, 1.838, K), (cx + .24, 1.838, K), (cx + .22, 1.78)], "neutral-tint-pale", .8, 7.1)
        touch(p, P_, f"cowl-{tag}-shade", "unit", "shade", crescent(cx, .37, .404, -35, 55), 8.1, 1.726, 1.843)
        drop(p, f"well-{tag}", "unit", "well", (0, 0, 4), "P", (cx, 1.6, 0.0), (.365, .012, .365))
        for k, (a, sweep, width) in enumerate(((10, 34, .062), (83, 31, .066), (153, 35, .06), (227, 32, .064), (297, 34, .061))):
            blade(p, f"fan-{tag}-blade-{k + 1}", f"fan-{tag}", cx, (.095, a - 14, .024), (.135, a - 8, .04), (.18, a - 1, .054), (.222, a + sweep * .3, width), (.258, a + sweep * .52, width - .003), (.29, a + sweep * .74, .049), (.314, a + sweep * .92, .033), (.33, a + sweep * 1.04, .014))
        drop(p, f"fan-{tag}-hub", f"fan-{tag}", "dark", 0, "", (cx, 1.705, 0.0), (.07, .02, .07))
        drop(p, f"motor-{tag}", "unit", "pit", (0, 0, 6), "P", (cx, 1.786, 0.0), (.09, .046, .09))
        for k, radius in enumerate((.12, .2, .28)):
            hoop(p, f"fanguard-hoop-{tag}-{k + 1}", cx, 1.834, radius, .003)
            s.pencil(P_, f"fanguard-hoop-{tag}-{k + 1}", "unit", ring(cx, 0.0, [radius, radius - .003, radius + .002, radius - .001, radius + .003, radius - .002]), 9, closed=True)
        for k, a in enumerate((8, 53, 98, 143)):
            dx, dz = .368 * math.cos(math.radians(a)), .368 * math.sin(math.radians(a))
            wire(p, f"fanguard-spoke-{tag}-{k + 1}", (cx - dx, 1.836, -dz), (cx + dx, 1.836, dz), .0025)
            s.pencil(P_, f"fanguard-spoke-{tag}-{k + 1}", "unit", [(cx - dx, -dz), (cx + .004, .003), (cx + dx, dz)], 9)
    s.wash(F_, "cowl-front", "unit", [(-.4, 1.72, K), (0.0, 1.723), (.4, 1.72, K), (.393, 1.84, K), (0.0, 1.842), (-.392, 1.84, K)], "paper", .95, 9)
    s.glaze(F_, "cowl-front-shade", "unit", [(.24, 1.728, K), (.397, 1.728, K), (.39, 1.837, K), (.25, 1.837, K), (.225, 1.78)], "neutral-tint-pale", .8, 9.1)

    for tag, y, seen in (("supply", .45, "EP"), ("return", .75, "E")):
        line(p, f"water-stub-{tag}", "unit", "pipe", 3.5, seen, (-1.0, y, .3, .03), (-1.04, y + .001, .3, .031), (-1.08, y, .3, .03))
        drop(p, f"stub-cap-{tag}", "unit", "cap", 3.6, seen, (-1.089, y, .3), (.012, .037, .037))
    line(p, "cable-stub", "unit", "cable", 3.5, "EP", (-1.0, .6, -.3, .016), (-1.05, .597, -.3, .016), (-1.1, .6, -.3, .015))


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-1.18, 0.0), (-.3, .012), (.5, 0.0), (1.08, .01), (1.14, -.036), (.1, -.05), (-1.14, -.044)])
    s.ground(F_, "ground", ROOT, [(-.67, 0.0), (-.1, .012), (.4, 0.0), (.67, .01), (.73, -.036), (.0, -.05), (-.65, -.044)])
    s.ground(P_, "ground", ROOT, [(-.4, -.64), (.4, -.66), (1.05, -.63), (1.06, .0), (1.05, .4), (1.11, .1), (1.13, -.68), (.8, -.74), (-.2, -.71)])
    mass(p, "bearer-rear", "bearers", "wood", 1, "EP", *block(-.67, -.53, 0.0, .14, -.6, .6, 6, .003, .004))
    mass(p, "bearer-front", "bearers", "wood", (1, 9, 1), "EFP", *block(.53, .67, 0.0, .14, -.6, .6, 6, -.003, -.004))
    touch(p, E_, "bearer-rear-shade", "bearers", "wood2", [(-.545, .012, K), (-.542, .12, K), (-.6, .05), (-.65, .014, K)], 1.1, -.6, -.61)
    touch(p, E_, "bearer-front-shade", "bearers", "wood2", [(.655, .012, K), (.657, .118, K), (.6, .05), (.55, .014, K)], 1.1, -.6, -.61)
    touch(p, F_, "bearer-front-side", "bearers", "wood2", [(.58, .014, K), (.583, .12, K), (.4, .06), (.0, .03), (-.5, .014, K)], 9.1, .67, .68)

    panel = ((0.0, 0.0, 0.0, .31, .46, 6), (.004, .015, .003, .311, .461, 6), (0.0, .03, 0.0, .31, .46, 6))
    for k in (1, 2):
        mass(p, f"service-panel-under-{k}", "service-panel", "sheet", (1, 2 + k / 10, 1), "F", *panel, wash=True)
        ghost(p, f"service-panel-under-{k}")
    mass(p, "service-panel", "service-panel", "sheet", (1.5, 2.3, 1.5), "EFP", *panel)
    mass(p, "service-panel-shade", "service-panel", "shade", (1.6, 2.4, 1.6), "FP", (.226, .028, .08, .064, .35, 2.4), (.228, .034, .085, .062, .345, 2.4), (.23, .04, .09, .054, .31, 2.4), wash=True)
    for tag, x, z, seen in (("rear-r", -.85, -.47, "E"), ("front-r", .85, -.47, "EF"), ("rear-l", -.85, .47, ""), ("front-l", .85, .47, "F")):
        mass(p, f"isolator-{tag}", "isolators", "dark", (2, 10, 0), seen, (x, .02, z, .05, .045), (x + .003, .08, z, .046, .042), (x, .14, z, .05, .045), wash=True)

    rail = [(-1.0, .14, K), (.1, .136), (1.0, .14, K), (1.003, .28, K), (-.2, .284), (-1.0, .28, K)]
    holes = [ring(-.75, .21, [.031, .029, .03, .032, .03, .029]), ring(.75, .21, [.03, .032, .029, .031, .03, .029])]
    flat(p, E_, "rail-r", "unit", "zinc", rail, 3, -.5, -.44, holes=holes)
    lay(p, E_, "rail-l", "unit", "zinc", rail, .44, .5, role="body", holes=holes)
    mass(p, "cross-rail-front", "unit", "zinc", (0, 3, 0), "F", *block(.94, 1.0, .14, .28, -.5, .5, 8, 0.0, .004))
    mass(p, "cross-rail-rear", "unit", "zinc", 0, "", *block(-1.0, -.94, .14, .28, -.44, .44, 8))
    touch(p, E_, "rail-shade", "unit", "zinc2", [(.985, .15, K), (.988, .27, K), (.9, .19), (.4, .165), (-.2, .15)], 3.1, -.5, -.51)

    mass(p, "rear-casing", "unit", "sheet", 0, "", *block(-1.0, .4, .28, .94, -.5, .5, 8, .003, .003))
    mass(p, "bay-floor", "unit", "zinc", 0, "", *block(.4, 1.0, .28, .31, -.5, .5, 8))
    mass(p, "bay-roof", "unit", "sheet", 0, "", *block(.4, 1.0, .91, .94, -.5, .5, 8))
    mass(p, "bay-wall-r", "unit", "sheet", 0, "", *block(.4, 1.0, .31, .91, -.5, -.47, 8))
    mass(p, "bay-wall-l", "unit", "sheet", 0, "", *block(.4, 1.0, .31, .91, .47, .5, 8))
    s.wash(E_, "casing-side", "unit", [(-1.0, .28, K), (.1, .285), (1.0, .28, K), (1.004, .62), (1.0, .94, K), (-.1, .945), (-1.0, .94, K), (-1.005, .6)], "paper", .95, 4)
    touch(p, E_, "casing-shade", "unit", "shade", [(.985, .295, K), (.988, .62), (.98, .92, K), (.7, .78), (.25, .5), (-.4, .36), (-.95, .298, K), (0.0, .292)], 4.1, -.5, -.51)
    for id, x in (("bay-back", .41), ("bay-dark", .42), ("bay-frame", .985)):
        twin(p, id, "unit", x, .6)
    s.glaze(F_, "bay-back", "unit", [(-.47, .3, K), (.47, .301, K), (.472, .92, K), (-.47, .919, K)], "neutral-tint-pale", .8, 3)
    lay(p, F_, "bay-back", "unit", "back", [(-.47, .31), (.47, .31), (.47, .91), (-.47, .91)], .4, .41)
    touch(p, F_, "bay-dark", "unit", "dark", [(-.44, .9, K), (.455, .902, K), (.457, .32, K), (.3, .34), (.05, .62), (-.3, .82)], 3.1, .41, .42)
    for k, z in ((1, -.3), (2, -.02)):
        mass(p, f"compressor-{k}", "unit", "back", (0, 4.1, 0), "F", (.72, .31, z, .118, .118), (.724, .55, z + .003, .122, .121), (.72, .79, z, .12, .12), (.72, .86, z, .08, .08), (.72, .88, z, .025, .025))
        mass(p, f"compressor-{k}-shade", "unit", "dark", (0, 4.2, 0), "F", (.765, .33, z + .055, .075, .07), (.77, .58, z + .06, .08, .072), (.765, .8, z + .05, .055, .05), wash=True)
    line(p, "suction-header", "unit", "copper", (0, 4.6, 0), "F", (.86, .76, -.31, .017), (.863, .768, -.16, .018), (.86, .76, -.01, .017))
    mass(p, "evaporator", "unit", "foam", (0, 4.1, 0), "F", *block(.62, .81, .31, .9, .14, .42, 5, .003, .004))
    s.wash(F_, "bay-frame", "unit", [(-.5, .28, K), (0.0, .285), (.5, .28, K), (.504, .6), (.5, .94, K), (0.0, .936), (-.5, .94, K), (-.503, .62)], "paper", .95, 6,
           holes=[[(-.465, .312, K), (0.0, .316), (.465, .312, K), (.467, .6), (.465, .908, K), (0.0, .904), (-.465, .908, K), (-.466, .6)]])

    for id, x, seen in (("end-panel-rear", -.95, "E"), ("end-panel-front", .95, "EF")):
        mass(p, id, "unit", "sheet", (5, 7, 0), seen, (x, .94, 0.0, .03, .21, 8), (x, 1.3, .003, .031, .347, 8), (x, 1.68, 0.0, .03, .49, 8))
    touch(p, F_, "end-panel-shade", "unit", "shade", [(-.17, .96, K), (.19, .958, K), (.465, 1.65, K), (.3, 1.42), (.05, 1.1)], 7.1, .98, .99)
    mass(p, "coil-r", "unit", "fins", 5, "E", (0.0, .94, -.1575, .92, .0525, 8), (.003, 1.31, -.2975, .92, .0525, 8), (0.0, 1.68, -.4375, .92, .0525, 8))
    mass(p, "coil-l", "unit", "fins", 0, "", (0.0, .94, .1575, .92, .0525, 8), (-.003, 1.31, .2975, .92, .0525, 8), (0.0, 1.68, .4375, .92, .0525, 8))
    mass(p, "coil-shade", "unit", "fins2", 5.1, "E", (.1, .97, -.228, .8, .018), (.4, 1.2, -.315, .5, .02), (.7, 1.5, -.428, .2, .018), wash=True)
    mass(p, "dented-fins", "unit", "dent", 5.2, "E", (0.485, 1.165, -0.312, 0.016, 0.02, 3), (0.472, 1.178, -0.317, 0.062, 0.02, 3), (0.445, 1.205, -0.327, 0.112, 0.02, 3), (0.415, 1.245, -0.342, 0.142, 0.02, 3), (0.388, 1.288, -0.358, 0.132, 0.02, 3), (0.36, 1.328, -0.373, 0.086, 0.02, 3), (0.342, 1.352, -0.382, 0.042, 0.02, 3), (0.335, 1.362, -0.386, 0.014, 0.02, 3), wash=True)
    for k, (y, z) in enumerate(((1.12, -.283), (1.31, -.355), (1.5, -.427))):
        s.pencil(E_, f"guard-wire-{k}", "unit", [(-.91, y + .004), (.0, y - .006), (.91, y + .002)], 5.4)
        wire(p, f"guard-wire-{k}", (-.91, y, z), (.91, y, z), .005)
    for k, x in enumerate((-.45, .2)):
        s.pencil(E_, f"fin-{k}", "unit", [(x, .98), (x + .01, 1.3), (x - .004, 1.64)], 5.3)
        wire(p, f"fin-{k}", (x, .98, -.23), (x, 1.64, -.48), .005)
    touch(p, E_, "deck-cast", "unit", "cool", [(-.88, 1.67, K), (.9, 1.67, K), (.88, 1.6), (.2, 1.635), (-.5, 1.64)], 5.6, -.49, -.5)

    deck = [(-1.0, -.5, K), (0.0, -.505), (1.0, -.5, K), (1.004, 0.0), (1.0, .5, K), (0.0, .503), (-1.0, .5, K), (-1.003, 0.0)]
    for k in (1, 2):
        twin(p, f"deck-under-{k}", "unit", 0.0, 1.7)
        s.glaze(P_, f"deck-under-{k}", "unit", deck, "paper", .95, 3 + k / 10)
    openings = [ring(.5, 0.0, [.372, .368, .371, .369, .373, .37, .368, .372, .37, .371, .368, .37]), ring(-.5, 0.0, [.369, .372, .37, .368, .371, .373, .37, .368, .372, .369, .371, .37])]
    flat(p, P_, "fan-deck", "unit", "sheet", deck, 7, 1.68, 1.72, holes=openings, curve=True)
    s.wash(E_, "fan-deck", "unit", [(-1.0, 1.68, K), (0.0, 1.685), (1.0, 1.68, K), (1.003, 1.72, K), (0.0, 1.724), (-1.0, 1.72, K)], "paper", .95, 6, curve=False)
    s.wash(F_, "fan-deck", "unit", [(-.5, 1.68, K), (0.0, 1.684), (.5, 1.68, K), (.502, 1.72, K), (0.0, 1.723), (-.5, 1.72, K)], "paper", .95, 8, curve=False)
    touch(p, P_, "deck-shade", "unit", "shade", [(.985, -.485, K), (.988, .3), (.93, -.2), (.8, -.425), (-.3, -.44), (-.97, -.487, K)], 7.1, 1.72, 1.73)
    for tag, cx, radii in (("front", .5, (.4, .397, .402, .399, .401, .398)), ("rear", -.5, (.399, .402, .4, .397, .401, .4))):
        p.add(lathe(f"cowl-{tag}", "unit", PC, "paper", [[0.0, .36], [0.0, .4], [.12, .392], [.12, .355], [0.0, .36]], [0, 1, 0], p.local("unit", (cx, 1.72, 0.0)), tone=.95))
        s.wash(E_, f"cowl-{tag}", "unit", [(cx - .4, 1.72, K), (cx, 1.725), (cx + .4, 1.72, K), (cx + .392, 1.84, K), (cx, 1.843), (cx - .391, 1.84, K)], "paper", .95, 7)
        s.wash(P_, f"cowl-{tag}", "unit", ring(cx, 0.0, radii), "paper", .95, 8, holes=[ring(cx, 0.0, [.357, .354, .358, .355, .357, .356])])
        s.glaze(E_, f"cowl-{tag}-shade", "unit", [(cx + .24, 1.73, K), (cx + .397, 1.73, K), (cx + .39, 1.836, K), (cx + .25, 1.836, K)], "neutral-tint-pale", .8, 7.1)
        touch(p, P_, f"cowl-{tag}-shade", "unit", "shade", crescent(cx, .365, .41, -30, 55, 6), 8.1, 1.73, 1.846)
        drop(p, f"well-{tag}", "unit", "well", (0, 0, 4), "P", (cx, 1.6, 0.0), (.365, .015, .365))
        for k, (a, sweep, width) in enumerate(((22, 28, .068), (95, 26, .071), (165, 29, .066), (239, 27, .07), (309, 28, .067))):
            blade(p, f"fan-{tag}-blade-{k + 1}", f"fan-{tag}", cx, (.1, a - 12, .034), (.15, a - 5, .052), (.2, a + 3, width - .003), (.246, a + sweep * .45, width), (.284, a + sweep * .74, .055), (.31, a + sweep * .95, .036), (.326, a + sweep * 1.1, .016))
        drop(p, f"fan-{tag}-hub", f"fan-{tag}", "dark", 0, "", (cx, 1.705, 0.0), (.07, .02, .07))
        drop(p, f"motor-{tag}", "unit", "pit", (0, 0, 6), "P", (cx, 1.786, 0.0), (.09, .046, .09))
        hoop(p, f"fanguard-hoop-{tag}", cx, 1.834, .2, .005)
        s.pencil(P_, f"fanguard-hoop-{tag}", "unit", ring(cx, 0.0, [.2, .196, .203, .199, .202, .197]), 9, closed=True)
        for k, a in enumerate((25, 115)):
            dx, dz = .36 * math.cos(math.radians(a)), .36 * math.sin(math.radians(a))
            wire(p, f"fanguard-spoke-{tag}-{k + 1}", (cx - dx, 1.836, -dz), (cx + dx, 1.836, dz), .005)
            s.pencil(P_, f"fanguard-spoke-{tag}-{k + 1}", "unit", [(cx - dx, -dz), (cx + .006, .004), (cx + dx, dz)], 9)
    s.wash(F_, "cowl-front", "unit", [(-.4, 1.72, K), (0.0, 1.725), (.4, 1.72, K), (.392, 1.84, K), (0.0, 1.843), (-.391, 1.84, K)], "paper", .95, 9)
    s.glaze(F_, "cowl-front-shade", "unit", [(.25, 1.73, K), (.396, 1.73, K), (.388, 1.836, K), (.26, 1.836, K)], "neutral-tint-pale", .8, 9.1)
    for tag, y, seen in (("supply", .45, "EP"), ("return", .75, "E")):
        drop(p, f"water-stub-{tag}", "unit", "cap", 3.5, seen, (-1.05, y, .3), (.05, .04, .04))
    line(p, "cable-stub", "unit", "cable", 3.5, "EP", (-1.0, .6, -.3, .015), (-1.05, .596, -.3, .016), (-1.1, .6, -.3, .015))


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-1.2, 0.0), (-.2, .02), (.6, 0.0), (1.1, .015), (1.18, -.07), (.0, -.1), (-1.14, -.085)])
    s.ground(F_, "ground", ROOT, [(-.68, 0.0), (.0, .02), (.68, 0.0), (.76, -.07), (.1, -.1), (-.64, -.085)])
    s.ground(P_, "ground", ROOT, [(-.2, -.66), (.6, -.68), (1.07, -.64), (1.08, .2), (1.16, -.1), (1.18, -.72), (.6, -.79), (-.1, -.76)])
    mass(p, "bearer-rear", "bearers", "wood", 1, "EP", *block(-.67, -.53, 0.0, .14, -.6, .6, 5, .004, .005))
    mass(p, "bearer-front", "bearers", "wood", (1, 9, 1), "EFP", *block(.53, .67, 0.0, .14, -.6, .6, 5, -.004, -.005))
    touch(p, F_, "bearer-front-side", "bearers", "wood2", [(.57, .02, K), (.575, .115, K), (.3, .06), (-.3, .025)], 9.1, .67, .69)
    panel = ((0.0, 0.0, 0.0, .31, .46, 5), (.005, .03, .004, .312, .462, 5), (0.0, .06, 0.0, .31, .46, 5))
    for k in (1, 2):
        mass(p, f"service-panel-under-{k}", "service-panel", "sheet", (1, 2 + k / 10, 1), "F", *panel, wash=True)
        ghost(p, f"service-panel-under-{k}")
    mass(p, "service-panel", "service-panel", "sheet", (1.5, 2.3, 1.5), "EFP", *panel)
    for tag, x, z, seen in (("rear-r", -.85, -.45, "E"), ("front-r", .85, -.45, "EF"), ("rear-l", -.85, .45, ""), ("front-l", .85, .45, "F")):
        mass(p, f"iso-block-{tag}", "isolators", "dark", (2, 10, 0), seen, (x, .02, z, .052, .05), (x + .004, .08, z, .048, .046), (x, .14, z, .052, .05), wash=True)
    mass(p, "base", "unit", "zinc", (3, 3, 0), "EF", *block(-1.0, 1.0, .14, .28, -.5, .5, 10, .004, .004))

    mass(p, "rear-casing", "unit", "sheet", 0, "", *block(-1.0, .4, .28, .94, -.5, .5, 6, .004, .004))
    mass(p, "bay-roof", "unit", "sheet", 0, "", *block(.4, 1.0, .88, .94, -.5, .5, 6))
    mass(p, "bay-wall-r", "unit", "sheet", 0, "", *block(.4, 1.0, .28, .88, -.5, -.44, 6))
    mass(p, "bay-wall-l", "unit", "sheet", 0, "", *block(.4, 1.0, .28, .88, .44, .5, 6))
    s.wash(E_, "casing-side", "unit", [(-1.0, .28, K), (.2, .288), (1.0, .28, K), (1.006, .6), (1.0, .94, K), (-.2, .948), (-1.0, .94, K), (-1.006, .62)], "paper", .95, 4)
    touch(p, E_, "casing-shade", "unit", "shade", [(.975, .3, K), (.98, .6), (.965, .9, K), (.6, .68), (.0, .42), (-.7, .31)], 4.1, -.5, -.52)
    for id, x in (("bay-back", .41), ("bay-frame", .985)):
        twin(p, id, "unit", x, .6)
    touch(p, F_, "bay-back", "unit", "back", [(-.45, .285, K), (.45, .286, K), (.452, .885, K), (-.45, .884, K)], 3, .4, .42)
    for k, z in ((1, -.3), (2, -.02)):
        mass(p, f"compressor-{k}", "unit", "dark", (0, 4.1, 0), "F", (.72, .28, z, .118, .118), (.726, .6, z + .004, .123, .122), (.72, .8, z, .112, .112), (.72, .86, z, .05, .05), wash=True)
    mass(p, "evaporator", "unit", "foam2", (0, 4.2, 0), "F", *block(.62, .81, .28, .88, .14, .42, 4, .004, .004), wash=True)
    s.wash(F_, "bay-frame", "unit", [(-.5, .28, K), (0.0, .288), (.5, .28, K), (.506, .6), (.5, .94, K), (0.0, .934), (-.5, .94, K), (-.505, .62)], "paper", .95, 6,
           holes=[[(-.435, .288, K), (.435, .288, K), (.438, .6), (.435, .875, K), (0.0, .868), (-.435, .875, K), (-.437, .6)]])

    mass(p, "top", "unit", "sheet", (5, 7, 0), "EF", (0.0, .94, 0.0, .98, .21, 6), (.005, 1.3, .004, .982, .347, 6), (0.0, 1.67, 0.0, .98, .486, 6))
    mass(p, "coil-r", "unit", "fins", 5.1, "E", (0.0, .97, -.224, .9, .025, 4), (.004, 1.3, -.349, .905, .03, 4), (0.0, 1.64, -.478, .9, .022, 4), wash=True)
    mass(p, "coil-l", "unit", "fins", 0, "", (0.0, .97, .224, .9, .025, 4), (-.004, 1.3, .349, .905, .03, 4), (0.0, 1.64, .478, .9, .022, 4), wash=True)
    mass(p, "dented-fins", "unit", "dent", 5.2, "E", (0.49, 1.172, -0.327, 0.02, 0.026, 3), (0.47, 1.195, -0.336, 0.085, 0.026, 3), (0.43, 1.24, -0.353, 0.145, 0.026, 3), (0.39, 1.295, -0.374, 0.142, 0.026, 3), (0.355, 1.345, -0.393, 0.08, 0.026, 3), (0.34, 1.37, -0.402, 0.022, 0.026, 3), wash=True)
    s.pencil(E_, "guard-wire", "unit", [(-.88, 1.21), (.0, 1.19), (.88, 1.2)], 5.4)
    touch(p, F_, "end-panel-shade", "unit", "shade", [(-.1, .97, K), (.19, .965, K), (.45, 1.62, K), (.2, 1.3)], 7.1, .98, 1.0)
    deck = block(-1.0, 1.0, 1.67, 1.73, -.5, .5, 10, .004, .004)
    mass(p, "deck-under", "unit", "sheet", (0, 0, 3), "P", *deck, wash=True)
    ghost(p, "deck-under")
    mass(p, "fan-deck", "unit", "sheet", (6, 8, 7), "EFP", *deck)
    touch(p, P_, "deck-shade", "unit", "shade", [(.975, -.475, K), (.98, .2), (.9, -.3), (.6, -.43), (-.6, -.455)], 7.1, 1.73, 1.75)
    for tag, cx, radii in (("front", .5, (.4, .395, .403, .398, .402, .397)), ("rear", -.5, (.398, .403, .4, .395, .402, .399))):
        p.add(lathe(f"fan-drum-{tag}", "unit", PC, "paper", [[0.0, 0.0], [0.0, .4], [.06, .399], [.11, .39], [.11, .33], [.05, .325], [.05, 0.0]], [0, 1, 0], p.local("unit", (cx, 1.73, 0.0)), tone=.95))
        s.wash(E_, f"fan-drum-{tag}", "unit", [(cx - .4, 1.73, K), (cx, 1.737), (cx + .4, 1.73, K), (cx + .39, 1.84, K), (cx, 1.846), (cx - .388, 1.84, K)], "paper", .95, 7)
        s.wash(P_, f"fan-drum-{tag}", "unit", ring(cx, 0.0, radii), "paper", .95, 8)
        drop(p, f"fan-opening-{tag}", "unit", "well", (0, 0, 8.1), "P", (cx, 1.785, 0.0), (.32, .012, .32))
    s.glaze(E_, "fan-drum-front-shade", "unit", [(.76, 1.74, K), (.895, 1.74, K), (.885, 1.835, K), (.77, 1.835, K)], "neutral-tint-pale", .8, 7.1)
    touch(p, P_, "fan-drum-front-shade", "unit", "shade", crescent(.5, .34, .415, -25, 50, 5), 8.3, 1.74, 1.85)
    s.wash(F_, "fan-drum-front", "unit", [(-.4, 1.73, K), (0.0, 1.737), (.4, 1.73, K), (.39, 1.84, K), (0.0, 1.846), (-.388, 1.84, K)], "paper", .95, 9)
    for tag, y, seen in (("supply", .45, "EP"), ("return", .75, "E")):
        drop(p, f"water-stub-{tag}", "unit", "cap", 3.5, seen, (-1.05, y, .3), (.05, .045, .045))


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-1.22, 0.0), (.0, .04), (1.2, 0.0), (1.1, -.2), (-1.1, -.18)])
    s.ground(F_, "ground", ROOT, [(-.72, 0.0), (.0, .04), (.74, 0.0), (.68, -.2), (-.64, -.18)])
    s.ground(P_, "ground", ROOT, [(.2, -.68), (1.1, -.64), (1.14, .2), (1.3, -.3), (1.1, -.86)])
    mass(p, "bearer-rear", "bearers", "wood", 1, "EP", *block(-.675, -.525, 0.0, .14, -.6, .6, 4, .006, .006), wash=True)
    mass(p, "bearer-front", "bearers", "wood", (1, 9, 1), "EFP", *block(.525, .675, 0.0, .14, -.6, .6, 4, -.006, -.006), wash=True)
    panel = ((0.0, 0.0, 0.0, .31, .42, 4), (.006, .07, .004, .313, .423, 4), (0.0, .14, 0.0, .31, .42, 4))
    for k in (1, 2):
        mass(p, f"service-panel-under-{k}", "service-panel", "sheet", (1, 2 + k / 10, 1), "F", *panel, wash=True)
        ghost(p, f"service-panel-under-{k}")
    mass(p, "service-panel", "service-panel", "shade", (1.5, 2.3, 1.5), "EFP", *panel, wash=True)
    for tag, x, z, seen in (("rear-r", -.84, -.42, "E"), ("front-r", .84, -.42, "EF"), ("rear-l", -.84, .42, ""), ("front-l", .84, .42, "F")):
        mass(p, f"iso-foot-{tag}", "isolators", "dark", (2, 10, 0), seen, (x, .02, z, .08, .078), (x + .006, .075, z, .078, .076), (x, .14, z, .082, .08), wash=True)
    mass(p, "unit", "unit", "sheet", (3, 3, 3), "EFP", (0.0, .14, 0.0, 1.0, .5, 8), (.006, .55, .005, 1.004, .503, 8), (0.0, .93, 0.0, 1.0, .5, 8), (0.0, .96, 0.0, .985, .235, 8), (0.0, 1.66, 0.0, .985, .488, 8), (0.0, 1.69, 0.0, 1.0, .5, 8), (0.0, 1.72, 0.0, 1.0, .5, 8))
    mass(p, "unit-under", "unit", "sheet", (0, 0, 2.5), "P", *block(-1.0, 1.0, 1.69, 1.72, -.5, .5, 8), wash=True)
    ghost(p, "unit-under")
    mass(p, "coil-r", "unit", "fins2", 3.1, "E", (0.0, 1.0, -.27, .88, .05, 3), (.01, 1.3, -.385, .885, .06, 3), (0.0, 1.62, -.5, .88, .05, 3), wash=True)
    mass(p, "coil-l", "unit", "fins2", 0, "", (0.0, 1.0, .27, .88, .05, 3), (-.01, 1.3, .385, .885, .06, 3), (0.0, 1.62, .5, .88, .05, 3), wash=True)
    touch(p, E_, "casing-drop", "unit", "core", [(.95, .2, K), (.96, .5), (.93, .78), (.78, .5), (.55, .3), (.4, .2)], 3.2, -.5, -.54)
    for id in ("bay-dark", "evaporator"):
        twin(p, id, "unit", .99, .6)
    touch(p, F_, "bay-dark", "unit", "dark", [(-.4, .34), (.0, .33), (.4, .34), (.41, .6), (.4, .86), (-.41, .85), (-.42, .6)], 3.2, 1.0, 1.03)
    p.s.glaze(F_, "evaporator", "unit", [(.13, .36), (.39, .36), (.4, .84), (.14, .85)], "sepia", .5, 3.3)
    lay(p, F_, "evaporator", "unit", "foam2", [(.13, .36), (.39, .36), (.4, .84), (.14, .85)], 1.03, 1.05)
    for tag, cx, radii in (("front", .5, (.4, .39, .405, .395, .402)), ("rear", -.5, (.395, .405, .4, .39, .403))):
        p.add(lathe(f"fan-drum-{tag}", "unit", PC, "neutral-tint-pale", [[0.0, 0.0], [0.0, .4], [.12, .385], [.12, 0.0]], [0, 1, 0], p.local("unit", (cx, 1.72, 0.0)), role="texture", tone=.8))
        s.glaze(E_, f"fan-drum-{tag}", "unit", [(cx - .4, 1.72, K), (cx + .4, 1.72, K), (cx + .385, 1.84, K), (cx, 1.85), (cx - .38, 1.84, K)], "neutral-tint-pale", .8, 4)
        s.glaze(P_, f"fan-drum-{tag}", "unit", ring(cx, 0.0, radii), "neutral-tint-pale", .8, 4)
    s.glaze(F_, "fan-drum-front", "unit", [(-.4, 1.72, K), (.4, 1.72, K), (.385, 1.84, K), (.0, 1.85), (-.38, 1.84, K)], "neutral-tint-pale", .8, 4)
    touch(p, P_, "deck-drop", "unit", "core", [(.96, -.46, K), (.97, .1), (.9, -.25), (.5, -.41), (-.3, -.46)], 3.5, 1.72, 1.75)


SHEETS = [
    (50, s50,
     [("The casing side is bare paper inside a swaying pencil contour with a neutral shade over the lower right half and a narrow dark pool at the service end; the coil is a pale grey field with a cool blue wedge under seven pencil guard wires and three fin strokes, the dent an open pencil arc over a sepia drop; from the service end the bay is a dark window with two round-shouldered shells, the copper header and the black evaporator; from above two paper rings hold five dark blades under a pencil spider.",
       "Die Gehäuseseite ist blankes Papier in einer schwankenden Bleistiftkontur mit neutralem Schatten über der unteren rechten Hälfte und einer schmalen dunklen Lache am Wartungsende;"
       " das Register ist ein hellgraues Feld mit einem kühlen blauen Keil unter sieben Bleistiftdrähten und drei Lamellenstrichen, die Delle ein offener Bleistiftbogen über einem Sepiatropfen;"
       " vom Wartungsende ist das Fach ein dunkles Fenster mit zwei rundschultrigen Verdichtern, dem Kupfersammler und dem schwarzen Verdampfer; von oben halten zwei Papierringe fünf dunkle Flügel unter einer Bleistiftspinne."),
      ("Bay floor, isolator plates and caps are painted 15 to 20 mm thick, guard wires and fins are pencil strokes, the cable is 32 mm wide; rails, casing, coil, deck and cowls keep their true sizes.",
       "Fachboden, Isolatorplatten und Kappen sind 15 bis 20 mm dick gemalt, Drähte und Lamellen sind Bleistiftstriche, das Kabel ist 32 mm breit; Holme, Gehäuse, Register, Deck und Hauben behalten ihre Maße."),
      ("The coil is one wash with three fin strokes instead of hundreds of fins; each fan guard is three hoops and four diameters; the isolators are a dark spring between two blue plates; stub and cap are a grey line with a red tip.",
       "Das Register ist eine Lavierung mit drei Lamellenstrichen statt hunderter Lamellen; jedes Schutzgitter sind drei Ringe und vier Durchmesser; die Isolatoren sind eine dunkle Feder zwischen zwei blauen Platten;"
       " Stutzen und Kappe sind ein grauer Strich mit roter Spitze."),
      ("Screws, panel seams, coil headers, the hidden left coil and left isolators in the side view, everything under the deck in the plan.",
       "Schrauben, Blechstöße, Registersammler, das verdeckte linke Register und die linken Isolatoren in der Seitenansicht, alles unter dem Deck im Grundriss.")],
     [("The lower casing is a closed block and an open bay of floor, roof, two walls and two posts round the two turned-looking shells, the header and the evaporator; the two coils lean as a V between funnel-shaped end panels under a deck with two real openings, each with a turned cowl ring, five paddles and a hub on the fan bone and a motor; shades are thin sheets cut from the painted outlines or lenses on the sloping coil, 4 to 12 mm proud.",
       "Das untere Gehäuse ist ein geschlossener Block und ein offenes Fach aus Boden, Decke, zwei Wänden und zwei Pfosten um die zwei Verdichter, den Sammler und den Verdampfer;"
       " die zwei Register lehnen als V zwischen trichterförmigen Stirnblechen unter einem Deck mit zwei echten Öffnungen, jede mit gedrehtem Haubenring, fünf Paddeln und Nabe auf dem Ventilatorknochen und einem Motor;"
       " Schatten sind dünne Blätter aus den gemalten Umrissen oder Linsen auf dem schrägen Register, 4 bis 12 mm vorstehend."),
      ("Guard wires 6 mm, fin strokes 5 mm, fan guard wires 5 to 6 mm, bay walls 20 mm, impeller blades as five swept brush strokes up to 130 mm wide.",
       "Gitterdrähte 6 mm, Lamellenstriche 5 mm, Drähte der Ventilatorgitter 5 bis 6 mm, Fachwände 20 mm, Laufradflügel als fünf geschwungene Pinselstriche bis 130 mm Breite."),
      ("The rails are two plates with real lifting holes and two cross rails; the well under each fan is a pale disc inside the V; the cowl shade is a quarter shell round the ring.",
       "Die Holme sind zwei Platten mit echten Anschlaglöchern und zwei Querholme; der Schacht unter jedem Ventilator ist eine helle Scheibe im V; der Haubenschatten ist eine Viertelschale um den Ring."),
      ("Ground wash, receiver, switchgear and piping behind the closed block, fins beyond three graphite strokes.",
       "Bodenlavierung, Sammler, Schaltgeräte und Rohre hinter dem geschlossenen Block, Lamellen bis auf drei Graphitstriche.")]),
    (100, s100,
     [("Casing side as paper with one neutral shade; the coil a grey field with a blue wedge, the sepia dent, three pencil wires and two fin strokes; the bay a dark window with two shells, the copper line and the black box; two rings with five dark blades, one pencil hoop and two diameters each.",
       "Gehäuseseite als Papier mit einem neutralen Schatten; das Register ein graues Feld mit blauem Keil, der Sepiadelle, drei Bleistiftdrähten und zwei Lamellenstrichen;"
       " das Fach ein dunkles Fenster mit zwei Verdichtern, der Kupferleitung und dem schwarzen Kasten; zwei Ringe mit fünf dunklen Flügeln, je ein Bleistiftring und zwei Durchmesser."),
      ("Panel 30 mm thick (0.3 mm on paper), bay floor, roof and walls 30 mm, lifting holes 60 mm, cable 32 mm.",
       "Klappe 30 mm dick (0,3 mm auf dem Papier), Fachboden, Decke und Wände 30 mm, Anschlaglöcher 60 mm, Kabel 32 mm."),
      ("Each isolator is one dark touch; stub and cap are one red touch; compressor feet, terminal boxes and bracket merge into shells and evaporator.",
       "Jeder Isolator ist ein dunkler Tupfer; Stutzen und Kappe sind ein roter Tupfer; Verdichterfüße, Klemmenkästen und Konsole gehen in Verdichtern und Verdampfer auf."),
      ("Type plate, sepia cores, bearer checks, bay posts, four of seven guard wires.",
       "Typenschild, Sepiakerne, Risse der Kanthölzer, Fachpfosten, vier der sieben Gitterdrähte.")],
     [("Closed block and open bay of floor, roof and two walls with two shells, header and evaporator; V of two coils between funnel end panels; deck with two real openings, cowl rings, paddles on the fan bones; shades 10 mm proud.",
       "Geschlossener Block und offenes Fach aus Boden, Decke und zwei Wänden mit zwei Verdichtern, Sammler und Verdampfer; V aus zwei Registern zwischen Trichterblechen;"
       " Deck mit zwei echten Öffnungen, Haubenringen, Paddeln auf den Ventilatorknochen; Schatten 10 mm vorstehend."),
      ("Graphite wires 10 mm, walls 30 mm, isolators as soft drums of 100 mm.", "Graphitdrähte 10 mm, Wände 30 mm, Isolatoren als weiche Trommeln von 100 mm."),
      ("One hoop and two diameters per fan guard; the front cross rail runs across the whole width.", "Ein Ring und zwei Durchmesser je Ventilatorgitter; der vordere Querholm läuft über die ganze Breite."),
      ("Ground wash, type plate, feet, terminal boxes.", "Bodenlavierung, Typenschild, Füße, Klemmenkästen.")]),
    (200, s200,
     [("One wash per mass: bearers, panel, zinc base, paper casing, paper funnel with the grey coil field, deck, two drums; one neutral touch low on the casing, the sepia dent, two red dots; the bay is a dark window with two dark shells and a sepia box.",
       "Eine Lavierung je Masse: Kanthölzer, Klappe, Zinksockel, Papiergehäuse, Papiertrichter mit dem grauen Registerfeld, Deck, zwei Trommeln; ein neutraler Tupfer unten am Gehäuse, die Sepiadelle, zwei rote Punkte;"
       " das Fach ist ein dunkles Fenster mit zwei dunklen Verdichtern und einem Sepiakasten."),
      ("Panel 60 mm thick (0.3 mm on paper), deck 60 mm, bay walls and roof 60 mm, stubs as dots of 90 mm.",
       "Klappe 60 mm dick (0,3 mm auf dem Papier), Deck 60 mm, Fachwände und Decke 60 mm, Stutzen als Punkte von 90 mm."),
      ("Rails and cross rails are one base band; end panels and the V are one funnel, the coil a line-less field on it; one pencil wire stands for the guard.",
       "Holme und Querholme sind ein Sockelband; Stirnbleche und V sind ein Trichter, das Register ein Feld ohne Linie darauf; ein Bleistiftdraht steht für das Gitter."),
      ("Impellers, motors, guards, cable, header, lifting holes, type plate.", "Laufräder, Motoren, Gitter, Kabel, Sammler, Anschlaglöcher, Typenschild.")],
     [("Base slab, closed block, bay of roof and two walls on the base with two shells and the evaporator, funnel with a coil lens on each slope, deck, two drums turned as cups with a rim, an inside and a floor; touches 20 to 30 mm proud.",
       "Sockelplatte, geschlossener Block, Fach aus Decke und zwei Wänden auf dem Sockel mit zwei Verdichtern und dem Verdampfer, Trichter mit einer Registerlinse auf jeder Schräge, Deck,"
       " zwei als Becher gedrehte Trommeln mit Rand, Innenraum und Boden; Tupfer 20 bis 30 mm vorstehend."),
      ("Walls 60 mm, coil lens up to 30 mm proud, drum wall 60 to 70 mm.", "Wände 60 mm, Registerlinse bis 30 mm vorstehend, Trommelwand 60 bis 70 mm."),
      ("The funnel is solid; the isolators are four soft blocks.", "Der Trichter ist massiv; die Isolatoren sind vier weiche Klötze."),
      ("Ground wash, pencil wire, impellers.", "Bodenlavierung, Bleistiftdraht, Laufräder.")]),
    (500, s500,
     [("One pencil contour for the whole machine: a paper block with its funnel; without a line the blue coil field, one dark drop low on the right, two grey drums, two sienna bearers, a dark foot under each end and the grey panel on the floor; from the service end the open bay is the dark drop with a sepia core.",
       "Eine Bleistiftkontur für die ganze Maschine: ein Papierblock mit seinem Trichter; ohne Linie das blaue Registerfeld, ein dunkler Tropfen unten rechts, zwei graue Trommeln, zwei Kanthölzer in Siena, ein dunkler Fuß unter jedem Ende und die graue Klappe am Boden;"
       " vom Wartungsende ist das offene Fach der dunkle Tropfen mit Sepiakern."),
      ("Panel painted 140 mm thick (0.28 mm on paper) and 840 mm wide, bearers 150 mm, isolators 160 mm wide instead of 100 mm.", "Klappe 140 mm dick gemalt (0,28 mm auf dem Papier) und 840 mm breit, Kanthölzer 150 mm, Isolatoren 160 statt 100 mm breit."),
      ("Rails, casing, coils, end panels and deck are one mass; compressors and evaporator are two dark fields; each isolator is one dark touch.", "Holme, Gehäuse, Register, Stirnbleche und Deck sind eine Masse; Verdichter und Verdampfer sind zwei dunkle Felder; jeder Isolator ist ein dunkler Tupfer."),
      ("Stubs (under 0.3 mm on paper), impellers, dent, all pencil details.", "Stutzen (unter 0,3 mm auf dem Papier), Laufräder, Delle, alle Bleistiftdetails.")],
     [("One soft body for block and funnel, a blue lens on each slope, a dark sheet low on the side and on the deck edge, the bay as a dark sheet with a sepia sheet on the service end, two grey drums, two bearers, four soft isolator feet that travel with the unit, the panel on its own bone.",
       "Ein weicher Körper für Block und Trichter, eine blaue Linse auf jeder Schräge, ein dunkles Blatt unten an der Seite und am Deckrand, das Fach als dunkles Blatt mit Sepiablatt am Wartungsende, zwei graue Trommeln,"
       " zwei Kanthölzer, vier weiche Isolatorfüße, die mit dem Gerät wandern, die Klappe auf ihrem eigenen Knochen."),
      ("Touches 30 to 70 mm proud, panel 140 mm, isolators as soft drums of 160 mm.", "Tupfer 30 bis 70 mm vorstehend, Klappe 140 mm, Isolatoren als weiche Trommeln von 160 mm."),
      ("The bay is not hollow at this scale.", "Das Fach ist in diesem Maßstab nicht hohl."),
      ("Ground wash, stubs.", "Bodenlavierung, Stutzen.")]),
]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
