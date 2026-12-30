"""🪨 Reclaimed roof slates in a slatted crate in aquarell at 1:50, 1:100, 1:200 and 1:500: a warm sienna crate on an ochre pallet round four rows of slate laid as a comb of neutral-tint brush strokes, and fifteen pale slates with pooled tails, dark lapped heads and lichen that lie on five old sarking boards when they are nailed again. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, LIMB, text, ring, stroke, slab, soft, cut, flowing
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/reclaimed-slate-crate", "yard"
SC, SW, PT, CT, LT, ST = "slate-clean", "slate-weathered", "pallet-timber", "crate-timber", "lath-timber", "sarking-timber"
INK = {"slate": (SC, "neutral-tint-pale", .9), "slate2": (SC, "neutral-tint", .66), "core": (SC, "sepia", .5), "sheen": (SC, "shadow-blue", .75),
       "tail": (SW, "neutral-tint-pale", .88), "tail2": (SW, "neutral-tint", .62), "bore": (SW, "sepia", .5), "spall": (SW, "paper", .95), "moss": (SW, "sap-green", .6), "lichen": (SW, "yellow-ochre", .65), "cool": (SW, "shadow-blue", .75),
       "pine": (PT, "yellow-ochre-pale", .9), "pine2": (PT, "yellow-ochre", .68), "scuff": (PT, "neutral-tint", .5),
       "crate": (CT, "burnt-sienna-pale", .88), "crate2": (CT, "burnt-sienna", .68), "nail": (CT, "sepia", .5), "bare": (CT, "paper", .95),
       "lath": (LT, "yellow-ochre-pale", .9), "sark": (ST, "burnt-sienna-pale", .9), "sark2": (ST, "burnt-sienna", .68), "check": (ST, "sepia", .5)}
NOTES = text("Seven hundred and sixty reclaimed roof slates on edge in a slatted crate, painted wet: the rows are a pale neutral wash with the slate edges set into it as a comb of darker brush strokes, the crate is pale sienna inside a swaying pencil line with the full pigment pooling low on the right, the pallet is ochre. The fifteen slates that are nailed again lie on old sarking boards; each has its own pooled tail, the top course shows the dark lapped heads with spalled nail holes, lost corners and lichen stay as touches of the brush.",
             "Siebenhundertsechzig gebrauchte Dachschiefer hochkant in einer Lattenkiste, nass gemalt: die Reihen sind eine helle neutrale Lavierung, in die die Schieferkanten als Kamm dunklerer Pinselstriche gesetzt sind, die Kiste ist helles Siena in einer schwankenden Bleistiftlinie, das volle Pigment sammelt sich unten rechts, die Palette ist Ocker. Die fünfzehn wieder genagelten Schiefer liegen auf alten Schalbrettern; jeder hat seinen eigenen Farbsaum am Fuß, das oberste Gebinde zeigt die dunklen überdeckten Köpfe mit ausgeplatzten Nagellöchern, verlorene Ecken und Flechten bleiben als Pinseltupfer.")


def isles(p, view, id, bone, rings, ink, z, role="texture"):
    """💧 Several separate touches of one brush load as one wash."""
    p.s.wash(view, id, bone, rings[0], INK[ink][1], INK[ink][2], z, role=role, holes=rings[1:])


def press(p, id, bone, ink, plane, outline, lo, hi, role="texture"):
    """🌘 A thin body of the model cut from a hand-drawn world outline (xy: x, y through z; zx: z, x through y; yz: y, z through x) between two world depths."""
    o = p.s.bones[bone]["frame"]["o"]
    a, b, c = {"xy": (0, 1, 2), "zx": (2, 0, 1), "yz": (1, 2, 0)}[plane]
    p.add(cut(id, bone, INK[ink][0], INK[ink][1], [(q[0] - o[a], q[1] - o[b]) for q in outline], plane, lo - o[c], hi - o[c], role=role, tone=INK[ink][2]))


def frame(p, id, bone, ink, plane, outline, gaps, lo, hi):
    """🪟 A wall of the model with its gaps cut through, from world outlines."""
    o = p.s.bones[bone]["frame"]["o"]
    a, b, c = {"xy": (0, 1, 2), "zx": (2, 0, 1), "yz": (1, 2, 0)}[plane]
    put = lambda ring_: [(q[0] - o[a], q[1] - o[b]) for q in ring_]
    p.add(cut(id, bone, INK[ink][0], INK[ink][1], put(outline), plane, lo - o[c], hi - o[c], tone=INK[ink][2], holes=[put(g) for g in gaps]))


def box(p, id, bone, ink, x, y, z, role="body", round=.004, **extra):
    """🧱 A softened box of the model between world bounds."""
    at = p.local(bone, ((x[0] + x[1]) / 2, (y[0] + y[1]) / 2, (z[0] + z[1]) / 2))
    p.add(slab(id, bone, INK[ink][0], INK[ink][1], (x[1] - x[0], y[1] - y[0], z[1] - z[0]), at, role=role, tone=INK[ink][2], round=round, **extra))


def swap(points):
    """🔁 A drawn outline with its two axes exchanged (plan x, z to z, x; front z, y to y, z)."""
    return [(q[1], q[0]) for q in points]


def brushed(sections, across):
    """🖌️ The placed sections of a touch with the spline laid through them and both ends drawn in to the round tip of the brush; `across` is the index of the half width."""
    narrow = lambda q, step, part: tuple(q[0] + step if k == 0 else c * part if k == across else c for k, c in enumerate(q))
    first, last = sections[0], sections[-1]
    reach = lambda q: min(.4 * q[across], .012)
    return [narrow(first, -reach(first), .35), narrow(first, -.6 * reach(first), .78), *flowing(sections, 3), narrow(last, .6 * reach(last), .78), narrow(last, reach(last), .35)]


def leaf(p, id, bone, ink, z, w, *sections, role="texture"):
    """🍂 A flat body in the plane of a slate, the same in the three views and in the model: sections (along the slate, centre across it, half width), between the two depths `w` of the slate frame."""
    mat, swatch, tone = INK[ink]
    placed = [(u, v, (w[0] + w[1]) / 2, half, (w[1] - w[0]) / 2, 9 if role == "body" else 4) for u, v, half in sections]
    if role == "texture":
        placed = brushed(placed, 3)
    p._loft(id, bone, placed, LIMB, swatch, tone, z, role, ALL)
    p.add(soft(id, bone, mat, swatch, placed, rot=LIMB, role=role, tone=tone))


def plank(p, id, bone, ink, z, v, *sections, role="body", solid=True):
    """🪵 A flat body in the plane of a sarking board: sections (across the board, centre along it, half length), between the two heights `v` over its face."""
    mat, swatch, tone = INK[ink]
    placed = [(u, (v[0] + v[1]) / 2, w, (v[1] - v[0]) / 2, half, 9 if role == "body" else 4) for u, w, half in sections]
    if role == "texture":
        placed = brushed(placed, 4)
    p._loft(id, bone, placed, LIMB, swatch, tone, z, role, ALL)
    if solid:
        p.add(soft(id, bone, mat, swatch, placed, rot=LIMB, role=role, tone=tone))


def teeth(groups):
    """🪮 The placed strokes of a comb: groups (first edge, stroke width, count, step) along the row."""
    return [(a + k * step, a + k * step + wide) for a, wide, count, step in groups for k in range(count)]


def comb(p, id, bone, ink, x, y, groups):
    """🪮 The same comb as packs of the model."""
    for k, (a, wide, count, step) in enumerate(groups):
        box(p, f"{id}-{k}", bone, ink, x, y, (a, a + wide), role="texture", round=.002, repeat={"count": count, "translation": [0, 0, round(step, 5)]})


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.06, 0.0), (.4, .008), (.84, 0.0), (.9, -.02), (.4, -.03), (-.05, -.024)])
    s.ground(F_, "ground", ROOT, [(-.65, 0.0), (0.0, .008), (.66, 0.0), (.7, -.02), (.1, -.03), (-.62, -.025)])
    s.ground(P_, "ground", ROOT, [(.12, -.61), (.5, -.62), (.81, -.61), (.815, .2), (.87, -.05), (.89, -.64), (.7, -.69), (.25, -.67)])

    s.wash(E_, "pallet", "pallet", [(0.0, 0.0, K), (.1, .002, K), (.101, .099, K), (.326, .101, K), (.327, 0.0, K), (.473, .002, K), (.473, .1, K), (.699, .099, K), (.7, .001, K), (.8, 0.0, K), (.802, .07), (.8, .144, K), (.656, .143, K), (.655, .124, K), (.614, .123, K), (.613, .144, K), (.514, .143, K), (.513, .124, K), (.473, .123, K), (.472, .144, K), (.328, .143, K), (.327, .123, K), (.287, .124, K), (.286, .144, K), (.187, .143, K), (.186, .124, K), (.146, .123, K), (.145, .144, K), (0.0, .143, K), (-.002, .07)], *INK["pine"][1:], 1)
    isles(p, E_, "pallet-shade", "pallet", [[(.05, .012), (.092, .01, K), (.093, .09), (.075, .05)], [(.4, .012), (.465, .01, K), (.466, .088), (.44, .06)], [(.725, .014), (.792, .01, K), (.794, .115, K), (.58, .118), (.7, .105), (.755, .085)]], "pine2", 1.1)
    s.glaze(E_, "fork-scuff", "pallet", [(.18, .102), (.24, .106), (.3, .103), (.27, .116), (.2, .117)], *INK["scuff"][1:], 1.2)
    s.pencil(E_, "deck-line", "pallet", [(.01, .121), (.13, .119), (.3, .1215)], 1.3)
    s.wash(F_, "pallet", "pallet", [(-.6, 0.0, K), (0.0, .003), (.6, 0.0, K), (.602, .07), (.6, .144, K), (0.0, .142), (-.6, .144, K), (-.602, .07)], *INK["pine"][1:], 1,
           holes=[[(-.454, .023, K), (-.074, .022, K), (-.073, .1, K), (-.455, .098, K)], [(.073, .022, K), (.455, .024, K), (.454, .099, K), (.074, .1, K)]])
    isles(p, F_, "pallet-shade", "pallet", [[(.02, .03), (.066, .028, K), (.067, .094), (.045, .07)], [(.5, .028), (.59, .012, K), (.593, .1), (.55, .07)], [(.12, .108), (.4, .106), (.59, .11, K), (.4, .119), (.2, .117)]], "pine2", 1.1)
    s.glaze(F_, "fork-scuff", "pallet", [(-.38, .102), (-.28, .105), (-.16, .102), (-.2, .113), (-.33, .115)], *INK["scuff"][1:], 1.2)
    s.pencil(F_, "deck-line", "pallet", [(-.59, .121), (-.2, .123), (.1, .12), (.58, .122)], 1.3)
    s.pencil(F_, "skid-line", "pallet", [(-.58, .023), (-.52, .021), (-.46, .023)], 1.3)
    s.wash(P_, "pallet", "pallet", [(0.0, -.6, K), (.4, -.602), (.8, -.6, K), (.802, 0.0), (.8, .6, K), (.4, .602), (0.0, .6, K), (-.002, 0.0)], *INK["pine"][1:], 1)
    s.glaze(P_, "pallet-shade", "pallet", [(.2, -.597, K), (.797, -.597, K), (.797, .35), (.774, .1), (.774, -.572, K), (.4, -.575)], *INK["pine2"][1:], 1.1)
    for k, (a, b) in enumerate(((.147, .186), (.288, .326), (.475, .512), (.615, .654))):
        isles(p, P_, f"deck-gap-{k}", "pallet", [[(a, z0, K), (b, z0 + .001, K), (b - .002, z1, K), (a + .001, z1, K)] for z0, z1 in ((-.598, -.571), (.571, .598))], "scuff", 1.2)
    press(p, "deck", "pallet", "pine", "xy", [(0.0, .1), (.8, .1), (.802, .12), (.8, .144), (.656, .143), (.655, .124), (.614, .123), (.613, .144), (.514, .143), (.513, .124), (.473, .123), (.472, .144), (.328, .143), (.327, .123), (.287, .124), (.286, .144), (.187, .143), (.186, .124), (.146, .123), (.145, .144), (0.0, .143), (-.002, .12)], -.6, .6, role="body")
    for k, (a, b) in enumerate(((0.0, .1), (.327, .473), (.7, .8))):
        press(p, f"skid-{k}", "pallet", "pine", "yz", [(0.0, -.6), (.003, 0.0), (0.0, .6), (.102, .6), (.101, .455), (.024, .455), (.022, .073), (.102, .073), (.101, -.073), (.022, -.074), (.023, -.454), (.102, -.455), (.101, -.6)], a, b, role="body")
    for k, piece in enumerate(([(.05, .012), (.092, .01), (.093, .09), (.075, .05)], [(.4, .012), (.465, .01), (.466, .088), (.44, .06)], [(.725, .014), (.792, .01), (.794, .115), (.7, .105), (.755, .085)])):
        press(p, f"pallet-shade-{k}", "pallet", "pine2", "xy", piece, -.604, -.597)
    press(p, "pallet-side-0", "pallet", "pine2", "yz", swap([(.02, .03), (.066, .028), (.067, .094), (.045, .07)]), .797, .804)
    press(p, "pallet-side-1", "pallet", "pine2", "yz", swap([(.5, .028), (.59, .012), (.593, .1), (.55, .07)]), .797, .804)
    press(p, "fork-scuff", "pallet", "scuff", "yz", swap([(-.38, .102), (-.28, .105), (-.16, .102), (-.2, .113), (-.33, .115)]), .797, .804)

    upper_a, upper_b = ((-.515, .019, 9, .029), (-.246, .024, 7, .034), (0.0, .017, 8, .0265), (.226, .022, 9, .0325)), ((-.512, .023, 7, .033), (-.272, .018, 10, .0275), (.012, .024, 6, .035), (.231, .019, 10, .0295))
    lower_a, lower_b = ((-.51, .026, 14, .0375), (.024, .022, 14, .035)), ((-.514, .021, 15, .0335), (0.0, .026, 13, .0395))
    for name, x0, y0, groups in (("row-t1-a", .078, .144, lower_a), ("row-t1-b", .422, .144, lower_b), ("row-t2-a", .078, .359, upper_a), ("row-t2-b", .422, .359, upper_b)):
        box(p, f"{name}-bed", name, "slate", (x0 + .006, x0 + .294), (y0, y0 + .19), (-.52, .52))
        comb(p, f"{name}-comb", name, "slate2", (x0, x0 + .3), (y0 + .002, y0 + .2), groups)
    for name, x0 in (("a", .078), ("b", .422)):
        box(p, f"laths-{name}", "laths", "lath", (x0 + .05, x0 + .095), (.344, .359), (-.522, .522), round=.002, repeat={"count": 2, "translation": [.155, 0, 0]})
        outer = [(x0, -.5225, K), (x0 + .15, -.524), (x0 + .3, -.522, K), (x0 + .301, 0.0), (x0 + .3, .5225, K), (x0 + .15, .524), (x0, .522, K), (x0 - .001, 0.0)]
        s.glaze(P_, f"row-{name}-paper", f"row-t2-{name}", outer, "paper", .95, 2.9)
        s.wash(P_, f"row-{name}", f"row-t2-{name}", outer, *INK["slate"][1:], 3)
        isles(p, P_, f"row-{name}-comb", f"row-t2-{name}", [[(x0 + .006 + .003 * (k % 3), a, K), (x0 + .15, a + .002), (x0 + .295 - .004 * (k % 2), a + .001, K), (x0 + .296, b, K), (x0 + .14, b - .002), (x0 + .008 - .002 * (k % 2), b, K)] for k, (a, b) in enumerate(teeth(upper_a if name == "a" else upper_b))], "slate2", 3.1)
    s.glaze(P_, "row-a-pool", "row-t2-a", [(.23, -.515), (.366, -.514, K), (.37, -.3), (.36, -.2), (.33, -.33), (.28, -.46)], *INK["core"][1:], 3.2)
    s.glaze(P_, "row-b-pool", "row-t2-b", [(.55, -.516), (.712, -.514, K), (.716, -.2), (.71, .05), (.68, -.18), (.64, -.42)], *INK["core"][1:], 3.2)
    s.glaze(P_, "row-a-sheen", "row-t2-a", [(.09, .2), (.12, .3), (.13, .44), (.105, .5), (.088, .36)], *INK["sheen"][1:], 3.3)
    s.glaze(P_, "row-b-sheen", "row-t2-b", [(.434, .28), (.462, .36), (.47, .47), (.444, .505), (.432, .4)], *INK["sheen"][1:], 3.3)
    press(p, "row-a-pool", "row-t2-a", "core", "zx", swap([(.23, -.515), (.366, -.514), (.37, -.3), (.36, -.2), (.33, -.33), (.28, -.46)]), .553, .562)
    press(p, "row-b-pool", "row-t2-b", "core", "zx", swap([(.55, -.516), (.712, -.514), (.716, -.2), (.71, .05), (.68, -.18), (.64, -.42)]), .553, .562)
    press(p, "row-a-sheen", "row-t2-a", "sheen", "zx", swap([(.09, .2), (.12, .3), (.13, .44), (.105, .5), (.088, .36)]), .553, .562)
    press(p, "row-b-sheen", "row-t2-b", "sheen", "zx", swap([(.434, .28), (.462, .36), (.47, .47), (.444, .505), (.432, .4)]), .553, .562)

    heads = {("t1", "a"): [(.13, .234), (.268, .236, K), (.274, .28), (.266, .342, K), (.16, .341), (.145, .29)], ("t1", "b"): [(.47, .235), (.616, .234, K), (.611, .29), (.619, .341, K), (.5, .342), (.49, .28)],
             ("t2", "a"): [(.127, .43), (.271, .428, K), (.275, .46), (.267, .498, K), (.18, .497), (.16, .462)], ("t2", "b"): [(.5, .429), (.62, .43, K), (.614, .465), (.621, .497, K), (.54, .498), (.53, .46)]}
    for (tier, name), head in heads.items():
        x0, y0 = .078 if name == "a" else .422, .144 if tier == "t1" else .359
        face = [(x0, y0, K), (x0 + .15, y0 + .002), (x0 + .3, y0, K), (x0 + .302, y0 + .1), (x0 + .3, y0 + .2, K), (x0 + .14, y0 + .199), (x0, y0 + .2, K), (x0 - .001, y0 + .1)]
        s.glaze(E_, f"row-{tier}-{name}-paper", f"row-{tier}-{name}", face, "paper", .95, 1.95)
        s.wash(E_, f"row-{tier}-{name}", f"row-{tier}-{name}", face, *INK["slate"][1:], 2)
        s.glaze(E_, f"lapped-{tier}-{name}", f"row-{tier}-{name}", head, *INK["slate2"][1:], 2.2)
        press(p, f"lapped-{tier}-{name}", f"row-{tier}-{name}", "slate2", "xy", head, -.529, -.515)
    for name, x, y in (("a", .168, .319), ("b", .512, .318)):
        s.glaze(E_, f"nail-hole-{name}", f"row-t1-{name}", ring(x, y, [.01, .009, .011, .009, .01]), *INK["core"][1:], 2.4)
    s.glaze(E_, "lichen-low", "row-t1-a", ring(.33, .275, [.02, .013, .018, .012, .016, .014]), "sap-green", .55, 2.4)
    s.glaze(E_, "lichen-high", "row-t2-b", ring(.665, .462, [.018, .012, .02, .014, .016]), "yellow-ochre", .6, 2.4)
    for tier, y0, lo, hi, groups in (("t1", .144, .232, .344, lower_b), ("t2", .359, .426, .5, upper_b)):
        face = [(-.5225, y0, K), (0.0, y0 + .002), (.5225, y0, K), (.523, y0 + .1), (.522, y0 + .2, K), (0.0, y0 + .199), (-.5225, y0 + .2, K), (-.523, y0 + .1)]
        s.glaze(F_, f"row-{tier}-paper", f"row-{tier}-b", face, "paper", .95, 2.9)
        s.wash(F_, f"row-{tier}", f"row-{tier}-b", face, *INK["slate"][1:], 3)
        isles(p, F_, f"row-{tier}-comb", f"row-{tier}-b", [[(a, lo, K), (b, lo + .002, K), (b - .001, hi, K), (a + .001, hi - .002, K)] for a, b in teeth(groups)], "slate2", 3.1)

    ends = [[(.056, .144, K), (.3, .146), (.744, .144, K), (.745, .239, K), (.45, .237), (.055, .24, K)], [(.055, .337, K), (.4, .339), (.745, .336, K), (.744, .432, K), (.35, .434), (.056, .431, K)], [(.055, .494, K), (.35, .496), (.6, .493), (.745, .495, K), (.744, .589, K), (.4, .587), (.056, .589, K)]]
    ends2 = [[(.38, .154), (.55, .15), (.67, .152, K), (.671, .222), (.6, .19), (.48, .17)], [(.47, .345), (.67, .343, K), (.671, .41), (.62, .38)], [(.34, .502), (.55, .5), (.67, .503, K), (.672, .55), (.6, .523), (.45, .516)]]
    walls = [[(-.525, .144, K), (0.0, .147), (.525, .144, K), (.526, .239, K), (.1, .241), (-.525, .238, K)], [(-.525, .337, K), (-.1, .335), (.525, .337, K), (.525, .431, K), (.1, .434), (-.526, .432, K)], [(-.525, .495, K), (.05, .492), (.525, .494, K), (.526, .588, K), (0.0, .586), (-.525, .589, K)]]
    walls2 = [[(.18, .154), (.35, .15), (.495, .153, K), (.496, .225), (.42, .195), (.3, .172)], [(-.2, .345), (-.1, .342), (-.04, .344, K), (-.04, .4), (-.1, .37)], [(.2, .502), (.4, .5), (.495, .502, K), (.496, .56), (.42, .53), (.3, .516)]]
    posts_e = [[(.03, .146, K), (.125, .144, K), (.127, .36), (.124, .588, K), (.031, .589, K), (.028, .35)], [(.676, .144, K), (.77, .145, K), (.772, .37), (.769, .589, K), (.675, .587, K), (.673, .36)]]
    posts_f = [[(-.57, .145, K), (-.5, .144, K), (-.498, .36), (-.501, .589, K), (-.569, .588, K), (-.572, .35)], [(-.035, .144, K), (.034, .145, K), (.036, .37), (.034, .588, K), (-.036, .589, K), (-.034, .36)], [(.5, .144, K), (.57, .145, K), (.572, .36), (.569, .589, K), (.501, .587, K), (.498, .36)]]
    for view, slats, shade, posts, post_shade in (
            (E_, ends, ends2, posts_e, [[(.09, .152), (.12, .15, K), (.121, .33), (.108, .28)], [(.715, .152), (.763, .15, K), (.764, .46), (.755, .53), (.745, .36), (.735, .22)]]),
            (F_, walls, walls2, posts_f, [[(-.53, .152), (-.506, .15, K), (-.505, .3), (-.516, .25)], [(.008, .151), (.029, .15, K), (.03, .42), (.018, .34)], [(.53, .152), (.564, .15, K), (.565, .5), (.554, .55), (.548, .36)]])):
        isles(p, view, "slats-paper", "crate", slats, "bare", 3.9)
        isles(p, view, "slats", "crate", slats, "crate", 4, role="body")
        isles(p, view, "slats-shade", "crate", shade, "crate2", 4.1)
        isles(p, view, "posts-paper", "crate", posts, "bare", 4.8)
        isles(p, view, "posts", "crate", posts, "crate", 5, role="body")
        isles(p, view, "posts-shade", "crate", post_shade, "crate2", 5.1)
    for k, line in enumerate(([(.15, .2), (.28, .207), (.42, .198)], [(.17, .39), (.33, .397), (.44, .388), (.55, .394)], [(.2, .55), (.36, .543), (.52, .552)], [(.56, .572), (.63, .567), (.672, .569)])):
        s.pencil(E_, f"grain-{k}", "crate", line, 4.2)
    for k, line in enumerate(([(-.44, .195), (-.3, .203), (-.1, .194)], [(.08, .39), (.24, .383), (.43, .392)], [(-.46, .545), (-.28, .538), (-.08, .548)])):
        s.pencil(F_, f"grain-{k}", "crate", line, 4.2)
    isles(p, E_, "nails", "crate", [ring(x, y, [.008, .007, .009, .008, .007]) for x in (.092, .708) for y in (.17, .215, .36, .41, .52, .566)], "nail", 5.3)
    isles(p, F_, "nails", "crate", [ring(z, y, [.008, .007, .009, .008, .007]) for z in (-.535, 0.0, .535) for y in (.19, .385, .542)], "nail", 5.3)
    s.wash(P_, "slats", "crate", [(.055, -.545, K), (.4, -.547), (.745, -.545, K), (.747, 0.0), (.745, .545, K), (.4, .546), (.055, .545, K), (.053, 0.0)], *INK["crate"][1:], 4, holes=[[(.075, -.525, K), (.075, .525, K), (.725, .525, K), (.725, -.525, K)]])
    s.glaze(P_, "slats-shade", "crate", [(.2, -.543, K), (.743, -.543, K), (.743, .25, K), (.727, .2, K), (.727, -.527, K), (.2, -.528, K)], *INK["crate2"][1:], 4.1, curve=False)
    isles(p, P_, "posts", "crate", [[(a, c, K), (b, c + .001, K), (b - .001, d, K), (a + .001, d - .001, K)] for a, b, c, d in ((.03, .055, -.57, -.5), (.03, .055, -.035, .035), (.03, .055, .5, .57), (.745, .77, -.57, -.5), (.745, .77, -.035, .035), (.745, .77, .5, .57), (.055, .125, -.57, -.545), (.675, .745, -.57, -.545), (.055, .125, .545, .57), (.675, .745, .545, .57))], "crate", 5, role="body")
    isles(p, P_, "posts-shade", "crate", [[(.749, -.566, K), (.767, -.566, K), (.767, -.504, K), (.755, -.51)], [(.749, -.03, K), (.767, -.03, K), (.767, .03, K), (.756, .0)], [(.69, -.567, K), (.742, -.567, K), (.742, -.549, K), (.7, -.552)], [(.08, -.567, K), (.122, -.567, K), (.122, -.549, K), (.09, -.553)]], "crate2", 5.1)
    for k, (lo, hi) in enumerate(((.144, .239), (.337, .432), (.494, .589))):
        frame(p, f"slats-{k}", "crate", "crate", "zx", [(-.545, .055), (-.546, .4), (-.545, .745), (0.0, .747), (.545, .745), (.546, .4), (.545, .055), (0.0, .053)], [[(-.525, .075), (-.525, .725), (.525, .725), (.525, .075)]], lo, hi)
        press(p, f"slats-shade-{k}", "crate", "crate2", "xy", ends2[k], -.549, -.542)
        press(p, f"slats-side-{k}", "crate", "crate2", "yz", swap(walls2[k]), .742, .751)
    for side, a, b in (("rear", .03, .055), ("front", .745, .77)):
        for k, (c, d, top) in enumerate(((-.57, -.5, .588), (-.035, .035, .589), (.5, .57, .587))):
            box(p, f"post-{side}-{k}", "crate", "crate", (a, b), (.144, top), (c, d), round=.005)
    for side, c, d in (("right", -.57, -.545), ("left", .545, .57)):
        for k, (a, b, top) in enumerate(((.055, .125, .587), (.675, .745, .589))):
            box(p, f"post-{side}-{k}", "crate", "crate", (a, b), (.144, top), (c, d), round=.005)
    press(p, "post-shade-right", "crate", "crate2", "xy", [(.695, .152), (.763, .15), (.764, .46), (.755, .53), (.745, .36), (.725, .22)], -.574, -.566)
    press(p, "post-shade-middle", "crate", "crate2", "yz", swap([(.008, .151), (.029, .15), (.03, .42), (.018, .34)]), .766, .774)
    press(p, "post-shade-left", "crate", "crate2", "yz", swap([(.53, .152), (.564, .15), (.565, .5), (.554, .55), (.548, .36)]), .766, .774)
    for k, (a, b) in enumerate((((.15, .2), (.42, .199)), ((.17, .391), (.55, .393)), ((.2, .55), (.52, .551)))):
        p.add(stroke(f"grain-{k}", "crate", CT, "graphite", p.local("crate", (*a, -.5455)), p.local("crate", (*b, -.5455)), .003, .003, role="detail", tone=.35))

    planks = (((0.0, 0.0, .517), (.05, .002, .521), (.1, -.002, .518), (.14, 0.0, .52)), ((0.0, .003, .516), (.06, 0.0, .52), (.14, -.003, .517)), ((0.0, -.002, .52), (.07, .001, .517), (.14, .002, .521)), ((0.0, .002, .518), (.045, -.002, .521), (.14, 0.0, .516)), ((0.0, 0.0, .521), (.08, .003, .517), (.14, -.001, .519)))
    stains = (((.05, -.46, .03), (.09, -.44, .06), (.132, -.43, .07)), ((.02, -.42, .02), (.07, -.445, .055), (.125, -.47, .035)), ((.07, -.47, .03), (.1, -.44, .065), (.134, -.44, .055)), ((.03, -.47, .02), (.08, -.45, .055), (.13, -.44, .068)), ((.04, -.4, .02), (.085, -.44, .06), (.13, -.45, .058)))
    left = (((.09, .44, .03), (.11, .43, .06), (.13, .44, .05)), None, ((.1, .47, .02), (.12, .44, .06), (.134, .44, .04)), ((.06, .4, .02), (.1, .43, .04), (.13, .46, .045)), None)
    for k in range(5):
        plank(p, f"board-{k}", f"board-{k}", "sark", 1.5 + .01 * k, (-.022, 0.0), *planks[k])
        plank(p, f"stain-{k}", f"board-{k}", "sark2", 1.55 + .01 * k, (-.004, .004), *stains[k], role="texture")
        if left[k]:
            plank(p, f"stain-left-{k}", f"board-{k}", "sark2", 1.55 + .01 * k, (-.004, .004), *left[k], role="texture")
    plank(p, "knot-1", "board-1", "check", 1.58, (-.003, .006), (.045, .42, .004), (.06, .425, .013), (.075, .42, .005), role="texture")
    plank(p, "knot-3", "board-3", "check", 1.6, (-.003, .006), (.05, -.41, .004), (.062, -.405, .016), (.074, -.41, .006), role="texture")
    plank(p, "fillet", "fillet", "sark", 1.62, (0.0, .015), (0.0, .001, .518), (.02, -.002, .52), (.045, 0.0, .517))

    plain = ((0.0, .1, .098), (.1, .101, .1), (.22, .099, .0995), (.3, .1, .097))
    rubbed = ((0.0, .101, .097), (.13, .099, .1), (.28, .1, .1), (.3, .102, .092))
    long_edge = ((0.0, .116, .082), (.026, .1, .1), (.15, .101, .099), (.262, .1, .1), (.3, .121, .078))
    corner = ((0.0, .099, .098), (.14, .1, .1), (.255, .1, .1), (.3, .081, .08))
    slates = {"c0-0": (plain, ((.225, .03, .012), (.255, .055, .045), (.285, .075, .062), (.293, .08, .05))), "c0-1": (long_edge, ((.25, .06, .01), (.272, .1, .06), (.291, .125, .066))), "c0-2": (rubbed, ((.205, .04, .03), (.24, .045, .036), (.28, .05, .03), (.292, .055, .015))),
              "c1-0": (rubbed, ((.24, .02, .008), (.265, .06, .05), (.29, .09, .078))), "c1-1": (corner, ((.21, .09, .075), (.25, .07, .058), (.288, .05, .035))), "c1-2": (plain, ((.255, .05, .03), (.278, .08, .066), (.292, .07, .055))),
              "c2-0": (plain, ((.21, .05, .04), (.245, .06, .05), (.285, .04, .028))), "c2-1": (long_edge, ((.25, .07, .02), (.272, .11, .07), (.291, .125, .062))), "c2-2": (plain, ((.22, .03, .018), (.26, .05, .042), (.29, .07, .06))),
              "c3-0": (rubbed, ((.262, .07, .04), (.28, .09, .072), (.292, .085, .06))), "c3-1": (corner, ((.205, .1, .08), (.235, .08, .06), (.27, .045, .03), (.29, .04, .015))), "c3-2": (plain, ((.235, .04, .03), (.262, .06, .05), (.291, .06, .045))),
              "c4-0": (plain, ((.248, .03, .012), (.27, .06, .045), (.291, .075, .06))), "c4-1": (long_edge, ((.262, .09, .03), (.28, .12, .06), (.292, .13, .05))), "c4-2": (rubbed, ((.25, .05, .035), (.275, .055, .042), (.291, .05, .03)))}
    for k, (name, (outline, pool)) in enumerate(slates.items()):
        z = 1.7 + .012 * k
        leaf(p, f"slate-{name}", f"slate-{name}", "tail", z, (-.008, 0.0), *outline, role="body")
        leaf(p, f"pool-{name}", f"slate-{name}", "tail2", z + .002, (-.0105, -.006), *pool)
    for name, head in (("c4-0", ((.012, .07, .055), (.08, .08, .07), (.16, .09, .082), (.198, .1, .09))), ("c4-1", ((.03, .09, .06), (.09, .095, .078), (.16, .09, .083), (.203, .1, .086))), ("c4-2", ((.01, .06, .045), (.07, .085, .075), (.15, .088, .08), (.196, .097, .09)))):
        leaf(p, f"lapped-{name}", f"slate-{name}", "tail2", 1.875, (-.0105, -.006), *head)
        for j, v in enumerate((.027, .174)):
            leaf(p, f"spall-{name}-{j}", f"slate-{name}", "spall", 1.88, (-.0125, -.008), (.074, v, .005), (.083, v + .002, .014), (.097, v, .015), (.106, v - .001, .006))
            leaf(p, f"hole-{name}-{j}", f"slate-{name}", "bore", 1.885, (-.0145, -.01), (.083, v, .003), (.09, v, .0075), (.097, v, .003))
    for name, ink, spot in (("c0-0", "moss", ((.221, .15, .013), (.234, .155, .02), (.25, .148, .014))), ("c1-1", "lichen", ((.233, .165, .012), (.245, .16, .017), (.257, .163, .011))), ("c1-2", "moss", ((.21, .14, .016), (.226, .148, .024), (.241, .143, .017))), ("c2-0", "lichen", ((.257, .13, .012), (.27, .134, .018), (.283, .13, .013))),
                            ("c3-0", "moss", ((.215, .05, .015), (.23, .046, .022), (.246, .052, .014))), ("c3-2", "lichen", ((.221, .15, .012), (.234, .146, .018), (.246, .15, .012))), ("c4-2", "moss", ((.226, .14, .017), (.243, .135, .025), (.261, .14, .016))), ("c0-2", "cool", ((.226, .13, .022), (.25, .14, .034), (.278, .145, .024)))):
        leaf(p, f"{ink}-{name}", f"slate-{name}", ink, 1.89, (-.0115, -.007), *spot)


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.08, 0.0), (.4, .012), (.86, 0.0), (.94, -.035), (.4, -.05), (-.06, -.04)])
    s.ground(F_, "ground", ROOT, [(-.67, 0.0), (0.0, .012), (.68, 0.0), (.74, -.035), (.1, -.05), (-.64, -.04)])
    s.ground(P_, "ground", ROOT, [(.18, -.61), (.55, -.625), (.81, -.61), (.82, .15), (.9, -.1), (.92, -.66), (.65, -.73), (.3, -.69)])

    s.wash(E_, "pallet", "pallet", [(0.0, 0.0, K), (.103, .002, K), (.1, .1, K), (.33, .097, K), (.326, 0.0, K), (.474, .003, K), (.471, .098, K), (.7, .1, K), (.698, .002, K), (.8, 0.0, K), (.803, .144, K), (.4, .141), (-.003, .144, K)], *INK["pine"][1:], 1)
    s.glaze(E_, "pallet-shade", "pallet", [(.36, .112), (.6, .106), (.715, .108), (.728, .02, K), (.79, .016, K), (.793, .128), (.6, .124)], *INK["pine2"][1:], 1.1)
    s.wash(F_, "pallet", "pallet", [(-.6, 0.0, K), (0.0, .005), (.6, 0.0, K), (.603, .144, K), (0.0, .141), (-.603, .144, K)], *INK["pine"][1:], 1, holes=[[(-.452, .03, K), (-.076, .028, K), (-.074, .098, K), (-.455, .096, K)], [(.074, .028, K), (.454, .031, K), (.452, .097, K), (.077, .099, K)]])
    s.glaze(F_, "pallet-shade", "pallet", [(.1, .112), (.4, .108), (.49, .106), (.5, .026, K), (.59, .016, K), (.593, .128), (.35, .124)], *INK["pine2"][1:], 1.1)
    s.wash(P_, "pallet", "pallet", [(0.0, -.6, K), (.4, -.604), (.8, -.6, K), (.803, .02), (.8, .6, K), (.42, .603), (0.0, .6, K), (-.003, -.03)], *INK["pine"][1:], 1)
    s.glaze(P_, "pallet-shade", "pallet", [(.3, -.594, K), (.794, -.594, K), (.795, .2), (.772, 0.0), (.77, -.568, K), (.45, -.572)], *INK["pine2"][1:], 1.1)
    press(p, "deck", "pallet", "pine", "xy", [(0.0, .1), (.4, .097), (.8, .1), (.803, .144), (.4, .141), (-.003, .144)], -.6, .6, role="body")
    for k, (a, b) in enumerate(((0.0, .102), (.327, .473), (.699, .8))):
        press(p, f"skid-{k}", "pallet", "pine", "yz", [(0.0, -.6), (.005, 0.0), (0.0, .6), (.103, .6), (.103, .453), (.03, .454), (.028, .075), (.103, .075), (.103, -.075), (.028, -.076), (.03, -.452), (.103, -.454), (.103, -.6)], a, b, role="body")
    press(p, "pallet-shade", "pallet", "pine2", "xy", [(.36, .112), (.6, .106), (.715, .108), (.728, .02), (.79, .016), (.793, .128), (.6, .124)], -.61, -.596)
    press(p, "pallet-side", "pallet", "pine2", "yz", swap([(.1, .112), (.4, .108), (.49, .106), (.5, .026), (.59, .016), (.593, .128), (.35, .124)]), .796, .81)

    upper_a, upper_b, lower = ((-.505, .036, 4, .066), (-.236, .043, 5, .075), (.142, .034, 6, .0645)), ((-.51, .042, 6, .073), (-.068, .035, 4, .063), (.19, .044, 4, .085)), ((-.5, .04, 7, .072), (.012, .036, 7, .076))
    for name, x0, y0, groups in (("row-t1-a", .078, .144, lower), ("row-t1-b", .422, .144, lower), ("row-t2-a", .078, .359, upper_a), ("row-t2-b", .422, .359, upper_b)):
        box(p, f"{name}-bed", name, "slate", (x0 + .008, x0 + .292), (y0, y0 + .186), (-.52, .52), round=.006)
        comb(p, f"{name}-comb", name, "slate2", (x0, x0 + .3), (y0 + .003, y0 + .2), groups)
    for name, x0, groups, pool, sheen in (("a", .078, upper_a, [(.22, -.51), (.364, -.51, K), (.366, -.22), (.33, -.32), (.27, -.44)], None), ("b", .422, upper_b, [(.54, -.51), (.708, -.51, K), (.712, .02), (.67, -.18), (.62, -.42)], [(.435, .25), (.48, .36), (.475, .49), (.44, .48)])):
        outer = [(x0, -.5225, K), (x0 + .15, -.525), (x0 + .3, -.522, K), (x0 + .302, .02), (x0 + .3, .5225, K), (x0 + .14, .525), (x0, .522, K), (x0 - .002, -.02)]
        s.glaze(P_, f"row-{name}-paper", f"row-t2-{name}", outer, "paper", .95, 2.9)
        s.wash(P_, f"row-{name}", f"row-t2-{name}", outer, *INK["slate"][1:], 3)
        isles(p, P_, f"row-{name}-comb", f"row-t2-{name}", [[(x0 + .012 + .005 * (k % 3), a, K), (x0 + .15, a + .004), (x0 + .29 - .006 * (k % 2), a + .002, K), (x0 + .292, b, K), (x0 + .13, b - .004), (x0 + .016 - .004 * (k % 2), b, K)] for k, (a, b) in enumerate(teeth(groups))], "slate2", 3.1)
        s.glaze(P_, f"row-{name}-pool", f"row-t2-{name}", pool, *INK["core"][1:], 3.2)
        press(p, f"row-{name}-pool", f"row-t2-{name}", "core", "zx", swap(pool), .55, .566)
        if sheen:
            s.glaze(P_, f"row-{name}-sheen", f"row-t2-{name}", sheen, *INK["sheen"][1:], 3.3)
            press(p, f"row-{name}-sheen", f"row-t2-{name}", "sheen", "zx", swap(sheen), .55, .566)
    heads = {("t1", "a"): [(.14, .232), (.27, .234, K), (.264, .34, K), (.17, .342), (.155, .28)], ("t1", "b"): [(.5, .234), (.612, .232, K), (.62, .342, K), (.53, .34), (.52, .29)], ("t2", "b"): [(.49, .428), (.618, .426, K), (.612, .5, K), (.53, .5)]}
    for tier, name in (("t1", "a"), ("t1", "b"), ("t2", "a"), ("t2", "b")):
        x0, y0 = .078 if name == "a" else .422, .144 if tier == "t1" else .359
        face = [(x0, y0, K), (x0 + .16, y0 + .003), (x0 + .3, y0, K), (x0 + .298, y0 + .2, K), (x0 + .15, y0 + .198), (x0, y0 + .2, K)]
        s.glaze(E_, f"row-{tier}-{name}-paper", f"row-{tier}-{name}", face, "paper", .95, 1.95)
        s.wash(E_, f"row-{tier}-{name}", f"row-{tier}-{name}", face, *INK["slate"][1:], 2)
        if (tier, name) in heads:
            s.glaze(E_, f"lapped-{tier}-{name}", f"row-{tier}-{name}", heads[tier, name], *INK["slate2"][1:], 2.2)
            press(p, f"lapped-{tier}-{name}", f"row-{tier}-{name}", "slate2", "xy", heads[tier, name], -.533, -.512)
    s.glaze(E_, "lichen-low", "row-t1-a", ring(.33, .28, [.026, .02, .028, .018, .022]), "sap-green", .55, 2.4)
    for tier, y0, lo, hi, groups in (("t1", .144, .23, .344, lower), ("t2", .359, .424, .502, upper_b)):
        face = [(-.5225, y0, K), (0.0, y0 + .003), (.5225, y0, K), (.522, y0 + .2, K), (0.0, y0 + .198), (-.5225, y0 + .2, K)]
        s.glaze(F_, f"row-{tier}-paper", f"row-{tier}-b", face, "paper", .95, 2.9)
        s.wash(F_, f"row-{tier}", f"row-{tier}-b", face, *INK["slate"][1:], 3)
        isles(p, F_, f"row-{tier}-comb", f"row-{tier}-b", [[(a, lo, K), (b, lo + .003, K), (b - .002, hi, K), (a + .002, hi - .002, K)] for a, b in teeth(groups)], "slate2", 3.1)

    wall = [(.03, .144, K), (.4, .149), (.77, .144, K), (.774, .36), (.77, .589, K), (.42, .584), (.03, .589, K), (.026, .37)]
    gaps = [[(.128, .24, K), (.4, .236), (.673, .241, K), (.671, .336, K), (.38, .339), (.127, .335, K)], [(.127, .43, K), (.42, .433), (.672, .429, K), (.674, .497, K), (.4, .494), (.129, .496, K)]]
    side = [(-.57, .144, K), (0.0, .149), (.57, .144, K), (.574, .37), (.57, .589, K), (.02, .584), (-.57, .589, K), (-.574, .36)]
    bays = [[(-.498, .24, K), (-.037, .238, K), (-.039, .336, K), (-.5, .338, K)], [(.037, .239, K), (.5, .241, K), (.497, .335, K), (.038, .338, K)], [(-.5, .431, K), (-.038, .429, K), (-.036, .496, K), (-.498, .494, K)], [(.038, .43, K), (.498, .432, K), (.5, .495, K), (.037, .497, K)]]
    touches_e = [[(.35, .162), (.6, .155), (.758, .16, K), (.76, .47), (.745, .54), (.72, .38), (.69, .23), (.52, .195)], [(.4, .347), (.665, .345, K), (.668, .415), (.56, .38)]]
    touches_f = [[(.12, .162), (.4, .155), (.558, .16, K), (.56, .46), (.545, .54), (.525, .38), (.505, .225), (.3, .19)], [(-.22, .347), (-.06, .344), (.025, .35, K), (.022, .42), (-.06, .385)], [(.25, .505), (.49, .503, K), (.492, .565), (.4, .53)]]
    for view, outline, holes, touches in ((E_, wall, gaps, touches_e), (F_, side, bays, touches_f)):
        s.wash(view, "crate-paper", "crate", outline, *INK["bare"][1:], 3.9, role="texture", holes=holes)
        s.wash(view, "crate-walls", "crate", outline, *INK["crate"][1:], 4, holes=holes)
        isles(p, view, "crate-shade", "crate", touches, "crate2", 4.1)
    s.pencil(E_, "post-line-rear", "crate", [(.126, .152), (.129, .37), (.125, .58)], 4.2)
    s.pencil(E_, "post-line-front", "crate", [(.674, .152), (.671, .36), (.675, .58)], 4.2)
    s.pencil(E_, "grain", "crate", [(.2, .39), (.36, .397), (.54, .386)], 4.2)
    for k, z in enumerate((-.499, -.037, .037, .499)):
        s.pencil(F_, f"post-line-{k}", "crate", [(z, .152), (z + .003, .36), (z - .002, .58)], 4.2)
    s.wash(P_, "crate-walls", "crate", [(.03, -.57, K), (.4, -.565), (.77, -.57, K), (.766, 0.0), (.77, .57, K), (.4, .566), (.03, .57, K), (.034, 0.0)], *INK["crate"][1:], 4, holes=[[(.073, -.525, K), (.072, .525, K), (.727, .525, K), (.728, -.525, K)]])
    s.glaze(P_, "crate-shade", "crate", [(.15, -.562, K), (.762, -.562, K), (.76, .3, K), (.735, .24, K), (.735, -.532, K), (.15, -.534, K)], *INK["crate2"][1:], 4.1, curve=False)
    for k, (z0, z1) in enumerate(((-.57, -.525), (.525, .57))):
        frame(p, f"wall-end-{k}", "crate", "crate", "xy", wall, gaps, z0, z1)
    for k, (x0, x1) in enumerate(((.03, .073), (.727, .77))):
        frame(p, f"wall-long-{k}", "crate", "crate", "yz", swap(side), [swap(b) for b in bays], x0, x1)
    for k, touch in enumerate(touches_e):
        press(p, f"crate-shade-{k}", "crate", "crate2", "xy", touch, -.581, -.565)
    for k, touch in enumerate(touches_f):
        press(p, f"crate-side-{k}", "crate", "crate2", "yz", swap(touch), .765, .781)
    for k, (x, y0, y1) in enumerate(((.127, .152, .58), (.673, .152, .58))):
        p.add(stroke(f"post-line-{k}", "crate", CT, "graphite", p.local("crate", (x, y0, -.571)), p.local("crate", (x, y1, -.571)), .005, .005, role="detail", tone=.35))

    planks = (((0.0, .003, .514), (.07, -.003, .52), (.14, 0.0, .516)), ((0.0, -.003, .519), (.14, .004, .514)), ((0.0, .002, .515), (.06, .004, .52), (.14, -.002, .517)), ((0.0, 0.0, .52), (.14, -.004, .515)), ((0.0, -.004, .516), (.08, .002, .521), (.14, .003, .515)))
    stains = {0: ((.05, -.46, .035), (.09, -.44, .062), (.13, -.44, .068)), 2: ((.03, -.44, .03), (.08, -.445, .06), (.13, -.45, .05)), 3: ((.06, -.45, .04), (.1, -.44, .066), (.132, -.435, .07)), 4: ((.02, -.42, .035), (.07, -.44, .06), (.12, -.46, .04))}
    for k in range(5):
        plank(p, f"board-{k}", f"board-{k}", "sark", 1.5 + .01 * k, (-.022, 0.0), *planks[k])
        if k in stains:
            plank(p, f"stain-{k}", f"board-{k}", "sark2", 1.55 + .01 * k, (-.004, .008), *stains[k], role="texture")
    plank(p, "stain-left", "board-1", "sark2", 1.6, (-.004, .008), (.05, .45, .03), (.09, .435, .06), (.13, .43, .05), role="texture")
    plank(p, "fillet", "fillet", "sark", 1.62, (0.0, .015), (0.0, .002, .516), (.045, -.002, .52))

    plain, rubbed, lost_edge, lost_corner = ((0.0, .101, .096), (.16, .099, .1), (.3, .1, .096)), ((0.0, .099, .098), (.24, .101, .1), (.3, .102, .09)), ((0.0, .101, .097), (.25, .1, .1), (.3, .126, .073)), ((0.0, .1, .097), (.245, .1, .1), (.3, .076, .074))
    slates = {"c0-0": (plain, ((.22, .04, .02), (.26, .065, .052), (.288, .08, .06))), "c0-1": (lost_edge, None), "c0-2": (rubbed, ((.21, .05, .034), (.25, .055, .044), (.288, .06, .03))), "c1-0": (rubbed, ((.24, .03, .015), (.265, .07, .056), (.288, .09, .074))), "c1-1": (lost_corner, ((.21, .1, .075), (.25, .08, .06), (.285, .06, .036))), "c1-2": (plain, None),
              "c2-0": (plain, None), "c2-1": (lost_edge, ((.24, .08, .03), (.265, .11, .068), (.288, .125, .058))), "c2-2": (plain, ((.215, .04, .024), (.255, .055, .044), (.288, .07, .055))), "c3-0": (rubbed, ((.25, .07, .04), (.27, .09, .07), (.288, .085, .058))), "c3-1": (lost_corner, None), "c3-2": (plain, ((.22, .045, .03), (.26, .06, .05), (.288, .06, .04))),
              "c4-0": (plain, ((.015, .07, .05), (.09, .08, .068), (.17, .092, .082), (.205, .1, .088))), "c4-1": (lost_edge, ((.03, .09, .055), (.1, .095, .078), (.17, .09, .082), (.198, .1, .084))), "c4-2": (rubbed, ((.012, .06, .04), (.08, .085, .072), (.16, .088, .08), (.202, .098, .088)))}
    for k, (name, (outline, pool)) in enumerate(slates.items()):
        z = 1.7 + .012 * k
        leaf(p, f"slate-{name}", f"slate-{name}", "tail", z, (-.011, 0.0), *outline, role="body")
        if pool:
            leaf(p, f"pool-{name}", f"slate-{name}", "tail2", z + .003, (-.016, -.009), *pool)
    for name, ink, spot in (("c1-2", "moss", ((.211, .09, .023), (.232, .1, .035), (.255, .095, .024))), ("c3-1", "lichen", ((.223, .13, .022), (.242, .125, .032), (.262, .13, .021))), ("c0-1", "cool", ((.217, .12, .03), (.245, .13, .044), (.274, .14, .031)))):
        leaf(p, f"{ink}-{name}", f"slate-{name}", ink, 1.89, (-.017, -.009), *spot)


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.1, 0.0), (.4, .02), (.9, 0.0), (1.0, -.07), (.4, -.1), (-.08, -.08)])
    s.ground(F_, "ground", ROOT, [(-.7, 0.0), (0.0, .02), (.72, 0.0), (.8, -.07), (.1, -.1), (-.66, -.08)])
    s.ground(P_, "ground", ROOT, [(.25, -.61), (.81, -.61), (.83, .1), (.95, -.15), (.96, -.7), (.6, -.78), (.35, -.72)])

    s.wash(E_, "pallet", "pallet", [(0.0, 0.0, K), (.11, .004, K), (.106, .092, K), (.322, .09, K), (.32, 0.0, K), (.48, .004, K), (.478, .09, K), (.694, .092, K), (.69, .003, K), (.8, 0.0, K), (.806, .144, K), (.4, .14), (-.006, .144, K)], *INK["pine"][1:], 1)
    s.glaze(E_, "pallet-shade", "pallet", [(.42, .108), (.7, .104, K), (.715, .03, K), (.77, .03, K), (.775, .118), (.6, .126)], *INK["pine2"][1:], 1.1)
    s.wash(F_, "pallet", "pallet", [(-.6, 0.0, K), (0.0, .008), (.6, 0.0, K), (.606, .144, K), (0.0, .14), (-.606, .144, K)], *INK["pine"][1:], 1, holes=[[(-.45, .034, K), (-.085, .034, K), (-.082, .096, K), (-.452, .096, K)], [(.082, .034, K), (.45, .034, K), (.452, .096, K), (.085, .096, K)]])
    s.glaze(F_, "pallet-shade", "pallet", [(.15, .112), (.47, .108, K), (.49, .03, K), (.57, .03, K), (.575, .118), (.35, .126)], *INK["pine2"][1:], 1.1)
    s.wash(P_, "pallet", "pallet", [(0.0, -.6, K), (.4, -.608), (.8, -.6, K), (.806, .03), (.8, .6, K), (.42, .606), (0.0, .6, K), (-.006, -.04)], *INK["pine"][1:], 1, role="texture")
    press(p, "deck", "pallet", "pine", "xy", [(0.0, .092), (.4, .088), (.8, .092), (.806, .144), (.4, .14), (-.006, .144)], -.6, .6, role="body")
    for k, (a, b) in enumerate(((0.0, .108), (.321, .479), (.692, .8))):
        press(p, f"skid-{k}", "pallet", "pine", "yz", [(0.0, -.6), (.008, 0.0), (0.0, .6), (.1, .6), (.1, .45), (.034, .45), (.034, .084), (.1, .084), (.1, -.084), (.034, -.084), (.034, -.45), (.1, -.45), (.1, -.6)], a, b, role="body")
    press(p, "pallet-shade", "pallet", "pine2", "xy", [(.42, .108), (.7, .104), (.715, .03), (.77, .03), (.775, .118), (.6, .126)], -.62, -.59)
    press(p, "pallet-side", "pallet", "pine2", "yz", swap([(.15, .112), (.47, .108), (.49, .03), (.57, .03), (.575, .118), (.35, .126)]), .79, .82)

    strokes_a, strokes_b = ((-.5, -.418), (-.352, -.27), (-.2, -.13), (-.05, .04), (.112, .18), (.262, .33), (.41, .47)), ((-.495, -.4), (-.33, -.255), (-.18, -.09), (-.02, .05), (.13, .21), (.28, .35), (.42, .49))
    for name, y0 in (("t1-a", .144), ("t1-b", .144), ("t2-a", .344), ("t2-b", .344)):
        x0, strokes = (.078, strokes_a) if name[-1] == "a" else (.422, strokes_b)
        box(p, f"row-{name}", f"row-{name}", "slate", (x0 + .012, x0 + .288), (y0, y0 + (.2 if y0 < .2 else .197)), (-.515, .515), round=.012)
        for k, (a, b) in enumerate(strokes):
            box(p, f"row-{name}-stroke-{k}", f"row-{name}", "slate2", (x0, x0 + .3), (y0 + .01, y0 + (.195 if y0 < .2 else .215)), (a, b), role="texture", round=.006)
    for name, x0, strokes in (("a", .078, strokes_a), ("b", .422, strokes_b)):
        outer = [(x0, -.522, K), (x0 + .16, -.526), (x0 + .3, -.522, K), (x0 + .303, .03), (x0 + .3, .522, K), (x0 + .14, .526), (x0, .522, K), (x0 - .003, -.03)]
        s.glaze(P_, f"row-{name}-paper", f"row-t2-{name}", outer, "paper", .95, 2.9)
        s.wash(P_, f"row-{name}", f"row-t2-{name}", outer, *INK["slate"][1:], 3, role="texture")
        isles(p, P_, f"row-{name}-comb", f"row-t2-{name}", [[(x0 + .014 + .01 * (k % 3), a, K), (x0 + .15, a + .008), (x0 + .288, a + .003, K), (x0 + .284, b, K), (x0 + .13, b - .007), (x0 + .02, b, K)] for k, (a, b) in enumerate(strokes)], "slate2", 3.1)
    s.glaze(E_, "rows-paper", "row-t1-a", [(.078, .15, K), (.378, .15, K), (.378, .555, K), (.078, .555, K)], "paper", .95, 1.94)
    s.glaze(E_, "rows-paper-front", "row-t1-b", [(.422, .15, K), (.722, .15, K), (.722, .555, K), (.422, .555, K)], "paper", .95, 1.94)
    s.wash(E_, "rows-a", "row-t1-a", [(.078, .15, K), (.378, .15, K), (.378, .555, K), (.078, .555, K)], *INK["slate"][1:], 2, role="texture")
    s.wash(E_, "rows-b", "row-t1-b", [(.422, .15, K), (.722, .15, K), (.722, .555, K), (.422, .555, K)], *INK["slate"][1:], 2, role="texture")
    lapped = {"rows-a-lapped": ("row-t1-a", [(.15, .222), (.275, .224, K), (.265, .35, K), (.18, .35)]), "rows-b-lapped": ("row-t1-b", [(.49, .222), (.62, .222, K), (.61, .35, K), (.53, .35)]), "rows-high-lapped": ("row-t2-b", [(.47, .418), (.615, .418, K), (.605, .51, K), (.52, .51)])}
    for id, (bone, outline) in lapped.items():
        s.glaze(E_, id, bone, outline, *INK["slate2"][1:], 2.2)
        press(p, id, bone, "slate2", "xy", outline, -.54, -.505)
    face = [(-.522, .15, K), (.522, .15, K), (.522, .555, K), (-.522, .555, K)]
    s.glaze(F_, "rows-paper", "row-t1-b", face, "paper", .95, 2.9)
    s.wash(F_, "rows", "row-t1-b", face, *INK["slate"][1:], 3, role="texture")
    for tier, lo, hi in (("t1", .225, .35), ("t2", .418, .51)):
        isles(p, F_, f"rows-{tier}-comb", f"row-{tier}-b", [[(a, lo, K), (b, lo, K), (b - .004, hi, K), (a + .003, hi, K)] for a, b in strokes_b], "slate2", 3.1)

    wall = [(.03, .144, K), (.4, .152), (.77, .144, K), (.777, .36), (.77, .589, K), (.42, .58), (.03, .589, K), (.023, .37)]
    gaps = [[(.13, .236, K), (.67, .238, K), (.667, .34, K), (.133, .336, K)], [(.132, .428, K), (.668, .426, K), (.67, .5, K), (.13, .498, K)]]
    side = [(-.57, .144, K), (0.0, .152), (.57, .144, K), (.578, .37), (.57, .589, K), (.02, .58), (-.57, .589, K), (-.578, .36)]
    bays = [[(-.49, .236, K), (-.045, .238, K), (-.045, .34, K), (-.492, .336, K)], [(.045, .238, K), (.49, .236, K), (.492, .338, K), (.045, .34, K)], [(-.492, .428, K), (-.045, .426, K), (-.045, .5, K), (-.49, .498, K)], [(.045, .426, K), (.492, .428, K), (.49, .5, K), (.045, .498, K)]]
    touch_e = [(.34, .18), (.6, .17), (.74, .176, K), (.745, .48), (.72, .53), (.7, .34), (.64, .222), (.5, .21)]
    touch_f = [(.1, .18), (.4, .17), (.54, .176, K), (.546, .48), (.525, .53), (.512, .34), (.46, .222), (.28, .21)]
    for view, outline, holes, touch in ((E_, wall, gaps, touch_e), (F_, side, bays, touch_f)):
        s.wash(view, "crate-paper", "crate", outline, *INK["bare"][1:], 3.9, role="texture", holes=holes)
        s.wash(view, "crate-walls", "crate", outline, *INK["crate"][1:], 4, holes=holes)
        s.glaze(view, "crate-shade", "crate", touch, *INK["crate2"][1:], 4.1)
    s.wash(P_, "crate-walls", "crate", [(.03, -.57, K), (.4, -.562), (.77, -.57, K), (.764, 0.0), (.77, .57, K), (.4, .563), (.03, .57, K), (.036, 0.0)], *INK["crate"][1:], 4, holes=[[(.078, -.52, K), (.077, .52, K), (.722, .52, K), (.723, -.52, K)]])
    s.glaze(P_, "crate-shade", "crate", [(.3, -.562, K), (.762, -.562, K), (.758, .15, K), (.728, .1, K), (.728, -.526, K), (.3, -.528, K)], *INK["crate2"][1:], 4.1, curve=False)
    for k, (z0, z1) in enumerate(((-.57, -.52), (.52, .57))):
        frame(p, f"wall-end-{k}", "crate", "crate", "xy", wall, gaps, z0, z1)
    for k, (x0, x1) in enumerate(((.03, .078), (.722, .77))):
        frame(p, f"wall-long-{k}", "crate", "crate", "yz", swap(side), [swap(b) for b in bays], x0, x1)
    press(p, "crate-shade", "crate", "crate2", "xy", touch_e, -.592, -.56)
    press(p, "crate-side", "crate", "crate2", "yz", swap(touch_f), .76, .792)

    planks = (((0.0, .004, .51), (.14, -.004, .52)), ((0.0, -.005, .52), (.14, .005, .512)), ((0.0, .005, .512), (.14, -.003, .521)), ((0.0, 0.0, .521), (.14, .006, .51)), ((0.0, -.006, .512), (.14, .002, .52)))
    for k in range(5):
        plank(p, f"board-{k}", f"board-{k}", "sark", 1.5 + .01 * k, (-.026, 0.0), *planks[k])
    plank(p, "stain-2", "board-2", "sark2", 1.6, (-.006, .009), (.02, -.45, .03), (.08, -.44, .06), (.136, -.44, .066), role="texture")
    plank(p, "stain-3", "board-3", "sark2", 1.61, (-.006, .009), (.004, -.44, .066), (.07, -.44, .062), (.13, -.45, .04), role="texture")
    plank(p, "stain-0", "board-0", "sark2", 1.62, (-.006, .009), (.05, .45, .03), (.09, .44, .055), (.13, .44, .06), role="texture")
    outlines = {"c0-0": ((0.0, .1, .094), (.3, .102, .098)), "c0-1": ((0.0, .1, .098), (.24, .1, .1), (.3, .13, .066)), "c0-2": ((0.0, .101, .097), (.3, .098, .094)), "c1-0": ((0.0, .1, .098), (.3, .1, .092)), "c1-1": ((0.0, .098, .096), (.24, .1, .1), (.3, .07, .068)), "c1-2": ((0.0, .1, .094), (.3, .1, .098)),
                "c2-0": ((0.0, .102, .096), (.3, .099, .097)), "c2-1": ((0.0, .1, .097), (.24, .1, .1), (.3, .128, .068)), "c2-2": ((0.0, .1, .096), (.3, .101, .093)), "c3-0": ((0.0, .099, .097), (.3, .101, .095)), "c3-1": ((0.0, .1, .096), (.24, .1, .1), (.3, .072, .07)), "c3-2": ((0.0, .101, .095), (.3, .1, .098)),
                "c4-0": ((0.0, .1, .096), (.3, .099, .098)), "c4-1": ((0.0, .1, .098), (.24, .1, .1), (.3, .13, .066)), "c4-2": ((0.0, .099, .095), (.3, .101, .097))}
    pools = {"c0-0": ((.208, .06, .05), (.25, .07, .06), (.284, .08, .055)), "c1-0": ((.212, .06, .046), (.25, .08, .066), (.284, .085, .06)), "c2-1": ((.21, .09, .066), (.245, .1, .074), (.282, .125, .045)), "c3-0": ((.23, .06, .035), (.26, .08, .06), (.286, .08, .055)), "c1-1": ((.206, .06, .045), (.24, .065, .05), (.28, .06, .035)),
             "c4-0": ((.03, .08, .06), (.12, .09, .08), (.2, .1, .084)), "c4-1": ((.05, .09, .055), (.12, .1, .076), (.195, .095, .084)), "c4-2": ((.02, .07, .045), (.1, .085, .07), (.205, .095, .08))}
    for k, (name, outline) in enumerate(outlines.items()):
        z = 1.7 + .012 * k
        leaf(p, f"slate-{name}", f"slate-{name}", "tail", z, (-.018, 0.0), *[(u, v, half) for u, v, half in outline], role="body")
        if name in pools:
            leaf(p, f"pool-{name}", f"slate-{name}", "tail2", z + .003, (-.027, -.014), *pools[name])
    leaf(p, "moss-c3-1", "slate-c3-1", "moss", 1.89, (-.027, -.014), (.212, .08, .03), (.24, .09, .045), (.27, .08, .03))
    for shapes in s.views.values():
        for shape in shapes:
            if shape["id"].startswith("slate-c"):
                shape["role"] = "texture"


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.15, 0.0), (.4, .04), (.95, 0.0), (1.1, -.13), (.4, -.2), (-.12, -.14)])
    s.ground(F_, "ground", ROOT, [(-.75, 0.0), (0.0, .04), (.78, 0.0), (.9, -.13), (.1, -.2), (-.7, -.14)])
    s.ground(P_, "ground", ROOT, [(.35, -.62), (.82, -.62), (.84, 0.0), (1.02, -.2), (1.03, -.78), (.5, -.84)])

    s.wash(E_, "pallet", "pallet", [(0.0, 0.0, K), (.4, .01), (.8, 0.0, K), (.81, .08), (.8, .16, K), (0.0, .16, K), (-.01, .08)], *INK["pine"][1:], 1, role="texture")
    s.wash(F_, "pallet", "pallet", [(-.6, 0.0, K), (0.0, .01), (.6, 0.0, K), (.61, .08), (.6, .16, K), (-.6, .16, K), (-.61, .08)], *INK["pine"][1:], 1, role="texture")
    s.wash(P_, "pallet", "pallet", [(0.0, -.6, K), (.4, -.612), (.8, -.6, K), (.81, 0.0), (.8, .6, K), (.4, .61), (0.0, .6, K), (-.01, 0.0)], *INK["pine"][1:], 1)
    press(p, "pallet", "pallet", "pine", "xy", [(0.0, 0.0), (.4, .01), (.8, 0.0), (.81, .08), (.8, .15), (0.0, .15), (-.01, .08)], -.605, .605, role="body")
    wall = [(.03, .144, K), (.4, .154), (.77, .144, K), (.782, .37), (.77, .589, K), (.4, .576), (.03, .589, K), (.018, .36)]
    side = [(-.57, .144, K), (0.0, .154), (.57, .144, K), (.582, .37), (.57, .589, K), (0.0, .576), (-.57, .589, K), (-.582, .36)]
    touch_e, touch_f = [(.36, .2), (.7, .19, K), (.71, .5), (.6, .34)], [(.08, .2), (.5, .19, K), (.51, .5), (.36, .33)]
    for view, outline, touch in ((E_, wall, touch_e), (F_, side, touch_f)):
        s.glaze(view, "crate-paper", "crate", outline, *INK["bare"][1:], 3.9)
        s.glaze(view, "crate-paper-again", "crate", outline, *INK["bare"][1:], 3.95)
        s.wash(view, "crate-walls", "crate", outline, *INK["crate"][1:], 4)
        s.glaze(view, "crate-shade", "crate", touch, *INK["crate2"][1:], 4.1)
    s.wash(P_, "crate-walls", "crate", [(.03, -.57, K), (.4, -.56), (.77, -.57, K), (.76, 0.0), (.77, .57, K), (.4, .56), (.03, .57, K), (.04, 0.0)], *INK["crate"][1:], 2.7, role="texture", holes=[[(.105, -.495, K), (.105, .495, K), (.695, .495, K), (.695, -.495, K)]])
    frame(p, "crate-walls", "crate", "crate", "zx", [(-.57, .03), (-.578, .4), (-.57, .77), (0.0, .778), (.57, .77), (.578, .4), (.57, .03), (0.0, .022)], [[(-.495, .105), (-.495, .695), (.495, .695), (.495, .105)]], .144, .589)
    press(p, "crate-shade", "crate", "crate2", "xy", touch_e, -.61, -.56)
    press(p, "crate-side", "crate", "crate2", "yz", swap(touch_f), .76, .81)
    for name, x0, x1 in (("a", .1, .372), ("b", .436, .7)):
        block = [(x0, -.5, K), ((x0 + x1) / 2, -.51), (x1, -.5, K), (x1 + .006, 0.0), (x1, .5, K), ((x0 + x1) / 2, .508), (x0, .5, K), (x0 - .006, 0.0)]
        s.glaze(P_, f"row-{name}-paper", f"row-t2-{name}", block, "paper", .95, 2.9)
        s.wash(P_, f"row-{name}", f"row-t2-{name}", block, *INK["slate"][1:], 3, role="texture")
        box(p, f"row-{name}", f"row-t2-{name}", "slate", (x0, x1), (.15, .545), (-.5, .5), round=.02)
    for name, pool in (("a", [(.17, -.47), (.35, -.475, K), (.36, .12), (.3, .02), (.24, -.2)]), ("b", [(.47, -.47), (.675, -.475, K), (.685, .3), (.6, .2), (.54, -.12)])):
        s.glaze(P_, f"row-{name}-shade", f"row-t2-{name}", pool, *INK["slate2"][1:], 3.1)
        press(p, f"row-{name}-shade", f"row-t2-{name}", "slate2", "zx", swap(pool), .53, .575)

    planks = (((0.0, .008, .505), (.14, -.006, .52)), ((0.0, -.008, .518), (.14, .008, .508)), ((0.0, .006, .51), (.14, -.006, .521)), ((0.0, -.004, .52), (.14, .008, .505)), ((0.0, -.01, .51), (.14, .004, .52)))
    covers = (((0.0, .004, .335), (.14, -.004, .352)), ((0.0, -.008, .352), (.14, .006, .344)), ((0.0, .006, .345), (.14, -.006, .355)), ((0.0, -.004, .353), (.14, .008, .34)), ((0.0, .002, .346), (.14, -.006, .33)))
    pools = {2: ((.03, -.24, .05), (.08, -.22, .09), (.128, -.2, .12)), 3: ((.012, -.18, .14), (.07, -.15, .175), (.128, -.13, .195)), 4: ((.012, -.12, .205), (.07, -.13, .2), (.125, -.15, .17))}
    for k in range(5):
        plank(p, f"board-{k}", f"board-{k}", "sark", 1.5 + .01 * k, (-.03, 0.0), *planks[k])
        plank(p, f"cover-paper-{k}", f"board-{k}", "spall", 1.555 + .01 * k, (-.002, .056), *covers[k], solid=False)
        plank(p, f"cover-{k}", f"board-{k}", "tail", 1.6 + .01 * k, (-.002, .056), *covers[k])
        if k in pools:
            plank(p, f"pool-{k}", f"board-{k}", "tail2", 1.7 + .01 * k, (.03, .076), *pools[k], role="texture")
    for shapes in s.views.values():
        for shape in shapes:
            if shape["id"].startswith(("board-", "cover-")):
                shape["role"] = "texture"


SHEETS = [
    (50, s50,
     [("A slatted crate in pale sienna on an ochre pallet, filled with four rows of slate that show as a comb of neutral-tint strokes in plan and through the slat gaps; in the side elevation the outermost slates stand broadside with the old lap line between dark head and pale tail. Fifteen single slates lie on five sarking boards when they are nailed again.", "Eine Lattenkiste in hellem Siena auf einer ockerfarbenen Palette, gefüllt mit vier Reihen Schiefer, die im Grundriss und durch die Lattenfugen als Kamm aus Strichen in Neutraltinte erscheinen; in der Seitenansicht stehen die äußersten Schiefer breitseits mit der alten Überdeckungslinie zwischen dunklem Kopf und hellem Fuß. Fünfzehn einzelne Schiefer liegen auf fünf Schalbrettern, wenn sie wieder genagelt sind."),
      ("Slate edges gathered into strokes of 17 to 26 mm (0.3 to 0.5 mm on paper) with pale lines of 9 to 14 mm between; the single slates painted 8 mm thick, nail holes 15 mm wide, lost corners a little larger than life.", "Schieferkanten zu Strichen von 17 bis 26 mm gesammelt (0,3 bis 0,5 mm auf dem Papier), dazwischen helle Linien von 9 bis 14 mm; die einzelnen Schiefer 8 mm dick gemalt, Nagellöcher 15 mm breit, verlorene Ecken etwas größer als in Wirklichkeit."),
      ("One comb stroke stands for three or four slates; the slats of a wall are one wash, nails are dots, grain is one stroke per slat.", "Ein Kammstrich steht für drei oder vier Schiefer; die Latten einer Wand sind eine Lavierung, Nägel sind Punkte, Maserung ist ein Strich je Latte."),
      ("Laths between the tiers, which the middle slat covers; the single patch slates stay covered by their rows while they are stored.", "Die Latten zwischen den Lagen, die die mittlere Kistenlatte verdeckt; die einzelnen Deckschiefer bleiben von ihren Reihen verdeckt, solange sie gelagert sind.")],
     [("A hollow crate of three slat rings behind ten cleats on a grooved pallet of three runners; every row is a pale block with proud neutral-tint packs, the sarking spine stands between the rows, every patch slate is a body of its own with a pooled tail.", "Eine hohle Kiste aus drei Lattenringen hinter zehn Leisten auf einer gerillten Palette mit drei Kufen; jede Reihe ist ein heller Block mit vorstehenden Paketen in Neutraltinte, die Schalbretter stehen als Rücken zwischen den Reihen, jeder Deckschiefer ist ein eigener Körper mit Farbsaum am Fuß."),
      ("As the 1:50 drawing; packs stand 10 mm above the pale bed, second touches 3 to 6 mm proud.", "Wie die Zeichnung 1:50; die Pakete stehen 10 mm über dem hellen Bett, der zweite Auftrag 3 bis 6 mm vor."),
      ("Deck boards and cross boards are one grooved plate, bottom board and blocks one runner.", "Deckbretter und Querbretter sind eine gerillte Platte, Bodenbrett und Klötze eine Kufe."),
      ("Nail heads of the crate, the lichen and nail holes of the stored rows, the split slat end, the ground wash.", "Nagelköpfe der Kiste, Flechten und Nagellöcher der gelagerten Reihen, das gespaltene Lattenende, die Bodenlavierung.")]),
    (100, s100,
     [("Each crate wall is one sienna wash with its gaps cut open, behind them a wider comb of slate strokes; three broadside slates keep their dark lapped head.", "Jede Kistenwand ist eine Siena-Lavierung mit offenen Fugen, dahinter ein breiterer Kamm aus Schieferstrichen; drei Schiefer in Breitseite behalten ihren dunklen überdeckten Kopf."),
      ("Comb strokes 34 to 44 mm with lights of 28 to 41 mm; the patch slates 11 mm thick; crate walls 43 mm in plan.", "Kammstriche 34 bis 44 mm mit Lichtern von 28 bis 41 mm; die Deckschiefer 11 mm dick; Kistenwände im Grundriss 43 mm."),
      ("Cleats show as pencil lines on the wall wash, eleven of the fifteen patch slates carry a dark touch, three a coloured one.", "Leisten erscheinen als Bleistiftlinien auf der Wandlavierung, elf der fünfzehn Deckschiefer tragen einen dunklen Tupfer, drei einen farbigen."),
      ("Nail holes, nails, fork scuffs, the grooves of the deck, all grain but one stroke.", "Nagellöcher, Nägel, Gabelspuren, die Rillen des Decks, alle Maserung bis auf einen Strich.")],
     [("Four wall frames with open gaps round four combed rows; patch slates and boards as single bodies with touches on their exposed parts.", "Vier Wandrahmen mit offenen Fugen um vier gekämmte Reihen; Deckschiefer und Bretter als einzelne Körper mit Tupfern auf ihren freien Teilen."),
      ("As the 1:100 drawing; packs 14 mm above the bed, wall touches 11 mm proud.", "Wie die Zeichnung 1:100; die Pakete 14 mm über dem Bett, die Tupfer der Wände 11 mm vorstehend."),
      ("Slats and cleats of a wall merge into one frame 45 mm deep; the deck is one plain plate.", "Latten und Leisten einer Wand verschmelzen zu einem 45 mm tiefen Rahmen; das Deck ist eine glatte Platte."),
      ("Laths, nail holes, grain, the ground wash.", "Latten zwischen den Lagen, Nagellöcher, Maserung, die Bodenlavierung.")]),
    (200, s200,
     [("One wash per mass: ochre pallet, sienna crate with two open gaps, slate behind them in seven broad strokes per row; one sienna touch gathers low on the right of each wall.", "Eine Lavierung je Masse: ockerfarbene Palette, Siena-Kiste mit zwei offenen Fugen, dahinter Schiefer in sieben breiten Strichen je Reihe; ein Siena-Tupfer sammelt sich unten rechts auf jeder Wand."),
      ("Slate strokes 60 to 95 mm wide; the upper gap opened from 62 to 74 mm; the patch slates 18 mm and the boards 26 mm thick.", "Schieferstriche 60 bis 95 mm breit; die obere Fuge von 62 auf 74 mm geöffnet; die Deckschiefer 18 mm und die Bretter 26 mm dick."),
      ("The two tiers are one wash behind the gaps; the patch slates have no pencil line, eight of them a dark touch, one a mossy one.", "Die zwei Lagen sind hinter den Fugen eine Lavierung; die Deckschiefer haben keine Bleistiftlinie, acht von ihnen einen dunklen Tupfer, einer einen moosigen."),
      ("Cleat lines, grain, tilting fillet, laths, lichen on the stored slates.", "Leistenlinien, Maserung, Aufschiebling, Latten, Flechten auf den gelagerten Schiefern.")],
     [("Four wall frames with their gaps round four pale blocks with seven proud strokes each, on a deck with three runners; fifteen slates on five boards.", "Vier Wandrahmen mit ihren Fugen um vier helle Blöcke mit je sieben vorstehenden Strichen, auf einem Deck mit drei Kufen; fünfzehn Schiefer auf fünf Brettern."),
      ("As the 1:200 drawing; second touches 9 to 22 mm proud.", "Wie die Zeichnung 1:200; der zweite Auftrag steht 9 bis 22 mm vor."),
      ("The upper rows take in the layer of laths; walls are 50 mm thick.", "Die oberen Reihen nehmen die Lattenlage auf; die Wände sind 50 mm dick."),
      ("Fillet, laths, the ground wash.", "Aufschiebling, Latten, die Bodenlavierung.")]),
    (500, s500,
     [("A pale sienna blot with one dark drop on an ochre slab; in plan two dark slate fields inside the crate with the warm sarking spine between them.", "Ein heller Siena-Fleck mit einem dunklen Tropfen auf einer ockerfarbenen Platte; im Grundriss zwei dunkle Schieferfelder in der Kiste, dazwischen der warme Rücken der Schalbretter."),
      ("Crate walls painted 75 mm wide in plan (0.15 mm on paper), boards 30 mm and slate covering 56 mm thick.", "Kistenwände im Grundriss 75 mm breit gemalt (0,15 mm auf dem Papier), Bretter 30 mm und Schieferdeckung 56 mm dick."),
      ("The crate is closed; the nailed patch is one strip of slate wash per board, three of them share one dark drop.", "Die Kiste ist geschlossen; die genagelte Fläche ist ein Streifen Schieferlavierung je Brett, drei davon teilen sich einen dunklen Tropfen."),
      ("Slat gaps, the comb of slate edges, single slates, pallet openings, every pencil detail.", "Lattenfugen, der Kamm der Schieferkanten, einzelne Schiefer, Palettenöffnungen, jedes Bleistiftdetail.")],
     [("A closed ring of walls on a slab with two sunken slate blocks and the board spine; five boards with a slate strip each.", "Ein geschlossener Wandring auf einer Platte mit zwei eingesenkten Schieferblöcken und dem Rücken aus Brettern; fünf Bretter mit je einem Schieferstreifen."),
      ("As the 1:500 drawing; second touches 20 to 40 mm proud.", "Wie die Zeichnung 1:500; der zweite Auftrag steht 20 bis 40 mm vor."),
      ("Both tiers are one block per side; the pallet is a solid slab.", "Beide Lagen sind je Seite ein Block; die Palette ist eine volle Platte."),
      ("Gaps, cleats, fillet, laths, the ground wash.", "Fugen, Leisten, Aufschiebling, Latten, die Bodenlavierung.")])]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
