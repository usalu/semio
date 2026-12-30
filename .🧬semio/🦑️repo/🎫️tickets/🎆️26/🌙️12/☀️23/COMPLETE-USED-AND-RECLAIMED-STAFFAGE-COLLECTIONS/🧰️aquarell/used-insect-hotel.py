"""🐝 Used insect hotel in aquarell at 1:50, 1:100, 1:200 and 1:500: the little house on two legs, its greyed larch as one pale neutral wash with warm remnants, the felt roof as a dark pool with a bare sienna strip where it is torn, and its face as a patchwork of five colours (sienna bricks, pale sienna logs and block with sepia drill holes, ochre reed, one dark emptied field) behind a warm frame with a torn mesh. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, text, ring, blob, stroke, slab, cut, soft, turn, move
from garden import Garden, orient
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🪑️objects/used-insect-hotel", "ground"
LW, LN, HD, CB, RD, PC, BF, GR, CW = "larch-weathered", "larch-new", "hardwood-drilled", "clay-brick", "reed", "pine-cone", "bitumen-felt", "galv-rusted", "concrete-weathered"
NT, NP, BS, BP, YO, YP, UP, SB, SG, SE = "neutral-tint", "neutral-tint-pale", "burnt-sienna", "burnt-sienna-pale", "yellow-ochre", "yellow-ochre-pale", "ultramarine-pale", "shadow-blue", "sap-green", "sepia"
INK = {
    "pad": (CW, NP, .85), "pad-dark": (CW, NT, .62), "wood": (LW, NP, .85), "wood-dark": (LW, NT, .62), "wood-warm": (LW, BP, .85), "algae": (LW, SG, .7),
    "new": (LN, YP, .9), "new-dark": (LN, YO, .7), "bare": (LW, BP, .85), "bare-dark": (LW, BS, .65), "felt": (BF, NP, .8), "felt-dark": (BF, NT, .6), "sheen": (BF, SB, .8), "moss": (BF, SG, .7),
    "log": (HD, BP, .9), "log-dark": (HD, BS, .65), "drill": (HD, SE, .45), "loam": (HD, YP, .95), "brick": (CB, BS, .7), "brick-dark": (CB, SE, .5), "brick-light": (CB, BP, .9),
    "reed": (RD, YP, .9), "reed-dark": (RD, YO, .7), "stem": (RD, SE, .5), "void": (LW, NT, .6), "core": (LW, SE, .5), "cone": (PC, BS, .7), "cone-dark": (PC, SE, .5),
    "zinc": (GR, UP, .85), "rust": (GR, BS, .7), "wire": (GR, NT, .5), "guard": (LW, BP, .8), "guard-dark": (LW, BS, .65),
}
NOTES = text("Insect hotel at the park edge, painted wet: a small house on two legs in greyed larch with warm remnants, under a dark felt roof whose torn strip shows the bare sienna board. The face is a patchwork of sienna bricks, drilled logs and block, ochre reed and one dark emptied compartment, behind a warm hinged frame with torn mesh. Handmade on the rig of the published asset; no picture and no object was measured.",
             "Insektenhotel am Parkrand, nass gemalt: ein kleines Haus auf zwei Beinen aus vergrauter Lärche mit warmen Resten, unter einem dunklen Pappdach, dessen abgerissener Streifen das nackte, sienafarbene Brett zeigt. Das Gesicht ist ein Flickenteppich aus sienafarbenen Ziegeln, gebohrten Stämmen und Klotz, ockerfarbenem Schilf und einem dunklen, geleerten Fach, hinter einem warmen Klapprahmen mit zerrissenem Gitter. Von Hand auf dem Rig des veröffentlichten Objekts gebaut; weder Bild noch Gegenstand wurden vermessen.")
FALL = 0.594
LEAN = math.degrees(math.atan(FALL))
DOTS = ([1.0, 0.86, 1.08, 0.92, 1.04], [0.9, 1.06, 0.95, 1.1, 0.88], [1.05, 0.92, 1.0, 0.87, 1.1])


def rounded(outline, steps=3):
    """🪢 The outline of a wash for its plate: the curve of the brush laid through the placed points, lifted corners kept."""
    out, count = [], len(outline)
    for i in range(count):
        a, b, c, d = (outline[(i + j) % count] for j in (-1, 0, 1, 2))
        for step in range(steps):
            t = step / steps
            hard = len(b) > 2 or len(c) > 2
            out.append(tuple(b[m] + (c[m] - b[m]) * t if hard else 0.5 * (2 * b[m] + (c[m] - a[m]) * t + (2 * a[m] - 5 * b[m] + 4 * c[m] - d[m]) * t * t + (3 * b[m] - a[m] - 3 * c[m] + d[m]) * t ** 3) for m in (0, 1)))
    return out


def plate(p, view, id, bone, ink, outline, at, thick, role="texture", holes=(), curve=True):
    """🧩 The body of one wash: its outline pushed forward from the plane x = `at` (front) or to the right from the plane z = `at` (elevation), in the frame of its bone."""
    material, swatch, tone = INK[ink]
    trace = (lambda pts: rounded(pts)) if curve else (lambda pts: [q[:2] for q in pts])
    o, upright = p.s.bones[bone]["frame"]["o"], bone.startswith("post")
    if view == F_:
        lay = (lambda pts: [(z - o[2], y - o[1]) for z, y in trace(pts)]) if upright else (lambda pts: [(y - o[1], z - o[2]) for z, y in trace(pts)])
        plane, lo, hi = ("zx", -(at + thick) + o[0], -at + o[0]) if upright else ("yz", at - o[0], at + thick - o[0])
    else:
        lay = (lambda pts: [(y - o[1], o[0] - x) for x, y in trace(pts)]) if upright else (lambda pts: [(x - o[0], y - o[1]) for x, y in trace(pts)])
        plane, lo, hi = "xy", at - thick - o[2], at - o[2]
    p.add(cut(f"{id}-{view[0]}", bone, material, swatch, lay(outline), plane, lo, hi, role=role, tone=tone, holes=[lay(hole) for hole in holes] or None))


def mass(p, view, id, bone, ink, outline, z, at, thick, role="body", holes=(), paper=0, curve=False):
    """💧 A first wash in its view and the board, block or shell it stands for; `paper` lays that many opaque underlays."""
    _, swatch, tone = INK[ink]
    for i in range(paper): p.s.glaze(view, f"{id}-paper{i}", bone, outline, "paper", .95, z - .04 + .01 * i, curve=curve)
    p.s.wash(view, id, bone, outline, swatch, tone, z, role=role, curve=curve, holes=holes)
    plate(p, view, id, bone, ink, outline, at, thick, role, holes, curve)


def flat(p, view, id, bone, ink, outline, z, role="body", paper=0, curve=False):
    """🖌️ A first wash of the drawing alone, for a body that another view has already built."""
    _, swatch, tone = INK[ink]
    for i in range(paper): p.s.glaze(view, f"{id}-paper{i}", bone, outline, "paper", .95, z - .04 + .01 * i, curve=curve)
    p.s.wash(view, id, bone, outline, swatch, tone, z, role=role, curve=curve)


def touch(p, view, id, bone, ink, outline, z, at=None, proud=.004):
    """🌊 A second wash in its view and, with `at`, as a thin plate on that face."""
    _, swatch, tone = INK[ink]
    p.s.glaze(view, id, bone, outline, swatch, tone, z)
    if at is not None: plate(p, view, id, bone, ink, outline, at, proud)


def dabs(p, id, bone, ink, spots, z, at, proud=.004, modelled=None):
    """⚫ Touches of the brush tip on the front face, laid as one shape: (z, y, radius[, squash]); the model gets each as a flat bead, or only the first `modelled` ones."""
    material, swatch, tone = INK[ink]
    loops = [ring(a, b, [r * k for k in DOTS[i % 3]], *(squash or [1.0]), 31 * i) for i, (a, b, r, *squash) in enumerate(spots)]
    p.s.wash(F_, id, bone, loops[0], swatch, tone, z, role="texture", holes=loops[1:])
    o = p.s.bones[bone]["frame"]["o"]
    for i, (a, b, r, *squash) in enumerate(spots[:modelled]):
        p.add(blob(f"{id}-{i}", bone, material, swatch, (at - o[0], b - o[1], a - o[2]), (proud, r * (squash or [1.0])[0], r), role="texture", tone=tone))


def bar(p, id, bone, ink, z, axis, *sections):
    """🪵 A member drawn and modelled at once along world z (x, y, z, half x, half y, exponent) or world x (x, y, z, half y, half z, exponent)."""
    material, swatch, tone = INK[ink]
    frame = p.s.bones[bone]["frame"]
    q = orient([[frame[a][k] for k in ((0, 1, 2) if axis == "z" else (1, 2, 0))] for a in "uvw"])
    placed = [(*p.local(bone, part[:3]), *part[3:]) for part in sections]
    p._loft(id, bone, placed, q, swatch, tone, z, "body", ALL)
    p.add(soft(id, bone, material, swatch, placed, rot=q, tone=tone))


def gable(a, b, lo, hi, bow=0.0):
    """🏠 The front outline of a roof layer from the lateral station a to b between two ridge heights, its upper edge bowed."""
    at = lambda z, ridge: ridge - FALL * abs(z)
    peak = [(0.0, lo, K)] if a < 0 < b else []
    crest = [(b * .5, at(b * .5, hi) + bow), (0.0, hi, K), (a * .5, at(a * .5, hi) - bow)] if a < 0 < b else [((a + b) / 2, at((a + b) / 2, hi) + bow)]
    return [(a, at(a, lo), K), *peak, (b, at(b, lo), K), (b, at(b, hi), K), *crest, (a, at(a, hi), K)]


def slope(p, id, ink, outline, z, side, ridge, proud, role="texture"):
    """🌧️ A wash on one roof plane: drawn in plan (x, z) and laid as a plate on the pitch, `side` 1 for the left plane and -1 for the right one."""
    material, swatch, tone = INK[ink]
    p.s.glaze(P_, id, "roof", outline, swatch, tone, z)
    run = math.cos(math.radians(LEAN))
    p.add(cut(f"{id}-p", "roof", material, swatch, [(w / run, x) for x, w in rounded(outline)], "zx", -.002, proud, role=role, tone=tone, transform=move((0, ridge - 1.25, 0), turn("u", side * LEAN))))


def twins(p):
    """👯 A paper twin in the elevation, at the height of the roof, for every wash of the roof that only the plan shows, so that the roof covers the raised guard."""
    known = {shape["id"] for shape in p.s.views[E_]}
    for shape in list(p.s.views[P_]):
        if shape["bone"] == "roof" and shape["id"] not in known:
            p.s.glaze(E_, shape["id"], "roof", [(.04, 1.41, K), (.04, 1.425, K), (.055, 1.425, K), (.055, 1.41, K)], "paper", .95, .05, curve=False)


def s50(p):
    s = p.s
    s.ground(F_, "ground", ROOT, [(-.66, .0), (-.2, .01), (.3, .006), (.72, .0), (.78, -.016), (.2, -.03), (-.4, -.026), (-.64, -.014)])
    s.ground(E_, "ground", ROOT, [(-.2, .0), (.0, .01), (.2, .006), (.42, .0), (.46, -.016), (.2, -.03), (-.05, -.026), (-.18, -.014)])
    s.ground(P_, "ground", ROOT, [(.0, -.58), (.17, -.585), (.21, -.5), (.2, -.1), (.21, .3), (.26, .1), (.275, -.4), (.24, -.63), (.08, -.645)])

    for name, a, b, lean in (("l", .255, .555, .004), ("r", -.555, -.255, -.003)):
        mass(p, F_, f"pad-{name}", f"footing-{name}", "pad", [(a, 0, K), (a + .003, .022, K), ((a + b) / 2, .025), (b, .021, K), (b, 0, K)], .5, -.15, .3)
        touch(p, F_, f"pad-shade-{name}", f"footing-{name}", "pad-dark", [(b - .12, .002), (b - .008, .002, K), (b - .008, .018, K), (b - .05, .012)], .6, .15)
        flat(p, P_, f"pad-{name}", f"footing-{name}", "pad", [(-.15, a, K), (-.152, (a + b) / 2), (-.15, b, K), (.15, b, K), (.151, (a + b) / 2), (.15, a, K)], .5)
        c = (a + b) / 2
        mass(p, F_, f"post-{name}", f"post-{name}", "wood", [(c - .045, .04, K), (c - .045 + lean, .6), (c - .045, 1.555 - FALL * abs(c - .045), K), (c + .045, 1.555 - FALL * abs(c + .045), K), (c + .045 + lean, .7), (c + .045, .04, K)], 1, -.045, .09)
        touch(p, F_, f"post-shade-{name}", f"post-{name}", "wood-dark", [(c + .012, .24), (c + .036, .22, K), (c + .036 + lean, .7), (c + .036, 1.24, K), (c + .02, 1.22), (c + .026, .9), (c + .018, .55)], 1.2, .045)
        touch(p, F_, f"post-warm-{name}", f"post-{name}", "wood-warm", [(c - .036, .3), (c - .006, .28), (c + .002, .42), (c - .012, .56), (c - .034, .5)], 1.1, .045, .003)
        s.pencil(F_, f"post-check-{name}", f"post-{name}", [(c - .016, .66), (c - .01, .84), (c - .018, 1.08)], 1.3)
        p.add(slab(f"shoe-foot-{name}", f"post-{name}", GR, NP, (.03, .1, .058), (.031, 0, 0), tone=.7, round=.004), slab(f"shoe-back-{name}", f"post-{name}", GR, UP, (.165, .008, .058), (.122, .049, 0), tone=.7, round=.003))
        mass(p, F_, f"shoe-{name}", f"post-{name}", "zinc", [(c - .03, .022, K), (c - .031, .2, K), (c + .03, .203, K), (c + .031, .022, K)], 1.4, .045, .01, role="texture")
        touch(p, F_, f"shoe-rust-{name}", f"post-{name}", "rust", [(c - .006, .165), (c + .014, .17), (c + .02, .13), (c + .014, .07), (c + .004, .045), (c - .002, .1)], 1.5, .055)
    touch(p, F_, "algae", "post-r", "algae", [(-.448, .05), (-.438, .05), (-.44, .16), (-.436, .27), (-.446, .3), (-.449, .16)], 1.45, .045, .006)

    holes = [[(-.334, .535, K), (-.336, .65), (-.334, .756, K), (.06, .758, K), (.061, .64), (.06, .534, K)], [(-.335, .788, K), (-.334, 1.006, K), (.06, 1.007, K), (.059, .787, K)], [(-.335, 1.037, K), (-.334, 1.13), (-.335, 1.218, K), (.06, 1.219, K), (.061, 1.12), (.06, 1.036, K)],
             [(.091, .535, K), (.09, .7), (.091, .864, K), (.336, .865, K), (.337, .69), (.336, .534, K)], [(.091, .894, K), (.09, 1.05), (.091, 1.218, K), (.336, 1.219, K), (.337, 1.05), (.336, .893, K)]]
    mass(p, F_, "carcass", "cabinet", "wood", [(-.36, .528, K), (-.362, .9), (-.36, 1.25, K), (0, 1.252), (.36, 1.25, K), (.362, .9), (.36, .528, K), (0, .526)], 2, -.085, .185, holes=holes)
    plate(p, F_, "back", "cabinet", "wood", [(-.36, .528, K), (-.36, 1.25, K), (.36, 1.25, K), (.36, .528, K)], -.1, .008, role="body", curve=False)
    plate(p, F_, "lining", "cabinet", "void", [(-.35, .53, K), (-.35, 1.24, K), (.35, 1.24, K), (.35, .53, K)], -.092, .012, curve=False)
    s.glaze(F_, "void-logs", "cabinet", [(-.33, .54, K), (-.33, .75, K), (.055, .752, K), (.055, .54, K)], NT, .6, 1.2, curve=False)
    s.glaze(F_, "void-top", "cabinet", [(-.33, 1.042, K), (-.332, 1.13), (-.33, 1.213, K), (.055, 1.214, K), (.055, 1.042, K)], NT, .6, 1.2, curve=False)
    touch(p, F_, "void-core", "cabinet", "core", [(-.325, 1.21, K), (-.05, 1.212), (.052, 1.21, K), (.052, 1.07), (.02, 1.12), (-.04, 1.165), (-.19, 1.175)], 1.25, -.08, .006)
    s.pencil(F_, "cobweb", "cabinet", [(-.325, 1.13), (-.27, 1.16), (-.235, 1.21)], 1.3)
    s.pencil(F_, "straw", "cabinet", [(-.2, 1.045), (-.13, 1.058), (-.08, 1.047)], 1.3)
    s.glaze(F_, "side-shade", "cabinet", [(.345, .56), (.356, .56, K), (.356, 1.2, K), (.342, 1.18), (.347, .9)], NT, .62, 2.1)
    s.glaze(F_, "eave-cool", "cabinet", [(-.355, 1.249, K), (.355, 1.249, K), (.355, 1.226), (.0, 1.232), (-.355, 1.228)], SB, .75, 3.2)

    logs = ((-.235, .632, [.1, .097, .103, .099, .096, .101, .098, .102]), (-.036, .624, [.094, .096, .091, .095, .093, .089, .095, .092]))
    for i, (c, y, radii) in enumerate(logs):
        mass(p, F_, f"log-{i}", "fill-logs", "log", ring(c, y, radii), 1.5, -.07, .15, paper=2, curve=True)
        r = radii[0]
        touch(p, F_, f"log-shade-{i}", "fill-logs", "log-dark", [(c - .03, y - r * .9), (c + .04, y - r * .84), (c + r * .84, y - .03), (c + r * .86, y + .03), (c + r * .5, y - .028), (c + .012, y - r * .56)], 1.6, .08)
        s.pencil(F_, f"log-ring-{i}", "fill-logs", ring(c - .006, y + .004, [r * k for k in (.52, .47, .55, .5, .46, .53)]), 1.65, closed=True)
    s.pencil(F_, "log-check", "fill-logs", [(-.24, .64), (-.268, .685), (-.282, .722)], 1.7)
    dabs(p, "log-drill", "fill-logs", "drill", [(-.284, .642, .009), (-.215, .686, .008), (-.196, .626, .009), (-.24, .582, .008), (-.07, .652, .008), (-.014, .668, .009), (.0, .608, .008), (-.05, .592, .009)], 1.8, .083)
    dabs(p, "log-loam", "fill-logs", "loam", [(-.268, .598, .011), (-.036, .632, .011)], 1.85, .083)

    mass(p, F_, "block", "fill-block", "log", [(-.33, .79, K), (-.329, 1.0, K), (-.13, 1.003), (.054, 1.0, K), (.055, .79, K)], 1.5, -.07, .15)
    touch(p, F_, "block-shade", "fill-block", "log-dark", [(-.31, .797, K), (.047, .796, K), (.049, .9, K), (.0, .858), (-.07, .848), (-.13, .822), (-.22, .818)], 1.6, .08)
    s.pencil(F_, "block-check", "fill-block", [(-.32, .87), (-.2, .876), (-.1, .864), (-.02, .872)], 1.7)
    dabs(p, "block-drill", "fill-block", "drill", [(-.296, .966, .009), (-.232, .972, .008), (-.166, .962, .01), (-.034, .97, .009), (-.264, .918, .008), (-.128, .92, .009), (-.066, .914, .008), (-.292, .83, .009), (-.226, .838, .009), (-.158, .828, .008), (.012, .934, .008)], 1.8, .083)
    dabs(p, "block-loam", "fill-block", "loam", [(-.1, .966, .011), (-.196, .92, .011), (-.092, .84, .012), (-.002, .84, .011)], 1.85, .083)

    for i, (y, high, chip) in enumerate(((.537, .104, 0), (.647, .104, 0), (.757, .104, 1))):
        outline = [(.096, y, K), (.095, y + high, K), (.3, y + high + .002, K), (.331, y + high - .03 * chip, K), (.332, y, K)]
        windows = [[(a, b, K), (a + .001, b + .028, K), (a + .034, b + .029, K), (a + .033, b, K)] for b in (y + .018, y + .06) for a in (.109, .163, .217, .271)]
        s.wash(F_, f"brick-{i}", "fill-bricks", outline, BS, (.62, .74, .66)[i], 1.5, curve=False)
        s.wash(F_, f"brick-holes-{i}", "fill-bricks", windows[0], SE, .5, 1.6, role="texture", curve=False, holes=windows[1:])
        plate(p, F_, f"brick-{i}", "fill-bricks", "brick", outline, -.035, .115, role="body", holes=windows, curve=False)
    plate(p, F_, "brick-deep", "fill-bricks", "brick-dark", [(.1, .54, K), (.1, .855, K), (.328, .85, K), (.328, .54, K)], .02, .006, curve=False)
    s.glaze(F_, "brick-light", "fill-bricks", [(.1, .86, K), (.2, .86), (.17, .82), (.11, .8)], BP, .8, 1.55)

    case = [[(.108, .908, K), (.107, 1.196, K), (.32, 1.197, K), (.321, .907, K)]]
    mass(p, F_, "case", "reed-box", "wood-warm", [(.094, .894, K), (.093, 1.05), (.094, 1.211, K), (.333, 1.212, K), (.335, 1.05), (.333, .893, K)], 1.5, -.08, .16, holes=case)
    s.glaze(F_, "case-void", "reed-box", [(.11, 1.06, K), (.11, 1.193, K), (.318, 1.194, K), (.318, 1.06, K)], NT, .6, 1.3, curve=False)
    plate(p, F_, "case-back", "reed-box", "void", [(.1, .9, K), (.1, 1.205, K), (.328, 1.205, K), (.328, .9, K)], -.08, .012, curve=False)
    bundle = [(.111, .911, K), (.11, 1.052, K), (.135, 1.07), (.165, 1.056), (.195, 1.076), (.225, 1.06), (.258, 1.073), (.29, 1.055), (.318, 1.062, K), (.318, .911, K)]
    mass(p, F_, "reed", "reed-box", "reed", bundle, 1.6, -.068, .142, paper=1, curve=True)
    touch(p, F_, "reed-shade", "reed-box", "reed-dark", [(.18, .917), (.311, .917, K), (.311, 1.045, K), (.29, .99), (.255, .955), (.21, .94)], 1.7, .074)
    dabs(p, "reed-stems", "reed-box", "stem", [(.13, 1.04, .008), (.156, 1.02, .008), (.184, 1.046, .008), (.21, 1.018, .008), (.238, 1.044, .008), (.266, 1.02, .008), (.296, 1.04, .008), (.128, .99, .008), (.176, .984, .008), (.222, .978, .008), (.27, .978, .008), (.146, .95, .008), (.196, .944, .008), (.298, .958, .008), (.246, .936, .008)], 1.8, .077, modelled=11)
    dabs(p, "reed-loose", "reed-box", "reed-dark", [(.15, 1.082, .011), (.212, 1.086, .01), (.282, 1.08, .011)], 1.75, .074, .003)
    for i, (z, y, a, b) in enumerate(((.15, 1.082, .02, .156), (.212, 1.086, .04, .152), (.282, 1.08, .012, .148))):
        p.add(stroke(f"stem-{i}", "reed-box", RD, YO, (a - .16, y - .891, z - .214), (b - .16, y - .891, z - .214), .009, .008, tone=.6))

    for i, (x, y, z, rx, ry, rz) in enumerate(((.035, 1.062, -.255, .03, .024, .025), (.05, 1.06, -.115, .024, .023, .036), (.0, 1.061, -.015, .03, .024, .025))):
        s.wash(F_, f"cone-{i}", "fill-cones", ring(z, y, [rz, rz * .93, rz * 1.04, rz * .9, rz * 1.02, rz * .95], ry / rz), BS, .65, 1.5)
        p.add(blob(f"cone-{i}", "fill-cones", PC, BS, (x, y - 1.034, z + .138), (rx, ry, rz), tone=.6), blob(f"cone-shade-{i}", "fill-cones", PC, SE, (x + .008, y - 1.042, z + .146), (rx * .85, ry * .72, rz * .78), role="texture", tone=.45))
    s.wash(F_, "cone-shade", "fill-cones", ring(-.247, 1.053, [.014, .012, .015, .011, .013], .8), SE, .5, 1.6, role="texture", holes=[ring(-.1, 1.051, [.02, .017, .021, .016, .019], .7), ring(-.007, 1.053, [.014, .012, .015, .011, .013], .8)])

    mass(p, F_, "floor", "cabinet", "new", [(-.36, .5, K), (-.361, .528, K), (0, .53), (.36, .527, K), (.36, .5, K), (0, .498)], 2.2, -.1, .2)
    touch(p, F_, "floor-shade", "cabinet", "new-dark", [(.05, .505), (.352, .504, K), (.352, .522, K), (.2, .516)], 2.3, .1)

    face = [(-.36, 1.252, K), (-.36, 1.341, K), (-.18, 1.448), (0, 1.555, K), (.18, 1.448), (.36, 1.341, K), (.36, 1.252, K), (0, 1.25)]
    mass(p, F_, "gable", "cabinet", "wood", face, 3, .08, .02)
    plate(p, F_, "gable-rear", "cabinet", "wood", face, -.1, .02, role="body", curve=False)
    plate(p, F_, "rear-shade", "cabinet", "wood-dark", [(-.35, .54, K), (-.352, 1.18, K), (-.318, 1.02), (-.29, .8), (-.2, .66), (-.02, .59), (.2, .565), (.24, .54)], -.104, .004)
    plate(p, F_, "rear-warm", "cabinet", "wood-warm", [(.33, .62), (.335, .86), (.27, .98), (.2, .9), (.215, .74), (.27, .63)], -.103, .003)
    for i, (z, lo, hi) in enumerate(((-.14, .72, 1.16), (.1, .64, 1.2))):
        p.add(stroke(f"rear-joint-{i}", "cabinet", LW, "graphite", (-.101, lo - .5, z), (-.101, hi - .5, z + .004), .003, .003, role="detail", tone=.35))
    touch(p, F_, "gable-shade", "cabinet", "wood-dark", [(.03, 1.528), (.2, 1.428), (.35, 1.338, K), (.35, 1.275), (.31, 1.3), (.22, 1.36), (.1, 1.435)], 3.1, .1)
    touch(p, F_, "gable-stain", "cabinet", "wood-warm", [(-.33, 1.345), (-.24, 1.395), (-.22, 1.34), (-.235, 1.28), (-.27, 1.31), (-.3, 1.262), (-.335, 1.29)], 3.1, .1)
    for i, (z, lo, hi) in enumerate(((-.12, 1.3, 1.385), (0, 1.345, 1.455), (.12, 1.29, 1.37))):
        touch(p, F_, f"slot-{i}", "cabinet", "core", [(z - .008, lo, K), (z - .009, hi, K), (z + .008, hi + .004, K), (z + .009, lo - .002, K)], 3.3, .1, .005)
    s.pencil(F_, "gable-grain", "cabinet", [(-.2, 1.275), (0, 1.281), (.2, 1.273)], 3.3)

    wires = [("wire-v0", [(-.205, .53), (-.202, .8), (-.206, 1.03), (-.222, 1.072)]), ("wire-v1", [(-.09, .53), (-.092, .8), (-.09, 1.0), (-.07, 1.03)]), ("wire-v2", [(.025, .53), (.022, .85), (.026, 1.21)]), ("wire-v3", [(.13, .53), (.133, .85), (.13, 1.21)]), ("wire-v4", [(.23, .53), (.228, .85), (.231, 1.21)]),
             ("wire-h0", [(-.32, .64), (0, .643), (.32, .638)]), ("wire-h1", [(-.32, .77), (0, .768), (.32, .772)]), ("wire-h2", [(-.32, .9), (0, .903), (.32, .899)]), ("wire-h3", [(-.32, 1.02), (-.27, 1.024), (-.24, 1.01)]), ("wire-h4", [(-.05, 1.035), (.1, 1.024), (.32, 1.03)]), ("wire-h5", [(-.02, 1.128), (.1, 1.122), (.32, 1.126)])]
    for name, points in wires:
        p.branch(name, "guard", "wire", (1.7, 5.8, 1.1), *((.11, y, z, .0028) for z, y in points))
    p.cloud("guard-r", "guard", "guard", (1.8, 6, 1.2), (.11, .52, -.325, .01, .015, 8), (.11, .85, -.327, .01, .0155, 8), (.11, 1.225, -.325, .01, .015, 8))
    p.cloud("guard-l", "guard", "guard", (1.75, 6, 1.2), (.11, .52, .325, .01, .015, 8), (.11, .9, .327, .01, .015, 8), (.11, 1.225, .325, .01, .0155, 8))
    bar(p, "guard-low", "guard", "guard", (1.85, 6.1, 1.3), "z", (.11, .53, -.34, .0105, .015, 8), (.11, .527, .02, .0105, .0155, 8), (.11, .53, .34, .0105, .015, 8))
    bar(p, "guard-top", "guard", "guard", (1.85, 6.1, 1.3), "z", (.11, 1.22, -.34, .0105, .015, 8), (.11, 1.222, -.05, .0105, .015, 8), (.11, 1.22, .34, .0105, .0155, 8))
    p.cloud("guard-l-shade", "guard", "guard-dark", (1.76, 6.2, 1.25), (.118, .56, .331, .006, .003, 4), (.118, .8, .331, .006, .007, 4), (.118, 1.1, .333, .006, .004, 4))
    bar(p, "guard-low-shade", "guard", "guard-dark", (1.86, 6.2, 1.35), "z", (.118, .521, .0, .006, .002, 4), (.118, .523, .18, .006, .007, 4), (.118, .523, .33, .006, .006, 4))
    pool(p, {"guard-l-shade", "guard-low-shade", *(name for name, _ in wires)})

    mass(p, F_, "roof-board", "roof", "bare", gable(-.53, .53, 1.555, 1.579, .002), 7, -.13, .31, paper=1)
    s.glaze(F_, "roof-board-shade", "roof", gable(.06, .52, 1.556, 1.569), BS, .65, 7.1)
    s.wash(F_, "felt-rear", "roof", gable(-.53, -.25, 1.579, 1.598, .002), NP, .8, 6.8, role="texture", curve=False)
    felt = gable(-.26, .53, 1.579, 1.6, -.002)
    s.wash(F_, "felt-front", "roof", felt, NP, .8, 7.2, curve=False)
    s.glaze(F_, "felt-front-shade", "roof", gable(-.02, .525, 1.581, 1.597), NT, .6, 7.3)
    s.pencil(F_, "felt-shred", "roof", [(-.26, 1.43), (-.29, 1.412), (-.3, 1.386)], 7.4)
    plate(p, F_, "felt-l", "roof", "felt", gable(.0, .53, 1.579, 1.6, -.002), -.13, .31, role="body", curve=False)
    plate(p, F_, "felt-r", "roof", "felt", gable(-.53, .0, 1.579, 1.6, .002), -.13, .215, role="body", curve=False)
    plate(p, F_, "felt-r-front", "roof", "felt", gable(-.26, .0, 1.579, 1.6), .085, .095, role="body", curve=False)

    s.wash(E_, "pad-r", "footing-r", [(-.15, 0, K), (-.149, .023, K), (0, .025), (.15, .022, K), (.15, 0, K)], NP, .85, .5, curve=False)
    touch(p, E_, "pad-shade", "footing-r", "pad-dark", [(.03, .002), (.142, .002, K), (.142, .018, K), (.09, .012)], .6, -.555)
    flat(p, E_, "case", "reed-box", "wood-warm", [(-.08, .894, K), (-.08, 1.211, K), (.08, 1.211, K), (.08, .893, K)], 1.0)
    s.glaze(E_, "case-shade", "reed-box", [(.01, .9), (.073, .9, K), (.073, 1.15, K), (.055, 1.02)], BS, .6, 1.1)
    flat(p, E_, "cabinet-side", "cabinet", "wood", [(-.1, .528, K), (-.102, .9), (-.1, 1.255, K), (.1, 1.255, K), (.101, .9), (.1, .528, K)], 3, paper=2)
    touch(p, E_, "cabinet-side-shade", "cabinet", "wood-dark", [(.055, .56), (.092, .545, K), (.093, 1.2, K), (.07, 1.18), (.076, .9), (.062, .7)], 3.1, -.36)
    touch(p, E_, "cabinet-side-warm", "cabinet", "wood-warm", [(-.092, .56), (-.055, .55), (-.05, .7), (-.066, .86), (-.09, .82)], 3.1, -.36)
    flat(p, E_, "floor", "cabinet", "new", [(-.1, .5, K), (-.1, .529, K), (.1, .527, K), (.1, .5, K)], 3.2, paper=1)
    s.glaze(E_, "floor-shade", "cabinet", [(.0, .505), (.094, .504, K), (.094, .523, K), (.05, .516)], YO, .7, 3.3)
    flat(p, E_, "post-r", "post-r", "wood", [(-.045, .04, K), (-.048, .6), (-.045, 1.27, K), (.045, 1.27, K), (.043, .7), (.045, .04, K)], 4, paper=1)
    touch(p, E_, "post-side-shade", "post-r", "wood-dark", [(.01, .14), (.036, .06, K), (.035, .7), (.037, 1.235, K), (.02, 1.21), (.027, .9), (.016, .5)], 4.1, -.45)
    touch(p, E_, "post-side-warm", "post-r", "wood-warm", [(-.038, .26), (-.012, .24), (-.004, .4), (-.018, .6), (-.036, .52)], 4.1, -.45, .003)
    s.pencil(E_, "post-check-0", "post-r", [(-.02, .7), (-.014, .92), (-.022, 1.14)], 4.2)
    for i, x in enumerate((-.054, .045)):
        s.wash(E_, f"shoe-side-{i}", "post-r", [(x, .022, K), (x, .2, K), (x + .009, .2, K), (x + .009, .022, K)], UP, .85, 3.9, role="texture", curve=False)
    s.wash(E_, "shoe-foot", "post-r", [(-.05, .022, K), (-.05, .042, K), (.05, .042, K), (.05, .022, K)], NP, .85, 3.8, role="texture", curve=False)
    touch(p, E_, "algae-side", "post-r", "algae", [(-.042, .05), (-.02, .048), (-.022, .1), (-.034, .17), (-.043, .13)], 4.2, -.45, .005)
    p.add(cut("post-l-side", "post-l", LW, NT, [(.14, -.01), (.06, -.036), (.7, -.035), (1.235, -.037), (1.21, -.02), (.9, -.027), (.5, -.016)], "xy", .045, .049, role="texture", tone=.62),
          cut("cabinet-l-side", "cabinet", LW, NT, [(.055, .06), (.092, .045), (.093, .7), (.07, .68), (.076, .4), (.062, .2)], "xy", .36, .364, role="texture", tone=.62))

    slant = [(-.13, 1.245, K), (-.131, 1.42), (-.13, 1.579, K), (.18, 1.579, K), (.181, 1.42), (.18, 1.243, K)]
    flat(p, E_, "roof-board", "roof", "bare", slant, 5, paper=2)
    torn = [(-.13, 1.262, K), (-.132, 1.42), (-.13, 1.6, K), (.03, 1.602), (.18, 1.6, K), (.181, 1.446, K), (.15, 1.44), (.12, 1.45), (.092, 1.44, K), (.086, 1.36), (.093, 1.3), (.085, 1.262, K)]
    flat(p, E_, "felt-r", "roof", "felt", torn, 5.1, paper=2)
    s.glaze(E_, "felt-r-shade", "roof", [(-.08, 1.272), (.076, 1.27, K), (.082, 1.36), (.084, 1.45), (.172, 1.456, K), (.172, 1.56, K), (.12, 1.5), (.05, 1.42), (.0, 1.33)], NT, .62, 5.2)
    s.glaze(E_, "roof-bare-shade", "roof", [(.13, 1.255), (.172, 1.255, K), (.172, 1.41, K), (.152, 1.34)], BS, .65, 5.2)
    s.glaze(E_, "sheen", "roof", [(-.118, 1.42), (-.108, 1.57), (-.05, 1.588), (-.096, 1.54)], SB, .8, 5.2)
    s.glaze(E_, "moss-r", "roof", [(-.126, 1.268), (-.07, 1.27), (-.082, 1.3), (-.1, 1.296), (-.112, 1.33), (-.127, 1.32)], SG, .7, 5.3)
    s.pencil(E_, "ridge-line", "roof", [(-.12, 1.56), (.02, 1.558), (.17, 1.562)], 5.4)
    s.pencil(E_, "board-gap", "roof", [(.1, 1.335), (.14, 1.332), (.176, 1.336)], 5.4)

    flat(p, P_, "case", "reed-box", "wood-warm", [(-.08, .094, K), (-.08, .334, K), (.08, .334, K), (.08, .094, K)], .9)
    s.glaze(P_, "reed", "reed-box", [(-.068, .108, K), (-.068, .32, K), (.074, .32, K), (.074, .108, K)], YO, .7, 1.0, curve=False)
    for name, a, b in (("roof-l", .0, .53), ("felt-r", -.53, .0)):
        outline = [(-.13, a, K), (-.132, (a + b) / 2), (-.13, b, K), (.18, b, K), (.181, (a + b) / 2), (.18, a, K)]
        if name == "felt-r":
            for i in range(2): s.glaze(P_, f"roof-board-paper{i}", "roof", outline, "paper", .95, 4.9 + .01 * i, curve=False)
            s.wash(P_, "roof-board", "roof", outline, BP, .85, 5, curve=False)
            outline = [(-.13, -.53, K), (-.132, -.26), (-.13, 0, K), (.18, 0, K), (.181, -.26, K), (.15, -.268), (.12, -.255), (.092, -.266, K), (.086, -.36), (.094, -.44), (.085, -.53, K)]
        flat(p, P_, name, "roof", "felt", outline, 5.1, paper=2)
    slope(p, "felt-r-shade", "felt-dark", [(-.07, -.518, K), (.074, -.518, K), (.078, -.4), (.078, -.25), (.17, -.246, K), (.17, -.03, K), (.11, -.1), (.05, -.2), (-.01, -.36)], 5.2, -1, 1.6, .004)
    slope(p, "felt-l-shade", "felt-dark", [(.02, .02), (.17, .016, K), (.17, .5, K), (.13, .4), (.1, .24), (.05, .12)], 5.2, 1, 1.6, .004)
    slope(p, "roof-bare-shade", "bare-dark", [(.13, -.522), (.173, -.522, K), (.173, -.29, K), (.15, -.4)], 5.2, -1, 1.579, .004)
    slope(p, "sheen-l", "sheen", [(-.12, .08), (-.1, .06), (-.08, .22), (-.092, .4), (-.114, .42), (-.108, .24)], 5.2, 1, 1.6, .003)
    slope(p, "moss-l", "moss", [(-.124, .44), (-.09, .46), (-.1, .49), (-.06, .505), (-.07, .524), (-.124, .524, K)], 5.3, 1, 1.6, .007)
    slope(p, "moss-r", "moss", [(-.124, -.524, K), (-.08, -.524), (-.09, -.49), (-.112, -.47), (-.124, -.45)], 5.3, -1, 1.6, .007)
    s.pencil(P_, "ridge-0", "roof", [(-.128, .06), (.03, .064), (.178, .06)], 5.4)
    s.pencil(P_, "ridge-1", "roof", [(-.128, -.06), (.02, -.064), (.178, -.06)], 5.4)
    for i, (x, z, r) in enumerate(((.02, .34, .02), (-.05, -.2, .018), (.05, .2, .014))):
        s.pencil(P_, f"lichen-{i}", "roof", ring(x, z, [r, r * .85, r * 1.1, r * .92, r * 1.02]), 5.4, closed=True)
    s.pencil(P_, "nail-line", "roof", [(.105, -.4), (.14, -.396), (.176, -.4)], 5.4)
    twins(p)


def s100(p):
    s = p.s
    s.ground(F_, "ground", ROOT, [(-.68, .0), (-.1, .016), (.4, .01), (.76, .0), (.84, -.03), (.2, -.05), (-.4, -.044), (-.66, -.026)])
    s.ground(E_, "ground", ROOT, [(-.22, .0), (.0, .016), (.24, .01), (.46, .0), (.52, -.03), (.2, -.05), (-.08, -.044), (-.2, -.026)])
    s.ground(P_, "ground", ROOT, [(.0, -.585), (.18, -.59), (.21, -.45), (.21, .28), (.28, .05), (.3, -.45), (.25, -.66), (.06, -.68)])

    for name, a, b in (("l", .255, .555), ("r", -.555, -.255)):
        mass(p, F_, f"pad-{name}", f"footing-{name}", "pad", [(a, 0, K), (a + .004, .036, K), (b, .034, K), (b, 0, K)], .5, -.15, .3)
        flat(p, P_, f"pad-{name}", f"footing-{name}", "pad", [(-.15, a, K), (-.151, b, K), (.15, b, K), (.15, a, K)], .5)
        c = (a + b) / 2
        mass(p, F_, f"post-{name}", f"post-{name}", "wood", [(c - .046, .036, K), (c - .042, .6), (c - .046, 1.545 - FALL * abs(c - .046), K), (c + .046, 1.545 - FALL * abs(c + .046), K), (c + .049, .7), (c + .046, .036, K)], 1, -.046, .092)
        touch(p, F_, f"post-shade-{name}", f"post-{name}", "wood-dark", [(c - .004, .24), (c + .036, .23, K), (c + .038, .7), (c + .036, 1.22, K), (c + .008, 1.17), (c + .016, .7)], 1.2, .046, .009)
        mass(p, F_, f"shoe-{name}", f"post-{name}", "zinc", [(c - .034, .034, K), (c - .032, .2, K), (c + .034, .205, K), (c + .032, .034, K)], 1.4, .046, .014, role="texture")
    touch(p, F_, "shoe-rust", "post-l", "rust", [(.39, .17), (.42, .18), (.43, .12), (.418, .05), (.4, .07)], 1.5, .06, .008)

    holes = [[(-.32, .55, K), (-.322, .65), (-.32, .75, K), (.05, .752, K), (.05, .548, K)], [(-.32, .788, K), (-.32, 1.0, K), (.05, 1.002, K), (.05, .787, K)], [(-.32, 1.04, K), (-.322, 1.12), (-.32, 1.2, K), (.05, 1.202, K), (.05, 1.038, K)], [(.09, .55, K), (.09, .855, K), (.32, .857, K), (.322, .7), (.32, .548, K)], [(.09, .895, K), (.09, 1.2, K), (.32, 1.202, K), (.322, 1.05), (.32, .893, K)]]
    mass(p, F_, "carcass", "cabinet", "wood", [(-.36, .535, K), (-.363, .9), (-.36, 1.25, K), (.36, 1.25, K), (.363, .9), (.36, .535, K)], 2, -.07, .17, holes=holes)
    plate(p, F_, "back", "cabinet", "wood", [(-.36, .535, K), (-.36, 1.25, K), (.36, 1.25, K), (.36, .535, K)], -.1, .015, role="body", curve=False)
    plate(p, F_, "lining", "cabinet", "void", [(-.34, .54, K), (-.34, 1.23, K), (.34, 1.23, K), (.34, .54, K)], -.085, .02, curve=False)
    s.glaze(F_, "void-logs", "cabinet", [(-.312, .56, K), (-.312, .742, K), (.042, .744, K), (.042, .56, K)], NT, .6, 1.2, curve=False)
    s.glaze(F_, "void-top", "cabinet", [(-.312, 1.048, K), (-.312, 1.192, K), (.042, 1.194, K), (.042, 1.048, K)], NT, .62, 1.2, curve=False)
    touch(p, F_, "void-core", "cabinet", "core", [(-.3, 1.186, K), (.036, 1.188, K), (.036, 1.08), (-.02, 1.13), (-.15, 1.152)], 1.25, -.065, .01)

    for i, (c, y, radii) in enumerate(((-.226, .642, [.094, .09, .096, .092, .089, .095, .091, .094]), (-.044, .636, [.088, .09, .085, .089, .087, .084, .089, .086]))):
        mass(p, F_, f"log-{i}", "fill-logs", "log", ring(c, y, radii), 1.5, -.065, .15, paper=2, curve=True)
        touch(p, F_, f"log-shade-{i}", "fill-logs", "log-dark", [(c - .026, y - .078), (c + .04, y - .07), (c + .074, y - .02), (c + .07, y + .032), (c + .036, y - .026), (c + .004, y - .046)], 1.6, .085, .01)
    dabs(p, "log-drill", "fill-logs", "drill", [(-.26, .672, .016), (-.21, .628, .015), (-.066, .666, .016), (-.03, .612, .015)], 1.8, .086, .008)
    mass(p, F_, "block", "fill-block", "log", [(-.313, .794, K), (-.312, .993, K), (.043, .995, K), (.043, .794, K)], 1.5, -.065, .15)
    touch(p, F_, "block-shade", "fill-block", "log-dark", [(-.29, .802, K), (.034, .8, K), (.035, .905, K), (-.03, .862), (-.13, .846), (-.2, .82)], 1.6, .085, .01)
    dabs(p, "block-drill", "fill-block", "drill", [(-.268, .95, .016), (-.19, .958, .015), (-.04, .952, .016), (-.232, .876, .016), (-.122, .9, .015)], 1.8, .086, .008)
    dabs(p, "block-loam", "fill-block", "loam", [(-.114, .955, .018), (-.05, .856, .018)], 1.85, .086, .012)

    stack = [(.097, .557, K), (.096, .85, K), (.276, .852, K), (.314, .822, K), (.314, .557, K)]
    slots = [[(a, b, K), (a, b + .042, K), (a + .074, b + .043, K), (a + .073, b, K)] for b in (.578, .674, .77) for a in (.116, .218)]
    s.wash(F_, "bricks", "fill-bricks", stack, BS, .68, 1.5, curve=False)
    s.wash(F_, "brick-slots", "fill-bricks", slots[0], SE, .5, 1.6, role="texture", curve=False, holes=slots[1:])
    plate(p, F_, "bricks", "fill-bricks", "brick", stack, -.035, .115, role="body", holes=slots, curve=False)
    plate(p, F_, "brick-deep", "fill-bricks", "brick-dark", [(.1, .56, K), (.1, .84, K), (.31, .82, K), (.31, .56, K)], .01, .012, curve=False)

    mass(p, F_, "case", "reed-box", "wood-warm", [(.096, .9, K), (.095, 1.195, K), (.314, 1.197, K), (.315, .899, K)], 1.5, -.08, .16, role="texture", holes=[[(.117, .921, K), (.117, 1.174, K), (.293, 1.175, K), (.293, .921, K)]])
    s.glaze(F_, "case-void", "reed-box", [(.119, 1.06, K), (.119, 1.172, K), (.291, 1.173, K), (.291, 1.06, K)], NT, .62, 1.3, curve=False)
    plate(p, F_, "case-back", "reed-box", "void", [(.1, .905, K), (.1, 1.19, K), (.31, 1.19, K), (.31, .905, K)], -.08, .02, curve=False)
    mass(p, F_, "reed", "reed-box", "reed", [(.119, .923, K), (.118, 1.055, K), (.155, 1.08), (.2, 1.058), (.245, 1.082), (.291, 1.058, K), (.291, .923, K)], 1.6, -.06, .134, paper=1, curve=True)
    touch(p, F_, "reed-shade", "reed-box", "reed-dark", [(.17, .93), (.285, .93, K), (.285, 1.045, K), (.262, .985), (.22, .955)], 1.7, .074, .008)
    dabs(p, "reed-stems", "reed-box", "stem", [(.145, 1.034, .013), (.194, 1.022, .012), (.246, 1.036, .013), (.162, .974, .012)], 1.8, .076, .006)
    dabs(p, "cones", "fill-cones", "cone", [(-.24, 1.074, .034, .85), (-.07, 1.072, .042, .72)], 1.5, .03, .03)
    dabs(p, "cones-shade", "fill-cones", "cone-dark", [(-.23, 1.062, .02, .8), (-.056, 1.062, .024, .7)], 1.6, .05, .016)

    mass(p, F_, "floor", "cabinet", "new", [(-.36, .5, K), (-.36, .536, K), (.36, .535, K), (.36, .5, K), (0, .497)], 2.2, -.1, .2)
    touch(p, F_, "floor-shade", "cabinet", "new-dark", [(.04, .506), (.35, .505, K), (.35, .53, K), (.2, .52)], 2.3, .1, .008)
    face = [(-.36, 1.25, K), (-.36, 1.331, K), (0, 1.545, K), (.36, 1.331, K), (.36, 1.25, K)]
    mass(p, F_, "gable", "cabinet", "wood", face, 3, .07, .03)
    plate(p, F_, "gable-rear", "cabinet", "wood", face, -.1, .03, role="body", curve=False)
    plate(p, F_, "rear-shade", "cabinet", "wood-dark", [(-.345, .55, K), (-.346, 1.12, K), (-.29, .88), (-.18, .69), (.0, .61), (.16, .55)], -.108, .008)
    plate(p, F_, "rear-warm", "cabinet", "wood-warm", [(.32, .64), (.325, .9), (.24, .98), (.19, .8), (.24, .65)], -.106, .006)
    touch(p, F_, "gable-shade", "cabinet", "wood-dark", [(.04, 1.51), (.2, 1.415), (.345, 1.33, K), (.345, 1.265), (.25, 1.32), (.12, 1.41)], 3.1, .1, .008)
    touch(p, F_, "gable-stain", "cabinet", "wood-warm", [(-.33, 1.335), (-.22, 1.395), (-.2, 1.33), (-.24, 1.275), (-.31, 1.27)], 3.1, .1, .008)
    dabs(p, "slots", "cabinet", "core", [(-.1, 1.34, .017, 2.6), (.02, 1.4, .018, 2.9)], 3.3, .1, .009)

    wires = [("wire-v0", [(-.16, .55), (-.156, .8), (-.162, 1.02)]), ("wire-v1", [(.02, .55), (.016, .88), (.02, 1.2)]), ("wire-v2", [(.2, .55), (.203, .88), (.2, 1.2)]), ("wire-h0", [(-.31, .72), (0, .724), (.31, .718)]), ("wire-h1", [(-.31, .89), (0, .886), (.31, .892)]), ("wire-h2", [(-.02, 1.05), (.14, 1.044), (.31, 1.05)])]
    for name, points in wires: p.branch(name, "guard", "wire", (1.7, 5.8, 1.1), *((.108, y, z, .0056) for z, y in points))
    p.cloud("guard-r", "guard", "guard", (1.8, 6, 1.2), (.108, .515, -.322, .015, .018, 8), (.108, .85, -.325, .015, .0185, 8), (.108, 1.235, -.322, .015, .018, 8))
    p.cloud("guard-l", "guard", "guard", (1.75, 6, 1.2), (.108, .515, .322, .015, .018, 8), (.108, .9, .325, .015, .018, 8), (.108, 1.235, .322, .015, .0185, 8))
    bar(p, "guard-low", "guard", "guard", (1.85, 6.1, 1.3), "z", (.108, .533, -.34, .0155, .018, 8), (.108, .53, .02, .0155, .0185, 8), (.108, .533, .34, .0155, .018, 8))
    bar(p, "guard-top", "guard", "guard", (1.85, 6.1, 1.3), "z", (.108, 1.217, -.34, .0155, .018, 8), (.108, 1.22, -.05, .0155, .018, 8), (.108, 1.217, .34, .0155, .0185, 8))
    bar(p, "guard-low-shade", "guard", "guard-dark", (1.86, 6.2, 1.35), "z", (.12, .524, -.02, .01, .003, 4), (.12, .527, .18, .01, .011, 4), (.12, .527, .33, .01, .009, 4))
    pool(p, {"guard-low-shade", *(name for name, _ in wires)})

    mass(p, F_, "roof-board", "roof", "bare", gable(-.53, .53, 1.54, 1.568, .003), 7, -.13, .31, paper=1)
    s.wash(F_, "felt-rear", "roof", gable(-.53, -.25, 1.568, 1.597, .003), NP, .8, 6.8, role="texture", curve=False)
    s.wash(F_, "felt-front", "roof", gable(-.26, .53, 1.568, 1.6, -.003), NP, .8, 7.2, curve=False)
    s.glaze(F_, "felt-front-shade", "roof", gable(-.03, .522, 1.571, 1.594), NT, .6, 7.3)
    plate(p, F_, "felt-l", "roof", "felt", gable(.0, .53, 1.568, 1.6, -.003), -.13, .31, role="body", curve=False)
    plate(p, F_, "felt-r", "roof", "felt", gable(-.53, .0, 1.568, 1.6, .003), -.13, .21, role="body", curve=False)
    plate(p, F_, "felt-r-front", "roof", "felt", gable(-.26, .0, 1.568, 1.6), .08, .1, role="body", curve=False)

    s.wash(E_, "pad-r", "footing-r", [(-.15, 0, K), (-.148, .036, K), (.15, .034, K), (.15, 0, K)], NP, .85, .5, curve=False)
    flat(p, E_, "case", "reed-box", "wood-warm", [(-.08, .9, K), (-.08, 1.196, K), (.08, 1.196, K), (.08, .9, K)], 1.0)
    s.glaze(E_, "case-shade", "reed-box", [(.0, .91), (.07, .908, K), (.07, 1.15, K), (.045, 1.0)], BS, .6, 1.1)
    flat(p, E_, "cabinet-side", "cabinet", "wood", [(-.1, .535, K), (-.103, .9), (-.1, 1.255, K), (.1, 1.255, K), (.101, .9), (.1, .535, K)], 3, paper=2)
    touch(p, E_, "cabinet-side-shade", "cabinet", "wood-dark", [(.052, .57), (.09, .56, K), (.09, 1.19, K), (.054, 1.13), (.062, .85)], 3.1, -.36, .008)
    flat(p, E_, "floor", "cabinet", "new", [(-.1, .5, K), (-.1, .537, K), (.1, .535, K), (.1, .5, K)], 3.2, paper=1)
    flat(p, E_, "post-r", "post-r", "wood", [(-.046, .036, K), (-.049, .6), (-.046, 1.27, K), (.046, 1.27, K), (.043, .7), (.046, .036, K)], 4, paper=1)
    touch(p, E_, "post-side-shade", "post-r", "wood-dark", [(.0, .12), (.037, .07, K), (.034, .7), (.037, 1.2, K), (.008, 1.14), (.014, .6)], 4.1, -.451, .008)
    touch(p, E_, "post-side-warm", "post-r", "wood-warm", [(-.04, .22), (-.008, .2), (-.004, .42), (-.022, .6), (-.04, .52)], 4.1, -.451, .006)
    s.pencil(E_, "post-check", "post-r", [(-.02, .72), (-.014, .92), (-.022, 1.12)], 4.2)
    p.add(cut("post-l-side", "post-l", LW, NT, [(.12, .0), (.07, -.037), (.7, -.034), (1.2, -.037), (1.14, -.008), (.6, -.014)], "xy", .046, .054, role="texture", tone=.62),
          cut("cabinet-l-side", "cabinet", LW, NT, [(.052, .07), (.09, .06), (.09, .69), (.054, .63), (.062, .35)], "xy", .36, .368, role="texture", tone=.62))

    flat(p, E_, "roof-board", "roof", "bare", [(-.13, 1.228, K), (-.13, 1.568, K), (.18, 1.568, K), (.18, 1.226, K)], 5, paper=2)
    flat(p, E_, "felt-r", "roof", "felt", [(-.13, 1.254, K), (-.133, 1.43), (-.13, 1.6, K), (.18, 1.6, K), (.181, 1.442, K), (.13, 1.434), (.083, 1.444, K), (.076, 1.34), (.082, 1.254, K)], 5.1, paper=2)
    s.glaze(E_, "felt-r-shade", "roof", [(-.09, 1.27), (.066, 1.266, K), (.072, 1.45), (.168, 1.454, K), (.168, 1.56, K), (.09, 1.49), (.0, 1.36)], NT, .62, 5.2)
    s.glaze(E_, "roof-bare-shade", "roof", [(.12, 1.242), (.17, 1.24, K), (.17, 1.4, K), (.145, 1.32)], BS, .65, 5.2)
    s.glaze(E_, "moss-r", "roof", [(-.124, 1.262), (-.06, 1.264), (-.08, 1.306), (-.122, 1.33)], SG, .7, 5.3)

    flat(p, P_, "case", "reed-box", "wood-warm", [(-.08, .096, K), (-.08, .314, K), (.08, .314, K), (.08, .096, K)], .9)
    s.glaze(P_, "reed", "reed-box", [(-.06, .12, K), (-.06, .29, K), (.072, .29, K), (.072, .12, K)], YO, .7, 1.0, curve=False)
    flat(p, P_, "roof-l", "roof", "felt", [(-.13, 0, K), (-.133, .27), (-.13, .53, K), (.18, .53, K), (.182, .26), (.18, 0, K)], 5.1, paper=2)
    flat(p, P_, "roof-board", "roof", "bare", [(-.13, -.53, K), (-.13, 0, K), (.18, 0, K), (.18, -.53, K)], 5, paper=2)
    flat(p, P_, "felt-r", "roof", "felt", [(-.13, -.53, K), (-.133, -.27), (-.13, 0, K), (.18, 0, K), (.181, -.26, K), (.13, -.27), (.083, -.256, K), (.076, -.4), (.082, -.53, K)], 5.1, paper=2)
    slope(p, "felt-r-shade", "felt-dark", [(-.08, -.51, K), (.066, -.51, K), (.07, -.24), (.166, -.236, K), (.166, -.05, K), (.09, -.14), (.0, -.34)], 5.2, -1, 1.6, .009)
    slope(p, "felt-l-shade", "felt-dark", [(.0, .03), (.166, .026, K), (.166, .48, K), (.11, .34), (.06, .15)], 5.2, 1, 1.6, .009)
    slope(p, "roof-bare-shade", "bare-dark", [(.12, -.515), (.17, -.515, K), (.17, -.3, K), (.145, -.4)], 5.2, -1, 1.568, .009)
    slope(p, "moss-l", "moss", [(-.12, .42), (-.075, .45), (-.05, .515), (-.12, .518, K)], 5.3, 1, 1.6, .014)
    slope(p, "moss-r", "moss", [(-.12, -.518, K), (-.06, -.516), (-.08, -.47), (-.12, -.44)], 5.3, -1, 1.6, .014)
    s.pencil(P_, "ridge-0", "roof", [(-.126, .064), (.02, .07), (.176, .064)], 5.4)
    s.pencil(P_, "ridge-1", "roof", [(-.126, -.064), (.02, -.07), (.176, -.064)], 5.4)
    twins(p)


def s200(p):
    s = p.s
    s.ground(F_, "ground", ROOT, [(-.7, .0), (.0, .03), (.8, .0), (.92, -.05), (.1, -.1), (-.66, -.05)])
    s.ground(E_, "ground", ROOT, [(-.24, .0), (.1, .03), (.52, .0), (.62, -.05), (.1, -.1), (-.22, -.05)])
    s.ground(P_, "ground", ROOT, [(.0, -.6), (.2, -.6), (.22, -.2), (.22, .26), (.32, .0), (.34, -.5), (.26, -.7), (.04, -.7)])

    for name, a, b in (("l", .255, .555), ("r", -.555, -.255)):
        mass(p, F_, f"pad-{name}", f"footing-{name}", "pad", [(a, 0, K), (a + .008, .06, K), (b - .004, .058, K), (b, 0, K)], .5, -.15, .3, role="texture")
        flat(p, P_, f"pad-{name}", f"footing-{name}", "pad", [(-.15, a, K), (-.15, b, K), (.15, b, K), (.15, a, K)], .5, role="texture")
        c = (a + b) / 2
        mass(p, F_, f"post-{name}", f"post-{name}", "wood", [(c - .05, .058, K), (c - .044, .6), (c - .05, 1.5 - FALL * abs(c - .05), K), (c + .05, 1.5 - FALL * abs(c + .05), K), (c + .055, .65), (c + .05, .058, K)], 1, -.05, .1)
    touch(p, F_, "post-shade", "post-l", "wood-dark", [(.395, .2), (.446, .18, K), (.448, .7), (.446, 1.16, K), (.41, 1.0), (.415, .6)], 1.2, .05, .016)
    plate(p, F_, "post-shade-r", "post-r", "wood-dark", [(-.415, .2), (-.364, .18, K), (-.362, .7), (-.364, 1.16, K), (-.4, 1.0), (-.395, .6)], .05, .016)

    cells = [[(-.295, .575, K), (-.295, .745, K), (.03, .75, K), (.03, .575, K)], [(-.295, .79, K), (-.295, .98, K), (.03, .982, K), (.03, .79, K)], [(-.295, 1.025, K), (-.295, 1.17, K), (.03, 1.172, K), (.03, 1.025, K)], [(.08, .575, K), (.08, .84, K), (.295, .842, K), (.295, .575, K)], [(.08, .885, K), (.08, 1.17, K), (.295, 1.172, K), (.295, .885, K)]]
    house = [(-.355, .5, K), (-.36, .9), (-.355, 1.286, K), (0, 1.5, K), (.355, 1.286, K), (.36, .9), (.355, .5, K), (0, .496)]
    s.wash(F_, "house", "cabinet", house, NP, .85, 2, curve=False)
    plate(p, F_, "house", "cabinet", "wood", house, -.06, .16, role="body", holes=cells, curve=False)
    plate(p, F_, "house-back", "cabinet", "wood", house, -.1, .02, role="body", curve=False)
    plate(p, F_, "rear-shade", "cabinet", "wood-dark", [(-.335, .53, K), (-.337, 1.06, K), (-.25, .8), (-.09, .64), (.12, .53)], -.116, .016)
    plate(p, F_, "lining", "cabinet", "void", [(-.34, .52, K), (-.34, 1.23, K), (.34, 1.23, K), (.34, .52, K)], -.08, .03, curve=False)
    s.glaze(F_, "void", "cabinet", [(-.292, 1.03, K), (-.29, 1.17, K), (.028, 1.172, K), (.03, 1.026, K)], NT, .62, 2.3, curve=False)
    s.glaze(F_, "void-logs", "cabinet", [(-.292, .575, K), (-.292, .74, K), (.03, .744, K), (.03, .575, K)], NT, .62, 2.3, curve=False)
    for i, (c, y, radii) in enumerate(((-.21, .66, [.082, .077, .084, .079, .08, .076]), (-.046, .656, [.075, .078, .073, .077, .074, .076]))):
        mass(p, F_, f"log-{i}", "fill-logs", "log", ring(c, y, radii), 2.5, -.05, .135, role="texture", paper=2, curve=True)
    mass(p, F_, "block", "fill-block", "log", [(-.292, .792, K), (-.29, .978, K), (.028, .98, K), (.03, .792, K)], 2.5, -.05, .135, role="texture", paper=1)
    touch(p, F_, "block-shade", "fill-block", "log-dark", [(-.27, .8, K), (.02, .798, K), (.022, .91, K), (-.05, .866), (-.15, .858), (-.2, .82)], 2.6, .085, .016)
    touch(p, F_, "log-shade", "fill-logs", "log-dark", [(-.08, .595), (-.02, .59), (.02, .64), (.012, .69), (-.02, .65), (-.05, .625)], 2.6, .085, .016)
    mass(p, F_, "bricks", "fill-bricks", "brick", [(.082, .577, K), (.08, .838, K), (.293, .84, K), (.295, .577, K)], 2.5, -.03, .115, role="texture")
    touch(p, F_, "brick-shade", "fill-bricks", "brick-dark", [(.15, .59), (.284, .587, K), (.284, .79, K), (.25, .69), (.21, .63)], 2.6, .085, .016)
    mass(p, F_, "case", "reed-box", "wood-warm", [(.084, .888, K), (.083, 1.167, K), (.291, 1.168, K), (.291, .888, K)], 2.4, -.08, .15, role="texture", holes=[[(.114, .918, K), (.114, 1.138, K), (.262, 1.138, K), (.262, .918, K)]])
    s.glaze(F_, "case-void", "reed-box", [(.114, 1.05, K), (.114, 1.136, K), (.262, 1.137, K), (.262, 1.05, K)], NT, .62, 2.45, curve=False)
    plate(p, F_, "case-back", "reed-box", "void", [(.09, .895, K), (.09, 1.16, K), (.285, 1.16, K), (.285, .895, K)], -.08, .03, curve=False)
    mass(p, F_, "reed", "reed-box", "reed", [(.114, .918, K), (.113, 1.045, K), (.16, 1.07), (.21, 1.048), (.262, 1.062, K), (.262, .918, K)], 2.5, -.05, .115, role="texture", paper=1)
    touch(p, F_, "reed-shade", "reed-box", "reed-dark", [(.16, .924), (.256, .924, K), (.257, 1.03, K), (.22, .965)], 2.6, .065, .014)

    mass(p, F_, "floor", "cabinet", "new", [(-.355, .492, K), (-.355, .515, K), (.355, .515, K), (.355, .492, K)], 2.2, -.1, .2, role="texture")
    for name, z in (("guard-r", -.32), ("guard-l", .32)):
        p.cloud(name, "guard", "guard", (1.8, 6, 1.2), (.1, .51, z, .03, .028, 7), (.1, .86, z * 1.012, .03, .029, 7), (.1, 1.235, z, .03, .028, 7))
    for name, y in (("guard-low", .54), ("guard-top", 1.205)):
        bar(p, name, "guard", "guard", (1.85, 6.1, 1.3), "z", (.1, y, -.346, .031, .028, 7), (.1, y - .004, .03, .031, .029, 7), (.1, y, .346, .031, .028, 7))
    bar(p, "guard-shade", "guard", "guard-dark", (1.86, 6.2, 1.35), "z", (.122, .527, -.06, .018, .004, 4), (.122, .53, .16, .018, .018, 4), (.122, .53, .335, .018, .014, 4))
    wires = [("wire-v0", [(-.13, .57), (-.126, .8), (-.134, .99)]), ("wire-v1", [(.1, .57), (.094, .88), (.1, 1.175)]), ("wire-h0", [(-.29, .78), (0, .786), (.29, .776)]), ("wire-h1", [(-.03, 1.01), (.13, 1.002), (.29, 1.01)])]
    for name, points in wires: p.branch(name, "guard", "wire", (1.7, 5.8, 1.1), *((.1, y, z, .011) for z, y in points))
    pool(p, {"guard-r", "guard-l", "guard-low", "guard-top", "guard-shade", *(name for name, _ in wires)})

    mass(p, F_, "roof", "roof", "felt", gable(-.53, .53, 1.5, 1.6, .004), 7, -.13, .31, paper=2)
    s.glaze(F_, "roof-shade", "roof", gable(-.05, .515, 1.51, 1.585), NT, .62, 7.2)
    s.glaze(F_, "roof-bare", "roof", gable(-.52, -.27, 1.512, 1.59), BP, .85, 7.2)
    touch(p, F_, "gable-shade", "cabinet", "wood-dark", [(.05, 1.44), (.34, 1.27, K), (.34, 1.21), (.2, 1.29), (.08, 1.37)], 3.1, .1, .016)

    s.wash(E_, "pad-r", "footing-r", [(-.15, 0, K), (-.146, .06, K), (.147, .058, K), (.15, 0, K)], NP, .85, .5, role="texture", curve=False)
    flat(p, E_, "case", "reed-box", "wood-warm", [(-.08, .888, K), (-.08, 1.167, K), (.07, 1.167, K), (.07, .888, K)], 1.0, role="texture")
    flat(p, E_, "house", "cabinet", "wood", [(-.1, .492, K), (-.104, .9), (-.1, 1.26, K), (.1, 1.26, K), (.102, .9), (.1, .492, K)], 3, paper=2)
    flat(p, E_, "floor", "cabinet", "new", [(-.096, .497, K), (-.096, .557, K), (.096, .555, K), (.096, .497, K)], 3.2, role="texture")
    flat(p, E_, "post-r", "post-r", "wood", [(-.05, .058, K), (-.054, .6), (-.05, 1.25, K), (.05, 1.25, K), (.047, .65), (.05, .058, K)], 4, paper=1)
    touch(p, E_, "side-shade", "post-r", "wood-dark", [(-.006, .16), (.042, .1, K), (.038, .7), (.042, 1.18, K), (.004, 1.06), (.01, .6)], 4.1, -.455, .016)
    p.add(cut("post-l-side", "post-l", LW, NT, [(.16, .006), (.1, -.042), (.7, -.038), (1.18, -.042), (1.06, -.004), (.6, -.01)], "xy", .05, .066, role="texture", tone=.62))
    flat(p, E_, "roof", "roof", "felt", [(-.13, 1.187, K), (-.134, 1.4), (-.13, 1.6, K), (.18, 1.6, K), (.182, 1.4), (.18, 1.185, K)], 5, paper=2)
    s.glaze(E_, "roof-shade", "roof", [(-.08, 1.21), (.07, 1.205, K), (.075, 1.45), (.166, 1.46, K), (.166, 1.565, K), (.07, 1.48), (-.02, 1.34)], NT, .62, 5.2)
    s.glaze(E_, "roof-bare", "roof", [(.09, 1.2, K), (.094, 1.43, K), (.172, 1.435, K), (.172, 1.198, K)], BP, .85, 5.2)

    flat(p, P_, "case", "reed-box", "wood-warm", [(-.08, .084, K), (-.08, .291, K), (.07, .291, K), (.07, .084, K)], .9, role="texture")
    flat(p, P_, "roof", "roof", "felt", [(-.13, -.53, K), (-.135, 0), (-.13, .53, K), (.18, .53, K), (.183, 0), (.18, -.53, K)], 5, paper=2)
    slope(p, "roof-shade", "felt-dark", [(-.08, -.505, K), (.07, -.51, K), (.075, -.24), (.166, -.24, K), (.166, -.03, K), (.08, -.1), (-.01, -.3)], 5.2, -1, 1.6, .018)
    slope(p, "roof-shade-l", "felt-dark", [(.02, .02), (.166, .02, K), (.166, .44, K), (.1, .3), (.06, .12)], 5.2, 1, 1.6, .018)
    slope(p, "roof-bare", "bare", [(.09, -.52, K), (.093, -.27, K), (.172, -.265, K), (.172, -.52, K)], 5.2, -1, 1.6, .016)
    slope(p, "moss", "moss", [(-.12, .4), (-.06, .42), (-.05, .515), (-.12, .515, K)], 5.3, 1, 1.6, .024)
    s.pencil(P_, "ridge", "roof", [(-.125, .0), (.02, .008), (.175, .0)], 5.4)
    twins(p)


def s500(p):
    s = p.s
    s.ground(F_, "ground", ROOT, [(-.75, .0), (.3, .06), (1.0, -.06), (.1, -.2), (-.7, -.12)])
    s.ground(E_, "ground", ROOT, [(-.28, .0), (.2, .06), (.8, -.06), (.2, -.2), (-.24, -.12)])
    s.ground(P_, "ground", ROOT, [(.05, -.62), (.26, -.56), (.24, .25), (.46, -.1), (.36, -.8), (.08, -.8)])

    for name, a, b, c in (("l", .255, .555, .38), ("r", -.555, -.255, -.38)):
        mass(p, F_, f"pad-{name}", f"footing-{name}", "pad", [(a, 0, K), (a + .006, .1, K), (b - .008, .098, K), (b, 0, K)], .5, -.15, .3, role="texture")
        flat(p, P_, f"pad-{name}", f"footing-{name}", "pad", [(-.15, a, K), (-.15, b, K), (.15, b, K), (.15, a, K)], .5, role="texture")
        mass(p, F_, f"post-{name}", f"post-{name}", "wood", [(c - .075, .098, K), (c - .07, .32), (c - .075, .5, K), (c + .075, .5, K), (c + .079, .3), (c + .075, .098, K)], 1, -.075, .15)
    s.wash(E_, "pad-r", "footing-r", [(-.15, 0, K), (-.144, .1, K), (.146, .098, K), (.15, 0, K)], NP, .85, .5, role="texture", curve=False)
    flat(p, E_, "post-r", "post-r", "wood", [(-.075, .098, K), (-.079, .3), (-.075, .5, K), (.075, .5, K), (.071, .32), (.075, .098, K)], 1, paper=1)

    house = [(-.45, .49, K), (-.455, 1.2, K), (0, 1.47, K), (.455, 1.2, K), (.45, .49, K)]
    mass(p, F_, "house", "cabinet", "wood", house, 2, -.1, .13, paper=2)
    mass(p, F_, "wood", "fill-logs", "log", [(-.35, .545), (-.395, .7), (-.375, .915), (-.2, .955), (-.02, .93), (.04, .8), (.015, .6), (-.13, .53)], 2.4, .0, .09, role="texture", paper=1, curve=True)
    mass(p, F_, "void", "fill-cones", "void", [(-.345, 1.005), (-.395, 1.1), (-.33, 1.16), (-.1, 1.15), (.03, 1.165), (.038, 1.05), (-.03, .985), (-.2, .99)], 2.4, .0, .06, role="texture", curve=True)
    mass(p, F_, "bricks", "fill-bricks", "brick", [(.1, .54), (.076, .66), (.082, .79), (.2, .82), (.345, .795), (.392, .7), (.38, .56), (.26, .532)], 2.4, .0, .09, role="texture", paper=1, curve=True)
    mass(p, F_, "reed", "reed-box", "reed", [(.105, .86), (.074, .96), (.1, 1.12), (.2, 1.165), (.36, 1.145), (.385, 1.02), (.392, .89), (.25, .85)], 2.4, .0, .1, role="texture", paper=1, curve=True)
    mass(p, F_, "roof", "roof", "felt-dark", gable(-.53, .53, 1.45, 1.6), 7, -.13, .31, role="texture", paper=2)

    s.glaze(E_, "reed", "reed-box", [(.0, .85, K), (.0, 1.15, K), (.1, 1.15, K), (.1, .85, K)], YP, .9, 1.0, curve=False)
    flat(p, E_, "house", "cabinet", "wood", [(-.1, .49, K), (-.105, .85), (-.1, 1.2, K), (.1, 1.2, K), (.1, .49, K)], 3, paper=2)
    touch(p, E_, "house-shade", "cabinet", "wood-dark", [(-.05, .53), (.085, .52, K), (.087, 1.1, K), (.05, .86), (.0, .66)], 3.1, -.455, .035)
    p.add(cut("house-l-shade", "cabinet", LW, NT, [(.0, .03), (.026, .02), (.026, .6), (-.04, .3)], "xy", .455, .49, role="texture", tone=.62))
    flat(p, E_, "roof", "roof", "felt-dark", [(-.13, 1.135, K), (-.13, 1.6, K), (.18, 1.6, K), (.18, 1.135, K)], 5, role="texture", paper=2)

    s.glaze(P_, "reed", "reed-box", [(.0, .075, K), (.0, .385, K), (.1, .385, K), (.1, .075, K)], YP, .9, 1.0, curve=False)
    flat(p, P_, "roof", "roof", "felt-dark", [(-.13, -.53, K), (-.135, 0), (-.13, .53, K), (.18, .53, K), (.183, 0), (.18, -.53, K)], 5, paper=2)
    light = [(-.1, .05, K), (.05, .04), (.06, .18), (.0, .34), (-.05, .5), (-.1, .5, K)]
    for i in range(2): s.glaze(P_, f"roof-light-paper{i}", "roof", light, "paper", .95, 5.1 + .01 * i)
    slope(p, "roof-light", "felt", light, 5.2, 1, 1.6, .03)
    twins(p)
    s.views[E_] = [shape for shape in s.views[E_] if not shape["id"].startswith("roof-light")]


def words(essence, proportions, simplified, omitted):
    """📝 The four decisions of one scale."""
    return {"essence": text(*essence), "proportions": text(*proportions), "simplified": text(*simplified), "omitted": text(*omitted)}


SIGN = ("A little house on two legs: dark felt roof, pale greyed larch, and a face like a paintbox.", "Ein kleines Haus auf zwei Beinen: dunkles Pappdach, blasse vergraute Lärche und ein Gesicht wie ein Malkasten.")
PAGES = {
    50: (s50, words(SIGN,
                    ("Outline within a few millimetres of the object; felt painted 21 mm thick, drill holes and stem ends 16 mm across, mesh wires 5.6 mm (0.11 mm on paper), each edge bowed by hand.", "Umriss auf wenige Millimeter am Objekt; Pappe 21 mm dick gemalt, Bohrlöcher und Halmenden 16 mm gross, Gitterdrähte 5,6 mm (0,11 mm auf dem Papier), jede Kante von Hand gebogen."),
                    ("The mesh is five upright and six cross wires that stop at the torn hole; reed is one ochre wash with fifteen sepia stem ends; wood grain is one pencil stroke per post.", "Das Gitter sind fünf senkrechte und sechs waagrechte Drähte, die am Riss enden; das Schilf ist eine Ockerlasur mit fünfzehn Halmenden in Sepia; die Maserung ist ein Bleistiftstrich je Pfosten."),
                    ("Screws, hinges, hook and the separate ridge strip as a body.", "Schrauben, Scharniere, Haken und der Firststreifen als eigener Körper.")),
         words(("A real open cabinet: one bored carcass with a dark lining, the five fillings standing inside it.", "Ein wirklich offener Kasten: ein ausgeschnittener Korpus mit dunkler Rückseite, darin die fünf Füllungen."),
               ("Second washes are plates 3 to 7 mm proud, cut from the brush outline; felt 21 mm, wires 5.6 mm.", "Zweite Lasuren sind 3 bis 7 mm vorstehende Platten aus dem Pinselumriss; Pappe 21 mm, Drähte 5,6 mm."),
               ("Drill holes and stem ends are flat sepia beads, eleven of fifteen stems; the bricks are truly pierced.", "Bohrlöcher und Halmenden sind flache Sepiaperlen, elf von fünfzehn Halmen; die Ziegel sind wirklich gelocht."),
               ("Pencil strokes, lichen rings, cobweb, straw, ground wash.", "Bleistiftstriche, Flechtenringe, Spinnweben, Stroh, Bodenlasur."))),
    100: (s100, words(SIGN,
                      ("Roof 60 mm thick, guard battens 36 mm wide, drill holes 30 mm, wires 11 mm (0.11 mm on paper), footing 36 mm high.", "Dach 60 mm dick, Rahmenleisten 36 mm breit, Bohrlöcher 30 mm, Drähte 11 mm (0,11 mm auf dem Papier), Fundament 36 mm hoch."),
                      ("Bricks become one sienna wash with six slots, each log keeps two holes and the block five; the mesh is three upright and three cross wires with the hole left open.", "Die Ziegel werden eine Sienalasur mit sechs Schlitzen, jeder Stamm behält zwei Löcher, der Klotz fünf; das Gitter sind drei senkrechte und drei waagrechte Drähte mit offenem Riss."),
                      ("Growth rings, cracks, loose stems, third cone, cobweb, lichen, algae.", "Jahrringe, Risse, lose Halme, dritter Zapfen, Spinnweben, Flechten, Algen.")),
          words(("An open cabinet with thick walls, the patchwork inside and the frame before it.", "Ein offener Kasten mit dicken Wänden, darin der Flickenteppich, davor der Rahmen."),
                ("Second washes stand 6 to 14 mm proud; case walls 21 mm, felt 32 mm.", "Zweite Lasuren stehen 6 bis 14 mm vor; Kassettenwände 21 mm, Pappe 32 mm."),
                ("Two cones, four stem ends, a single pierced brick block, one rust touch on the left shoe.", "Zwei Zapfen, vier Halmenden, ein gelochter Ziegelblock, ein Rosttupfer am linken Schuh."),
                ("Separate bricks, loose stems, shoe backs, sheen on the felt.", "Einzelne Ziegel, lose Halme, hintere Schuhlaschen, Schimmer auf der Pappe."))),
    200: (s200, words(SIGN,
                      ("Roof one band of 100 mm, guard frame 57 mm wide, posts 100 mm, footing 60 mm high.", "Dach ein Band von 100 mm, Klapprahmen 57 mm breit, Pfosten 100 mm, Fundament 60 mm hoch."),
                      ("Cabinet and gable are one wash; each filling is one patch of colour without a line and at most one touch; the torn felt stays as one bare patch; the mesh is two upright and two cross wires of 22 mm (0.11 mm on paper) with the hole left open.", "Kasten und Giebel sind eine Lasur; jede Füllung ist ein Farbfleck ohne Linie mit höchstens einem Tupfer; die abgerissene Pappe bleibt als ein nackter Fleck; das Gitter sind zwei senkrechte und zwei waagrechte Drähte von 22 mm (0,11 mm auf dem Papier), das Loch bleibt offen."),
                      ("Drill holes, brick slots, cones, post shoes, gable slots.", "Bohrlöcher, Ziegelschlitze, Zapfen, Pfostenschuhe, Giebelschlitze.")),
          words(("Still hollow: five deep cells in one house body, a dark lining behind.", "Noch immer hohl: fünf tiefe Fächer in einem Hauskörper, dahinter dunkel."),
                ("Second washes 14 to 24 mm proud, cassette walls 30 mm.", "Zweite Lasuren 14 bis 24 mm vorstehend, Kassettenwände 30 mm."),
                ("Two round logs, block, brick block and reed cassette as one body each; the guard as four soft battens with four wires.", "Zwei runde Stämme, Klotz, Ziegelblock und Schilfkassette je ein Körper; der Rahmen aus vier weichen Leisten mit vier Drähten."),
                ("Holes, cones, shoes.", "Löcher, Zapfen, Schuhe."))),
    500: (s500, words(("A dark roof drop on a pale house with four dabs of colour, on two short legs.", "Ein dunkler Dachtropfen auf einem blassen Haus mit vier Farbtupfern, auf zwei kurzen Beinen."),
                      ("House widened to 0.91 m over the posts, posts 150 mm wide on footings of 300 by 100 mm, roof band 150 mm: nothing below 0.3 mm on paper except the footing height of 0.2 mm.", "Das Haus reicht mit 0,91 m über die Pfosten, Pfosten 150 mm breit auf Fundamenten von 300 auf 100 mm, Dachband 150 mm: nichts unter 0,3 mm auf dem Papier ausser der Fundamenthöhe von 0,2 mm."),
                      ("Logs and block are one pale sienna dab; post and shoe are one straight post that stands on its own footing pad; only the main mass keeps a pencil line.", "Stämme und Klotz sind ein blasser Sienatupfer; Pfosten und Schuh sind ein gerader Pfosten, der auf seinem eigenen Fundament steht; nur die Hauptmasse behält eine Bleistiftlinie."),
                      ("The hinged guard, as in the realistic drawing of this scale, the torn felt and all traces of use.", "Der Klapprahmen, wie in der realistischen Zeichnung dieses Massstabs, die abgerissene Pappe und alle Gebrauchsspuren.")),
          words(("One house block with four coloured dabs set into its face, the roof as a dark cap with one pale light.", "Ein Hausblock mit vier farbigen Tupfern im Gesicht, das Dach als dunkle Kappe mit einem blassen Licht."),
                ("Fillings stand 30 to 70 mm proud, shades 30 to 35 mm.", "Die Füllungen stehen 30 bis 70 mm vor, die Schatten 30 bis 35 mm."),
                ("The reed block stays a body of its own, so it still slides out in maintenance.", "Der Schilfblock bleibt ein eigener Körper und gleitet bei der Wartung noch heraus."),
                ("Hollow cells, guard, torn felt.", "Hohle Fächer, Klapprahmen, abgerissene Pappe."))),
}

if __name__ == "__main__":
    for scale, (artist, drawing, volume) in PAGES.items():
        page = Garden(PATH, scale, INK)
        artist(page)
        page.write(drawing, volume, NOTES)
