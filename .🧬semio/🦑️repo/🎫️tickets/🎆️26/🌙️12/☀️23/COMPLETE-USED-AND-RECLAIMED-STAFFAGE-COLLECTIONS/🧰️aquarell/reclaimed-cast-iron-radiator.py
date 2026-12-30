"""♨️ Reclaimed cast-iron column radiator strapped on a Euro pallet in aquarell at 1:50, 1:100, 1:200 and 1:500: a rank of pale neutral brush strokes with bare paper between them and one dark touch down the right of each, the replaced section in raw sienna, the brass valve an ochre drop, the lashing strap one green line, the sill board of the niche a warm wash behind. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, text, stroke, cut
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT, R = "🧱️components/reclaimed-cast-iron-radiator", "floor", "radiator"
CI, BR, PS, SW, PO, RS = "cast-iron", "brass", "pipe-steel", "softwood", "polyester", "ratchet-steel"
INK = {"iron": (CI, "neutral-tint-pale", .85), "iron2": (CI, "neutral-tint", .62), "core": (CI, "sepia", .5), "bare": (CI, "paper", .95),
       "raw": (CI, "burnt-sienna-pale", .9), "raw2": (CI, "burnt-sienna", .66), "rust": (CI, "burnt-sienna", .62),
       "brass": (BR, "yellow-ochre", .75), "brass2": (BR, "burnt-sienna", .62), "pipe": (PS, "neutral-tint", .6), "bore": (PS, "sepia", .5),
       "wood": (SW, "yellow-ochre-pale", .9), "wood2": (SW, "yellow-ochre", .66), "sill": (SW, "burnt-sienna-pale", .88), "sill2": (SW, "burnt-sienna", .6),
       "strap": (PO, "sap-green", .72), "ratchet": (RS, "neutral-tint", .62), "lever": (RS, "shadow-blue", .8)}
NOTES = text("Reclaimed fifteen-section cast-iron column radiator strapped on a Euro pallet with the sill board of its niche, painted wet: every section is one pale neutral stroke of the flat brush with a dark touch down its right side and bare paper to the next one, the replaced section stands raw in sienna among them, the crowns are one scalloped pencil line, rust sits on the cast feet, the brass valve and union are ochre drops, the strap is one sap-green line with a grey ratchet, the pallet a pale ochre wash and the pine sill board a warm sienna one.",
             "Gebrauchter Gussheizkörper mit fünfzehn Gliedern, auf einer Europalette verzurrt, mit dem Fensterbrett seiner Nische, nass gemalt: jedes Glied ist ein heller neutraler Strich des Flachpinsels"
             " mit einem dunklen Zug an der rechten Seite und blankem Papier bis zum nächsten, das ersetzte Glied steht roh in Siena dazwischen, die Köpfe sind eine gebogte Bleistiftlinie, Rost sitzt an den Gussfüßen,"
             " Messingventil und Verschraubung sind Ockertropfen, der Gurt ist eine saftgrüne Linie mit grauer Ratsche, die Palette eine helle Ockerlavierung und das Kiefern-Fensterbrett eine warme in Siena.")
SWAY = (.0012, -.001, .0016, 0.0, -.0014, .0008, -.0018, .001, .0004, -.0008, .0015, -.0012, .0006, -.0016, .001)


def hide(p, view, *ids):
    """🙈 Takes bodies out of the one view in which another part covers them completely in every pose."""
    p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] not in ids]


def shell(p, id, bone, ink, *rings):
    """🧱 A soft body that only the model has: its views are drawn flat by hand instead."""
    drawn, p.s.views = p.s.views, {view: [] for view in ALL}
    p.cloud(id, bone, ink, 0, *rings)
    p.s.views = drawn


def touch(p, view, id, bone, ink, outline, z, lo, hi):
    """💧 A second wash on a flat face: the same outline as a glaze in the drawing and as a thin proud body in the model, between the world depths lo and hi."""
    o = p.s.bones[bone]["frame"]["o"]
    material, swatch, tone = INK[ink]
    p.s.glaze(view, id, bone, outline, swatch, tone, z)
    k, plane, profile = {E_: (2, "xy", [(a - o[0], b - o[1]) for a, b, *_ in outline]), F_: (0, "yz", [(b - o[1], a - o[2]) for a, b, *_ in outline]), P_: (1, "zx", [(b - o[2], a - o[0]) for a, b, *_ in outline])}[view]
    p.add(cut(id, bone, material, swatch, profile, plane, min(lo, hi) - o[k], max(lo, hi) - o[k], role="texture", tone=tone))


def strokes(p, view, id, bone, ink, z, rings, role="texture"):
    """💧 Several separate touches of one brush load as one wash."""
    p.s.wash(view, id, bone, rings[0], INK[ink][1], INK[ink][2], z, role=role, holes=rings[1:])


def under(p, *ids):
    """📄 One layer of paper under translucent washes, so that what lies behind them does not show through, also in the poses."""
    for view, shapes in p.s.views.items():
        for shape in list(shapes):
            if shape["id"] in ids: p.s._add(view, dict(shape, id=shape["id"] + "-paper", swatch="paper", tone=.95, role="texture", z=shape["z"] - .05))


def rib(x, half, foot, head, waist, i):
    """🖌️ One section as a stroke of the flat brush: a rounded head and foot and a slightly drawn-in waist."""
    a, b = SWAY[i % 15], SWAY[(i + 4) % 15]
    low, high = foot + 1.3 * half, head - 1.3 * half
    return [(x - .62 * half, foot + .2 * half), (x - half, low), (x - waist + a, (low + high) / 2 + 20 * b), (x - half, high), (x - .66 * half, head - .22 * half), (x + a, head + b), (x + .66 * half, head - .24 * half), (x + half, high), (x + waist + b, (low + high) / 2 - 16 * a), (x + half, low), (x + .6 * half, foot + .18 * half), (x + b, foot)]


def between(edges, low, high):
    """🕳️ The dark hub string where it shows in the slits: one short touch from each section edge to the next."""
    return [[(a, low + SWAY[k % 15], K), (a, high + SWAY[(k + 5) % 15], K), (b, high - SWAY[k % 15], K), (b, low - SWAY[(k + 6) % 15], K)] for k, (a, b) in enumerate(edges)]


def drag(x, half, low, high, i):
    """🌘 The dark touch down the right of a section: a slim drag of the brush, set down broad and lifted thin."""
    a, b = SWAY[(i + 2) % 15], SWAY[(i + 7) % 15]
    return [(x - .75 * half, low + .01), (x - .55 * half + a, low + .32 * (high - low)), (x + .25 * half + b, high - .02), (x + .7 * half, high), (x + half, low + .6 * (high - low)), (x + half + a * .4, low + .25 * (high - low)), (x + .55 * half, low - .004)]


def lashing(p, wide, web, zs):
    """🎗️ The lashing strap as six flat bands, each on its own bone, that meet at the corners of the loop: the near half grows outwards, the far half inwards, so the released strap lies folded on the deck. `wide` is the half width, `web` the thickness."""
    x, h = .39, web / 2
    run = (.0455 + h) if web < .02 else .0545
    p.cloud("strap-near", "strap", "strap", zs[0], (x, .121 - web, -.089 - h, wide, h, 8), (x + .003, .58, -.089 - h, wide, h, 8), (x, 1.045 + web, -.089 - h, wide, h, 8))
    p.cloud("strap-top-a", "strap-top-a", "strap", zs[1], (x, 1.044, -run, wide, run, 8), (x + .001, 1.044 + h, -run, wide, run, 8), (x, 1.044 + web, -run, wide, run, 8))
    p.cloud("strap-top-b", "strap-top-b", "strap", zs[1], (x, 1.047 - web, .0455, wide, .0455, 8), (x + .001, 1.047 - h, .0455, wide, .0455, 8), (x, 1.047, .0455, wide, .0455, 8))
    p.cloud("strap-far", "strap-far", "strap", zs[2], (x, .12, .092 - h, wide, h, 8), (x - .003, .58, .092 - h, wide, h, 8), (x, 1.046, .092 - h, wide, h, 8))
    p.cloud("strap-bottom-b", "strap-bottom-b", "strap", zs[3], (x, .12, .0455, wide, .0455, 8), (x, .12 + h, .0455, wide, .0455, 8), (x, .12 + web, .0455, wide, .0455, 8))
    p.cloud("strap-bottom-a", "strap-bottom-a", "strap", zs[3], (x, .122 - web, -run, wide, run, 8), (x, .122 - h, -run, wide, run, 8), (x, .122, -run, wide, run, 8))
    pool(p, {"strap-near", "strap-top-a", "strap-top-b", "strap-far", "strap-bottom-b", "strap-bottom-a"})


def s50(p):
    s = p.s
    print(s.ruler[str(s.scale)])
    s.ground(E_, "ground", ROOT, [(-.05, 0.0), (.3, .008), (.8, 0.0), (1.22, .006), (1.3, -.02), (.7, -.03), (-.02, -.026)])
    s.ground(F_, "ground", ROOT, [(-.45, 0.0), (-.1, .008), (.3, 0.0), (.45, .006), (.52, -.02), (.1, -.03), (-.43, -.026)])
    s.ground(P_, "ground", ROOT, [(.12, -.408), (.7, -.418), (1.206, -.41), (1.216, 0.0), (1.21, .3), (1.262, .1), (1.276, -.43), (1.15, -.475), (.3, -.462)])
    for j, z, h in ((1, -.35, .05), (2, 0.0, .0725), (3, .35, .05)):
        p.cloud(f"bottom-board-{j}", "pallet", "wood2", (1, 1, 0), (.6, 0.0, z, .6, h, 10), (.602, .011, z + .001, .6, h + .001, 10), (.6, .022, z, .6, h, 10))
        for i, x in ((1, .0725), (2, .6), (3, 1.1275)):
            p.cloud(f"block-{i}-{j}", "pallet", "wood", (2, 2, 0), (x, .022, z, .0725, h, 6), (x + .002, .06, z - .001, .0735, h + .001, 6), (x, .1, z, .0725, h, 6))
    for i, x in ((1, .0725), (2, .6), (3, 1.1275)):
        p.cloud(f"cross-board-{i}", "pallet", "wood2", (2.5, 3, 1), (x, .1, 0, .0725, .4, 10), (x + .001, .111, .002, .073, .4, 10), (x, .122, 0, .0725, .4, 10))
    for j, z, h, bow in ((1, -.3275, .0725, .002), (2, -.1637, .05, -.002), (3, 0.0, .0725, .001), (4, .1637, .05, .002), (5, .3275, .0725, -.002)):
        p.cloud(f"deck-board-{j}", "pallet", "wood", (3, 4, 2), (.6, .122, z, .6, h, 12), (.6 + bow, .133, z + bow, .6, h, 12), (.6, .144, z, .6, h, 12))
    pool(p, {"bottom-board-1", "bottom-board-2", "bottom-board-3", "cross-board-1", "cross-board-2", "cross-board-3"})
    hide(p, E_, "bottom-board-2", "bottom-board-3", "deck-board-2", "deck-board-3", "deck-board-4", "deck-board-5", *[f"block-{i}-{j}" for i in (1, 2, 3) for j in (2, 3)])
    hide(p, F_, "cross-board-1", "cross-board-2", *[f"block-{i}-{j}" for i in (1, 2) for j in (1, 2, 3)])
    hide(p, P_, "bottom-board-1", "bottom-board-2", "bottom-board-3", *[f"block-{i}-{j}" for i in (1, 2, 3) for j in (1, 2, 3)])
    touch(p, P_, "deck-shade-1", "pallet", "wood2", [(1.194, -.394, K), (1.195, -.262, K), (1.13, -.268), (1.09, -.32), (.9, -.356), (.55, -.37), (.2, -.38), (.03, -.394, K), (.6, -.397)], 2.1, .143, .148)
    touch(p, P_, "deck-shade-2", "pallet", "wood2", [(1.194, -.209, K), (1.195, -.118, K), (1.12, -.121), (1.075, -.16), (.93, -.19), (.78, -.21, K)], 2.1, .143, .148)
    touch(p, P_, "deck-shade-3", "pallet", "wood2", [(1.194, -.068, K), (1.195, .068, K), (1.15, .06), (1.13, -.01), (1.09, -.068, K)], 2.1, .143, .148)
    for k, (z, x0, x1) in enumerate(((-.31, .08, .62), (-.35, .5, 1.02), (-.165, .1, .55), (.012, .42, .78))):
        s.pencil(P_, f"grain-{k}", "pallet", [(x0, z), ((x0 + x1) / 2, z + .005), (x1, z - .002)], 2.2)
        p.add(stroke(f"grain-{k}", "pallet", SW, "graphite", p.local("pallet", (x0, .1445, z)), p.local("pallet", (x1, .1445, z)), .0025, .0025, role="detail", tone=.35))
    p.cloud("sill-board", "sill", "sill", (3.5, 4.4, 9), (.6, .144, .255, .6, .122, 12), (.602, .159, .254, .6, .125, 12), (.6, .174, .256, .6, .122, 12))
    under(p, "sill-board")
    touch(p, P_, "sill-shade", "sill", "sill2", [(1.193, .137, K), (1.194, .37, K), (1.15, .35), (1.12, .24), (.98, .178), (.66, .16), (.3, .152), (.12, .138, K), (.7, .135)], 9.1, .173, .178)
    s.pencil(P_, "sill-grain", "sill", [(.09, .3), (.5, .306), (.92, .297)], 9.2)
    p.add(stroke("sill-grain", "sill", SW, "graphite", p.local("sill", (.09, .1745, .3)), p.local("sill", (.92, .1745, .299)), .0025, .0025, role="detail", tone=.35))

    old = [i for i in range(15) if i != 9]
    at = [.18 + .06 * i for i in range(15)]
    slits = [(x + .0205, x + .0395) for x in at[:14]]
    strokes(p, E_, "hubs", R, "iron2", 5.1, between(slits, .972, 1.022) + between(slits, .273, .323))
    strokes(p, E_, "feet", R, "iron", 4.6, [[(x - .026, .144, K), (x - .024, .158), (x - .017, .2), (x - .021, .275, K), (x + .021, .275, K), (x + .017, .2), (x + .025, .158), (x + .026, .144, K)] for x in (.18, 1.02)])
    strokes(p, E_, "sections", R, "iron", 5, [rib(at[i], .0192, .254, 1.041, .0172, i) for i in old])
    s.wash(E_, "replaced", R, [(.699, .256, K), (.698, .33), (.701, .65), (.698, .96), (.7, 1.036, K), (.72, 1.04), (.741, 1.037, K), (.743, .95), (.74, .6), (.743, .34), (.742, .257, K)], *INK["raw"][1:], 5, role="texture")
    under(p, "feet")
    lows = (.62, .5, .54, .46, .42, .45, .38, .36, .35, 0, .3, .29, .285, .28, .275)
    tops = (.9, .88, .93, .86, .92, .9, .95, .89, .94, 0, .93, .96, .92, .97, .98)
    strokes(p, E_, "shade", R, "iron2", 5.2, [drag(at[i] + .0085, .008, lows[i], tops[i], i) for i in old])
    s.glaze(E_, "replaced-shade", R, [(.72, .268), (.722, .5), (.729, .84), (.738, .93), (.739, .6), (.74, .262, K)], *INK["raw2"][1:], 5.2)
    s.glaze(E_, "replaced-bloom", R, [(.702, .99), (.71, 1.024), (.732, 1.028), (.738, .985), (.722, .955)], *INK["raw2"][1:], 5.3)
    s.glaze(E_, "pool", R, [(1.01, .262), (1.018, .3), (1.036, .33), (1.039, .285), (1.032, .26)], *INK["core"][1:], 5.4)
    strokes(p, E_, "chips", R, "bare", 5.5, [[(.29, .7), (.295, .742), (.309, .75), (.313, .715), (.303, .69)], [(.528, .43), (.531, .47), (.547, .478), (.553, .444), (.542, .422)], [(.888, .82), (.892, .858), (.907, .862), (.912, .83), (.9, .808)]])
    strokes(p, E_, "chip-rust", R, "rust", 5.6, [[(.296, .7), (.306, .708), (.309, .66), (.302, .62), (.297, .655)], [(.535, .43), (.546, .438), (.549, .39), (.541, .35), (.535, .385)], [(.895, .818), (.906, .826), (.908, .78), (.901, .745), (.895, .775)]])
    crown = [(.156, 1.0)]
    for i, x in enumerate(at): crown += [(x - .014, 1.032 + SWAY[i]), (x + SWAY[i], 1.045 + SWAY[(i + 3) % 15]), (x + .015, 1.031 - SWAY[i]), (x + .03, 1.004)][: 4 if i < 14 else 3]
    s.pencil(E_, "crowns", R, crown, 5.8)
    s.pencil(E_, "edge-rear", R, [(.157, .98), (.16, .62), (.158, .31), (.168, .258)], 5.8)
    s.pencil(E_, "edge-front", R, [(1.043, 1.0), (1.041, .66), (1.043, .33), (1.032, .256)], 5.8)
    s.pencil(E_, "edge-replaced", R, [(.744, 1.03), (.742, .62), (.744, .26)], 5.8)
    s.pencil(E_, "edge-middle", R, [(.502, .93), (.499, .6), (.502, .34)], 5.8)
    s.pencil(E_, "foot-line", R, [(1.044, .27), (1.038, .2), (1.046, .147), (.995, .146), (1.002, .2)], 5.8)

    loop = [(-.07, .256), (-.088, .275), (-.09, .33), (-.087, .6), (-.09, .97), (-.084, 1.03), (-.05, 1.043), (0.0, 1.041), (.05, 1.043), (.084, 1.028), (.09, .97), (.088, .62), (.09, .33), (.088, .274), (.07, .255), (0.0, .253)]
    slots = [[(z - .0125, .372), (z - .0115, .65), (z - .0125, .93), (z, .948), (z + .0125, .928), (z + .012, .64), (z + .0125, .37), (z, .352)] for z in (-.034, .034)]
    s.wash(F_, "sections", R, loop, *INK["iron"][1:], 5, holes=slots)
    strokes(p, F_, "feet", R, "iron", 4.6, [[(q * .036, .144, K), (q * .042, .19), (q * .042, .272, K), (q * .087, .272, K), (q * .08, .2), (q * .09, .16), (q * .092, .144, K)] for q in (-1, 1)])
    for shape in [shape for shape in s.views[F_] if shape["id"] in ("sections", "feet")]: s._add(F_, dict(shape, id=shape["id"] + "-paper", swatch="paper", tone=.95, role="texture", z=shape["z"] - .05))
    strokes(p, F_, "shade", R, "iron2", 5.2, [[(.058, .29), (.064, .55), (.072, .9), (.082, .96), (.0845, .6), (.084, .3), (.074, .268)], [(-.002, .33, K), (.003, .5), (.006, .72), (.0125, .9, K), (.0165, .7), (.0175, .5), (.016, .335, K)], [(-.066, .33, K), (-.062, .44), (-.059, .56), (-.0555, .66, K), (-.0525, .54), (-.0515, .43), (-.053, .335, K)]])

    strokes(p, P_, "hubs", R, "iron2", 5.1, between(slits, -.031, .031))
    lens = lambda x, i: [(x - .011, -.087), (x - .019, -.066), (x - .018 + SWAY[i], 0.0), (x - .019, .066), (x - .011, .087), (x + SWAY[i], .09), (x + .011, .086), (x + .0195, .064), (x + .018 + SWAY[i], -.004), (x + .019, -.066), (x + .011, -.087), (x, -.09)]
    strokes(p, P_, "sections", R, "iron", 5, [lens(at[i], i) for i in old])
    s.wash(P_, "replaced", R, [(.699, -.088, K), (.701, 0.0), (.699, .088, K), (.742, .087, K), (.74, 0.0), (.742, -.088, K)], *INK["raw"][1:], 5, role="texture")
    for shape in [shape for shape in s.views[P_] if shape["id"] in ("sections", "replaced")]: s._add(P_, dict(shape, id=shape["id"] + "-paper", swatch="paper", tone=.95, role="texture", z=4.95))
    strokes(p, P_, "shade", R, "iron2", 5.2, [[(at[i] + .001, -.08), (at[i] + .006, -.03 + 8 * SWAY[i]), (at[i] + .012, .03 + 12 * SWAY[i]), (at[i] + .018, .02), (at[i] + .0185, -.05), (at[i] + .012, -.082)] for i in old])
    s.glaze(P_, "replaced-shade", R, [(.721, -.082), (.725, -.02), (.732, .05), (.739, .03), (.739, -.08, K)], *INK["raw2"][1:], 5.2)
    s.pencil(P_, "edge-rear", R, [(.157, .07), (.16, 0.0), (.157, -.07)], 5.8)
    s.pencil(P_, "edge-front", R, [(1.043, .07), (1.04, 0.0), (1.043, -.07), (1.03, -.09)], 5.8)

    for tag, first, count, ink in (("a", 0, 4, "iron"), ("b", 4, 5, "iron"), ("c", 10, 5, "iron"), ("new", 9, 1, "raw")):
        m, w, t = INK[ink]
        dark = INK["raw2" if ink == "raw" else "iron2"]
        again = {"count": count, "translation": [.06, 0, 0]} if count > 1 else None
        x = at[first]
        shell(p, f"header-low-{tag}", R, ink, (x, .254, 0, .012, .07, 5), (x, .272, 0, .0185, .087, 6), (x + .0005, .31, 0, .0195, .09, 6), (x, .348, 0, .016, .084, 5))
        square = .0195 if ink == "raw" else .013
        shell(p, f"header-top-{tag}", R, ink, (x, .95, 0, .016, .084, 5), (x, .985, 0, .0195, .09, 6), (x - .0005, 1.018, 0, .019, .089, 6), (x, 1.036, 0, square, .082, 5), (x, 1.042, 0, square - .008, .07, 5))
        for solid in p.solids[-2:]:
            if again: solid["repeat"] = again
        for side, z, ends in (("near", -.066, (m, w, t)), ("mid", 0.0, dark), ("far", .066, (m, w, t))):
            p.add(stroke(f"column-{side}-{tag}", R, ends[0], ends[1], p.local(R, (x, .335, z)), p.local(R, (x + .001, .96, z)), .019, .0195, role="texture" if side == "mid" else "body", tone=ends[2], repeat=again))
        low, high = {"a": (.52, .88), "b": (.4, .92), "c": (.3, .95), "new": (.3, .9)}[tag]
        for side, z in (("near", -.0795), ("far", .0795)):
            p.add(stroke(f"shade-{side}-{tag}", R, dark[0], dark[1], p.local(R, (x + .0095, low, z)), p.local(R, (x + .011, high, z)), .011, .008, role="texture", tone=dark[2], repeat=again))
        if tag != "a": p.add(stroke(f"crown-shade-{tag}", R, dark[0], dark[1], p.local(R, (x + .0105, 1.026, -.066)), p.local(R, (x + .01, 1.029, .03)), .0115, .0075, role="texture", tone=dark[2], repeat=again))
    for id, z0, z1, low, high in (("end-shade-left", .072, .074, .3, .95), ("end-shade-mid", .006, .008, .35, .8)):
        p.add(stroke(id, R, CI, "neutral-tint", p.local(R, (1.032, low, z0)), p.local(R, (1.033, high, z1)), .014, .009, role="texture", tone=.62))
    for id, y in (("hub-top", .999), ("hub-low", .299)):
        p.add(stroke(id, R, CI, "neutral-tint", p.local(R, (.17, y, 0)), p.local(R, (1.03, y, 0)), .031, .031, role="texture", tone=.62))
    for k, (x, z) in enumerate(((.18, -.064), (.18, .064), (1.02, -.064), (1.02, .064))):
        out = -1 if z < 0 else 1
        shell(p, f"foot-{k + 1}", R, "iron", (x, .144, z, .026, .028, 5), (x, .158, z, .025, .027, 5), (x, .2, z - .003 * out, .018, .018, 4), (x, .24, z, .021, .022, 4), (x, .275, z, .021, .024, 5))
        p.dab(f"foot-rust-{k + 1}", R, "rust", (4.8, 4.8, 0), (x + .004, .168, z + .003 * out), (.0245, .02, .0265))
    pool(p, {f"foot-rust-{k}" for k in (1, 2, 3, 4)})
    hide(p, E_, "foot-rust-2", "foot-rust-4")
    hide(p, F_, "foot-rust-1", "foot-rust-2")
    hide(p, P_, *[f"foot-rust-{k}" for k in (1, 2, 3, 4)])
    for k, (x, y) in enumerate(((.302, .72), (.541, .45), (.9, .835))):
        shell(p, f"chip-{k}", R, "bare", (x - .004, y - .032, -.0865, .006, .004), (x - .003, y, -.0875, .01, .0045), (x - .004, y + .03, -.0865, .006, .004))
        shell(p, f"chip-rust-{k}", R, "rust", (x - .001, y - .1, -.0865, .003, .003), (x, y - .055, -.088, .006, .005), (x - .001, y - .015, -.0885, .005, .005))

    p.dab("plug-top", R, "iron2", (4.4, 0, 4.4), (.141, .999, 0), (.014, .028, .028))
    p.dab("plug-low", R, "iron2", (4.4, 6, 4.4), (1.06, .299, 0), (.015, .029, .029))
    p.branch("valve", R, "brass", (6, 6, 6), (1.046, .999, 0, .026), (1.06, .999, 0, .019), (1.082, 1.0, 0, .024), (1.108, .999, 0, .02), (1.13, .999, 0, .013))
    p.branch("valve-tail", R, "brass", (5.9, 5.9, 5.9), (1.087, .994, 0, .014), (1.0865, .96, 0, .0145), (1.087, .928, 0, .019), (1.087, .92, 0, .018))
    p.branch("valve-stub", R, "pipe", (5.8, 5.8, 5.8), (1.087, .926, 0, .0145), (1.0875, .89, 0, .0145), (1.087, .864, 0, .0145))
    p.branch("valve-wheel", R, "brass", (6.2, 6.2, 6.2), (1.129, .999, 0, .03), (1.133, .999, 0, .034), (1.144, .999, 0, .034), (1.147, .999, 0, .03))
    p.dab("valve-wheel-shade", R, "brass2", (6.3, 6.3, 6.3), (1.1395, .982, .012), (.0085, .0155, .02))
    p.branch("union", R, "brass", (6, 0, 6), (.152, .299, 0, .024), (.137, .299, 0, .017), (.112, .3, 0, .021), (.096, .299, 0, .015))
    p.branch("union-tail", R, "brass", (5.9, 0, 5.9), (.114, .296, 0, .014), (.1145, .26, 0, .0145), (.114, .238, 0, .019), (.114, .23, 0, .018))
    p.branch("union-stub", R, "pipe", (5.8, 0, 5.8), (.114, .234, 0, .0145), (.1135, .2, 0, .0145), (.114, .174, 0, .0145))
    p.dab("union-shade", R, "brass2", (6.1, 0, 0), (.118, .291, -.012), (.018, .011, .012))
    pool(p, {"plug-top", "plug-low", "valve", "valve-tail", "valve-stub", "valve-wheel", "valve-wheel-shade", "union", "union-tail", "union-stub", "union-shade"})
    hide(p, F_, "plug-top", "union", "union-tail", "union-stub", "union-shade")
    hide(p, P_, "valve-tail", "valve-stub", "union-tail", "union-stub", "union-shade")

    lashing(p, .025, .008, ((7, 4.45, 7), (7, 4.46, 8), (4, 4.44, 4), (3.2, 4.2, 1.5)))
    p.cloud("ratchet", "strap", "ratchet", (7.2, 4.48, 7.2), (.39, .562, -.108, .029, .013, 6), (.392, .62, -.111, .032, .016, 6), (.39, .676, -.108, .029, .013, 6))
    p.cloud("ratchet-lever", "strap", "lever", (7.3, 4.49, 7.3), (.389, .598, -.127, .018, .004, 5), (.39, .635, -.129, .02, .0045, 5), (.389, .672, -.127, .018, .004, 5))
    p.cloud("strap-tail", "strap", "strap", (7.1, 4.47, 7.1), (.374, .398, -.101, .013, .004, 6), (.381, .47, -.103, .013, .004, 6), (.386, .57, -.101, .013, .004, 6))
    pool(p, {"ratchet", "ratchet-lever", "strap-tail"})


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.06, 0.0), (.5, .012), (1.2, 0.0), (1.32, -.035), (.7, -.05), (-.03, -.04)])
    s.ground(F_, "ground", ROOT, [(-.46, 0.0), (0.0, .012), (.44, 0.0), (.54, -.035), (.05, -.05), (-.44, -.04)])
    s.ground(P_, "ground", ROOT, [(.2, -.41), (.8, -.424), (1.21, -.41), (1.22, .15), (1.28, -.05), (1.29, -.44), (1.1, -.5), (.4, -.48)])
    for j, z, h in ((1, -.35, .05), (2, 0.0, .0725), (3, .35, .05)):
        p.cloud(f"runner-{j}", "pallet", "wood2", (1, 1, 0), (.6, 0.0, z, .6, h, 8), (.603, .015, z, .6, h + .001, 8), (.6, .03, z, .6, h, 8))
        for i, x in ((1, .0725), (2, .6), (3, 1.1275)):
            p.cloud(f"block-{i}-{j}", "pallet", "wood", (2, 2, 0), (x, .03, z, .0725, h, 5), (x - .003, .065, z + .002, .074, h + .001, 5), (x, .1, z, .0725, h, 5))
    for i, x in ((1, .0725), (2, .6), (3, 1.1275)):
        p.cloud(f"cross-board-{i}", "pallet", "wood2", (2.4, 2.5, 1), (x, .098, 0, .0725, .395, 8), (x + .002, .112, .003, .074, .395, 8), (x, .126, 0, .0725, .395, 8))
    for j, z, bow in ((1, -.3, .003), (2, 0.0, -.003), (3, .3, .002)):
        p.cloud(f"plank-{j}", "pallet", "wood", (3, 4, 2), (.6, .108, z, .6, .1, 10), (.6 + bow, .126, z + bow, .6, .1, 10), (.6, .144, z, .6, .1, 10))
    pool(p, {"runner-1", "runner-2", "runner-3", "cross-board-1", "cross-board-2", "cross-board-3", *[f"block-{i}-{j}" for i in (1, 2, 3) for j in (1, 2, 3)]})
    hide(p, E_, "runner-2", "runner-3", "plank-2", "plank-3", "cross-board-1", "cross-board-2", "cross-board-3", *[f"block-{i}-{j}" for i in (1, 2, 3) for j in (2, 3)])
    hide(p, F_, "cross-board-1", "cross-board-2", *[f"block-{i}-{j}" for i in (1, 2) for j in (1, 2, 3)])
    hide(p, P_, "runner-1", "runner-2", "runner-3", *[f"block-{i}-{j}" for i in (1, 2, 3) for j in (1, 2, 3)])
    touch(p, P_, "plank-shade-1", "pallet", "wood2", [(1.19, -.392, K), (1.192, -.21, K), (1.12, -.24), (1.04, -.33), (.7, -.352), (.3, -.366), (.08, -.392, K)], 2.1, .143, .153)
    touch(p, P_, "plank-shade-2", "pallet", "wood2", [(1.19, -.092, K), (1.192, .09, K), (1.14, .05), (1.09, -.06), (1.07, -.092, K)], 2.1, .143, .153)
    p.cloud("sill-board", "sill", "sill", (3.5, 4.4, 9), (.6, .144, .255, .6, .122, 10), (.603, .16, .253, .6, .125, 10), (.6, .176, .257, .6, .122, 10))
    under(p, "sill-board")
    touch(p, P_, "sill-shade", "sill", "sill2", [(1.19, .14, K), (1.192, .365, K), (1.13, .33), (1.08, .205), (.7, .176), (.25, .142, K)], 9.1, .175, .184)

    at = (.18, .2735, .3665, .46, .5535, .6465, .74, .8335, .9265, 1.02)
    old = [i for i in range(10) if i != 6]
    slits = [(a + .031, b - .031) for a, b in zip(at, at[1:])]
    strokes(p, E_, "hubs", R, "iron2", 5.1, between(slits, .972, 1.024) + between(slits, .272, .326))
    strokes(p, E_, "feet", R, "iron", 4.6, [[(x - .034, .144, K), (x - .024, .2), (x - .026, .28, K), (x + .026, .28, K), (x + .024, .2), (x + .034, .144, K)] for x in (.18, 1.02)])
    strokes(p, E_, "sections", R, "iron", 5, [[(x - .022, .257), (x - .03, .29), (x - .028 + SWAY[i], .63), (x - .03, .99), (x - .02, 1.034), (x, 1.042 + SWAY[i]), (x + .021, 1.032), (x + .03, .985), (x + .028 + SWAY[i + 3], .6), (x + .03, .29), (x + .021, .256)] for i, x in enumerate(at) if i != 6])
    s.wash(E_, "replaced", R, [(.71, .256, K), (.712, .64), (.709, 1.036, K), (.74, 1.041), (.771, 1.037, K), (.769, .6), (.771, .257, K)], *INK["raw"][1:], 5, role="texture")
    under(p, "feet")
    strokes(p, E_, "shade", R, "iron2", 5.2, [[(x - .004, low), (x + .003, (low + top) / 2), (x + .012, top), (x + .025, top - .04), (x + .0265, (low + top) / 2 - .05), (x + .024, low - .01)] for x, low, top in ((.2735, .56, .9), (.46, .44, .93), (.5535, .5, .88), (.6465, .36, .95), (.8335, .3, .92), (.9265, .29, .96), (1.02, .275, .98))])
    s.glaze(E_, "replaced-shade", R, [(.738, .27), (.742, .55), (.755, .93), (.768, .85), (.767, .264, K)], *INK["raw2"][1:], 5.2)
    s.glaze(E_, "chip-rust", R, [(.538, .44), (.545, .5), (.568, .505), (.572, .44), (.558, .34)], *INK["rust"][1:], 5.6)
    crown = [(.151, .99)]
    for i, x in enumerate(at): crown += [(x - .018, 1.036), (x + .002, 1.046 + SWAY[i]), (x + .02, 1.034), (x + .0467, 1.0)][: 4 if i < 9 else 3]
    s.pencil(E_, "crowns", R, crown, 5.8)
    s.pencil(E_, "edge-front", R, [(1.051, 1.0), (1.048, .62), (1.05, .27)], 5.8)
    s.pencil(E_, "edge-rear", R, [(.15, .96), (.153, .62), (.151, .3)], 5.8)

    s.wash(F_, "sections", R, [(-.076, .256), (-.09, .3), (-.087, .62), (-.09, .99), (-.07, 1.04), (0.0, 1.042), (.07, 1.038), (.09, .98), (.087, .6), (.09, .3), (.075, .255), (0.0, .253)], *INK["iron"][1:], 5)
    strokes(p, F_, "feet", R, "iron", 4.6, [[(q * .034, .144, K), (q * .042, .27, K), (q * .087, .27, K), (q * .08, .2), (q * .093, .144, K)] for q in (-1, 1)])
    for shape in [shape for shape in s.views[F_] if shape["id"] in ("sections", "feet")]: s._add(F_, dict(shape, id=shape["id"] + "-paper", swatch="paper", tone=.95, role="texture", z=shape["z"] - .05))
    strokes(p, F_, "shade", R, "iron2", 5.2, [[(.04, .29), (.05, .55), (.062, .92), (.08, .95), (.083, .6), (.08, .28)], [(-.032, .29, K), (-.027, .48), (-.02, .68), (-.004, .85, K), (.004, .66), (.006, .46), (.002, .295, K)]])

    strokes(p, P_, "hubs", R, "iron2", 5.1, between(slits, -.031, .031))
    strokes(p, P_, "sections", R, "iron", 5, [[(x - .02, -.088), (x - .03, -.05), (x - .029, .05), (x - .02, .088), (x + .02, .087), (x + .03, .05), (x + .029 + SWAY[i], -.04), (x + .02, -.088)] for i, x in enumerate(at) if i != 6])
    s.wash(P_, "replaced", R, [(.71, -.088, K), (.712, 0.0), (.71, .088, K), (.771, .087, K), (.769, 0.0), (.771, -.088, K)], *INK["raw"][1:], 5, role="texture")
    for shape in [shape for shape in s.views[P_] if shape["id"] in ("sections", "replaced")]: s._add(P_, dict(shape, id=shape["id"] + "-paper", swatch="paper", tone=.95, role="texture", z=4.95))
    strokes(p, P_, "shade", R, "iron2", 5.2, [[(x - .006, -.08), (x + .004, -.02), (x + .014, .045), (x + .025, .03), (x + .026, -.05), (x + .016, -.082)] for x in (at[i] for i in old[2:])])
    s.glaze(P_, "replaced-shade", R, [(.738, -.08), (.747, -.01), (.76, .05), (.768, .03), (.767, -.08, K)], *INK["raw2"][1:], 5.2)

    for i, x in enumerate(at):
        ink, dark = ("raw", "raw2") if i == 6 else ("iron", "iron2")
        a = 2 * SWAY[i]
        shell(p, f"section-{i + 1:02d}", R, ink, (x, .254, 0, .02, .072, 5), (x, .28, 0, .03, .088, 5), (x + a, .62, a, .028, .087, 5), (x, .98, 0, .03, .089, 5), (x, 1.026, 0, .026 if i == 6 else .023, .084, 5), (x, 1.042, 0, .018 if i == 6 else .01, .07, 5))
        if i not in (0, 2):
            low, top = {1: (.56, .9), 3: (.44, .93), 4: (.5, .88), 5: (.36, .95), 6: (.28, .93), 7: (.3, .92), 8: (.29, .96), 9: (.275, .98)}[i]
            for side, z in (("near", -.084), ("far", .084)):
                shell(p, f"shade-{side}-{i + 1:02d}", R, dark, (x + .013, low, z, .009, .007), (x + .0125, low + .08, z, .0145, .013), (x + .014, (low + top) / 2, z, .013, .013), (x + .018, top, z, .006, .006))
                pool(p, {f"shade-{side}-{i + 1:02d}"})
        if i in (4, 5, 6, 7, 8, 9): p.add(stroke(f"crown-shade-{i + 1:02d}", R, INK[dark][0], INK[dark][1], p.local(R, (x + .016, 1.024, -.055)), p.local(R, (x + .015, 1.028, .03)), .0165, .011, role="texture", tone=.62))
    shell(p, "end-shade", R, "iron2", (1.044, .3, .05, .01, .02), (1.046, .5, .052, .014, .028), (1.046, .8, .058, .013, .022), (1.043, .94, .064, .008, .012))
    shell(p, "chip-rust-1", R, "rust", (.556, .34, -.092, .004, .006), (.553, .42, -.094, .013, .01), (.553, .5, -.092, .01, .006))
    pool(p, {"end-shade", "chip-rust-1"})
    for id, y in (("hub-top", .999), ("hub-low", .299)):
        p.add(stroke(id, R, CI, "neutral-tint", p.local(R, (.18, y, 0)), p.local(R, (1.02, y, 0)), .031, .031, role="texture", tone=.62))
    for k, (x, z) in enumerate(((.18, -.064), (.18, .064), (1.02, -.064), (1.02, .064))):
        shell(p, f"foot-{k + 1}", R, "iron", (x, .144, z, .034, .029, 4), (x, .165, z, .031, .027, 4), (x, .21, z, .023, .02, 4), (x, .275, z, .026, .024, 4))
        p.dab(f"foot-rust-{k + 1}", R, "rust", (4.8, 4.8, 0), (x + .005, .172, z), (.032, .026, .03))
    pool(p, {f"foot-rust-{k}" for k in (1, 2, 3, 4)})
    hide(p, E_, "foot-rust-2", "foot-rust-4")
    hide(p, F_, "foot-rust-1", "foot-rust-2")
    hide(p, P_, *[f"foot-rust-{k}" for k in (1, 2, 3, 4)])
    p.branch("valve", R, "brass", (6, 6, 6), (1.046, .999, 0, .024), (1.08, 1.0, 0, .026), (1.12, .999, 0, .018))
    p.branch("valve-tail", R, "brass", (5.9, 5.9, 5.9), (1.087, .99, 0, .016), (1.0875, .93, 0, .0175), (1.087, .866, 0, .016))
    p.branch("valve-wheel", R, "brass2", (6.2, 6.2, 6.2), (1.118, .999, 0, .034), (1.13, .999, 0, .038), (1.147, .999, 0, .034))
    p.branch("union", R, "brass", (6, 0, 6), (.153, .299, 0, .022), (.12, .3, 0, .022), (.097, .299, 0, .016))
    p.branch("union-tail", R, "brass", (5.9, 0, 5.9), (.114, .292, 0, .016), (.1135, .23, 0, .0175), (.114, .174, 0, .016))
    pool(p, {"valve", "valve-tail", "valve-wheel", "union", "union-tail"})
    hide(p, F_, "union", "union-tail")
    hide(p, P_, "valve-tail", "union-tail")

    lashing(p, .03, .012, ((7, 4.45, 7), (7, 4.46, 8), (4, 4.44, 4), (3.2, 4.2, 1.5)))
    p.cloud("ratchet", "strap", "ratchet", (7.2, 4.48, 7.2), (.39, .55, -.113, .034, .014, 5), (.393, .62, -.117, .037, .018, 5), (.39, .69, -.113, .034, .014, 5))
    pool(p, {"ratchet"})


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.08, 0.0), (.5, .02), (1.2, 0.0), (1.36, -.07), (.6, -.1), (-.04, -.08)])
    s.ground(F_, "ground", ROOT, [(-.48, 0.0), (0.0, .02), (.44, 0.0), (.58, -.07), (.05, -.1), (-.45, -.08)])
    s.ground(P_, "ground", ROOT, [(.3, -.41), (.9, -.43), (1.21, -.4), (1.22, .1), (1.31, -.1), (1.33, -.46), (1.1, -.54), (.5, -.52)])
    for i, x in ((1, .0725), (2, .6), (3, 1.1275)):
        for j, z, h in ((1, -.35, .05), (2, 0.0, .0725), (3, .35, .05)):
            p.cloud(f"foot-block-{i}-{j}", "pallet", "wood2", (1, 1, 0), (x, 0.0, z, .0725, h, 5), (x + .004, .05, z, .075, h + .002, 5), (x, .104, z, .0725, h, 5))
        p.cloud(f"beam-{i}", "pallet", "wood2", (0, 1.5, 1), (x, .09, 0, .0725, .39, 6), (x + .003, .108, .004, .075, .39, 6), (x, .128, 0, .0725, .39, 6))
    for j, z, h, bow in ((1, -.31, .09, .004), (2, 0.0, .1, -.004), (3, .31, .09, .004)):
        p.cloud(f"plank-{j}", "pallet", "wood", (3, 4, 2), (.6, .09, z, .6, h, 8), (.6 + bow, .117, z + bow, .6, h, 8), (.6, .144, z, .6, h, 8))
    pool(p, {"beam-1", "beam-2", "beam-3", *[f"foot-block-{i}-{j}" for i in (1, 2, 3) for j in (1, 2, 3)]})
    hide(p, E_, "beam-1", "beam-2", "beam-3", "plank-2", "plank-3", *[f"foot-block-{i}-{j}" for i in (1, 2, 3) for j in (2, 3)])
    hide(p, F_, "beam-1", "beam-2", *[f"foot-block-{i}-{j}" for i in (1, 2) for j in (1, 2, 3)])
    hide(p, P_, *[f"foot-block-{i}-{j}" for i in (1, 2, 3) for j in (1, 2, 3)])
    touch(p, P_, "plank-shade", "pallet", "wood2", [(1.18, -.385, K), (1.183, -.235, K), (1.08, -.29), (.7, -.325), (.2, -.383, K)], 2.1, .142, .162)
    p.cloud("sill-board", "sill", "sill", (3.5, 4.4, 9), (.6, .144, .275, .6, .12, 8), (.605, .17, .272, .6, .125, 8), (.6, .194, .277, .6, .12, 8))
    under(p, "sill-board")
    touch(p, P_, "sill-shade", "sill", "sill2", [(1.18, .165, K), (1.183, .375, K), (1.09, .31), (.95, .23), (.4, .167, K)], 9.1, .192, .21)

    s.wash(E_, "sections", R, [(.15, .144, K), (.146, .6), (.152, 1.03, K), (.4, 1.046), (.7, 1.038), (1.048, 1.042, K), (1.054, .6), (1.05, .144, K), (.972, .146, K), (.965, .252, K), (.6, .258), (.236, .25, K), (.228, .146, K)], *INK["iron"][1:], 5)
    s.wash(E_, "replaced", R, [(.68, .262, K), (.677, .65), (.682, 1.036, K), (.77, 1.035, K), (.774, .6), (.769, .26, K)], *INK["raw"][1:], 5.1, role="texture")
    s.wash(F_, "sections", R, [(-.09, .144, K), (-.094, .6), (-.088, 1.035, K), (0.0, 1.045), (.088, 1.036, K), (.094, .6), (.09, .144, K), (0.0, .148)], *INK["iron"][1:], 5)
    s.wash(P_, "sections", R, [(.15, -.088, K), (.146, 0.0), (.15, .088, K), (.6, .092), (1.05, .087, K), (1.054, 0.0), (1.05, -.088, K), (.6, -.092)], *INK["iron"][1:], 5)
    s.wash(P_, "replaced", R, [(.68, -.086, K), (.678, 0.0), (.68, .086, K), (.77, .085, K), (.773, 0.0), (.77, -.086, K)], *INK["raw"][1:], 5.1, role="texture")
    under(p, "sections")
    bars = ((.23, .275, .6), (.515, .275, .74), (.86, .275, .92), (.985, .17, .99))
    strokes(p, E_, "shade", R, "iron2", 5.2, [[(x - .034, low, K), (x - .026, low + .16), (x - .008, top - .1), (x + .014, top), (x + .029, top - .08), (x + .034, low + .2), (x + .032, low + .004, K)] for x, low, top in bars])
    s.glaze(E_, "replaced-shade", R, [(.725, .275), (.732, .55), (.752, .9), (.768, .7), (.763, .27, K)], *INK["raw2"][1:], 5.3)
    s.glaze(F_, "shade", R, [(.01, .17), (.03, .5), (.055, .93), (.082, .9), (.084, .5), (.08, .16, K)], *INK["iron2"][1:], 5.2)
    strokes(p, P_, "shade", R, "iron2", 5.2, [[(x - .03, -.08), (x - .01, -.01), (x + .016, .045), (x + .034, .0), (x + .03, -.08)] for x in (.515, .86, .975)])

    shell(p, "radiator-mass", R, "iron", (.6, .25, 0, .445, .084, 6), (.6, .3, 0, .45, .09, 6), (.603, .65, .002, .45, .09, 6), (.6, 1.0, 0, .45, .089, 6), (.6, 1.043, 0, .44, .078, 6))
    for name, x in (("rear", .19), ("front", 1.01)):
        for side, z in (("near", -.062), ("far", .062)):
            shell(p, f"leg-{name}-{side}", R, "iron", (x, .144, z, .04, .03, 5), (x, .2, z, .035, .025, 5), (x, .27, z, .04, .028, 5))
    shell(p, "replaced", R, "raw", (.725, .256, 0, .043, .09, 5), (.727, .65, 0, .048, .098, 5), (.725, 1.0, 0, .045, .097, 5), (.725, 1.054, 0, .038, .08, 5))
    for k, (x, low, top) in enumerate(bars):
        for side, z in (("near", -.082), ("far", .082)):
            shell(p, f"shade-{side}-{k + 1}", R, "iron2", (x + .006, low + .01, z, .02, .012), (x + .004, low + .12, z, .036, .026), (x + .006, (low + top) / 2, z, .032, .026), (x + .014, top, z, .014, .01))
        if k: shell(p, f"crown-shade-{k + 1}", R, "iron2", (x + .006, 1.02, -.015, .032, .062, 3), (x + .006, 1.05, -.018, .028, .055, 3), (x + .006, 1.058, -.02, .014, .035, 3))
    shell(p, "replaced-shade", R, "raw2", (.75, .28, -.09, .013, .012), (.748, .42, -.094, .02, .02), (.752, .7, -.094, .018, .02), (.758, .9, -.09, .008, .01))
    shell(p, "end-shade", R, "iron2", (1.045, .2, .035, .01, .025), (1.05, .4, .038, .022, .04), (1.05, .75, .05, .02, .03), (1.045, .95, .062, .01, .015))
    pool(p, {"replaced-shade", "end-shade", "shade-near-1", "shade-near-2", "shade-near-3", "shade-near-4", "shade-far-1", "shade-far-2", "shade-far-3", "shade-far-4", "crown-shade-2", "crown-shade-3", "crown-shade-4"})
    p.dab("valve", R, "brass", (6, 6, 6), (1.093, .985, 0), (.054, .04, .04))
    p.dab("union", R, "brass", (6, 0, 6), (.115, .299, 0), (.036, .038, .036))
    pool(p, {"valve", "union"})
    hide(p, F_, "union")
    lashing(p, .035, .02, ((7, 4.45, 7), (7, 4.46, 8), (4, 4.44, 4), (3.2, 4.2, 1.5)))


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.12, 0.0), (.6, .03), (1.36, 0.0), (1.3, -.2), (-.04, -.18)])
    s.ground(F_, "ground", ROOT, [(-.52, 0.0), (0.0, .03), (.56, 0.0), (.5, -.2), (-.46, -.18)])
    s.ground(P_, "ground", ROOT, [(.5, -.45), (1.23, -.42), (1.25, .1), (1.42, -.2), (1.3, -.62)])
    s.wash(E_, "pallet", "pallet", [(0.0, 0.0, K), (-.004, .07), (0.0, .144, K), (.6, .15), (1.2, .144, K), (1.206, .07), (1.2, 0.0, K), (.6, .005)], *INK["wood"][1:], 1, role="texture")
    s.wash(F_, "pallet", "pallet", [(-.4, 0.0, K), (-.4, .144, K), (0.0, .15), (.4, .144, K), (.4, 0.0, K), (.3, 0.0, K), (.285, .085), (.1, .085), (.075, 0.0, K), (-.075, 0.0, K), (-.1, .085), (-.285, .085), (-.3, 0.0, K)], *INK["wood"][1:], 1, role="texture")
    strokes(p, E_, "runners", "pallet", "wood2", 1.1, [[(.02, .01, K), (.02, .06), (.5, .072), (1.18, .098, K), (1.185, .012, K), (.6, .014)]])
    strokes(p, F_, "runners", "pallet", "wood2", 1.1, [[(-.385, .01, K), (-.38, .09, K), (-.315, .085, K), (-.31, .01, K)], [(-.06, .01, K), (-.055, .085, K), (.075, .09, K), (.065, .01, K)], [(.31, .01, K), (.32, .09, K), (.385, .1, K), (.388, .01, K)]])
    s.wash(P_, "pallet", "pallet", [(0.0, -.4, K), (-.006, 0.0), (0.0, .4, K), (.6, .406), (1.2, .4, K), (1.206, 0.0), (1.2, -.4, K), (.6, -.406)], *INK["wood"][1:], 1, role="texture")
    for j, z, h in ((1, -.35, .05), (2, 0.0, .075), (3, .35, .05)):
        shell(p, f"runner-{j}", "pallet", "wood2", (.6, 0.0, z, .6, h, 6), (.605, .05, z, .6, h, 6), (.6, .1, z, .6, h, 6))
    shell(p, "deck", "pallet", "wood", (.6, .08, 0, .6, .4, 8), (.606, .11, -.005, .6, .4, 8), (.6, .144, 0, .6, .4, 8))
    pool(p, {"runner-1", "runner-2", "runner-3"})
    touch(p, P_, "pallet-touch", "pallet", "wood2", [(1.17, -.38, K), (1.175, -.02, K), (1.04, -.2), (.6, -.27), (.12, -.375, K)], 1.1, .14, .18)
    p.cloud("sill-board", "sill", "sill", (2, 2, 9), (.6, .144, .255, .6, .12, 6), (.606, .18, .252, .6, .125, 6), (.6, .219, .257, .6, .12, 6))
    under(p, "sill-board")
    pool(p, {"sill-board"})

    s.wash(E_, "sections", R, [(.15, .144, K), (.142, .6), (.155, 1.035, K), (.6, 1.05), (1.046, 1.035, K), (1.058, .6), (1.05, .144, K), (.86, .15, K), (.83, .27), (.6, .285), (.37, .27), (.34, .15, K)], *INK["iron"][1:], 5)
    s.wash(F_, "sections", R, [(-.1, .144, K), (-.106, .6), (-.096, 1.035, K), (.096, 1.038, K), (.106, .6), (.1, .144, K)], *INK["iron"][1:], 5)
    s.wash(P_, "sections", R, [(.15, -.098, K), (.142, 0.0), (.15, .098, K), (.6, .104), (1.05, .098, K), (1.058, 0.0), (1.05, -.098, K), (.6, -.104)], *INK["iron"][1:], 5)
    under(p, "sections")
    s.wash(E_, "replaced", R, [(.6, .31, K), (.594, .65), (.604, 1.0, K), (.775, .995, K), (.783, .6), (.773, .305, K)], *INK["raw2"][1:], 5.1, role="texture")
    s.wash(P_, "replaced", R, [(.6, -.09, K), (.596, 0.0), (.602, .09, K), (.775, .088, K), (.781, 0.0), (.773, -.09, K)], *INK["raw2"][1:], 5.1, role="texture")
    s.glaze(E_, "shade", R, [(.85, .3), (.87, .55), (.93, .86), (1.03, .8), (1.035, .4), (1.02, .19), (.9, .19)], *INK["iron2"][1:], 5.2)
    s.glaze(F_, "shade", R, [(-.05, .2), (-.01, .5), (.04, .85), (.09, .7), (.09, .19, K)], *INK["iron2"][1:], 5.2)
    s.glaze(P_, "shade", R, [(.84, -.085), (.88, .0), (.96, .06), (1.035, .03), (1.03, -.085, K)], *INK["iron2"][1:], 5.2)
    shell(p, "radiator-mass", R, "iron", (.6, .26, 0, .435, .092, 5), (.6, .34, 0, .45, .1, 5), (.605, .65, .004, .45, .1, 5), (.6, .97, 0, .45, .099, 5), (.6, 1.044, 0, .43, .08, 5))
    for name, x in (("rear", .245), ("front", .955)):
        shell(p, f"leg-{name}", R, "iron", (x, .144, 0, .095, .098, 5), (x, .22, 0, .088, .092, 5), (x, .31, 0, .1, .095, 5))
    shell(p, "replaced", R, "raw2", (.688, .29, 0, .086, .106, 7), (.691, .6, 0, .09, .112, 7), (.688, .95, 0, .089, .11, 7), (.688, 1.056, 0, .084, .1, 7))
    for side, z in (("near", -.09), ("far", .09)):
        shell(p, f"shade-{side}", R, "iron2", (.955, .17, z, .075, .034, 5), (.948, .4, z, .096, .046, 5), (.955, .64, z, .086, .044, 5), (.985, .86, z, .05, .03, 5))
    shell(p, "end-shade", R, "iron2", (1.035, .17, .005, .03, .085, 5), (1.045, .4, .005, .042, .09, 5), (1.045, .64, .012, .038, .08, 5), (1.035, .85, .03, .026, .055, 5))
    pool(p, {"replaced", "shade-near", "shade-far", "end-shade"})


SHEETS = [
    (50, s50,
     [("Fifteen upright strokes of the flat brush with bare paper between them, a dark touch down the right of each, the replaced section raw in sienna; dark hub strings in the slits, one scalloped pencil line over the crowns, an ochre valve, a green strap.",
       "Fünfzehn stehende Striche des Flachpinsels mit blankem Papier dazwischen, je ein dunkler Zug an der rechten Seite, das ersetzte Glied roh in Siena; dunkle Nabenstränge in den Fugen, eine gebogte Bleistiftlinie über den Köpfen, ein Ventil in Ocker, ein grüner Gurt."),
      ("Sections 38 mm wide instead of 46 mm so that the slits stay 22 mm of bare paper, the end section with two slots of 25 mm; the strap web is painted 8 mm thick instead of 2 mm, the handwheel 18 mm instead of 12 mm; everything else in its true size.",
       "Glieder 38 mm breit statt 46 mm, damit die Fugen 22 mm blankes Papier bleiben, das Endglied mit zwei Schlitzen von 25 mm; das Gurtband ist 8 mm dick gemalt statt 2 mm, das Handrad 18 mm statt 12 mm; alles andere in wahrer Größe."),
      ("All old sections are one load of the brush without a contour, only five open pencil strokes hold the edges; three of the six paint chips as paper spots with a rust run; bushes and nuts swell out of the brass line.",
       "Alle alten Glieder sind eine Pinselfüllung ohne Kontur, nur fünf offene Bleistiftstriche halten die Kanten; drei der sechs Farbabplatzungen als Papierflecken mit Rostlauf; Reduzierstücke und Muttern schwellen aus der Messinglinie."),
      ("Column edges in the side elevation, casting relief, nails, the bores of the two pipe stubs.", "Säulenkanten in der Seitenansicht, Gussrelief, Nägel, die Bohrungen der zwei Rohrstummel.")],
     [("Every section has a soft bottom and top header and three round columns, the slits and slots are open; the middle columns, the hub strings and one slim drag on each outer column are the second wash.",
       "Jedes Glied hat einen weichen unteren und oberen Kopf und drei runde Säulen, Fugen und Schlitze sind offen; die mittleren Säulen, die Nabenstränge und je ein schmaler Zug an jeder äußeren Säule sind die zweite Lavierung."),
      ("Columns 38 mm, headers 39 mm, dark drags 22 mm wide and 2 to 4 mm proud, strap bands 8 mm on their six bones.",
       "Säulen 38 mm, Köpfe 39 mm, dunkle Züge 22 mm breit und 2 bis 4 mm vorstehend, Gurtbänder 8 mm auf ihren sechs Knochen."),
      ("Sections repeat in groups of four, five and five with the replaced one between; the feet are waisted lofts with a rust lens each.",
       "Die Glieder wiederholen sich in Gruppen von vier, fünf und fünf mit dem ersetzten dazwischen; die Füße sind taillierte Lofts mit je einer Rostlinse."),
      ("Ground wash, pencil contours, bores of the stubs, nails.", "Bodenlavierung, Bleistiftkonturen, Bohrungen der Stummel, Nägel.")]),
    (100, s100,
     [("Ten wider strokes stand for the fifteen sections, the seventh in raw sienna; seven of them carry a dark drag, the crowns are one scalloped pencil line, one rust bloom sits on the front.",
       "Zehn breitere Striche stehen für die fünfzehn Glieder, der siebte in rohem Siena; sieben tragen einen dunklen Zug, die Köpfe sind eine gebogte Bleistiftlinie, eine Rostblüte sitzt auf der Vorderseite."),
      ("Strokes 60 mm wide with slits of 33 mm (0.33 mm on paper), strap 60 mm wide and 12 mm thick, feet flared to 68 mm.",
       "Striche 60 mm breit mit Fugen von 33 mm (0,33 mm auf dem Papier), Gurt 60 mm breit und 12 mm dick, Füße auf 68 mm ausgestellt."),
      ("Sections are whole slabs without columns; five deck boards become three planks with their cross boards showing in the gaps; each brass tail and its pipe stub are one line.",
       "Glieder sind ganze Platten ohne Säulen; aus fünf Deckbrettern werden drei Bohlen, in den Fugen zeigen sich die Querbretter; jeder Messinganschluss und sein Rohrstummel sind eine Linie."),
      ("Plugs, ratchet lever, strap tail, wood grain, paint chips but one, sepia pool.", "Stopfen, Ratschenhebel, Gurtende, Holzmaserung, Farbabplatzungen bis auf eine, Sepialache.")],
     [("Ten soft slabs on two dark hub strings with open slits; dark lenses run down the right half of both faces and over six crowns.",
       "Zehn weiche Platten auf zwei dunklen Nabensträngen mit offenen Fugen; dunkle Linsen laufen an beiden Seiten rechts herab und über sechs Köpfe."),
      ("Slabs 60 mm, lenses 29 mm wide and 7 mm proud, wood and sill touches 9 mm proud.", "Platten 60 mm, Linsen 29 mm breit und 7 mm vorstehend, Tupfer auf Holz und Fensterbrett 9 mm vorstehend."),
      ("Four waisted feet with a rust lens each, valve as body, tail and wheel, union as body and tail.", "Vier taillierte Füße mit je einer Rostlinse, Ventil als Körper, Anschluss und Rad, Verschraubung als Körper und Anschluss."),
      ("Ground wash, columns, lever, strap tail, grain.", "Bodenlavierung, Säulen, Hebel, Gurtende, Maserung.")]),
    (200, s200,
     [("One pale wash with the notch between the feet, four loose dark strokes that recall the sections and one band of raw sienna; two ochre dots for valve and union, one green line for the strap.",
       "Eine helle Lavierung mit der Kerbe zwischen den Füßen, vier lose dunkle Striche, die an die Glieder erinnern, und ein Band in rohem Siena; zwei Ockerpunkte für Ventil und Verschraubung, eine grüne Linie für den Gurt."),
      ("Dark strokes 65 mm, sienna band 90 mm instead of 46 mm, strap 70 mm wide and 20 mm thick, sill board 50 mm thick.", "Dunkle Striche 65 mm, Sienaband 90 mm statt 46 mm, Gurt 70 mm breit und 20 mm dick, Fensterbrett 50 mm dick."),
      ("All sections, hubs and feet merge into one mass; the pallet is three planks on nine dark blocks.", "Alle Glieder, Naben und Füße verschmelzen zu einer Masse; die Palette sind drei Bohlen auf neun dunklen Klötzen."),
      ("Slits, ratchet, handwheel, pipe stubs, rust, every pencil detail.", "Fugen, Ratsche, Handrad, Rohrstummel, Rost, alle Bleistiftdetails.")],
     [("One soft block on four short legs, dark lenses in the rhythm of the strokes on both faces and over the crown, the sienna section as its own band around the block.",
       "Ein weicher Block auf vier kurzen Beinen, dunkle Linsen im Rhythmus der Striche auf beiden Seiten und über dem Kopf, das Sienaglied als eigenes Band um den Block."),
      ("Lenses 72 mm wide and 18 mm proud, sienna band 8 to 10 mm proud, touches on wood 16 to 18 mm.", "Linsen 72 mm breit und 18 mm vorstehend, Sienaband 8 bis 10 mm vorstehend, Tupfer auf Holz 16 bis 18 mm."),
      ("Valve and union are two round drops; the strap keeps its six bands so that it still folds.", "Ventil und Verschraubung sind zwei runde Tropfen; der Gurt behält seine sechs Bänder und faltet sich weiterhin."),
      ("Ground wash, slits, ratchet.", "Bodenlavierung, Fugen, Ratsche.")]),
    (500, s500,
     [("One pale blot in pencil with the notch below, a dark drop in the lower right and the sienna section as the sign of its repair, on an ochre dash.",
       "Ein heller Fleck in Bleistift mit der Kerbe unten, ein dunkler Tropfen unten rechts und das Sienaglied als Zeichen der Reparatur, auf einem Ockerstrich."),
      ("Sienna section 180 mm wide instead of 46 mm, depth 200 mm instead of 180 mm, sill board 75 mm thick.", "Sienaglied 180 mm breit statt 46 mm, Tiefe 200 mm statt 180 mm, Fensterbrett 75 mm dick."),
      ("Only the radiator carries the pencil; pallet and sill board are washes without a line.", "Nur der Heizkörper trägt den Bleistift; Palette und Fensterbrett sind Lavierungen ohne Linie."),
      ("Strap, valve, union, sections, every pencil detail.", "Gurt, Ventil, Verschraubung, Glieder, alle Bleistiftdetails.")],
     [("A soft block on two broad feet with a sienna band around it and dark drops low on the front end, on both faces and round the end.",
       "Ein weicher Block auf zwei breiten Füßen mit einem Sienaband darum und dunklen Tropfen tief am vorderen Ende, auf beiden Seiten und um die Stirn."),
      ("Drops 35 to 40 mm proud, sienna band 10 mm proud, pallet touch 36 mm.", "Tropfen 35 bis 40 mm vorstehend, Sienaband 10 mm vorstehend, Palettentupfer 36 mm."),
      ("The pallet is a deck on three runners with both fork openings, the sill board one bar on its own bone.", "Die Palette ist ein Deck auf drei Kufen mit beiden Gabelöffnungen, das Fensterbrett ein Balken auf eigenem Knochen."),
      ("Ground wash, strap, fittings.", "Bodenlavierung, Gurt, Armaturen.")]),
]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
