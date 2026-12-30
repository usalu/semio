"""🚸 Used playground picket fence with its gate in aquarell at 1:50, 1:100, 1:200 and 1:500: every greyed picket one pale stroke of the flat brush without a line, the rails dark touches in the gaps behind them, posts in pencil, zinc in pale ultramarine, the one replaced picket in fresh ochre. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, FLAT, text, ring, soft, blob, stroke, cut
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-23"
PATH, ROOT = "🧱️components/used-picket-playground-fence", "base"
PW, PF, ZN, CO = "pine-weathered", "pine-fresh", "zinc-weathered", "concrete-weathered"
INK = {"paper": (PW, "paper", .95), "grey": (PW, "neutral-tint-pale", .85), "dark": (PW, "neutral-tint", .65), "warm": (PW, "burnt-sienna-pale", .8), "moss": (PW, "sap-green", .7), "fresh": (PF, "yellow-ochre-pale", .9), "zinc": (ZN, "ultramarine-pale", .8), "zinc2": (ZN, "neutral-tint", .6), "rust": (ZN, "burnt-sienna", .65), "stone": (CO, "neutral-tint-pale", .85), "stone2": (CO, "neutral-tint", .78), "cool": (CO, "shadow-blue", .75)}
NOTES = text("Used playground fence of round-headed pickets with a self-closing gate, painted wet: the greyed pickets are pale neutral strokes of the flat brush without a pencil line, the rails behind them dark touches in the gaps, the posts stand in a swaying pencil contour with a warm sienna remnant low, shoes, hinges and latch are pale ultramarine with a rust bloom running down, the concrete footings are granulated grey under the blue ground stroke. The one replaced picket stays fresh ochre at every scale; the chipped head, the picket hanging askew, algae at the feet and the kick scuffs on the gate are touches of the brush.", "Gebrauchter Spielplatzzaun aus Rundkopflatten mit selbstschliessendem Tor, nass gemalt: die vergrauten Latten sind helle neutrale Striche des Flachpinsels ohne Bleistiftlinie, die Riegel dahinter dunkle Tupfer in den Lücken, die Pfosten stehen in einer schwankenden Bleistiftkontur mit einem warmen Siena-Rest unten, Pfostenschuhe, Bänder und Falle sind helles Ultramarin mit einer herablaufenden Rostblüte, die Betonfundamente sind granuliertes Grau unter dem blauen Bodenstrich. Die eine ersetzte Latte bleibt in jedem Massstab frisches Ocker; der abgesplitterte Kopf, die schief hängende Latte, Algen an den Füssen und die Trittspuren am Tor sind Tupfer des Pinsels.")
SWAY = (0.004, -0.003, 0.005, 0.0, -0.004, 0.002, -0.005, 0.003, 0.001, -0.002)
POSTS = (-3.135, -0.545, 0.545, 3.135)


def row(*groups):
    """🪜 The pickets (centre, half width, head, foot) of hand-set groups (first centre, pitch, count, half width, head, foot)."""
    return [(x0 + i * pitch, hw, top, foot) for x0, pitch, count, hw, top, foot in groups for i in range(count)]


def pale(xc, hw, top, foot, i, head):
    """🖌️ One picket as a stroke of the flat brush: bowed sides, a head of `head` contour points."""
    b, c = SWAY[i % 10], SWAY[(i + 3) % 10]
    crown = {5: [(xc - hw, top - hw * 1.05), (xc - hw * .68, top - hw * .28), (xc + b * .6, top + c * .5), (xc + hw * .7, top - hw * .3), (xc + hw, top - hw)], 3: [(xc - hw, top - hw * .9), (xc + b * .6, top + c * .5), (xc + hw, top - hw * .8)], 2: [(xc - hw + b, top - c, K), (xc + hw + c, top + b, K)]}[head]
    return [(xc - hw + c * .5, foot + b * .5, K), (xc - hw + b * .6, (top + foot) / 2), *crown, (xc + hw + b * .6, (top + foot) / 2 + c * 6), (xc + hw + c * .5, foot - b * .5, K)]


def strokes(s, view, id, bone, rings, ink, z, role="texture"):
    """💧 Several separate touches of one brush load as one wash."""
    s.wash(view, id, bone, rings[0], INK[ink][1], INK[ink][2], z, role=role, holes=rings[1:])


def comb(s, id, bone, pales, head, z, ink="grey"):
    """🪥 A picket row in the long elevation, every picket its own stroke, the gaps bare paper."""
    strokes(s, E_, id, bone, [pale(*q, i, head) for i, q in enumerate(pales)], ink, z)


def gaps(pales, x0, x1, y, h, inset=0.0):
    """🕳️ The pieces of a rail that show between the pickets."""
    edges = [x0, *[e for xc, hw, *_ in sorted(pales) for e in (xc - hw, xc + hw)], x1]
    return [[(a + inset, y - h + SWAY[k % 10] * .4, K), (a + inset, y + h, K), (b - inset, y + h + SWAY[(k + 4) % 10] * .4, K), (b - inset, y - h, K)] for k, (a, b) in enumerate(zip(edges[::2], edges[1::2])) if b - a > 2.5 * inset + 0.01]


def dashes(pales, z0, z1):
    """➖ The picket heads seen from above."""
    return [[(xc - hw, z0, K), (xc + hw, z0 + SWAY[i % 10] * .3, K), (xc + hw, z1, K), (xc - hw, z1 + SWAY[(i + 5) % 10] * .3, K)] for i, (xc, hw, *_) in enumerate(pales)]


def boards(p, id, bone, ink, group, i, head, z0, z1):
    """🪵 The solid pickets of one group: one hand-drawn board repeated along the rail."""
    x0, pitch, count, hw, top, foot = group
    o = p.s.bones[bone]["frame"]["o"][0]
    profile = [(q[0] - o, q[1]) for q in reversed(pale(x0, hw, top, foot, i, head))]
    return cut(id, bone, INK[ink][0], INK[ink][1], profile, "xy", z0, z1, tone=.7, repeat={"count": count, "translation": [pitch, 0, 0]} if count > 1 else None)


def rise(p, id, bone, ink, rings, role="body", tone=.6):
    """🏺 A soft body rising through hand-placed world rings (x, y, z, half x, half z[, exponent]) on a bone whose frame is not turned."""
    return soft(id, bone, INK[ink][0], INK[ink][1], [(*p.local(bone, q[:3]), *q[3:]) for q in rings], rot=FLAT, role=role, tone=tone)


def rail(p, id, bone, x0, x1, y, h, z, d, bow=.002):
    """🪵 The solid rail behind the pickets, in the dark second swatch."""
    m, l = (x0 + x1) / 2, (x1 - x0) / 2
    return rise(p, id, bone, "dark", [(m, y - h, z, l, d, 8), (m, y + bow, z + bow, l, d + bow, 8), (m, y + h, z, l, d, 8)], role="texture", tone=.45)


def underlay(p, ids):
    """📄 One layer of paper under pale strokes, so that the dark rail behind them does not show through."""
    for view, shapes in p.s.views.items():
        for shape in list(shapes):
            if shape["id"] in ids: p.s._add(view, dict(shape, id=shape["id"] + "-paper", swatch="paper", tone=.95, role="texture", z=shape["z"] - .05))


def grain(p, prefix):
    """🌫️ Granulating pigment in the first wash of the concrete."""
    for shapes in p.s.views.values():
        for shape in shapes:
            if shape["id"].startswith(prefix) and shape["role"] == "body": shape["hatch"] = "granulation"


def once(p, *parts):
    """🙈 Posts and footings stand behind each other in the end view: only the first of each is painted there."""
    hide(p, F_, *[f"{part}-{n}" for part in parts for n in (2, 3, 4)])


def strip(p, id, n, x, outline, z0, z1):
    """🌘 The second touch of a footing in the model: a thin body cut from a hand-drawn strip (x from the post axis, y) along the shadow edge of the face towards the viewer; it replaces the body of the 2D touch."""
    p.solids[:] = [solid for solid in p.solids if solid["id"] != id]
    p.add(cut(id, f"footing-{n}", CO, "neutral-tint", [(-y, dx) for dx, y in outline], "xy", z0, z1, role="texture", tone=.5))


def hide(p, view, *ids):
    """🙈 Takes bodies out of the one view in which an equal one covers them completely."""
    p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] not in ids]


def s50(p):
    s = p.s
    a = [(-3.0215, .139, 4, .04, 1.0, .05), (-2.4645, .1385, 3, .0405, .996, .052), (-2.049, .1395, 3, .039, 1.0, .05), (-1.4925, .139, 4, .04, .998, .05), (-.937, .139, 3, .0405, 1.0, .052)]
    b = [(.6585, .139, 3, .04, 1.0, .05), (1.0755, .1385, 3, .0405, .997, .052), (1.6315, .139, 3, .04, 1.0, .05), (2.0485, .1395, 3, .039, .996, .05), (2.6045, .139, 4, .04, 1.0, .051)]
    fresh = (-1.6315, .139, 1, .04, 1.0, .05)
    chipped = [(1.4525, .05, K), (1.451, .5), (1.4525, .948, K), (1.481, .968, K), (1.5, .922, K), (1.5325, .943, K), (1.534, .5), (1.5325, .05, K)]
    leaning = [(2.418, .052, K), (2.432, .5), (2.447, .955), (2.46, .99), (2.489, 1.0), (2.515, .975), (2.527, .95), (2.513, .5), (2.498, .049, K)]
    s.ground(E_, "ground", ROOT, [(-3.45, 0.0), (-2.6, .008), (-1.4, 0.0), (-0.2, .009), (1.1, .002), (2.4, .01), (3.5, .003), (3.53, -.018), (2.0, -.03), (0.4, -.024), (-1.5, -.03), (-3.43, -.028)])
    s.ground(F_, "ground", ROOT, [(-.36, 0.0), (0.0, .008), (.38, 0.0), (.4, -.02), (0.0, -.03), (-.35, -.025)])
    s.ground(P_, "ground", ROOT, [(-3.0, -.16), (-1.0, -.168), (1.5, -.16), (3.3, -.162), (3.36, 0.0), (3.42, -.15), (3.25, -.22), (1.0, -.21), (-1.2, -.215), (-2.9, -.2)])
    for n, x in enumerate(POSTS, 1):
        w = SWAY[n] * .8
        p.cloud(f"footing-{n}", f"footing-{n}", "stone", 1, (x + w, -.8, 0, .144, .145, 7), (x - w, -.6, .002, .15, .149, 7), (x + .002, -.4, 0, .151, .15, 7), (x - .002, -.2, -.002, .148, .15, 7), (x, 0.0, 0, .147, .149, 7))
        p.cloud(f"footing-shade-{n}", f"footing-{n}", "stone2", 1.1, (x + .128, -.775, -.06, .004, .015), (x + .115, -.72, -.055, .03, .06), (x + .112, -.55, -.05, .044, .088), (x + .114 + w, -.38, -.052, .04, .08), (x + .12, -.22, -.056, .028, .055), (x + .128, -.15, -.06, .004, .015))
        strip(p, f"footing-shade-{n}", n, x, [(.1, -.735), (.14, -.775), (.146, -.6), (.144 + w, -.38), (.14, -.2), (.128, -.14), (.12, -.3), (.112 + w, -.5), (.108, -.64)], -.155, -.149)
        s.glaze(E_, f"footing-cool-{n}", f"footing-{n}", [(x - .1, -.785), (x + .06, -.78), (x + .135, -.77), (x + .13, -.72), (x + .03, -.735), (x - .09, -.75)], "shadow-blue", .75, 1.2)
        p.cloud(f"post-{n}", f"post-{n}", "grey", 3, (x, .05, 0, .045, .045, 8), (x + w, .3, 0, .046, .045, 8), (x - w * .6, .6, 0, .0445, .045, 8), (x + w * .5, .85, 0, .0455, .045, 8), (x, 1.024, 0, .045, .045, 8), (x, 1.05, 0, .004, .044, 8))
        p.cloud(f"post-warm-{n}", f"post-{n}", "warm", 3.1, (x + .034, .055, 0, .008, .02), (x + .03, .13, 0, .019, .036), (x + .032, .25, 0, .017, .034), (x + .036, .4, 0, .005, .015))
        p.cloud(f"post-shade-{n}", f"post-{n}", "dark", 3.15, (x + .038, .52, 0, .004, .012), (x + .034, .62, 0, .014, .032), (x + .033 + w * .3, .82, 0, .015, .036), (x + .034, .97, 0, .013, .03), (x + .038, 1.015, 0, .004, .012))
        p.cloud(f"anchor-{n}", f"footing-{n}", "zinc", 3.2, (x, -.02, 0, .031, .052, 8), (x + w * .4, .1, 0, .03, .0515, 8), (x, .24, 0, .0295, .052, 8))
        c = SWAY[n + 4]
        s.pencil(E_, f"check-{n}", f"post-{n}", [(x - .012 + c, .32 + 8 * c), (x - .006, .5), (x - .013 - c, .7), (x - .008, .9 - 6 * c)], 3.4)
        p.add(stroke(f"check-{n}", f"post-{n}", PW, "graphite", p.local(f"post-{n}", (x - .012 + c, .32 + 8 * c, -.046)), p.local(f"post-{n}", (x - .008, .9 - 6 * c, -.046)), .003, .003, role="detail", tone=.35))
    grain(p, "footing-")
    pool(p, {f"{part}-{n}" for part in ("footing-shade", "post-warm", "post-shade") for n in range(1, 5)})
    once(p, "footing", "footing-shade", "post", "post-warm", "post-shade", "anchor")
    hide(p, F_, "footing-shade-1", "post-warm-1", "post-shade-1")
    s.glaze(F_, "footing-shade-1", "footing-1", [(.04, -.74), (.1, -.765), (.128, -.6), (.126, -.3), (.105, -.15), (.05, -.2), (.065, -.45)], "neutral-tint", .65, 1.1)
    s.glaze(F_, "footing-cool-1", "footing-1", [(-.1, -.785), (.06, -.78), (.135, -.77), (.13, -.72), (.03, -.735), (-.09, -.75)], "shadow-blue", .75, 1.2)
    s.glaze(F_, "post-warm-1", "post-1", [(.006, .06), (.04, .055), (.041, .25), (.036, .4), (.02, .3), (.012, .15)], "burnt-sienna-pale", .8, 3.1)
    s.glaze(F_, "post-shade-1", "post-1", [(.014, .55), (.03, .52), (.04, .7), (.039, 1.0), (.022, .98), (.02, .75)], "neutral-tint", .65, 3.15)
    for f, bone, groups, extra, x0, x1 in (("a", "pickets-a", a, [(-1.6315, .04)], -3.09, -.59), ("b", "pickets-b", b, [(1.4925, .04), (2.4725, .047)], .59, 3.09)):
        pales = row(*groups)
        every = sorted([*pales, *extra])
        for part, y in (("upper", .8), ("lower", .3)):
            strokes(s, E_, f"rail-{f}-{part}", f"field-{f}", gaps(every, x0, x1, y, .035), "dark", 4)
            p.add(rail(p, f"rail-{f}-{part}", f"field-{f}", x0, x1, y, .035, .005, .02))
        strokes(s, P_, f"rail-{f}-upper", f"field-{f}", [[(x0, -.015, K), (x0 + .8, -.017), (x1 - .7, -.013), (x1, -.015, K), (x1, .025, K), (x1 - .9, .027), (x0 + .6, .023), (x0, .025, K)]], "dark", 4)
        strokes(s, E_, f"pickets-{f}", bone, [pale(*q, i, 5) for i, q in enumerate(pales)] + ([chipped] if f == "b" else []), "grey", 5)
        strokes(s, P_, f"pickets-{f}", bone, dashes(every if f == "b" else pales, -.035, -.015), "grey", 5)
        for g, group in enumerate(groups):
            p.add(boards(p, f"pickets-{f}{g}", bone, "grey", group, g, 5, -.035, -.015))
    s.wash(E_, "picket-fresh", "pickets-a", pale(-1.6315, .04, 1.0, .05, 6, 5), "yellow-ochre-pale", .9, 5.1)
    s.glaze(E_, "picket-fresh-touch", "pickets-a", [(-1.625, .08), (-1.597, .07), (-1.596, .3), (-1.598, .5), (-1.612, .34)], "yellow-ochre", .7, 5.2)
    s.pencil(E_, "picket-fresh-grain", "pickets-a", [(-1.64, .56), (-1.634, .7), (-1.641, .86)], 5.3)
    s.wash(P_, "picket-fresh", "pickets-a", [(-1.6715, -.036, K), (-1.5915, -.035, K), (-1.5915, -.015, K), (-1.6715, -.014, K)], "yellow-ochre-pale", .9, 5.1)
    p.add(boards(p, "picket-fresh", "pickets-a", "fresh", fresh, 6, 5, -.036, -.015),
          cut("picket-fresh-touch", "pickets-a", PF, "yellow-ochre", [(1.47, .07), (1.494, .07), (1.494, .5), (1.478, .34)], "xy", -.039, -.036, role="texture", tone=.5))
    s.wash(E_, "picket-leaning", "pickets-b", leaning, "neutral-tint-pale", .85, 5.1)
    s.glaze(E_, "picket-leaning-touch", "pickets-b", [(2.47, .08), (2.494, .07), (2.505, .4), (2.488, .3)], "burnt-sienna-pale", .8, 5.2)
    o = .59
    p.add(cut("picket-chipped", "pickets-b", PW, "neutral-tint-pale", [(q[0] - o, q[1]) for q in reversed(chipped)], "xy", -.035, -.015, tone=.7),
          cut("picket-leaning", "pickets-b", PW, "neutral-tint-pale", [(q[0] - o, q[1]) for q in reversed(leaning)], "xy", -.036, -.016, tone=.7),
          cut("picket-leaning-touch", "pickets-b", PW, "burnt-sienna-pale", [(2.47 - o, .08), (2.494 - o, .07), (2.505 - o, .4), (2.488 - o, .3)], "xy", -.039, -.036, role="texture", tone=.55),
          blob("chip-drop", "pickets-b", PW, "sepia", (1.495 - o, .9, -.036), (.012, .02, .004), role="texture", tone=.4))
    s.pencil(E_, "chip", "pickets-b", [(1.452, .952), (1.481, .97), (1.5, .924), (1.533, .945)], 5.4)
    s.glaze(E_, "chip-drop", "pickets-b", ring(1.495, .9, [.012, .016, .013, .02, .012]), "sepia", .5, 5.3)
    for k, (bone, x, lo) in enumerate((("pickets-a", -2.7835, .22), ("pickets-a", -2.089, .3), ("pickets-a", -.977, .18), ("pickets-b", 1.0355, .26), ("pickets-b", 2.5645, .2))):
        s.pencil(E_, f"stroke-{k}", bone, [(x - .001, lo), (x + .001, .6), (x - .001, .95), (x + .012, .985), (x + .04, 1.002), (x + .066, .98)], 5.4)
    for f, bone, xs, hs in (("a", "pickets-a", (-3.0615, -2.9225, -2.7835, -2.6445), (.1, .13, .09, .07)), ("b", "pickets-b", (2.5645, 2.7035, 2.8425, 2.9815), (.07, .1, .14, .11))):
        strokes(s, E_, f"algae-{f}", bone, [[(x, .05, K), (x + .08, .051, K), (x + .08, .05 + h, K), (x + .04, .04 + h), (x, .058 + h, K)] for x, h in zip(xs, hs)], "moss", 5.3)
        o = p.s.bones[bone]["frame"]["o"][0]
        p.add(cut(f"algae-{f}", bone, PW, "sap-green", [(xs[0] - o, .05), (xs[0] - o + .08, .05), (xs[0] - o + .08, .15), (xs[0] - o, .16)], "xy", -.039, -.035, role="texture", tone=.5, repeat={"count": 4, "translation": [.139, 0, 0]}))
    strokes(s, F_, "pickets-a", "pickets-a", [[(-.035, .05, K), (-.0365, .5), (-.035, .97), (-.025, 1.0), (-.015, .97), (-.014, .5), (-.015, .05, K)]], "grey", 5)
    for part, y in (("upper", .8), ("lower", .3)):
        strokes(s, F_, f"rail-a-{part}", "field-a", [[(-.015, y - .035, K), (-.015, y + .035, K), (.025, y + .036, K), (.025, y - .035, K)]], "dark", 4)
    names = set()
    for i, x in enumerate((-.417, -.278, -.139, 0.0, .139, .278, .417)):
        w = SWAY[i + 2] * .5
        p.cloud(f"gate-picket-{i}", "gate-pickets", "grey", 7, (x, .05, -.025, .04, .01, 10), (x + w, .5, -.025, .0405, .011, 10), (x, .955, -.025, .04, .01, 10), (x - w, .975, -.025, .034, .01, 8), (x, .992, -.025, .02, .009, 6), (x, 1.0, -.025, .005, .005))
        names.add(f"gate-picket-{i}")
    for part, y in (("upper", .8), ("lower", .3)):
        p.cloud(f"gate-rail-{part}", "gate", "dark", 6, (0, y - .035, .005, .485, .02, 10), (.002, y, .006, .485, .0205, 10), (0, y + .035, .005, .485, .02, 10))
        p.branch(f"strap-{part}", "gate", "zinc", 7.2, (-.485, y, -.041, .02), (-.39, y + .002, -.041, .02), (-.3, y - .001, -.041, .019), (-.21, y, -.041, .016))
        p.dab(f"hinge-{part}", "post-2", "zinc2", 7.3, (-.489, y, -.052), (.013, .06, .013))
        p.dab(f"rust-{part}", "post-2", "rust", 7.4, (-.512, y - .13, -.047), (.014, .06, .005))
    p.branch("gate-brace", "gate", "dark", 6.1, (-.42, .34, .005, .026), (-.14, .482, .007, .028), (.14, .622, .005, .028), (.42, .762, .006, .026))
    p.dab("latch", "gate", "zinc", 7.3, (.437, .79, -.045), (.05, .03, .011))
    p.dab("latch-keeper", "post-3", "zinc2", 7.3, (.522, .79, -.05), (.034, .026, .007))
    p.dab("rust-keeper", "post-3", "rust", 7.4, (.526, .7, -.047), (.012, .05, .005))
    p.dab("kick-scuff-0", "gate-pickets", "warm", 7.4, (-.139, .14, -.037), (.028, .07, .005))
    p.dab("kick-scuff-1", "gate-pickets", "warm", 7.4, (.139, .11, -.037), (.03, .05, .005))
    p.dab("sticker", "post-3", "paper", 7.4, (.548, .6, -.046), (.03, .04, .004))
    s.glaze(E_, "sticker-glue", "post-3", ring(.552, .59, [.014, .018, .012, .016, .013]), "yellow-ochre-pale", .85, 7.5)
    pool(p, names | {"gate-rail-upper", "gate-rail-lower", "gate-brace", "hinge-upper", "hinge-lower", "rust-upper", "rust-lower", "latch-keeper", "rust-keeper", "kick-scuff-0", "kick-scuff-1", "sticker"})
    underlay(p, names)


def s100(p):
    s = p.s
    a = [(-3.0215, .139, 5, .04, 1.0, .05), (-2.325, .1385, 5, .041, .995, .055), (-1.493, .139, 4, .04, 1.0, .05), (-.936, .1385, 3, .04, .995, .05)]
    b = [(.6585, .139, 6, .04, 1.0, .05), (1.4925, .139, 1, .04, .945, .05), (1.6315, .1385, 5, .041, .995, .055), (2.3265, .139, 6, .04, 1.0, .05)]
    fresh = (-1.6315, .139, 1, .041, 1.0, .05)
    s.ground(E_, "ground", ROOT, [(-3.5, 0.0), (-2.0, .012), (-0.4, 0.0), (1.6, .014), (3.58, .004), (3.62, -.03), (1.2, -.05), (-1.0, -.04), (-3.47, -.05)])
    s.ground(F_, "ground", ROOT, [(-.42, 0.0), (0.0, .012), (.44, 0.0), (.48, -.03), (0.0, -.05), (-.4, -.04)])
    s.ground(P_, "ground", ROOT, [(-2.9, -.165), (0.0, -.175), (3.3, -.165), (3.42, 0.0), (3.5, -.17), (3.2, -.27), (0.5, -.25), (-2.7, -.24)])
    for n, x in enumerate(POSTS, 1):
        w = SWAY[n + 1]
        p.cloud(f"footing-{n}", f"footing-{n}", "stone", 1, (x + w, -.8, 0, .143, .144, 6), (x - w, -.55, .003, .151, .15, 6), (x + .003, -.25, 0, .148, .149, 6), (x, 0.0, 0, .146, .148, 6))
        p.cloud(f"footing-shade-{n}", f"footing-{n}", "stone2", 1.1, (x + .125, -.77, -.06, .006, .02), (x + .11, -.68, -.055, .04, .07), (x + .112 + w, -.45, -.05, .05, .09), (x + .115, -.25, -.055, .04, .07), (x + .125, -.16, -.06, .006, .02))
        strip(p, f"footing-shade-{n}", n, x, [(.095, -.72), (.14, -.77), (.146, -.5), (.142 + w, -.25), (.13, -.15), (.115, -.35), (.105 + w, -.55)], -.158, -.149)
        p.cloud(f"post-{n}", f"post-{n}", "grey", 3, (x, .05, 0, .045, .045, 6), (x + w, .4, 0, .046, .045, 6), (x - w, .8, 0, .044, .045, 6), (x, 1.024, 0, .045, .045, 6), (x, 1.05, 0, .006, .044, 6))
        p.cloud(f"post-warm-{n}", f"post-{n}", "warm", 3.1, (x + .037, .06, 0, .01, .026), (x + .035, .2, 0, .02, .038), (x + .037, .44, 0, .006, .02))
        p.cloud(f"anchor-{n}", f"footing-{n}", "zinc", 3.2, (x, -.02, 0, .033, .053, 6), (x + w * .4, .12, 0, .031, .052, 6), (x, .24, 0, .03, .052, 6))
    grain(p, "footing-")
    pool(p, {f"{part}-{n}" for part in ("footing-shade", "post-warm", "anchor") for n in range(1, 5)})
    once(p, "footing", "footing-shade", "post", "post-warm", "anchor")
    hide(p, F_, "footing-shade-1", "post-warm-1")
    s.glaze(F_, "footing-shade-1", "footing-1", [(.03, -.7), (.11, -.73), (.125, -.45), (.115, -.14), (.05, -.2), (.06, -.45)], "neutral-tint", .65, 1.1)
    s.glaze(F_, "post-warm-1", "post-1", [(.008, .07), (.04, .06), (.041, .42), (.02, .3)], "burnt-sienna-pale", .8, 3.1)
    s.glaze(E_, "footing-cool", "footing-4", [(3.0, -.78), (3.2, -.775), (3.26, -.7), (3.1, -.68)], "shadow-blue", .75, 1.2)
    for f, bone, groups, x0, x1 in (("a", "pickets-a", [*a, fresh], -3.09, -.59), ("b", "pickets-b", b, .59, 3.09)):
        pales = row(*groups)
        own = a if f == "a" else b
        for part, y in (("upper", .8), ("lower", .3)):
            strokes(s, E_, f"rail-{f}-{part}", f"field-{f}", gaps(pales, x0, x1, y, .035), "dark", 4)
            p.add(rail(p, f"rail-{f}-{part}", f"field-{f}", x0, x1, y, .035, .006, .021))
        strokes(s, P_, f"rail-{f}-upper", f"field-{f}", [[(x0, -.012, K), ((x0 + x1) / 2, -.016), (x1, -.012, K), (x1, .026, K), ((x0 + x1) / 2, .03), (x0, .027, K)]], "dark", 4)
        comb(s, f"pales-{f}", bone, row(*own), 3, 5)
        strokes(s, P_, f"pales-{f}", bone, dashes(pales, -.042, -.012), "grey", 5)
        for g, group in enumerate(own):
            p.add(boards(p, f"pales-{f}{g}", bone, "grey", group, g + 1, 3, -.04, -.012))
    s.wash(E_, "picket-fresh", "pickets-a", pale(-1.6315, .041, 1.0, .05, 4, 3), "yellow-ochre-pale", .9, 5.1)
    p.add(boards(p, "picket-fresh", "pickets-a", "fresh", fresh, 4, 3, -.042, -.012))
    strokes(s, E_, "algae-b", "pickets-b", [[(x, .05, K), (x + .08, .052, K), (x + .081, .05 + h), (x + .04, .04 + h), (x, .06 + h)] for x, h in ((2.5645, .08), (2.7035, .12), (2.8425, .15), (2.9815, .1))], "moss", 5.3)
    p.add(cut("algae-b", "pickets-b", PW, "sap-green", [(1.9745, .05), (2.0545, .05), (2.0545, .13), (1.9745, .15)], "xy", -.047, -.04, role="texture", tone=.5, repeat={"count": 4, "translation": [.139, 0, 0]}))
    s.pencil(E_, "chip", "pickets-b", [(1.452, .93), (1.485, .955), (1.5, .925), (1.533, .945)], 5.4)
    s.pencil(E_, "stroke-a", "pickets-a", [(-2.228, .2), (-2.226, .9), (-2.2, .985), (-2.16, .96)], 5.4)
    s.pencil(E_, "stroke-b", "pickets-b", [(2.565, .25), (2.566, .92), (2.6, .995), (2.64, .955)], 5.4)
    s.pencil(E_, "check-1", "post-1", [(-3.142, .3), (-3.136, .55), (-3.145, .85)], 3.4)
    s.pencil(E_, "check-3", "post-3", [(.552, .42), (.546, .7), (.554, .96)], 3.4)
    p.add(stroke("check-1", "post-1", PW, "graphite", p.local("post-1", (-3.142, .3, -.046)), p.local("post-1", (-3.145, .85, -.046)), .004, .004, role="detail", tone=.35),
          stroke("check-3", "post-3", PW, "graphite", p.local("post-3", (.552, .42, -.046)), p.local("post-3", (.554, .96, -.046)), .004, .004, role="detail", tone=.35))
    strokes(s, F_, "pales-a", "pickets-a", [[(-.042, .05, K), (-.044, .5), (-.041, .97), (-.027, 1.0), (-.013, .97), (-.011, .5), (-.012, .05, K)]], "grey", 5)
    for part, y in (("upper", .8), ("lower", .3)):
        strokes(s, F_, f"rail-a-{part}", "field-a", [[(-.012, y - .035, K), (-.012, y + .035, K), (.027, y + .037, K), (.027, y - .035, K)]], "dark", 4)
    names = set()
    for i, x in enumerate((-.417, -.278, -.139, 0.0, .139, .278, .417)):
        w = SWAY[(i + 5) % 10] * .6
        p.cloud(f"gate-picket-{i}", "gate-pickets", "grey", 7, (x, .05, -.026, .04, .014, 8), (x + w, .5, -.026, .041, .015, 8), (x, .955, -.026, .04, .014, 8), (x - w, .985, -.026, .027, .013, 6), (x, 1.0, -.026, .006, .006))
        names.add(f"gate-picket-{i}")
    for part, y in (("upper", .8), ("lower", .3)):
        p.cloud(f"gate-rail-{part}", "gate", "dark", 6, (0, y - .035, .006, .485, .02, 8), (.002, y, .007, .485, .021, 8), (0, y + .035, .006, .485, .02, 8))
        p.branch(f"strap-{part}", "gate", "zinc", 7.2, (-.49, y, -.046, .02), (-.36, y + .003, -.046, .02), (-.215, y, -.046, .017))
        p.dab(f"hinge-{part}", "post-2", "zinc2", 7.3, (-.503, y, -.058), (.02, .06, .014))
    p.branch("gate-brace", "gate", "dark", 6.1, (-.41, .345, .006, .028), (0.0, .552, .008, .03), (.41, .757, .006, .028))
    p.dab("latch", "gate", "zinc", 7.3, (.437, .79, -.046), (.05, .032, .012))
    p.dab("rust", "post-2", "rust", 7.4, (-.515, .67, -.047), (.022, .07, .006))
    p.dab("kick-scuff", "gate-pickets", "warm", 7.4, (.139, .13, -.041), (.03, .075, .006))
    pool(p, names | {"gate-rail-upper", "gate-rail-lower", "gate-brace", "strap-upper", "strap-lower", "hinge-upper", "hinge-lower", "latch", "rust", "kick-scuff"})
    underlay(p, names)


def s200(p):
    s = p.s
    a = [(-2.965, .25, 4, .06, 1.0, .05), (-1.962, .248, 2, .058, .99, .06), (-1.21, .25, 3, .06, 1.0, .05)]
    b = [(.715, .25, 3, .06, 1.0, .05), (1.465, .25, 1, .06, .92, .05), (1.716, .249, 3, .058, .99, .06), (2.465, .25, 3, .06, 1.0, .05)]
    fresh = (-1.465, .25, 1, .061, 1.0, .05)
    s.ground(E_, "ground", ROOT, [(-3.6, 0.0), (-1.5, .02), (0.5, 0.0), (3.7, .012), (3.76, -.06), (1.0, -.1), (-1.2, -.08), (-3.55, -.09)])
    s.ground(F_, "ground", ROOT, [(-.5, 0.0), (0.0, .02), (.5, 0.0), (.56, -.06), (0.0, -.1), (-.46, -.07)])
    s.ground(P_, "ground", ROOT, [(-2.9, -.17), (0.0, -.19), (3.3, -.17), (3.5, 0.0), (3.62, -.2), (3.2, -.36), (0.5, -.33), (-2.6, -.3)])
    for n, x in enumerate(POSTS, 1):
        w = SWAY[n]
        p.cloud(f"footing-{n}", f"footing-{n}", "stone", 1, (x + w, -.8, 0, .14, .14, 5), (x - w, -.5, .003, .152, .15, 5), (x + .003, -.2, 0, .148, .15, 5), (x, 0.0, 0, .145, .148, 5))
        p.cloud(f"footing-shade-{n}", f"footing-{n}", "stone2", 1.1, (x + .12, -.76, -.06, .008, .02), (x + .105, -.66, -.055, .05, .07), (x + .11 + w, -.42, -.05, .062, .092), (x + .115, -.2, -.055, .05, .075), (x + .125, -.1, -.06, .008, .02))
        strip(p, f"footing-shade-{n}", n, x, [(.085, -.7), (.138, -.76), (.146, -.45), (.14 + w, -.18), (.125, -.1), (.105, -.4)], -.164, -.149)
        p.cloud(f"shoe-{n}", f"footing-{n}", "zinc", 2, (x, 0.0, 0, .078, .076, 5), (x + w * .5, .12, 0, .074, .075, 5), (x, .24, 0, .07, .072, 5))
        p.cloud(f"post-{n}", f"post-{n}", "grey", 3, (x, .2, 0, .046, .046, 6), (x + w, .6, 0, .05, .047, 6), (x - w * .5, .98, 0, .046, .046, 6), (x, 1.05, 0, .028, .044, 6))
    pool(p, {f"footing-shade-{n}" for n in range(1, 5)} | {f"shoe-{n}" for n in range(1, 5)})
    hide(p, F_, *[f"{part}-{n}" for part in ("footing", "footing-shade", "shoe", "post") for n in (2, 3, 4)])
    for f, bone, groups, x0, x1 in (("a", "pickets-a", [*a, fresh], -3.09, -.59), ("b", "pickets-b", b, .59, 3.09)):
        pales = row(*groups)
        for part, y in (("upper", .8), ("lower", .3)):
            strokes(s, E_, f"rail-{f}-{part}", f"field-{f}", gaps(pales, x0, x1, y, .04), "dark", 4)
            p.add(rise(p, f"rail-{f}-{part}", f"field-{f}", "dark", [((x0 + x1) / 2, y - .04, .02, 1.25, .024, 8), ((x0 + x1) / 2, y, .021, 1.25, .026, 8), ((x0 + x1) / 2, y + .04, .02, 1.25, .024, 8)], role="texture", tone=.45))
        strokes(s, P_, f"rail-{f}-upper", f"field-{f}", [[(x0, -.004, K), ((x0 + x1) / 2, -.008), (x1, -.004, K), (x1, .046, K), ((x0 + x1) / 2, .05), (x0, .046, K)]], "dark", 4)
        comb(s, f"pales-{f}", bone, row(*(a if f == "a" else b)), 3, 5)
        strokes(s, P_, f"pales-{f}", bone, dashes(pales, -.05, .0), "grey", 5)
        for g, group in enumerate(a if f == "a" else b):
            p.add(boards(p, f"pales-{f}{g}", bone, "grey", group, g, 3, -.045, -.005))
    comb(s, "pale-fresh", "pickets-a", row(fresh), 3, 5.1, "fresh")
    p.add(boards(p, "pale-fresh", "pickets-a", "fresh", fresh, 2, 3, -.047, -.005))
    strokes(s, F_, "pales-a", "pickets-a", [[(-.045, .05, K), (-.047, .5), (-.044, .96), (-.025, 1.0), (-.006, .96), (-.004, .5), (-.005, .05, K)]], "grey", 5)
    for part, y in (("upper", .8), ("lower", .3)):
        strokes(s, F_, f"rail-a-{part}", "field-a", [[(-.004, y - .04, K), (-.004, y + .04, K), (.046, y + .042, K), (.046, y - .04, K)]], "dark", 4)
    strokes(s, E_, "algae", "pickets-b", [[(2.655, .05, K), (2.775, .052, K), (2.777, .2), (2.71, .17), (2.653, .21)], [(2.905, .05, K), (3.025, .051, K), (3.026, .16), (2.96, .19), (2.904, .15)]], "moss", 5.3)
    p.add(cut("algae", "pickets-b", PW, "sap-green", [(2.065, .05), (2.185, .05), (2.185, .2), (2.065, .21)], "xy", -.06, -.045, role="texture", tone=.5, repeat={"count": 2, "translation": [.25, 0, 0]}))
    for i, x in enumerate((-.364, -.121, .121, .364)):
        w = SWAY[i + 2]
        p.cloud(f"gate-pale-{i}", "gate-pickets", "grey", 7, (x, .05, -.025, .06, .02, 6), (x + w, .5, -.025, .061, .021, 6), (x, .94, -.025, .06, .02, 6), (x - w * .4, .985, -.025, .036, .018, 4), (x, 1.0, -.025, .008, .008))
    for part, y in (("upper", .8), ("lower", .3)):
        p.cloud(f"gate-rail-{part}", "gate", "dark", 6, (0, y - .04, .02, .485, .024, 8), (.002, y, .021, .485, .026, 8), (0, y + .04, .02, .485, .024, 8))
        p.branch(f"strap-{part}", "gate", "zinc", 7.2, (-.5, y, -.052, .03), (-.38, y + .004, -.052, .03), (-.27, y, -.052, .027))
    p.branch("gate-brace", "gate", "dark", 6.1, (-.4, .34, .02, .034), (0.0, .555, .02, .036), (.4, .76, .02, .034))
    pool(p, {f"gate-pale-{i}" for i in range(4)} | {"gate-rail-upper", "gate-rail-lower", "gate-brace", "strap-upper", "strap-lower"})
    underlay(p, {f"gate-pale-{i}" for i in range(4)})
    s.glaze(E_, "rust", "post-2", ring(-.52, .68, [.045, .04, .07, .05, .04, .06]), "burnt-sienna", .65, 7.4)
    p.add(blob("rust", "post-2", ZN, "burnt-sienna", p.local("post-2", (-.52, .68, -.045)), (.07, .04, .02), role="texture", tone=.5))


def s500(p):
    s = p.s
    a = [(-2.84, .5, 2, .1, 1.0, .05), (-1.34, .5, 2, .098, .99, .05)]
    b = [(.84, .5, 3, .1, 1.0, .05), (2.34, .5, 2, .098, .99, .05)]
    fresh = (-1.84, .5, 1, .1, 1.0, .05)
    s.ground(E_, "ground", ROOT, [(-3.8, 0.0), (0.0, .03), (3.9, 0.0), (3.96, -.14), (0.3, -.2), (-3.7, -.15)])
    s.ground(F_, "ground", ROOT, [(-.6, 0.0), (0.0, .03), (.6, 0.0), (.66, -.13), (0.0, -.2), (-.55, -.14)])
    s.ground(P_, "ground", ROOT, [(-2.6, -.2), (3.3, -.19), (3.55, .02), (3.75, -.25), (3.2, -.5), (-2.2, -.45)])
    for n, x in enumerate(POSTS, 1):
        w = SWAY[n + 3]
        p.cloud(f"footing-{n}", f"footing-{n}", "stone", 1, (x, -.8, 0, .142, .142, 5), (x + w, -.4, 0, .15, .15, 5), (x, 0.0, 0, .146, .148, 5))
        p.cloud(f"post-{n}", f"post-{n}", "grey", 3, (x, 0.0, 0, .07, .07, 6), (x + w, .5, 0, .074, .072, 6), (x, 1.05, 0, .066, .07, 6))
    p.cloud("drop", "footing-4", "stone2", 1.1, (3.26, -.74, -.06, .008, .02), (3.25, -.66, -.055, .05, .075), (3.245, -.45, -.05, .068, .1), (3.25, -.26, -.055, .05, .075), (3.26, -.17, -.06, .008, .02))
    strip(p, "drop", 4, 3.135, [(.07, -.68), (.136, -.75), (.146, -.45), (.138, -.16), (.11, -.3), (.085, -.5)], -.163, -.149)
    pool(p, {"footing-1", "footing-2", "footing-3", "footing-4", "drop"})
    once(p, "footing", "post")
    for f, bone, groups, x0, x1 in (("a", "pickets-a", [*a, fresh], -3.06, -.62), ("b", "pickets-b", b, .62, 3.06)):
        pales = row(*groups)
        strokes(s, E_, f"rails-{f}", f"field-{f}", gaps(pales, x0, x1, .8, .055) + gaps(pales, x0, x1, .3, .055), "dark", 4)
        for part, y in (("upper", .8), ("lower", .3)):
            p.add(rail(p, f"rail-{f}-{part}", f"field-{f}", x0, x1, y, .055, .03, .034, .004))
        strokes(s, P_, f"rails-{f}", f"field-{f}", [[(x0, .0, K), ((x0 + x1) / 2, -.006), (x1, .0, K), (x1, .07, K), ((x0 + x1) / 2, .076), (x0, .07, K)]], "dark", 4)
        comb(s, f"pales-{f}", bone, row(*(a if f == "a" else b)), 3, 5)
        strokes(s, P_, f"pales-{f}", bone, dashes(pales, -.075, .0), "grey", 5)
        for g, group in enumerate(a if f == "a" else b):
            p.add(boards(p, f"pales-{f}{g}", bone, "grey", group, g + 4, 3, -.07, -.004))
    comb(s, "pale-fresh", "pickets-a", row(fresh), 3, 5.1, "fresh")
    p.add(boards(p, "pale-fresh", "pickets-a", "fresh", fresh, 1, 3, -.074, -.004))
    strokes(s, F_, "pales-a", "pickets-a", [[(-.072, .05, K), (-.075, .5), (-.07, .93), (-.036, 1.0), (-.004, .93), (-.002, .5), (-.004, .05, K)]], "grey", 5)
    strokes(s, F_, "rails-a", "field-a", [[(.0, y - .055, K), (.0, y + .055, K), (.07, y + .057, K), (.07, y - .055, K)] for y in (.8, .3)], "dark", 4)
    for i, x in enumerate((-.33, .33)):
        w = SWAY[i + 6]
        p.cloud(f"gate-pale-{i}", "gate-pickets", "grey", 7, (x, .05, -.037, .1, .033, 6), (x + w, .5, -.037, .1, .034, 6), (x, .92, -.037, .095, .033, 6), (x, 1.0, -.037, .03, .02))
    for part, y in (("upper", .8), ("lower", .3)):
        p.cloud(f"gate-rail-{part}", "gate", "dark", 6, (0, y - .06, .03, .46, .033, 8), (.003, y, .032, .46, .035, 8), (0, y + .06, .03, .46, .033, 8))
    pool(p, {"gate-pale-0", "gate-pale-1", "gate-rail-upper", "gate-rail-lower"})
    underlay(p, {"gate-pale-0", "gate-pale-1"})


SHEETS = [
    (50, s50,
     [("The fence as it stands at the playground, painted wet: every picket is one pale neutral stroke of the flat brush with a round head and no pencil line, the rails are dark touches in the gaps behind them, the four posts stand in a swaying pencil contour with a warm sienna remnant low and a neutral shade high on the right; anchors, straps and latch are pale ultramarine with sienna rust runs, the footings granulated grey with a darker lens and a cool corner.", "Der Zaun, wie er am Spielplatz steht, nass gemalt: jede Latte ist ein heller neutraler Strich des Flachpinsels mit rundem Kopf und ohne Bleistiftlinie, die Riegel sind dunkle Tupfer in den Lücken dahinter, die vier Pfosten stehen in einer schwankenden Bleistiftkontur mit einem warmen Siena-Rest unten und einem neutralen Schatten oben rechts; Anker, Bänder und Falle sind helles Ultramarin mit Rostläufen in Siena, die Fundamente granuliertes Grau mit einer dunkleren Linse und einer kühlen Ecke."),
      ("Envelope 6.57 x 0.30 x 1.85 m. 18 pickets of 80 mm at 139 mm pitch per field and 7 on the gate, heads at 1.00 m, posts 90 mm to 1.05 m, rails 70 mm at 0.30 and 0.80 m. The hinge barrels are painted 26 mm thick instead of 24 mm, the straps 40 mm, the brace as a round stroke of 54 mm.", "Hülle 6,57 x 0,30 x 1,85 m. 18 Latten von 80 mm im Raster 139 mm je Feld und 7 am Tor, Köpfe auf 1,00 m, Pfosten 90 mm bis 1,05 m, Riegel 70 mm auf 0,30 und 0,80 m. Die Bandrollen sind 26 mm dick gemalt statt 24 mm, die Bänder 40 mm, die Strebe als runder Strich von 54 mm."),
      ("Each picket row is one brush load set down picket by picket; five open pencil strokes along a side and a head suggest the repeat. Pintle plate and barrel are one dark touch, the anchor is one blue strip round the post foot.", "Jede Lattenreihe ist eine Pinselfüllung, Latte für Latte abgesetzt; fünf offene Bleistiftstriche an einer Flanke und einem Kopf deuten die Wiederholung an. Klobenplatte und Bandrolle sind ein dunkler Tupfer, der Anker ist ein blauer Streifen um den Pfostenfuss."),
      ("Screws, anchor bolts, field connectors, the latch lever and the ridge line of the post heads.", "Schrauben, Ankerbolzen, Feldverbinder, der Fallenhebel und die Firstlinie der Pfostenköpfe.")],
     [("Seventy-two bodies: every picket a thin board with a round head in groups of three or four, the fresh one ochre, the chipped and the leaning one cut by hand; soft posts with a gabled head, dark rails behind the pickets, the gate of seven soft pickets on two rails and a brace; second touches are bodies of their own in sienna, neutral tint, sap green and ochre.", "Zweiundsiebzig Körper: jede Latte ein dünnes Brett mit rundem Kopf in Gruppen zu drei oder vier, die frische in Ocker, die abgesplitterte und die schiefe von Hand geschnitten; weiche Pfosten mit Giebelkopf, dunkle Riegel hinter den Latten, das Tor aus sieben weichen Latten auf zwei Riegeln und einer Strebe; die zweiten Lavierungen sind eigene Körper in Siena, Neutraltinte, Saftgrün und Ocker."),
      ("As the 1:50 drawing; second-touch bodies stand 4 to 13 mm proud, the post checks are graphite strokes of 6 mm.", "Wie die Zeichnung 1:50; die Körper der zweiten Lavierung stehen 4 bis 13 mm vor, die Trockenrisse der Pfosten sind Graphitstriche von 6 mm."),
      ("The pickets of a group are one hand-drawn board repeated along the rail; the brace is a round stroke; the anchor is one sleeve.", "Die Latten einer Gruppe sind ein von Hand gezeichnetes Brett, entlang des Riegels wiederholt; die Strebe ist ein runder Strich; der Anker ist eine Hülse."),
      ("Open pencil strokes, the cool corner of the footings, the glue of the sticker and the ground wash (paint on the paper).", "Offene Bleistiftstriche, die kühle Ecke der Fundamente, der Kleber des Aufklebers und die Bodenlavierung (Farbe auf dem Papier).")]),
    (100, s100,
     [("Half the size, a bigger brush: the pickets are still single pale strokes, now with a pointed dab for the head, the rails dark touches between them; each post keeps only its warm sienna remnant, each footing one darker lens; hinges are a dark dot with a blue strap, one rust run and one kick scuff remain.", "Halbe Grösse, grösserer Pinsel: die Latten sind noch einzelne helle Striche, jetzt mit einem spitzen Tupfer als Kopf, die Riegel dunkle Tupfer dazwischen; jeder Pfosten behält nur seinen warmen Siena-Rest, jedes Fundament eine dunklere Linse; die Bänder sind ein dunkler Punkt mit blauem Band, ein Rostlauf und eine Trittspur bleiben."),
      ("Envelope 6.57 x 0.30 x 1.85 m. Pickets 80 mm at 139 mm pitch, painted 30 mm thick in plan and end view instead of 20 mm; straps 40 mm, hinge dots 40 mm, brace 58 mm.", "Hülle 6,57 x 0,30 x 1,85 m. Latten 80 mm im Raster 139 mm, im Grundriss und in der Stirnansicht 30 mm dick gemalt statt 20 mm; Bänder 40 mm, Bandpunkte 40 mm, Strebe 58 mm."),
      ("Two open pencil strokes stand for all picket edges, two for the drying checks; anchor plates are one blue sleeve; the algae sit on four picket feet of field B only.", "Zwei offene Bleistiftstriche stehen für alle Lattenkanten, zwei für die Trockenrisse; die Ankerplatten sind eine blaue Hülse; die Algen sitzen nur an vier Lattenfüssen von Feld B."),
      ("The leaning picket (straight here, as in the realistic drawing), latch keeper, sticker residue, shade of the posts, algae of field A, second scuff, lower rust run.", "Die schiefe Latte (hier gerade, wie in der realistischen Zeichnung), Fallenkloben, Aufkleberrest, Schatten der Pfosten, Algen von Feld A, zweite Trittspur, unterer Rostlauf.")],
     [("Fifty-three bodies: picket boards in four groups per field with a pointed head, the chipped one shorter, soft gabled posts with a sienna lens, dark rails, a gate of seven soft pickets; footings with a darker lens on the shadow side.", "Dreiundfünfzig Körper: Lattenbretter in vier Gruppen je Feld mit spitzem Kopf, die abgesplitterte kürzer, weiche Giebelpfosten mit einer Siena-Linse, dunkle Riegel, ein Tor aus sieben weichen Latten; Fundamente mit einer dunkleren Linse auf der Schattenseite."),
      ("As the 1:100 drawing; second-touch bodies stand 8 to 15 mm proud, the two checks are graphite strokes of 8 mm.", "Wie die Zeichnung 1:100; die Körper der zweiten Lavierung stehen 8 bis 15 mm vor, die zwei Trockenrisse sind Graphitstriche von 8 mm."),
      ("The chipped head is a shorter board without the notch; algae are four thin green boards on the picket feet.", "Der abgesplitterte Kopf ist ein kürzeres Brett ohne Kerbe; die Algen sind vier dünne grüne Brettchen an den Lattenfüssen."),
      ("Open pencil strokes, the cool corner of footing 4 and the ground wash (paint on the paper).", "Offene Bleistiftstriche, die kühle Ecke von Fundament 4 und die Bodenlavierung (Farbe auf dem Papier).")]),
    (200, s200,
     [("One touch per pale: ten broad pale strokes per field and four on the gate before two dark rail lines, posts as thin pencilled stakes on blue shoes, footings as grey blocks with one darker lens; the fresh pale in ochre, one rust bloom at the upper hinge and green on two feet are the only traces.", "Ein Tupfer je Latte: zehn breite helle Striche je Feld und vier am Tor vor zwei dunklen Riegellinien, die Pfosten als dünne Pfähle in Bleistift auf blauen Schuhen, die Fundamente als graue Blöcke mit einer dunkleren Linse; die frische Latte in Ocker, eine Rostblüte am oberen Band und Grün an zwei Füssen sind die einzigen Spuren."),
      ("Envelope 6.57 x 0.30 x 1.85 m. Pales are painted 120 mm wide at 250 mm pitch (0.6 mm on paper, gaps 0.65 mm), rails 80 mm, straps 60 mm, shoes 150 mm, the brace 70 mm.", "Hülle 6,57 x 0,30 x 1,85 m. Die Latten sind 120 mm breit im Raster 250 mm gemalt (0,6 mm auf dem Papier, Lücken 0,65 mm), Riegel 80 mm, Bänder 60 mm, Schuhe 150 mm, die Strebe 70 mm."),
      ("Eighteen pickets become ten pales, seven on the gate four; hinge and strap are one blue stroke; the chipped pale is only shorter.", "Aus achtzehn Latten werden zehn, am Tor aus sieben vier; Band und Rolle sind ein blauer Strich; die abgesplitterte Latte ist nur kürzer."),
      ("Latch, keeper, post gables, checks, kick scuffs, every pencil detail.", "Falle, Kloben, Pfostengiebel, Trockenrisse, Trittspuren, jedes Bleistiftdetail.")],
     [("Thirty-nine bodies: pale boards in three or four groups per field, dark rails behind them, soft stakes on blue shoes, footings with a darker lens, a gate of four soft pales on two rails with a brace.", "Neununddreissig Körper: helle Bretter in drei oder vier Gruppen je Feld, dunkle Riegel dahinter, weiche Pfähle auf blauen Schuhen, Fundamente mit einer dunkleren Linse, ein Tor aus vier weichen Latten auf zwei Riegeln mit Strebe."),
      ("As the 1:200 drawing; pales 40 mm thick, second-touch bodies stand 15 to 25 mm proud.", "Wie die Zeichnung 1:200; Latten 40 mm dick, die Körper der zweiten Lavierung stehen 15 bis 25 mm vor."),
      ("The algae are two thin green boards; the rust bloom is one flat ellipsoid on the hinge post.", "Die Algen sind zwei dünne grüne Brettchen; die Rostblüte ist ein flaches Ellipsoid am Bandpfosten."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (500, s500,
     [("The sign of the fence, thirteen millimetres long on the paper: five pale dabs per field with two dark rail touches between them, four pencilled posts, the fresh pale as one ochre dab, grey footings without a line and one dark drop on the last of them, on a blue dash.", "Das Zeichen des Zauns, dreizehn Millimeter lang auf dem Papier: fünf helle Tupfer je Feld mit zwei dunklen Riegeltupfern dazwischen, vier Pfosten in Bleistift, die frische Latte als ein Ockertupfer, graue Fundamente ohne Linie und ein dunkler Tropfen auf dem letzten, auf einem blauen Strich."),
      ("Envelope 6.57 x 0.30 x 1.85 m. Pales are painted 200 mm wide at 500 mm pitch, posts 145 mm instead of 90 mm, rails 110 mm instead of 70 mm.", "Hülle 6,57 x 0,30 x 1,85 m. Die Latten sind 200 mm breit im Raster 500 mm gemalt, die Pfosten 145 mm statt 90 mm, die Riegel 110 mm statt 70 mm."),
      ("Only the posts carry the pencil; both rails of a field are one brush load; the gate is two pale stiles on two dark rails; the post shoes are part of the posts.", "Nur die Pfosten tragen den Bleistift; beide Riegel eines Feldes sind eine Pinselfüllung; das Tor sind zwei helle Holme auf zwei dunklen Riegeln; die Pfostenschuhe gehen in den Pfosten auf."),
      ("Brace, hinges, latch, shoes, algae, rust, the chipped head.", "Strebe, Bänder, Falle, Schuhe, Algen, Rost, der abgesplitterte Kopf.")],
     [("Twenty-two bodies: five pale boards per field, the dark rails behind them as the second touch, four soft posts on four footings, one dark lens on the last footing, a gate of two stiles and two rails.", "Zweiundzwanzig Körper: fünf helle Bretter je Feld, die dunklen Riegel dahinter als zweite Lavierung, vier weiche Pfosten auf vier Fundamenten, eine dunkle Linse am letzten Fundament, ein Tor aus zwei Holmen und zwei Riegeln."),
      ("As the 1:500 drawing; pales 66 mm thick, the rails stand 35 mm proud behind them.", "Wie die Zeichnung 1:500; Latten 66 mm dick, die Riegel stehen dahinter 35 mm vor."),
      ("Posts are three sections without a gable; footings three sections.", "Die Pfosten sind drei Schnitte ohne Giebel; die Fundamente drei Schnitte."),
      ("The ground dash (paint on the paper).", "Der Bodenstrich (Farbe auf dem Papier).")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
