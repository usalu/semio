"""🌬️ Used flat-bed dry cooler on two bearers in aquarell at 1:50, 1:100, 1:200 and 1:500: a long paper casing inside a swaying pencil contour on four thin pale blue legs, the finned coil as a cool dark strip along its foot, two paper rings round dark sickle blades lying on the deck, and at one end only the copper pipework with its two red-brown flanges; four green slings lie along the deck edges. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, text, ring, stroke, lathe, cut
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/used-dry-cooler", "yard"
CS, GS, AF, CO, PS, ZP, CW, MH, AI, PO, PV, SL, TC, SW = "coated-sheet", "galvanised-steel", "aluminium-fins", "copper-oxidised", "primed-steel", "zinc-plated-steel", "coated-wire", "motor-housing", "aluminium-impeller", "polycarbonate", "pvc-cable", "polyester-sling", "tag-card", "spruce-weathered"
INK = {"sheet": (CS, "paper", .95), "shade": (CS, "neutral-tint-pale", .8), "core": (CS, "neutral-tint", .55), "cool": (CS, "shadow-blue", .7), "plate": (CS, "shadow-blue", .8), "rust": (GS, "burnt-sienna", .62),
       "zinc": (GS, "ultramarine-pale", .85), "zinc2": (GS, "neutral-tint", .6),
       "fins": (AF, "neutral-tint-pale", .85), "fins2": (AF, "shadow-blue", .8), "fins3": (AF, "neutral-tint", .55), "dent": (AF, "sepia", .5),
       "copper": (CO, "burnt-sienna-pale", .88), "copper2": (CO, "burnt-sienna", .66), "primer": (PS, "burnt-sienna", .72), "primer2": (PS, "sepia", .5), "bolt": (ZP, "ultramarine-pale", .9),
       "blade": (AI, "neutral-tint", .6), "hub": (MH, "sepia", .5), "motor": (MH, "neutral-tint", .6),
       "box": (PO, "neutral-tint-pale", .85), "box2": (PO, "shadow-blue", .75), "cable": (PV, "sepia", .5), "sling": (SL, "sap-green", .68), "tag": (TC, "yellow-ochre-pale", .9),
       "wood": (SW, "neutral-tint-pale", .88), "wood2": (SW, "burnt-sienna-pale", .8), "wood3": (SW, "neutral-tint", .6)}
NOTES = text("Used flat-bed dry cooler stored on two squared timbers, painted wet: the chalked casing stays bare paper inside a swaying pencil contour with a neutral shade low on the right, the finned coil is a cool blue-grey strip along its foot with sepia hail dents, the four galvanised legs are thin pale ultramarine strokes with a rust bloom at the feet and leave the space under the casing open, two paper rings on the deck hold five dark sickle blades each under a pencil grille, and the copper headers with their two red-brown blanked flanges sit at one end only; four green round slings lie along the deck edges.",
             "Gebrauchter Tisch-Rückkühler auf zwei Kanthölzern, nass gemalt: das gekreidete Gehäuse bleibt blankes Papier in einer schwankenden Bleistiftkontur mit einem neutralen Schatten unten rechts,"
             " das Lamellenregister ist ein kühler blaugrauer Streifen an seinem Fuß mit Hageldellen in Sepia, die vier verzinkten Füße sind dünne helle Ultramarinstriche mit einer Rostblüte unten und lassen den Raum unter dem Gehäuse offen,"
             " zwei Papierringe auf dem Deck halten je fünf dunkle Sichelschaufeln unter einem Bleistiftgitter, und die Kupfersammler mit ihren zwei rotbraunen Blindflanschen sitzen nur an einem Ende; vier grüne Rundschlingen liegen an den Deckkanten.")
SEEN = {"E": E_, "F": F_, "P": P_}


def keep(p, id, seen, wash=False):
    """🙈 Leaves a body only in the views that show it; `wash` makes it a second wash without a line."""
    for key, view in SEEN.items():
        if key not in seen: p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] != id]
    if wash: pool(p, {id})


def mass(p, id, bone, ink, z, seen, *rings, wash=False):
    """☁️ A soft body of stacked hand-placed rings, drawn in the views named in `seen` (none: only the model has it)."""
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


def paint(p, view, id, bone, ink, outline, z, holes=(), curve=False):
    """🎨 A first wash with its pencil that only the drawing has."""
    p.s.wash(view, id, bone, outline, INK[ink][1], INK[ink][2], z, curve=curve, holes=holes)


def touch(p, view, id, bone, ink, outline, z, lo, hi):
    """💧 A second wash on a flat face, the same outline in the drawing and as a proud body in the model."""
    p.s.glaze(view, id, bone, outline, INK[ink][1], INK[ink][2], z)
    lay(p, view, id, bone, ink, outline, lo, hi)


def glaze(p, view, id, bone, ink, outline, z):
    """🌊 A second wash that only the drawing has."""
    p.s.glaze(view, id, bone, outline, INK[ink][1], INK[ink][2], z)


def flat(p, view, id, bone, ink, outline, z, lo, hi, holes=(), curve=False):
    """📄 A first wash with its pencil on a flat face and the plate of the same outline in the model."""
    paint(p, view, id, bone, ink, outline, z, holes, curve)
    lay(p, view, id, bone, ink, outline, lo, hi, role="body", holes=holes)


def sickle(cx, cy, r0, r1, a0, a1, n=7):
    """🌙 The outline of a shell round (cx, cy) from a0 to a1 degrees, 0 pointing right and 90 down."""
    arc = lambda r, a: (cx + r * math.cos(math.radians(a)), cy - r * math.sin(math.radians(a)))
    outer = [arc(r1, a0 + (a1 - a0) * i / (n - 1)) for i in range(n)]
    inner = [arc(r0, a1 - (a1 - a0) * i / (n - 1)) for i in range(n)]
    return [(*outer[0], K), *outer[1:-1], (*outer[-1], K), (*inner[0], K), *inner[1:-1], (*inner[-1], K)]


def lune(cx, r, swell, a0, a1, n=9):
    """🌒 A crescent on the circle of radius r round (cx, 0) that swells by `swell` (inward when negative) and tapers to nothing at both ends."""
    at = lambda q, a: (cx + q * math.cos(math.radians(a)), -q * math.sin(math.radians(a)))
    angles = [a0 + (a1 - a0) * i / (n - 1) for i in range(n)]
    return [(*at(r, a0), K), *(at(r, a) for a in angles[1:-1]), (*at(r, a1), K), *(at(r + swell * math.sin(math.pi * (i / (n - 1)) ** .8), angles[i]) for i in range(n - 2, 0, -1))]


def blade(p, id, bone, thick, *spine):
    """🌀 One swept sheet blade through (radius, angle, half width) round the shaft, flat in the plane of the wheel."""
    p.tube(id, bone, [(.05, -r * math.cos(math.radians(a)), r * math.sin(math.radians(a)), thick, w) for r, a, w in spine], INK["blade"][1], AI, INK["blade"][2], (0, 0, 5), tips=False)
    keep(p, id, "P", True)


def wire(p, id, a, b, r, bone="unit", material=CW):
    """✏️ A graphite wire of the model from the world point a to b."""
    p.add(stroke(id, bone, material, "graphite", p.local(bone, a), p.local(bone, b), r, r, role="detail", tone=.35))


def hoop(p, id, cx, y, radius, r):
    """⭕ One turned wire hoop of a guard grille in the model."""
    p.add(lathe(id, "unit", CW, "graphite", [[-r, radius - r], [r, radius - r], [r, radius + r], [-r, radius + r], [-r, radius - r]], [0, 1, 0], p.local("unit", (cx, y, 0)), role="detail", tone=.35))


def strap(p, tag, z, radius, *points):
    """🪢 One round sling: a swaying brush line in the drawing and one straight stroke of the given radius in the model, so its green is not lost between two contours; the points are set so high that the underside of the stroke runs 10 mm under the bone, on deck and yard."""
    line(p, f"sling-{tag}", f"sling-{tag}", "sling", z, "EFP", *points)
    ghost(p, f"sling-{tag}")
    a, b = (p.local(f"sling-{tag}", q[:3]) for q in (points[0], points[-1]))
    p.add(stroke(f"sling-{tag}", f"sling-{tag}", SL, INK["sling"][1], a, b, radius, radius, role="texture", tone=INK["sling"][2]))


def ghost(p, id):
    """👻 Leaves a body to the drawing alone."""
    p.solids[:] = [solid for solid in p.solids if solid["id"] != id]


def link(p, z, seen, radius, thick):
    """🔗 The master link: one closed brush line in the frame of its bone, lifted across it until a wire thicker than 20 mm rests on the yard."""
    p.tube("sling-link-ring", "sling-link", [(.05 + radius * u, radius * v, max(thick - .01, 0.0), thick, thick) for u, v in ((1, 0), (.72, .7), (0, 1), (-.7, .72), (-1, 0), (-.71, -.7), (0, -1), (.7, -.72), (1, 0))], INK["zinc2"][1], GS, .6, z, tips=False)
    keep(p, "sling-link-ring", seen, True)


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.06, 0.0), (.5, .008), (1.4, 0.0), (2.5, .007), (2.72, -.02), (1.6, -.031), (.3, -.026)])
    s.ground(F_, "ground", ROOT, [(-.6, 0.0), (-.2, .008), (.3, 0.0), (.62, .006), (.7, -.022), (.1, -.031), (-.57, -.026)])
    s.ground(P_, "ground", ROOT, [(.3, -.585), (1.3, -.6), (2.5, -.575), (2.655, -.44), (2.66, .1), (2.72, -.2), (2.7, -.62), (2.2, -.672), (.9, -.66)])
    mass(p, "bearer-rear", "bearer-rear", "wood", 1, "EP", *block(.09, .19, 0.0, .1, -.55, .55, 10, .002, .002))
    mass(p, "bearer-front", "bearer-front", "wood", 1, "EFP", *block(2.31, 2.41, 0.0, .1, -.55, .55, 10, -.002, -.002))
    touch(p, E_, "bearer-rear-shade", "bearer-rear", "wood3", [(.185, .006, K), (.186, .06), (.183, .092, K), (.16, .05), (.13, .022), (.1, .006, K)], 1.2, -.55, -.555)
    touch(p, E_, "bearer-front-shade", "bearer-front", "wood3", [(2.405, .006, K), (2.406, .05), (2.403, .093, K), (2.385, .045), (2.35, .018), (2.32, .006, K)], 1.2, -.55, -.555)
    touch(p, F_, "bearer-front-warm", "bearer-front", "wood2", [(-.5, .02), (-.2, .028), (.12, .02), (.2, .05), (-.05, .068), (-.35, .06)], 1.1, 2.41, 2.413)
    touch(p, F_, "bearer-front-side", "bearer-front", "wood3", [(.54, .008, K), (.543, .05), (.538, .09, K), (.46, .05), (.2, .024), (-.12, .008, K)], 1.2, 2.41, 2.415)
    s.pencil(F_, "bearer-front-check", "bearer-front", [(-.42, .076), (-.1, .066), (.24, .08), (.44, .073)], 1.3)

    for tag, x, z, seen in (("rear-r", .14, -.5, "E"), ("front-r", 2.36, -.5, "EF"), ("rear-l", .14, .5, ""), ("front-l", 2.36, .5, "F")):
        mass(p, f"foot-{tag}", "unit", "zinc", 2, seen, *block(x - .06, x + .06, .1, .115, z - .05, z + .05, 10), wash=True)
    for tag, x, z, seen, sx in (("rear-r", .14, -.52, "E", .003), ("front-r", 2.36, -.52, "EF", -.003), ("rear-l", .14, .52, "", .002), ("front-l", 2.36, .52, "F", -.002)):
        mass(p, f"leg-{tag}", "unit", "zinc", 2.2, seen, *block(x - .04, x + .04, .112, .6, z - .03, z + .03, 8, sx, sx))
    mass(p, "cross-strut-rear", "unit", "zinc", 0, "", *block(.12, .16, .3, .34, -.49, .49, 12))
    mass(p, "cross-strut-front", "unit", "zinc", 2.1, "F", *block(2.34, 2.38, .3, .34, -.49, .49, 12, 0.0, .002))
    touch(p, E_, "leg-rear-shade", "unit", "zinc2", [(.176, .12, K), (.18, .35), (.178, .592, K), (.142, .59, K), (.158, .45), (.164, .28), (.155, .12, K)], 2.3, -.55, -.555)
    touch(p, E_, "leg-front-shade", "unit", "zinc2", [(2.395, .12, K), (2.392, .35), (2.396, .592, K), (2.358, .59, K), (2.372, .47), (2.38, .26), (2.373, .12, K)], 2.3, -.55, -.555)
    touch(p, F_, "leg-front-l-shade", "unit", "zinc2", [(.546, .12, K), (.543, .35), (.546, .592, K), (.517, .59, K), (.529, .4), (.53, .2), (.524, .12, K)], 2.3, 2.4, 2.405)
    touch(p, F_, "leg-front-r-shade", "unit", "zinc2", [(-.493, .12, K), (-.496, .35), (-.493, .592, K), (-.521, .59, K), (-.508, .45), (-.51, .2), (-.515, .12, K)], 2.3, 2.4, 2.405)
    touch(p, F_, "cross-strut-shade", "unit", "zinc2", [(-.4, .303), (.1, .304), (.486, .303, K), (.487, .337, K), (.3, .32), (0.0, .313)], 2.15, 2.38, 2.384)
    for id, view, points, lo, hi in (("rust-rear", E_, [(.104, .118, K), (.166, .117, K), (.158, .16), (.141, .15), (.133, .2), (.119, .165), (.106, .172)], -.555, -.558),
                                     ("rust-front", E_, [(2.326, .118, K), (2.388, .117, K), (2.386, .19), (2.37, .158), (2.352, .172), (2.336, .15)], -.555, -.558),
                                     ("rust-front-r", F_, [(-.547, .118, K), (-.496, .118, K), (-.502, .165), (-.517, .15), (-.53, .2), (-.545, .16)], 2.405, 2.408)):
        touch(p, view, id, "unit", "rust", points, 2.4, lo, hi)

    coil = [(.062, .6, K), (.7, .597), (1.6, .602), (2.438, .6, K), (2.441, .71), (2.438, .82, K), (1.2, .823), (.062, .82, K), (.059, .7)]
    flat(p, E_, "coil", "unit", "fins", coil, 4, -.545, .545)
    coolside = [(2.43, .607, K), (2.434, .71), (2.43, .813, K), (2.2, .795), (1.75, .742), (1.2, .7), (.62, .66), (.12, .609, K), (1.2, .604)]
    touch(p, E_, "coil-shade", "unit", "fins2", coolside, 4.1, -.545, -.55)
    lay(p, E_, "coil-shade-l", "unit", "fins2", [(.075, .607), (.07, .81), (.3, .8), (.8, .74), (1.5, .69), (2.38, .608), (1.2, .604)], .545, .55)
    touch(p, E_, "coil-core", "unit", "fins3", [(2.426, .609, K), (2.429, .69), (2.424, .77, K), (2.3, .69), (2.0, .65), (1.6, .628), (1.2, .61, K)], 4.2, -.55, -.553)
    for k, x in enumerate((.21, .38, .57, .73, .95, 1.13, 1.36, 1.55, 1.7, 1.93, 2.12, 2.31)):
        s.pencil(E_, f"fin-{k}", "unit", [(x, .612), (x + .004, .7), (x - .002, .81)], 4.4)
        wire(p, f"fin-{k}", (x, .612, -.551), (x, .81, -.551), .0025, material=AF)
    for k, points in enumerate(([(.43, .65), (.49, .672), (.545, .655), (.52, .636), (.46, .632)], [(.98, .728), (1.04, .752), (1.09, .735), (1.06, .713), (1.0, .708)], [(1.77, .645), (1.83, .672), (1.9, .652), (1.86, .63), (1.8, .625)])):
        touch(p, E_, f"hail-{k}", "unit", "dent", points, 4.5, -.55, -.555)
    flat(p, E_, "bend-cover", "unit", "sheet", [(0.0, .601, K), (.03, .599), (.061, .6, K), (.06, .82, K), (.03, .822), (.001, .819, K), (-.001, .71)], 3, -.5, .5)
    paint(p, P_, "bend-cover", "unit", "sheet", [(0.0, -.5, K), (.061, -.5, K), (.061, .5, K), (.001, .499, K), (-.002, 0.0)], 3)
    touch(p, E_, "bend-cover-shade", "unit", "shade", [(.032, .606, K), (.057, .606, K), (.056, .814, K), (.046, .7)], 3.1, -.5, -.504)

    panel = [(.06, .82, K), (1.2, .817), (2.44, .82, K), (2.443, .96), (2.44, 1.1, K), (1.7, 1.103), (.7, 1.098), (.06, 1.1, K), (.057, .95)]
    paint(p, E_, "side-panel", "unit", "sheet", panel, 5)
    body = [(.06, .82), (1.2, .817), (2.44, .82), (2.44, 1.085), (.06, 1.085)]
    lay(p, E_, "side-panel", "unit", "sheet", body, -.55, -.53, role="body")
    lay(p, E_, "side-panel-l", "unit", "sheet", body, .53, .55, role="body")
    lay(p, F_, "end-plate-rear", "unit", "sheet", [(-.53, .6), (.53, .6), (.53, 1.085), (-.53, 1.085)], .06, .08, role="body")
    lay(p, F_, "partition", "unit", "shade", [(-.53, .82), (.53, .82), (.53, 1.085), (-.53, 1.085)], 1.24, 1.26, role="body")
    touch(p, E_, "panel-shade", "unit", "shade", [(2.43, .828, K), (2.434, .97), (2.43, 1.075, K), (2.36, 1.0), (2.18, .935), (1.86, .9), (1.45, .866), (.85, .848), (.32, .828, K), (1.4, .825)], 5.1, -.55, -.554)
    lay(p, E_, "panel-shade-l", "unit", "shade", [(.07, .828), (.066, 1.06), (.2, .97), (.55, .9), (1.3, .86), (2.1, .828), (1.1, .825)], .55, .554)
    touch(p, E_, "panel-core", "unit", "core", [(2.426, .83, K), (2.43, .9), (2.426, .985, K), (2.38, .9), (2.24, .86), (1.98, .832, K)], 5.2, -.554, -.558)
    touch(p, E_, "deck-cast", "unit", "cool", [(.1, 1.092, K), (1.2, 1.094), (2.42, 1.092, K), (2.3, 1.07), (1.3, 1.076), (.4, 1.072)], 5.3, -.55, -.553)
    s.pencil(E_, "panel-joint", "unit", [(1.25, .825), (1.253, .95), (1.249, 1.095)], 5.5)
    wire(p, "panel-joint", (1.25, .825, -.555), (1.25, 1.095, -.555), .003, material=CS)
    touch(p, E_, "type-plate", "unit", "plate", [(2.08, .91, K), (2.238, .912, K), (2.24, 1.002, K), (2.081, 1.0, K)], 5.6, -.554, -.56)
    s.pencil(E_, "label-ghost", "unit", [(.31, .9, K), (.62, .903), (.622, 1.03), (.3, 1.028), (.305, .915)], 5.5)
    s.pencil(E_, "chalk-number", "unit", [(1.42, .9), (1.45, 1.01), (1.49, .905), (1.535, 1.015), (1.57, .9), (1.6, .96), (1.68, .962)], 5.5)
    for k, points in enumerate(([(.47, 1.09, K), (.515, 1.09, K), (.507, 1.0), (.495, .94), (.484, 1.0)], [(.85, 1.09, K), (.885, 1.09, K), (.876, 1.02), (.866, .985)], [(1.68, 1.09, K), (1.73, 1.09, K), (1.722, 1.01), (1.708, .925), (1.694, 1.0)])):
        touch(p, E_, f"dust-run-{k}", "unit", "shade", points, 5.4, -.55, -.553)

    paint(p, F_, "end-plate", "unit", "sheet", [(-.55, .6, K), (0.0, .597), (.55, .6, K), (.553, .85), (.55, 1.1, K), (.1, 1.103), (-.55, 1.1, K), (-.552, .84)], 3)
    lay(p, F_, "end-plate", "unit", "sheet", [(-.53, .6), (0.0, .597), (.53, .6), (.53, 1.085), (-.53, 1.085)], 2.42, 2.44, role="body")
    touch(p, F_, "end-plate-shade", "unit", "shade", [(.54, .607, K), (.543, .85), (.54, 1.08, K), (.5, .98), (.36, .86), (.12, .8), (-.15, .7), (-.46, .608, K), (.1, .604)], 3.1, 2.44, 2.444)
    touch(p, F_, "end-plate-cast", "unit", "cool", [(-.5, 1.092, K), (0.0, 1.094), (.53, 1.092, K), (.4, 1.07), (0.0, 1.076), (-.4, 1.072)], 3.2, 2.44, 2.443)
    s.pencil(F_, "plate-fold", "unit", [(-.545, .822), (-.1, .818), (.3, .823), (.545, .82)], 3.3)
    for name, y, w, seen in (("outlet", .655, -.3, "EF"), ("inlet", .765, .3, "EFP")):
        p.add(stroke(f"tubes-{name}", "unit", CO, "burnt-sienna", p.local("unit", (2.436, y, -.4)), p.local("unit", (2.462, y, -.4)), .009, .009, role="texture", tone=.6, repeat={"count": 9, "translation": [0, 0, .1]}))
        line(p, f"header-{name}", "unit", "copper", (4.5, 5, 4), seen, (2.48, y, -.45, .026), (2.479, y + .002, -.15, .028), (2.481, y - .002, .2, .027), (2.48, y, .45, .026), wash=False)
        line(p, f"header-{name}-shade", "unit", "copper2", (4.6, 5.1, 4.1), seen.replace("E", ""), (2.489, y - .012, -.38, .012), (2.491, y - .013, -.05, .017), (2.49, y - .012, .43, .018))
        line(p, f"stub-{name}", "unit", "copper2", (4.7, 5.2, 4.2), "EP", (2.49, y, w, .03), (2.525, y + .001, w, .029), (2.56, y, w, .03))
        p.add(lathe(f"flange-{name}", "unit", PS, "burnt-sienna", [[0.0, 0.0], [0.0, .082], [.005, .0825], [.031, .0825], [.036, .08], [.036, 0.0]], [1, 0, 0], p.local("unit", (2.556, y, w)), tone=.72))
        paint(p, E_, f"flange-{name}", "unit", "primer", [(2.556, y - .082, K), (2.592, y - .0825, K), (2.594, y), (2.592, y + .0825, K), (2.556, y + .082, K), (2.554, y)], 4.8)
        paint(p, P_, f"flange-{name}", "unit", "primer", [(2.556, w - .082, K), (2.592, w - .0825, K), (2.594, w), (2.592, w + .0825, K), (2.556, w + .082, K), (2.554, w)], 4.8)
        paint(p, F_, f"flange-{name}", "unit", "primer", ring(w, y, [.082, .083, .081, .0825, .084, .082, .081, .083]), 7, curve=True)
        touch(p, F_, f"flange-{name}-core", "unit", "primer2", sickle(w, y, .052, .076, -25, 100), 7.1, 2.592, 2.596)
        for k, (dz, dy) in enumerate(((.045, .044), (-.044, .045), (-.045, -.044), (.044, -.045))):
            drop(p, f"flange-{name}-bolt-{k + 1}", "unit", "bolt", (0, 7.2, 0), "F", (2.594, y + dy, w + dz), (.007, .0125, .0125))
    touch(p, F_, "flange-rust-run", "unit", "rust", [(-.325, .585), (-.29, .583), (-.297, .55), (-.31, .515), (-.318, .555)], 6.9, 2.44, 2.446)
    mass(p, "terminal-box", "unit", "box", (6, 6, 6), "EFP", *block(2.44, 2.54, .88, 1.08, -.1, .1, 10, .001, .001))
    touch(p, F_, "terminal-box-shade", "unit", "box2", [(.094, .887, K), (.096, .98), (.092, 1.06, K), (.06, .97), (0.0, .92), (-.07, .887, K)], 6.1, 2.54, 2.544)
    touch(p, E_, "terminal-box-side", "unit", "box2", [(2.534, .888, K), (2.535, 1.07, K), (2.51, .98), (2.47, .888, K)], 6.1, -.1, -.104)
    drop(p, "terminal-box-knob", "unit", "hub", (0, 6.3, 0), "F", (2.543, .985, 0.0), (.007, .021, .021))
    line(p, "cable-tail", "unit", "cable", 5.8, "EF", (2.49, .886, .05, .008), (2.494, .85, .054, .009), (2.5, .815, .064, .008))
    flat(p, F_, "exchange-tag", "unit", "tag", [(.39, .636, K), (.455, .633, K), (.457, .7, K), (.393, .702, K)], 7.5, 2.51, 2.514)
    s.pencil(F_, "tag-string", "unit", [(.425, .7), (.43, .73), (.424, .765)], 7.6)

    deck = [(.06, -.55, K), (.8, -.553), (1.7, -.548), (2.44, -.55, K), (2.443, 0.0), (2.44, .55, K), (1.2, .553), (.06, .55, K), (.057, 0.0)]
    for k in (1, 2, 3):
        s.glaze(P_, f"deck-under-{k}", "unit", deck, "paper", .95, 3 + k / 10)
    openings = [ring(.655, 0.0, [.343, .342, .344, .343, .342, .343, .344, .342, .343, .344, .342, .343, .342, .344, .343, .342]), ring(1.845, 0.0, [.342, .344, .343, .342, .344, .342, .343, .343, .342, .343, .344, .342, .343, .342, .344, .343])]
    flat(p, P_, "deck", "unit", "sheet", deck, 7, 1.085, 1.1, holes=openings, curve=True)
    touch(p, P_, "deck-shade", "unit", "shade", [(2.43, -.54, K), (2.433, 0.0), (2.43, .47), (2.4, .2), (2.37, -.24), (2.26, -.42), (1.9, -.465), (1.3, -.452), (.7, -.488), (.1, -.542, K), (1.3, -.544)], 7.1, 1.1, 1.104)
    s.pencil(P_, "deck-seam", "unit", [(1.25, -.545), (1.253, -.1), (1.248, .3), (1.25, .545)], 7.2)
    wire(p, "deck-seam", (1.25, 1.101, -.54), (1.25, 1.101, .54), .003, material=CS)
    for k, bone, cx, radii in ((1, "fan-1", .655, (.34, .338, .341, .339, .34, .342, .339, .34)), (2, "fan-2", 1.845, (.339, .341, .34, .338, .342, .34, .339, .341))):
        p.add(lathe(f"collar-{k}", "unit", CS, "paper", [[0.0, .322], [0.0, .34], [.07, .3405], [.14, .34], [.145, .337], [.145, .324], [0.0, .322]], [0, 1, 0], p.local("unit", (cx, 1.04, 0.0)), tone=.95))
        rim = [(cx - .34, 1.1, K), (cx, 1.103), (cx + .34, 1.1, K), (cx + .338, 1.185, K), (cx, 1.187), (cx - .339, 1.185, K)]
        paint(p, E_, f"collar-{k}", "unit", "sheet", rim, 3)
        paint(p, P_, f"collar-{k}", "unit", "sheet", ring(cx, 0.0, radii), 8, holes=[ring(cx, 0.0, [.322, .32, .323, .321, .322, .321, .323, .322])], curve=True)
        glaze(p, E_, f"collar-{k}-shade", "unit", "shade", [(cx + .16, 1.106, K), (cx + .336, 1.105, K), (cx + .334, 1.18, K), (cx + .22, 1.18, K), (cx + .2, 1.14)], 3.1)
        lay(p, P_, f"collar-{k}-shade", "unit", "shade", sickle(cx, 0.0, .335, .345, -20, 80, 11), 1.104, 1.182)
        touch(p, P_, f"deck-dust-{k}", "unit", "shade", lune(cx, .345, .055, -15, 115), 7.3, 1.1, 1.105)
        mass(p, f"well-{k}", "unit", "fins", (0, 0, 4), "P", (cx, .822, 0.0, .322, .322), (cx, .828, 0.0, .322, .322), wash=True)
        touch(p, P_, f"well-{k}-shade", "unit", "fins2", lune(cx, .315, -.17, 130, 305, 11), 4.1, .828, .834)
        for j, (a, sweep, width) in enumerate(((6, 30, .062), (79, 33, .065), (150, 29, .06), (222, 32, .064), (293, 31, .061))):
            blade(p, f"fan-{k}-blade-{j + 1}", bone, .007, (.085, a - 12, .034), (.13, a - 7, .046), (.18, a, .058), (.225, a + sweep * .3, width), (.262, a + sweep * .55, width - .006), (.29, a + sweep * .78, .042), (.306, a + sweep * .95, .024), (.313, a + sweep * 1.05, .01))
        mass(p, f"fan-{k}-hub", bone, "hub", (0, 0, 5.5), "P", (cx, 1.05, 0.0, .088, .088), (cx + .001, 1.1, 0.0, .091, .09), (cx, 1.15, 0.0, .088, .088), wash=True)
        mass(p, f"motor-{k}", "unit", "motor", (2.9, 0, 8.5), "EP", (cx, 1.15, 0.0, .07, .07), (cx, 1.175, 0.0, .08, .079), (cx, 1.193, 0.0, .079, .08), (cx, 1.2, 0.0, .066, .067), wash=True)
        touch(p, P_, f"motor-{k}-core", "unit", "hub", sickle(cx, 0.0, .042, .07, -20, 105), 8.6, 1.197, 1.2)
        for j, radius in enumerate((.14, .205, .27)):
            hoop(p, f"guard-{k}-hoop-{j + 1}", cx, 1.189, radius, .003)
            s.pencil(P_, f"guard-{k}-hoop-{j + 1}", "unit", ring(cx, 0.0, [radius, radius - .003, radius + .002, radius - .001, radius + .003, radius - .002, radius + .001, radius - .003]), 9, closed=True)
        for j, a in enumerate((44, 135, 226, 314)):
            c, d = math.cos(math.radians(a)), math.sin(math.radians(a))
            wire(p, f"guard-{k}-strut-{j + 1}", (cx + .075 * c, 1.188, .075 * d), (cx + .333 * c, 1.188, .333 * d), .005)
            s.pencil(P_, f"guard-{k}-strut-{j + 1}", "unit", [(cx + .075 * c, .075 * d), (cx + .2 * c + .003, .2 * d - .002), (cx + .333 * c, .333 * d)], 9.1)
    paint(p, F_, "collar-2", "unit", "sheet", [(-.34, 1.1, K), (0.0, 1.103), (.34, 1.1, K), (.338, 1.185, K), (0.0, 1.187), (-.339, 1.185, K)], 2.5)
    glaze(p, F_, "collar-2-shade", "unit", "shade", [(.16, 1.106, K), (.336, 1.105, K), (.334, 1.18, K), (.22, 1.18, K), (.2, 1.14)], 2.6)
    glaze(p, F_, "motor-2", "unit", "motor", [(-.078, 1.184, K), (.079, 1.184, K), (.072, 1.2, K), (-.07, 1.2, K)], 2.4)

    for tag, x, z, order in (("rear-r", .3, -.515, 6), ("front-r", 2.2, -.515, 6), ("rear-l", .3, .515, 2), ("front-l", 2.2, .515, 2)):
        lug = [(x - .035, 1.1, K), (x + .035, 1.1, K), (x + .034, 1.15), (x + .018, 1.171), (x - .018, 1.17), (x - .035, 1.149)]
        eye = ring(x, 1.14, [.014, .013, .014, .013, .014, .013])
        lay(p, E_, f"lug-{tag}", "unit", "zinc", lug, z - .008, z + .008, role="body", holes=[eye])
        if order == 6: paint(p, E_, f"lug-{tag}", "unit", "zinc", lug, order, holes=[eye], curve=True)
        if tag.startswith("front"): glaze(p, F_, f"lug-{tag}", "unit", "zinc2", [(z - .008, 1.1, K), (z + .008, 1.1, K), (z + .008, 1.17, K), (z - .008, 1.169, K)], 6)
        glaze(p, P_, f"lug-{tag}", "unit", "zinc2", [(x - .035, z - .008, K), (x + .035, z - .008, K), (x + .035, z + .008, K), (x - .035, z + .008, K)], 7.6)
    for tag, x, away, tip, z, order in (("rear-r", .3, 1, 2.0375, (-.515, -.385), 7), ("front-r", 2.2, -1, .559, (-.515, -.533), 6.8), ("rear-l", .3, 1, 2.0375, (.515, .385), 1.6), ("front-l", 2.2, -1, .559, (.515, .533), 1.5)):
        w = lambda t: z[0] + (z[1] - z[0]) * t
        at = lambda t: x + (tip - x) * t
        strap(p, tag, (order, .6 if tag.startswith("front") else .5, 9.5), .0145, (at(.035), 1.1435, w(.035), .0135), (at(.3), 1.138, w(.3) + .002, .0155), (at(.66), 1.126, w(.66) - .002, .014), (at(.88), 1.1175, w(.88), .0155), (at(1), 1.1145, w(1), .0135))
        line(p, f"shackle-{tag}", f"sling-{tag}", "zinc2", (order + .1, .65 if tag.startswith("front") else .55, 9.6), "EFP", (x - away * .012, 1.142, z[0], .012), (x + away * .025, 1.151, z[0], .021), (x + away * .062, 1.144, w(.035), .014))
    link(p, (1.7, .7, 9.7), "EFP", .05, .0095)


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.08, 0.0), (.8, .013), (1.9, 0.0), (2.68, .01), (2.76, -.035), (1.3, -.052), (.1, -.044)])
    s.ground(F_, "ground", ROOT, [(-.62, 0.0), (.0, .013), (.6, 0.0), (.72, -.035), (.1, -.052), (-.58, -.044)])
    s.ground(P_, "ground", ROOT, [(.4, -.6), (1.5, -.62), (2.5, -.59), (2.67, -.42), (2.68, .05), (2.75, -.25), (2.72, -.66), (1.9, -.71), (.8, -.69)])
    mass(p, "bearer-rear", "bearer-rear", "wood", 1, "EP", *block(.09, .19, 0.0, .1, -.55, .55, 8, .003, .003))
    mass(p, "bearer-front", "bearer-front", "wood", 1, "EFP", *block(2.31, 2.41, 0.0, .1, -.55, .55, 8, -.003, -.003))
    touch(p, F_, "bearer-front-side", "bearer-front", "wood3", [(.535, .012, K), (.538, .085, K), (.4, .045), (.1, .016), (-.2, .012)], 1.2, 2.41, 2.42)
    touch(p, E_, "bearer-front-shade", "bearer-front", "wood3", [(2.4, .012, K), (2.4, .088, K), (2.375, .04), (2.325, .012, K)], 1.2, -.55, -.558)
    touch(p, E_, "bearer-rear-shade", "bearer-rear", "wood3", [(.18, .012, K), (.18, .088, K), (.15, .045), (.11, .012, K)], 1.2, -.55, -.558)

    for tag, x, z, seen, sx in (("rear-r", .14, -.52, "E", .004), ("front-r", 2.36, -.52, "EF", -.004), ("rear-l", .14, .52, "", .003), ("front-l", 2.36, .52, "F", -.003)):
        mass(p, f"leg-{tag}", "unit", "zinc", 2.2, seen, *block(x - .04, x + .04, .1, .6, z - .03, z + .03, 6, sx, sx))
    mass(p, "cross-strut-rear", "unit", "zinc", 0, "", *block(.12, .16, .3, .34, -.49, .49, 10))
    mass(p, "cross-strut-front", "unit", "zinc", 2.1, "F", *block(2.34, 2.38, .298, .342, -.49, .49, 10, 0.0, .003), wash=True)
    touch(p, E_, "leg-rear-shade", "unit", "zinc2", [(.174, .11, K), (.176, .59, K), (.145, .588, K), (.16, .35), (.148, .11, K)], 2.3, -.55, -.558)
    touch(p, E_, "leg-front-shade", "unit", "zinc2", [(2.39, .11, K), (2.392, .59, K), (2.36, .588, K), (2.37, .3), (2.362, .11, K)], 2.3, -.55, -.558)
    touch(p, F_, "leg-front-shade-l", "unit", "zinc2", [(.543, .11, K), (.543, .59, K), (.515, .588, K), (.527, .35), (.518, .11, K)], 2.3, 2.4, 2.408)
    touch(p, E_, "rust-rear", "unit", "rust", [(.1, .105, K), (.165, .105, K), (.15, .165), (.125, .215), (.104, .17)], 2.4, -.558, -.563)
    touch(p, F_, "rust-front", "unit", "rust", [(-.547, .105, K), (-.497, .105, K), (-.505, .18), (-.53, .22), (-.545, .16)], 2.4, 2.4, 2.408)

    flat(p, E_, "coil", "unit", "fins", [(.062, .6, K), (1.1, .596), (2.438, .6, K), (2.442, .71), (2.438, .82, K), (1.4, .824), (.062, .82, K), (.058, .71)], 4, -.545, .545)
    touch(p, E_, "coil-shade", "unit", "fins2", [(2.424, .612, K), (2.426, .806, K), (2.1, .77), (1.5, .705), (.8, .66), (.2, .613, K)], 4.1, -.545, -.553)
    lay(p, E_, "coil-shade-l", "unit", "fins2", [(.08, .612), (.078, .8), (.5, .75), (1.2, .69), (2.2, .614)], .545, .553)
    touch(p, E_, "coil-core", "unit", "fins3", [(2.418, .614, K), (2.42, .745, K), (2.25, .675), (1.85, .635), (1.5, .614, K)], 4.2, -.553, -.558)
    for k, x in enumerate((.36, .78, 1.2, 1.63, 2.08)):
        s.pencil(E_, f"fin-{k}", "unit", [(x, .625), (x + .006, .7), (x - .003, .8)], 4.4)
        wire(p, f"fin-{k}", (x, .625, -.554), (x, .8, -.554), .005, material=AF)
    touch(p, E_, "hail", "unit", "dent", [(.93, .7), (.99, .738), (1.07, .72), (1.05, .685), (.98, .678)], 4.5, -.553, -.56)
    flat(p, E_, "bend-cover", "unit", "sheet", [(0.0, .6, K), (.062, .6, K), (.061, .82, K), (.0, .819, K), (-.003, .7)], 3, -.5, .5)
    paint(p, P_, "bend-cover", "unit", "sheet", [(0.0, -.5, K), (.062, -.5, K), (.061, .5, K), (.0, .5, K), (-.004, .05)], 3)

    paint(p, E_, "side-panel", "unit", "sheet", [(.06, .82, K), (1.3, .815), (2.44, .82, K), (2.445, .96), (2.44, 1.1, K), (1.1, 1.105), (.06, 1.1, K), (.055, .96)], 5)
    side = [(.06, .82), (2.44, .82), (2.44, 1.075), (.06, 1.075)]
    lay(p, E_, "side-panel", "unit", "sheet", side, -.55, -.52, role="body")
    lay(p, E_, "side-panel-l", "unit", "sheet", side, .52, .55, role="body")
    lay(p, F_, "end-plate-rear", "unit", "sheet", [(-.52, .6), (.52, .6), (.52, 1.075), (-.52, 1.075)], .06, .09, role="body")
    lay(p, F_, "partition", "unit", "shade", [(-.52, .82), (.52, .82), (.52, 1.075), (-.52, 1.075)], 1.235, 1.265, role="body")
    touch(p, E_, "panel-shade", "unit", "shade", [(2.424, .833, K), (2.428, 1.06, K), (2.3, .965), (1.85, .915), (1.1, .87), (.4, .834, K)], 5.1, -.55, -.558)
    lay(p, E_, "panel-shade-l", "unit", "shade", [(.076, .833), (.072, 1.05), (.35, .94), (1.0, .88), (1.9, .835)], .55, .558)
    touch(p, E_, "panel-core", "unit", "core", [(2.418, .836, K), (2.42, .96, K), (2.32, .87), (2.08, .838, K)], 5.2, -.558, -.563)
    s.pencil(E_, "panel-joint", "unit", [(1.25, .83), (1.255, .96), (1.248, 1.09)], 5.5)
    wire(p, "panel-joint", (1.25, .83, -.558), (1.25, 1.09, -.558), .005, material=CS)
    touch(p, E_, "dust-run", "unit", "shade", [(.46, 1.088, K), (.53, 1.088, K), (.515, 1.0), (.495, .925), (.478, 1.0)], 5.4, -.55, -.556)

    paint(p, F_, "end-plate", "unit", "sheet", [(-.55, .6, K), (.1, .596), (.55, .6, K), (.555, .85), (.55, 1.1, K), (-.1, 1.105), (-.55, 1.1, K), (-.554, .86)], 3)
    lay(p, F_, "end-plate", "unit", "sheet", [(-.52, .6), (.52, .6), (.52, 1.075), (-.52, 1.075)], 2.41, 2.44, role="body")
    touch(p, F_, "end-plate-shade", "unit", "shade", [(.534, .612, K), (.538, 1.06, K), (.42, .9), (.1, .81), (-.2, .69), (-.42, .613, K)], 3.1, 2.44, 2.448)
    for name, y, w, seen in (("outlet", .65, -.3, "EF"), ("inlet", .77, .3, "EFP")):
        line(p, f"header-{name}", "unit", "copper", (4.5, 5, 4), seen, (2.467, y, -.45, .027), (2.468, y + .004, -.1, .029), (2.467, y - .003, .25, .028), (2.467, y, .45, .027), wash=False)
        line(p, f"header-{name}-shade", "unit", "copper2", (0, 5.1, 0), "F", (2.483, y - .012, -.32, .015), (2.485, y - .013, .05, .019), (2.483, y - .012, .43, .02))
        line(p, f"stub-{name}", "unit", "copper2", (4.7, 0, 4.2), "EP", (2.48, y, w, .03), (2.52, y + .001, w, .029), (2.565, y, w, .03))
        p.add(lathe(f"flange-{name}", "unit", PS, "burnt-sienna", [[0.0, 0.0], [0.0, .082], [.03, .083], [.04, .078], [.04, 0.0]], [1, 0, 0], p.local("unit", (2.556, y, w)), tone=.72))
        for view, at in ((E_, y), (P_, w)):
            p.s.wash(view, f"flange-{name}", "unit", [(2.556, at - .082, K), (2.596, at - .081, K), (2.598, at), (2.596, at + .082, K), (2.556, at + .083, K)], "burnt-sienna", .72, 4.8, role="texture", curve=False)
        paint(p, F_, f"flange-{name}", "unit", "primer", ring(w, y, [.082, .084, .081, .083, .082, .084, .081]), 7, curve=True)
        touch(p, F_, f"flange-{name}-core", "unit", "primer2", sickle(w, y, .035, .073, -20, 95, 5), 7.1, 2.596, 2.602)
    mass(p, "terminal-box", "unit", "box", 6, "EFP", *block(2.44, 2.54, .88, 1.08, -.1, .1, 8, .002, .002))
    touch(p, F_, "terminal-box-shade", "unit", "box2", [(.09, .892, K), (.09, 1.05, K), (.04, .95), (-.06, .892, K)], 6.1, 2.54, 2.548)

    deck = [(.06, -.55, K), (1.2, -.555), (2.44, -.55, K), (2.445, 0.0), (2.44, .55, K), (1.0, .554), (.06, .55, K), (.055, 0.0)]
    for k in (1, 2, 3):
        s.glaze(P_, f"deck-under-{k}", "unit", deck, "paper", .95, 3 + k / 10)
    openings = [ring(.655, 0.0, [.342, .34, .343, .341, .342, .34, .343, .341, .342, .343, .34, .342]), ring(1.845, 0.0, [.341, .343, .34, .342, .341, .343, .341, .342, .34, .343, .342, .341])]
    flat(p, P_, "deck", "unit", "sheet", deck, 7, 1.075, 1.1, holes=openings, curve=True)
    touch(p, P_, "deck-shade", "unit", "shade", [(2.424, -.534, K), (2.43, .35), (2.37, -.1), (2.24, -.41), (1.3, -.45), (.3, -.535, K)], 7.1, 1.1, 1.108)
    for k, bone, cx, radii in ((1, "fan-1", .655, (.34, .336, .342, .338, .341, .337, .34)), (2, "fan-2", 1.845, (.337, .341, .339, .342, .336, .341, .338))):
        p.add(lathe(f"collar-{k}", "unit", CS, "paper", [[0.0, .315], [0.0, .34], [.08, .341], [.145, .337], [.145, .315], [0.0, .315]], [0, 1, 0], p.local("unit", (cx, 1.04, 0.0)), tone=.95))
        paint(p, E_, f"collar-{k}", "unit", "sheet", [(cx - .34, 1.1, K), (cx, 1.105), (cx + .34, 1.1, K), (cx + .337, 1.185, K), (cx, 1.189), (cx - .338, 1.185, K)], 3)
        paint(p, P_, f"collar-{k}", "unit", "sheet", ring(cx, 0.0, radii), 8, holes=[ring(cx, 0.0, [.314, .311, .316, .312, .315, .311, .314])], curve=True)
        glaze(p, E_, f"collar-{k}-shade", "unit", "shade", [(cx + .15, 1.112, K), (cx + .33, 1.11, K), (cx + .328, 1.176, K), (cx + .2, 1.176, K)], 3.1)
        lay(p, P_, f"collar-{k}-shade", "unit", "shade", sickle(cx, 0.0, .335, .349, -20, 75, 9), 1.108, 1.18)
        mass(p, f"well-{k}", "unit", "fins", (0, 0, 4), "P", (cx, .822, 0.0, .315, .315), (cx, .834, 0.0, .315, .315), wash=True)
        touch(p, P_, f"well-{k}-shade", "unit", "fins2", lune(cx, .305, -.18, 135, 300), 4.1, .834, .842)
        for j, (a, sweep) in enumerate(((10, 26), (80, 29), (154, 25), (224, 28), (298, 26))):
            blade(p, f"fan-{k}-blade-{j + 1}", bone, .012, (.08, a - 10, .042), (.15, a - 3, .06), (.21, a + sweep * .3, .068), (.26, a + sweep * .7, .054), (.3, a + sweep, .02))
        mass(p, f"fan-{k}-hub", bone, "hub", (0, 0, 5.5), "P", (cx, 1.05, 0.0, .088, .088), (cx + .002, 1.1, 0.0, .092, .09), (cx, 1.148, 0.0, .086, .088), wash=True)
        mass(p, f"motor-{k}", "unit", "motor", (2.9, 0, 8.5), "EP", (cx, 1.148, 0.0, .07, .07), (cx, 1.175, 0.0, .082, .08), (cx, 1.2, 0.0, .07, .072), wash=True)
        hoop(p, f"guard-{k}-hoop", cx, 1.186, .2, .005)
        s.pencil(P_, f"guard-{k}-hoop", "unit", ring(cx, 0.0, [.2, .195, .203, .198, .202, .196]), 9, closed=True)
        for j, a in enumerate((43, 137)):
            c, d = math.cos(math.radians(a)), math.sin(math.radians(a))
            wire(p, f"guard-{k}-strut-{j + 1}", (cx - .325 * c, 1.186, -.325 * d), (cx + .325 * c, 1.186, .325 * d), .006)
            for half, (q0, q1) in (("a", (-.325, -.085)), ("b", (.085, .325))):
                s.pencil(P_, f"guard-{k}-strut-{j + 1}{half}", "unit", [(cx + q0 * c, q0 * d), (cx + (q0 + q1) / 2 * c + .004, (q0 + q1) / 2 * d), (cx + q1 * c, q1 * d)], 9)
    paint(p, F_, "collar-2", "unit", "sheet", [(-.34, 1.1, K), (0.0, 1.105), (.34, 1.1, K), (.337, 1.185, K), (0.0, 1.189), (-.338, 1.185, K)], 2.5)
    glaze(p, F_, "collar-2-shade", "unit", "shade", [(.15, 1.112, K), (.33, 1.11, K), (.328, 1.176, K), (.2, 1.176, K)], 2.6)

    for tag, x, z in (("rear-r", .3, -.512), ("front-r", 2.2, -.512), ("rear-l", .3, .512), ("front-l", 2.2, .512)):
        lug = [(x - .038, 1.1, K), (x + .038, 1.1, K), (x + .034, 1.155), (x, 1.175), (x - .035, 1.153)]
        lay(p, E_, f"lug-{tag}", "unit", "zinc2", lug, z - .015, z + .015)
        if tag.endswith("r"): glaze(p, E_, f"lug-{tag}", "unit", "zinc2", lug, 6)
        if tag.startswith("front"): glaze(p, F_, f"lug-{tag}", "unit", "zinc2", [(z - .015, 1.1, K), (z + .015, 1.1, K), (z + .014, 1.172, K), (z - .014, 1.172, K)], 6)
        glaze(p, P_, f"lug-{tag}", "unit", "zinc2", [(x - .038, z - .015, K), (x + .038, z - .015, K), (x + .038, z + .015, K), (x - .038, z + .015, K)], 7.6)
    for tag, x, tip, z, order in (("rear-r", .3, 2.0375, (-.515, -.385), 7), ("front-r", 2.2, .559, (-.515, -.528), 6.8), ("rear-l", .3, 2.0375, (.515, .385), 1.6), ("front-l", 2.2, .559, (.515, .528), 1.5)):
        strap(p, tag, (order, .6 if tag.startswith("front") else .5, 9.5), .02, (x, 1.15, z[0], .013), (x + (tip - x) * .35, 1.143, z[0] + (z[1] - z[0]) * .35, .0165), (x + (tip - x) * .7, 1.128, z[0] + (z[1] - z[0]) * .7, .015), (tip, 1.12, z[1], .0135))
    link(p, (1.7, .7, 9.7), "EFP", .055, .016)


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.12, 0.0), (1.0, .02), (2.1, 0.0), (2.74, .015), (2.82, -.07), (1.4, -.1), (.0, -.085)])
    s.ground(F_, "ground", ROOT, [(-.66, 0.0), (.0, .02), (.66, 0.0), (.76, -.07), (.1, -.1), (-.62, -.085)])
    s.ground(P_, "ground", ROOT, [(.6, -.63), (1.7, -.65), (2.6, -.62), (2.7, -.3), (2.71, .0), (2.8, -.3), (2.78, -.7), (1.9, -.77), (.8, -.74)])
    mass(p, "bearer-rear", "bearer-rear", "wood", 1, "EP", *block(.09, .19, 0.0, .1, -.55, .55, 6, .005, .004))
    mass(p, "bearer-front", "bearer-front", "wood", 1, "EFP", *block(2.31, 2.41, 0.0, .1, -.55, .55, 6, -.005, -.004))
    touch(p, F_, "bearer-front-side", "bearer-front", "wood3", [(.52, .02, K), (.525, .085, K), (.25, .05), (-.15, .02)], 1.2, 2.41, 2.43)
    for tag, x, z, seen, sx in (("rear-r", .14, -.515, "E", .006), ("front-r", 2.36, -.515, "EF", -.006), ("rear-l", .14, .515, "", .005), ("front-l", 2.36, .515, "F", -.005)):
        mass(p, f"leg-{tag}", "unit", "zinc", 2.2, seen, *block(x - .042, x + .042, .1, .6, z - .035, z + .035, 5, sx, sx), wash=True)
    line(p, "cross-strut-rear", "unit", "zinc2", 0, "", (.14, .32, -.49, .028), (.14, .325, 0.0, .03), (.14, .32, .49, .028))
    line(p, "cross-strut-front", "unit", "zinc2", (0, 2.1, 0), "F", (2.36, .32, -.49, .028), (2.36, .326, .05, .031), (2.36, .32, .49, .028))
    touch(p, E_, "rust-rear", "unit", "rust", [(.1, .105, K), (.18, .105, K), (.165, .19), (.125, .23)], 2.4, -.55, -.565)

    paint(p, E_, "casing", "unit", "sheet", [(.0, .6, K), (1.2, .592), (2.44, .6, K), (2.449, .85), (2.44, 1.1, K), (1.3, 1.108), (.06, 1.1, K), (.056, .83, K), (.0, .82, K)], 4)
    touch(p, E_, "coil", "unit", "fins2", [(.09, .625, K), (1.3, .618), (2.41, .625, K), (2.415, .8, K), (1.2, .808), (.09, .8, K)], 4.1, -.55, -.565)
    lay(p, E_, "coil-body", "unit", "fins", [(.0, .6), (2.44, .6), (2.44, .82), (.0, .82)], -.55, .55, role="body")
    lay(p, E_, "coil-l", "unit", "fins2", [(.09, .625), (1.2, .618), (2.41, .625), (2.41, .8), (1.3, .808), (.09, .8)], .55, .565)
    touch(p, E_, "coil-core", "unit", "fins3", [(2.4, .632, K), (2.402, .78, K), (2.1, .72), (1.5, .66), (1.1, .632, K)], 4.2, -.565, -.575)
    touch(p, E_, "casing-shade", "unit", "shade", [(2.41, .84, K), (2.415, 1.06, K), (2.1, .955), (1.4, .89), (.9, .842)], 4.3, -.55, -.565)
    for id, z0, z1 in (("wall-r", -.55, -.49), ("wall-l", .49, .55)):
        lay(p, E_, id, "unit", "sheet", [(.06, .82), (2.44, .82), (2.44, 1.06), (.06, 1.06)], z0, z1, role="body")
    for id, x0, x1 in (("wall-rear", .06, .12), ("partition", 1.22, 1.28), ("wall-front", 2.38, 2.44)):
        lay(p, F_, id, "unit", "sheet", [(-.49, .82), (.49, .82), (.49, 1.06), (-.49, 1.06)], x0, x1, role="body")
    paint(p, F_, "end-plate", "unit", "sheet", [(-.55, .6, K), (.1, .592), (.55, .6, K), (.558, .85), (.55, 1.1, K), (-.1, 1.107), (-.55, 1.1, K), (-.557, .84)], 3)
    lay(p, F_, "end-plate", "unit", "sheet", [(-.55, .6), (.1, .592), (.55, .6), (.55, 1.06), (-.55, 1.06)], 2.44, 2.446, role="body")
    touch(p, F_, "end-plate-shade", "unit", "shade", [(.52, .625, K), (.525, 1.05, K), (.35, .87), (-.05, .79), (-.35, .63)], 3.1, 2.446, 2.465)
    line(p, "manifold", "unit", "copper2", (4.6, 5, 4), "EFP", (2.48, .71, -.44, .06), (2.482, .716, -.1, .068), (2.48, .706, .25, .064), (2.48, .71, .44, .058))
    for name, y, w in (("outlet", .655, -.3), ("inlet", .765, .3)):
        p.add(lathe(f"flange-{name}", "unit", PS, "sepia", [[0.0, 0.0], [0.0, .083], [.05, .086], [.08, .072], [.08, 0.0]], [1, 0, 0], p.local("unit", (2.52, y, w)), role="texture", tone=.5))
        glaze(p, F_, f"flange-{name}", "unit", "primer2", ring(w, y, [.084, .088, .082, .087, .083, .086]), 7)
        for view, at in ((E_, y), (P_, w)):
            glaze(p, view, f"flange-{name}", "unit", "primer2", [(2.52, at - .083, K), (2.585, at - .083), (2.6, at), (2.585, at + .083), (2.52, at + .083, K)], 4.8)
    mass(p, "terminal-box", "unit", "box2", 6, "EFP", *block(2.44, 2.54, .88, 1.08, -.1, .1, 6, .004, .004), wash=True)

    deck = [(.06, -.55, K), (1.3, -.559), (2.44, -.55, K), (2.449, .05), (2.44, .55, K), (1.1, .558), (.06, .55, K), (.052, -.05)]
    for k in (1, 2, 3):
        s.glaze(P_, f"deck-under-{k}", "unit", deck, "paper", .95, 3 + k / 10)
    glaze(p, P_, "bend-cover", "unit", "fins", [(.0, -.5, K), (.06, -.5, K), (.06, .5, K), (.0, .5, K)], 2.9)
    openings = [ring(.655, 0.0, [.32, .316, .322, .318, .321, .317, .32, .318]), ring(1.845, 0.0, [.317, .321, .318, .322, .316, .32, .319, .321])]
    flat(p, P_, "deck", "unit", "sheet", deck, 7, 1.06, 1.1, holes=openings, curve=True)
    touch(p, P_, "deck-shade", "unit", "shade", [(2.41, -.52, K), (2.42, .25), (2.3, -.2), (2.15, -.42), (1.3, -.46), (.5, -.525)], 7.1, 1.1, 1.12)
    for k, bone, cx, radii in ((1, "fan-1", .655, (.355, .349, .358, .352, .357, .35)), (2, "fan-2", 1.845, (.35, .357, .352, .358, .349, .355))):
        p.add(lathe(f"collar-{k}", "unit", CS, "paper", [[0.0, .3], [0.0, .355], [.05, .355], [.095, .346], [.095, .3], [0.0, .3]], [0, 1, 0], p.local("unit", (cx, 1.095, 0.0)), tone=.95))
        paint(p, E_, f"collar-{k}", "unit", "sheet", [(cx - .355, 1.1, K), (cx, 1.108), (cx + .355, 1.1, K), (cx + .346, 1.19, K), (cx, 1.197), (cx - .347, 1.19, K)], 3)
        paint(p, P_, f"collar-{k}", "unit", "sheet", ring(cx, 0.0, radii), 8, holes=[ring(cx, 0.0, [.3, .295, .303, .297, .302, .296])], curve=True)
        touch(p, P_, f"collar-{k}-shade", "unit", "shade", lune(cx, .36, -.05, -40, 100), 8.1, 1.12, 1.2)
        glaze(p, E_, f"collar-{k}-shade", "unit", "shade", [(cx + .12, 1.115, K), (cx + .335, 1.115, K), (cx + .33, 1.18, K), (cx + .2, 1.18, K)], 3.1)
        mass(p, f"fan-{k}-disc", bone, "blade", (0, 0, 5), "P", (cx, 1.08, 0.0, .28, .28), (cx + .003, 1.1, .002, .298, .296), (cx, 1.12, 0.0, .28, .282), wash=True)
        glaze(p, P_, f"well-{k}", "unit", "fins", ring(cx, 0.0, [.315, .312, .316, .313, .315, .312]), 4)
        mass(p, f"fan-{k}-hub", bone, "hub", (0, 0, 5.5), "P", (cx, 1.12, 0.0, .1, .1), (cx + .004, 1.16, 0.0, .108, .105), (cx, 1.195, 0.0, .09, .092), wash=True)
    paint(p, F_, "collar-2", "unit", "sheet", [(-.355, 1.1, K), (0.0, 1.108), (.355, 1.1, K), (.346, 1.19, K), (0.0, 1.197), (-.347, 1.19, K)], 2.5)
    glaze(p, F_, "collar-2-shade", "unit", "shade", [(.12, 1.115, K), (.335, 1.115, K), (.33, 1.18, K), (.2, 1.18, K)], 2.6)
    for tag, x, z in (("rear-r", .3, -.505), ("front-r", 2.2, -.505), ("rear-l", .3, .505), ("front-l", 2.2, .505)):
        mass(p, f"lug-{tag}", "unit", "zinc2", (6 if tag.endswith("r") else 1.4, 6, 7.6), ("E" if tag.endswith("r") else "") + ("F" if tag.startswith("front") else "") + "P", (x, 1.09, z, .046, .032, 4), (x + .003, 1.14, z, .042, .032, 4), (x, 1.178, z, .024, .026, 4), wash=True)
    for tag, x, tip, z, order in (("rear-r", .3, 2.0375, (-.512, -.4), 7), ("front-r", 2.2, .559, (-.512, -.515), 6.8), ("rear-l", .3, 2.0375, (.512, .4), 1.6), ("front-l", 2.2, .559, (.512, .515), 1.5)):
        strap(p, tag, (order, .6 if tag.startswith("front") else .5, 9.5), .03, (x, 1.16, z[0], .02), (x + (tip - x) * .4, 1.153, z[0] + (z[1] - z[0]) * .4, .026), (x + (tip - x) * .75, 1.137, z[0] + (z[1] - z[0]) * .75, .024), (tip, 1.13, z[1], .019))
    link(p, (1.7, .7, 9.7), "EP", .06, .028)


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.15, 0.0), (1.3, .04), (2.8, 0.0), (2.65, -.2), (.05, -.18)])
    s.ground(F_, "ground", ROOT, [(-.72, 0.0), (.0, .04), (.74, 0.0), (.68, -.2), (-.64, -.18)])
    s.ground(P_, "ground", ROOT, [(1.2, -.68), (2.6, -.66), (2.72, .1), (2.88, -.35), (2.7, -.88)])
    mass(p, "bearer-rear", "bearer-rear", "wood3", 1, "EP", *block(.06, .22, 0.0, .1, -.55, .55, 5, .008, .006), wash=True)
    mass(p, "bearer-front", "bearer-front", "wood3", 1, "EFP", *block(2.28, 2.44, 0.0, .1, -.55, .55, 5, -.008, -.006), wash=True)
    for tag, x, z, seen, sx in (("rear-r", .14, -.49, "E", .012), ("front-r", 2.36, -.49, "EF", -.012), ("rear-l", .14, .49, "", .01), ("front-l", 2.36, .49, "F", -.01)):
        mass(p, f"leg-{tag}", "unit", "zinc", 2, seen, *block(x - .07, x + .07, .1, .62, z - .06, z + .06, 4, sx, sx), wash=True)
    flat(p, E_, "casing", "unit", "sheet", [(.0, .6, K), (1.2, .588), (2.44, .6, K), (2.456, .86), (2.44, 1.1, K), (1.2, 1.112), (.0, 1.1, K), (-.012, .84)], 3, -.55, .55)
    paint(p, F_, "casing", "unit", "sheet", [(-.55, .6, K), (.0, .588), (.55, .6, K), (.562, .86), (.55, 1.1, K), (.0, 1.112), (-.55, 1.1, K), (-.56, .84)], 3)
    s.glaze(P_, "casing-under", "unit", [(.0, -.55, K), (2.44, -.55, K), (2.44, .55, K), (.0, .55, K)], "paper", .95, 2.5)
    s.glaze(P_, "casing-under-2", "unit", [(.0, -.55, K), (2.44, -.55, K), (2.44, .55, K), (.0, .55, K)], "paper", .95, 2.6)
    paint(p, P_, "casing", "unit", "sheet", [(.0, -.55, K), (1.2, -.565), (2.44, -.55, K), (2.456, .0), (2.44, .55, K), (1.2, .562), (.0, .55, K), (-.014, .0)], 3)
    touch(p, E_, "coil", "unit", "fins2", [(.1, .65), (1.2, .632), (2.36, .65), (2.38, .73), (2.34, .82), (1.2, .81), (.1, .8), (.07, .72)], 3.1, -.55, -.57)
    lay(p, E_, "coil-l", "unit", "fins2", [(.1, .65), (1.2, .632), (2.36, .65), (2.38, .73), (2.34, .82), (1.2, .81), (.1, .8), (.07, .72)], .55, .57)
    touch(p, E_, "casing-drop", "unit", "fins3", [(2.37, .65, K), (2.4, .85), (2.36, 1.0), (2.1, .82), (1.7, .7), (1.5, .64)], 3.2, -.57, -.582)
    touch(p, F_, "end-shade", "unit", "shade", [(.49, .64, K), (.505, .85), (.49, 1.04, K), (.38, .9), (.12, .83), (-.2, .82), (-.3, .64, K)], 3.1, 2.45, 2.48)
    line(p, "manifold", "unit", "copper2", 4, "EFP", (2.51, .71, -.38, .08), (2.515, .72, .0, .09), (2.51, .71, .38, .08))
    for k, bone, cx, radii in ((1, "fan-1", .655, (.34, .325, .345, .33, .342)), (2, "fan-2", 1.845, (.33, .345, .328, .342, .334))):
        p.add(lathe(f"fan-drum-{k}", "unit", CW, "neutral-tint-pale", [[0.0, 0.0], [0.0, .34], [.095, .325], [.095, .0]], [0, 1, 0], p.local("unit", (cx, 1.1, 0.0)), role="texture", tone=.85))
        glaze(p, E_, f"fan-drum-{k}", "unit", "shade", [(cx - .34, 1.1, K), (cx + .34, 1.1, K), (cx + .325, 1.195, K), (cx, 1.205), (cx - .325, 1.195, K)], 4)
        glaze(p, P_, f"fan-drum-{k}", "unit", "shade", ring(cx, 0.0, radii), 4)
        mass(p, f"fan-{k}-wheel", bone, "blade", (0, 0, 5), "P", (cx, 1.15, 0.0, .22, .22), (cx + .01, 1.2, -.01, .215, .21), (cx + .01, 1.21, -.01, .16, .16), wash=True)
    glaze(p, F_, "fan-drum-2", "unit", "shade", [(-.34, 1.1, K), (.34, 1.1, K), (.325, 1.195, K), (.0, 1.205), (-.325, 1.195, K)], 2.5)
    touch(p, P_, "deck-drop", "unit", "shade", [(2.39, -.49, K), (2.4, .1), (2.3, -.25), (2.0, -.4), (1.2, -.49)], 3.5, 1.1, 1.13)
    for tag, x, tip, z, order in (("rear-r", .3, 2.0375, (-.49, -.41), 7), ("front-r", 2.2, .559, (-.49, -.49), 6.8), ("rear-l", .3, 2.0375, (.49, .41), 1.6), ("front-l", 2.2, .559, (.49, .49), 1.5)):
        strap(p, tag, (order, .6 if tag.startswith("front") else .5, 9.5), .044, (x, 1.174, z[0], .026), (x + (tip - x) * .5, 1.16, z[0] + (z[1] - z[0]) * .5, .031), (tip, 1.144, z[1], .026))


SHEETS = [
    (50, s50,
     [("The casing is bare paper on four thin blue legs with the open air left under it; along its foot runs the coil, a grey strip with a cool blue wedge, twelve pencil fins and three sepia hail dents; dust runs hang from the deck edge and rust blooms at the feet; the header end shows two copper tubes and two red-brown flanges with four pale bolts each, the grey terminal box with its cut cable and the ochre tag; from above two paper rings hold five dark sickle blades under a pencil grille, four green slings lie along the edges.",
       "Das Gehäuse ist blankes Papier auf vier dünnen blauen Füßen, die Luft darunter bleibt offen; an seinem Fuß läuft das Register, ein grauer Streifen mit kühlem blauem Keil, zwölf Bleistiftlamellen und drei Hageldellen in Sepia;"
       " Staubfahnen hängen von der Deckkante, Rost blüht an den Füßen; das Sammlerende zeigt zwei Kupferrohre und zwei rotbraune Flansche mit je vier hellen Schrauben, den grauen Klemmenkasten mit abgeschnittenem Kabel und den ockerfarbenen Anhänger;"
       " von oben halten zwei Papierringe fünf dunkle Sichelschaufeln unter einem Bleistiftgitter, vier grüne Schlingen liegen an den Kanten."),
      ("Foot plates are painted 15 mm thick instead of 8, lugs 16 mm instead of 10, the cable 17 mm wide, the slings 30 mm (0.6 mm on paper) instead of 20; casing, coil, legs, collars, headers and flanges keep their true sizes.",
       "Fußplatten sind 15 statt 8 mm dick gemalt, Ösen 16 statt 10 mm, das Kabel 17 mm breit, die Schlingen 30 mm (0,6 mm auf dem Papier) statt 20; Gehäuse, Register, Füße, Düsen, Sammler und Flansche behalten ihre Maße."),
      ("Twelve fin strokes stand for about eleven hundred fins; each guard is three hoops and four struts instead of four hoops; shackle and pin are one grey touch.",
       "Zwölf Lamellenstriche stehen für rund elfhundert Lamellen; jedes Gitter sind drei Ringe und vier Streben statt vier Ringen; Schäkel und Bolzen sind ein grauer Tupfer."),
      ("Panel beads, coil rails, the lines of the type plate, the hidden left legs in the side view and the rear legs in the front view, the tube ends in the plan.",
       "Blechsicken, Registerschienen, die Zeilen des Typenschilds, die verdeckten linken Füße in der Seitenansicht und die hinteren Füße in der Vorderansicht, die Rohrenden im Grundriss.")],
     [("The coil is one block, above it a hollow casing of four walls, a partition and a deck with two real openings; in each opening a turned collar ring, five flat sickle blades and a hub on the fan bone, a motor drum and a wire grille, and below them the coil face as the floor of the well; shades are thin sheets cut from the painted outlines, 3 to 6 mm proud.",
       "Das Register ist ein Block, darüber ein hohles Gehäuse aus vier Wänden, Trennwand und einem Deck mit zwei echten Öffnungen; in jeder Öffnung ein gedrehter Düsenring, fünf flache Sichelschaufeln und eine Nabe auf dem Ventilatorknochen,"
       " eine Motortrommel und ein Drahtgitter, darunter die Registerfläche als Boden des Schachts; Schatten sind dünne Blätter aus den gemalten Umrissen, 3 bis 6 mm vorstehend."),
      ("Casing walls 20 mm, deck 15 mm, blades 14 mm, guard hoops 6 mm, struts 10 mm, slings 29 mm.", "Gehäusewände 20 mm, Deck 15 mm, Schaufeln 14 mm, Gitterringe 6 mm, Streben 10 mm, Schlingen 29 mm."),
      ("The blades lie flat in the wheel plane; the headers are solid brush lines joined to the plate by nine short tube ends each.", "Die Schaufeln liegen flach in der Radebene; die Sammler sind massive Pinselstriche mit je neun kurzen Rohrenden zum Blech."),
      ("Ground wash, label ghost, chalk number, tag string.", "Bodenlavierung, Etikettenschatten, Kreidenummer, Schnur des Anhängers.")]),
    (100, s100,
     [("A paper casing with one neutral shade and a small dark core on four blue legs; the coil strip with a blue wedge, five fin strokes and one sepia dent; the header end with two copper lines and two red-brown discs; two rings with five dark blades under one pencil hoop and two diameters.",
       "Ein Papiergehäuse mit einem neutralen Schatten und kleinem dunklem Kern auf vier blauen Füßen; der Registerstreifen mit blauem Keil, fünf Lamellenstrichen und einer Sepiadelle;"
       " das Sammlerende mit zwei Kupferstrichen und zwei rotbraunen Scheiben; zwei Ringe mit fünf dunklen Schaufeln unter einem Bleistiftring und zwei Durchmessern."),
      ("Slings are 30 mm wide (0.3 mm on paper), lugs 30 mm thick, the two headers stand 10 mm further apart than built.", "Schlingen sind 30 mm breit (0,3 mm auf dem Papier), Ösen 30 mm dick, die zwei Sammler stehen 10 mm weiter auseinander als gebaut."),
      ("Flange, blank and bolts are one disc; leg and foot plate are one stroke; one dust run and one rust bloom per view.", "Flansch, Blindflansch und Schrauben sind eine Scheibe; Fuß und Fußplatte sind ein Strich; je Ansicht eine Staubfahne und eine Rostblüte."),
      ("Cable, tag, type plate, chalk number, shackles, tube ends.", "Kabel, Anhänger, Typenschild, Kreidenummer, Schäkel, Rohrenden.")],
     [("Coil block, hollow casing of four walls, partition and a deck with two real openings, collar rings, blades and hubs on the fan bones, motors under one hoop and two diameters; shades 5 to 8 mm proud on both long sides.",
       "Registerblock, hohles Gehäuse aus vier Wänden, Trennwand und einem Deck mit zwei echten Öffnungen, Düsenringe, Schaufeln und Naben auf den Ventilatorknochen, Motoren unter einem Ring und zwei Durchmessern;"
       " Schatten 5 bis 8 mm vorstehend an beiden Längsseiten."),
      ("Walls 30 mm, deck 25 mm, blades 24 mm, collar wall 25 mm, slings 40 mm, graphite wires 10 to 12 mm.", "Wände 30 mm, Deck 25 mm, Schaufeln 24 mm, Düsenwand 25 mm, Schlingen 40 mm, Graphitdrähte 10 bis 12 mm."),
      ("Headers lie against the end plate without tube ends; lugs are closed plates.", "Sammler liegen ohne Rohrenden am Stirnblech; Ösen sind geschlossene Platten."),
      ("Ground wash, foot plates, bolts, cable, tag.", "Bodenlavierung, Fußplatten, Schrauben, Kabel, Anhänger.")]),
    (200, s200,
     [("One paper mass for the casing with the coil as a blue strip without a line and one dark touch low on the right; four blue leg strokes, two grey bearers, two paper rings with a dark wheel and a sepia hub, one copper stroke with two sepia flange dots.",
       "Eine Papiermasse für das Gehäuse mit dem Register als blauem Streifen ohne Linie und einem dunklen Tupfer unten rechts; vier blaue Fußstriche, zwei graue Kanthölzer, zwei Papierringe mit dunklem Rad und Sepianabe, ein Kupferstrich mit zwei Flanschpunkten in Sepia."),
      ("Slings 50 mm (0.25 mm on paper), cross strut 60 mm, legs 84 mm, collar ring 55 mm wide.", "Schlingen 50 mm (0,25 mm auf dem Papier), Querstrebe 60 mm, Füße 84 mm, Düsenring 55 mm breit."),
      ("Blades are one dark disc; both headers are one stroke; bend cover and casing share one contour.", "Die Schaufeln sind eine dunkle Scheibe; beide Sammler sind ein Strich; Bogenabdeckung und Gehäuse teilen eine Kontur."),
      ("Guard grilles, fins, hail dents, dust runs, all pencil details; the master link in the front view.", "Schutzgitter, Lamellen, Hageldellen, Staubfahnen, alle Bleistiftdetails; das Aufhängeglied in der Vorderansicht.")],
     [("Coil block under a hollow casing of walls, partition and a deck with two wells, collar rings with a rim, wheels as soft discs with a hub on the fan bones, one manifold stroke with two turned flanges; touches 15 to 25 mm proud.",
       "Registerblock unter einem hohlen Gehäuse aus Wänden, Trennwand und einem Deck mit zwei Schächten, Düsenringe mit Rand, Räder als weiche Scheiben mit Nabe auf den Ventilatorknochen, ein Sammlerstrich mit zwei gedrehten Flanschen; Tupfer 15 bis 25 mm vorstehend."),
      ("Walls 60 mm, deck 40 mm, collar wall 55 mm, slings 60 mm.", "Wände 60 mm, Deck 40 mm, Düsenwand 55 mm, Schlingen 60 mm."),
      ("The wheel fills its well as a disc; the lugs are four soft blocks.", "Das Rad füllt seinen Schacht als Scheibe; die Ösen sind vier weiche Klötze."),
      ("Ground wash, motors, grilles, bend cover as a part of its own.", "Bodenlavierung, Motoren, Gitter, die Bogenabdeckung als eigenes Teil.")]),
    (500, s500,
     [("One pencil contour: the paper box high on its legs. Without a line the blue coil strip with one dark drop on the right, four leg strokes, two bearers, two grey drums with a dark wheel, the copper touch at the header end.",
       "Eine Bleistiftkontur: der Papierkasten hoch auf seinen Füßen. Ohne Linie der blaue Registerstreifen mit einem dunklen Tropfen rechts, vier Fußstriche, zwei Kanthölzer, zwei graue Trommeln mit dunklem Rad, der Kupfertupfer am Sammlerende."),
      ("Legs 140 mm wide (0.28 mm on paper) instead of 80, bearers 160 mm, slings 60 mm, manifold 180 mm.", "Füße 140 mm breit (0,28 mm auf dem Papier) statt 80, Kanthölzer 160 mm, Schlingen 60 mm, Sammler 180 mm."),
      ("Headers and flanges are one copper touch; collar, grille and motor are one grey drum.", "Sammler und Flansche sind ein Kupfertupfer; Düse, Gitter und Motor sind eine graue Trommel."),
      ("Cross struts, lugs, master link, terminal box, every pencil detail and trace of use.", "Querstreben, Ösen, Aufhängeglied, Klemmenkasten, alle Bleistiftdetails und Gebrauchsspuren.")],
     [("One soft-edged box on four legs with a blue strip on both long sides, a dark drop low on the right, two grey drums with a dark wheel on the fan bone, one copper stroke, two bearers and four slings on their own bones.",
       "Ein weich begrenzter Kasten auf vier Füßen mit blauem Streifen an beiden Längsseiten, einem dunklen Tropfen unten rechts, zwei grauen Trommeln mit dunklem Rad auf dem Ventilatorknochen, einem Kupferstrich, zwei Kanthölzern und vier Schlingen auf eigenen Knochen."),
      ("Touches 20 to 32 mm proud, legs 140 mm, slings 88 mm.", "Tupfer 20 bis 32 mm vorstehend, Füße 140 mm, Schlingen 88 mm."),
      ("Casing and drums are not hollow at this scale.", "Gehäuse und Trommeln sind in diesem Maßstab nicht hohl."),
      ("Ground wash, cross struts, terminal box.", "Bodenlavierung, Querstreben, Klemmenkasten.")]),
]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
