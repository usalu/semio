"""🚰 Used motorised valves in a slatted crate on a pallet in aquarell at 1:50, 1:100, 1:200 and 1:500: warm larch slats over a greyed pallet, a crowd of paper-white actuator boxes with a cool corner and a dark lever each, the dark cast-iron and ochre bronze bodies showing through the gaps, three foil shells on a pale wood-wool bed. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, FLAT, LIMB, text, ring, blob, stroke, slab, soft, cut
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/used-motorised-valve-crate", "yard"
PT, CT, WW, VB, CI, ST, AB, PV, PI, MW = "pallet-timber", "crate-timber", "wood-wool", "valve-bronze", "grey-cast-iron", "plated-steel", "actuator-abs", "pvc-cable", "pipe-steel", "mineral-wool-shell"
UPRIGHT = [0, 0, 0, 1]
VT, VF = "valves-threaded", "valves-flanged"
INK = {"grey": (PT, "neutral-tint-pale", .85), "grey2": (PT, "neutral-tint", .65), "warm": (PT, "burnt-sienna-pale", .8),
       "larch": (CT, "burnt-sienna-pale", .88), "larch2": (CT, "burnt-sienna", .68), "chalk": (CT, "paper", .95), "nail": (CT, "sepia", .5),
       "wool": (WW, "yellow-ochre-pale", .9), "wool2": (WW, "yellow-ochre", .7),
       "bronze": (VB, "yellow-ochre", .75), "bronze2": (VB, "burnt-sienna", .65), "bore": (VB, "sepia", .5), "hemp": (VB, "yellow-ochre-pale", .9),
       "iron": (CI, "neutral-tint-pale", .82), "iron2": (CI, "neutral-tint", .6), "pit": (CI, "sepia", .5), "rust": (CI, "burnt-sienna", .65), "tow": (CI, "yellow-ochre-pale", .9),
       "abs": (AB, "paper", .95), "abs2": (AB, "shadow-blue", .72), "yellowed": (AB, "yellow-ochre-pale", .85),
       "plate": (ST, "neutral-tint-pale", .78), "lever": (ST, "neutral-tint", .5), "cable": (PV, "sepia", .5),
       "pipe": (PI, "burnt-sienna", .65), "foil": (MW, "neutral-tint-pale", .86), "foil2": (MW, "shadow-blue", .72)}
NOTES = text("Ten used motorised valves bedded in a slatted crate on a pallet, painted wet: the larch slats are pale sienna washes inside a swaying pencil line with the full pigment pooling low on the right, the pallet is a greyed neutral wash, the actuator housings are bare paper with a shadow-blue corner, a yellowed top and one dark lever stroke each, the cast-iron bodies are neutral-tint drops and the bronze ones ochre drops behind the slat gaps, the pipe offcuts are foil-grey brush strokes with sienna ends. The chalk lot number, the split slat end, the cut cables, the hemp on the threads and the rust on the flange faces stay as touches of the brush.", "Zehn gebrauchte Motorregelventile, in einer Lattenkiste auf einer Palette gebettet, nass gemalt: die Lärchenlatten sind helle Siena-Lavierungen in einer schwankenden Bleistiftlinie, das volle Pigment sammelt sich unten rechts, die Palette ist eine vergraute neutrale Lavierung, die Antriebsgehäuse sind blankes Papier mit einer schattenblauen Ecke, einem vergilbten Deckel und je einem dunklen Hebelstrich, die Graugusskörper sind Tropfen in Neutraltinte und die Rotgusskörper Ockertropfen hinter den Lattenfugen, die Rohrstücke sind foliengraue Pinselstriche mit Siena-Enden. Die Kreide-Losnummer, das gespaltene Lattenende, die gekappten Kabel, der Hanf auf den Gewinden und der Rost auf den Flanschflächen bleiben als Pinseltupfer.")
VALVES = (("a1", VT, "bronze", .14, .24, .184, .2365, .0525, .027, .3565, .05, .04, .4515), ("a2", VT, "bronze", .34, .24, .184, .2365, .0525, .027, .3565, .05, .04, .4515), ("a3", VT, "bronze", .54, .24, .184, .244, .06, .033, .372, .05, .04, .467),
          ("hero", "hero", "bronze", .74, .24, .184, .244, .06, .033, .372, .05, .04, .467),
          ("c1", VT, "iron2", .15, -.24, .184, .249, .065, .036, .383, .062, .05, .503), ("c2", VT, "iron2", .38, -.24, .184, .249, .065, .036, .383, .062, .05, .503), ("c3", VT, "iron2", .62, -.24, .184, .259, .075, .044, .405, .062, .05, .525), ("c4", VT, "iron2", .87, -.24, .184, .259, .075, .044, .405, .062, .05, .525),
          ("f1", VF, "iron2", .16, 0.0, .2165, .2865, .096, .038, .4465, .062, .05, .5665), ("f2", VF, "iron2", .46, 0.0, .2165, .2865, .096, .038, .4465, .062, .05, .5665))
ROW = {.24: 2, 0.0: 3, -.24: 4}
COVERED = ("a1", "a2", "c1", "c2", "c3", "f1")


def hide(p, view, *ids):
    """🙈 Takes bodies out of the one view in which another part covers them completely in every pose."""
    p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] not in ids]


def veil(p, view, *heads):
    """🌫️ Takes every body of the named valves out of a view in which the valve in front of them never moves away."""
    p.s.views[view] = [shape for shape in p.s.views[view] if not shape["id"].startswith(tuple(f"{h}-" for h in heads))]


def isles(s, view, id, bone, rings, ink, z, role="texture"):
    """💧 Several separate touches of one brush load as one wash."""
    s.wash(view, id, bone, rings[0], INK[ink][1], INK[ink][2], z, role=role, holes=rings[1:])


def rise(p, id, bone, ink, rings, role="body"):
    """🏺 A soft body of the model rising through hand-placed world rings (x, y, z, half x, half z[, exponent])."""
    p.add(soft(id, bone, INK[ink][0], INK[ink][1], [(*p.local(bone, q[:3]), *q[3:]) for q in rings], rot=FLAT, role=role, tone=INK[ink][2]))


def roll(p, id, bone, ink, z, *points, across=LIMB):
    """🧻 A round length through world points (x, y, z, radius) whose sections all stand the same way (`LIMB` across x, `UPRIGHT` across z), so that a swaying shell or cable keeps its girth instead of twisting."""
    mat, swatch, tone = INK[ink]
    sections = [(*p.local(bone, q[:3]), q[3], q[3]) for q in points]
    p._loft(id, bone, sections, across, swatch, tone, z, "body", ALL)
    p.add(soft(id, bone, mat, swatch, sections, rot=across, tone=tone))


def press(p, id, bone, ink, plane, outline, lo, hi, role="texture"):
    """🌘 A thin body of the model cut from a hand-drawn world outline (xy: x, y through z; zx: z, x through y; yz: y, z through x) between two world depths: the second touch on a flat face."""
    o = p.s.bones[bone]["frame"]["o"]
    a, b, c = {"xy": (0, 1, 2), "zx": (2, 0, 1), "yz": (1, 2, 0)}[plane]
    p.add(cut(id, bone, INK[ink][0], INK[ink][1], [(q[0] - o[a], q[1] - o[b]) for q in outline], plane, lo - o[c], hi - o[c], role=role, tone=INK[ink][2]))


def box(p, id, bone, ink, size, at, role="body", round=.004):
    """🧱 A softened box of the model at a world point."""
    p.add(slab(id, bone, INK[ink][0], INK[ink][1], size, p.local(bone, at), role=role, tone=INK[ink][2], round=round))


def swap(points):
    """🔁 A drawn outline with its two axes exchanged (plan x, z to z, x; front z, y to y, z)."""
    return [(q[1], q[0]) for q in points]


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.08, 0.0), (.3, .008), (.9, 0.0), (1.26, .006), (1.3, -.02), (.6, -.03), (-.06, -.025)])
    s.ground(F_, "ground", ROOT, [(-.46, 0.0), (0.0, .008), (.46, 0.0), (.48, -.02), (0.0, -.03), (-.45, -.025)])
    s.ground(P_, "ground", ROOT, [(.2, -.41), (.7, -.42), (1.21, -.41), (1.215, .1), (1.27, -.1), (1.29, -.44), (1.1, -.5), (.4, -.48)])
    s.wash(E_, "pallet", "pallet", [(0.0, 0.0, K), (.6, .003), (1.2, 0.0, K), (1.203, .07), (1.2, .144, K), (.6, .141), (0.0, .144, K), (-.002, .07)], "neutral-tint-pale", .85, 1,
           holes=[[(.147, .024, K), (.527, .022, K), (.526, .1, K), (.146, .099, K)], [(.674, .023, K), (1.054, .024, K), (1.055, .1, K), (.673, .098, K)]])
    s.glaze(E_, "pallet-warm", "pallet", [(.015, .03), (.13, .028), (.132, .09), (.07, .094), (.012, .088)], "burnt-sienna-pale", .8, 1.1)
    s.glaze(E_, "pallet-shade", "pallet", [(.7, .104), (1.0, .108), (1.19, .106, K), (1.192, .028, K), (1.07, .03, K), (1.066, .09), (.9, .118), (.72, .114)], "neutral-tint", .65, 1.2)
    s.pencil(E_, "deck-line", "pallet", [(.02, .122), (.5, .125), (1.0, .121), (1.18, .123)], 1.3)
    s.pencil(E_, "skid-line", "pallet", [(.16, .022), (.34, .024), (.52, .021)], 1.3)
    s.wash(F_, "pallet", "pallet", [(-.4, .144, K), (0.0, .141), (.4, .144, K), (.402, .07), (.4, 0.0, K), (.3, .002, K), (.298, .1, K), (.0735, .098, K), (.0725, 0.0, K), (-.0725, .002, K), (-.074, .1, K), (-.299, .099, K), (-.3, 0.0, K), (-.401, .002, K), (-.402, .07)], "neutral-tint-pale", .85, .5)
    s.glaze(F_, "pallet-warm", "pallet", [(-.06, .012), (.06, .01), (.062, .088), (0.0, .092), (-.062, .086)], "burnt-sienna-pale", .8, .6)
    s.glaze(F_, "pallet-shade", "pallet", [(.1, .108), (.3, .112), (.392, .108, K), (.393, .012, K), (.31, .014, K), (.306, .09), (.2, .12)], "neutral-tint", .65, .7)
    s.pencil(F_, "deck-line", "pallet", [(-.38, .122), (0.0, .125), (.38, .121)], .8)
    for k, (z, w) in enumerate(((-.35, .1), (0.0, .145), (.35, .1))):
        box(p, f"skid-{k}", "pallet", "grey", (1.2, .022, w), (.6, .011, z))
        for j, x in enumerate((.0725, .6, 1.1275)):
            box(p, f"block-{j}{k}", "pallet", "grey2" if j == 2 else "warm", (.145, .078, w), (x, .061, z), role="texture", round=.006)
    box(p, "deck", "pallet", "grey", (1.2, .044, .8), (.6, .122, 0.0))

    tiers = ((.144, .214), (.259, .329), (.374, .444))
    long = [[(0.0, .144, K), (.4, .146), (.8, .143), (1.2, .144, K), (1.202, .214, K), (.78, .216), (.35, .212), (-.001, .214, K)],
            [(.001, .259, K), (.5, .261), (1.199, .258, K), (1.2, .329, K), (.7, .331), (.3, .327), (0.0, .33, K)],
            [(0.0, .374, K), (.45, .376), (.9, .373), (1.2, .375, K), (1.201, .404, K), (1.12, .408, K), (1.2, .413, K), (1.2, .444, K), (.6, .446), (-.001, .444, K)]]
    long2 = [[(.62, .156), (.9, .152), (1.19, .154, K), (1.19, .2), (1.0, .176), (.8, .17)], [(.85, .268), (1.19, .266, K), (1.191, .318), (1.05, .29)], [(.5, .384), (.8, .381), (1.1, .383), (1.0, .4), (.7, .396)]]
    chalk = [(.38, .275), (.395, .315), (.41, .282), (.43, .314), (.45, .276), (.44, .276), (.43, .3), (.41, .268), (.395, .3), (.388, .275)]
    isles(s, E_, "posts", "crate", [[(x - .022, a + .003, K), (x + .023, a + .002, K), (x + .022, b - .002, K), (x - .023, b - .003, K)] for x in (.0425, 1.1575) for a, b in ((.214, .259), (.329, .374))], "larch2", 5)
    isles(s, E_, "slats-paper", "crate", long, "chalk", 5.9)
    isles(s, E_, "slats", "crate", long, "larch", 6, role="body")
    isles(s, E_, "slats-shade", "crate", long2, "larch2", 6.1)
    s.glaze(E_, "chalk-number", "crate", chalk, "paper", .95, 6.2)
    isles(s, E_, "nails", "crate", [ring(x, y, [.008, .007, .009, .008, .007]) for x in (.043, 1.156) for y in (.181, .292, .41)], "nail", 6.3)
    s.pencil(E_, "grain-low", "crate", [(.1, .18), (.3, .186), (.52, .178)], 6.4)
    s.pencil(E_, "grain-top", "crate", [(.25, .41), (.5, .415), (.72, .407)], 6.4)
    s.pencil(E_, "split", "crate", [(1.05, .411), (1.12, .407), (1.19, .409)], 6.4)
    end = [[(-.4, .144, K), (0.0, .146), (.4, .144, K), (.401, .214, K), (.05, .212), (-.4, .215, K)], [(-.399, .259, K), (-.05, .261), (.4, .258, K), (.4, .329, K), (0.0, .331), (-.401, .328, K)], [(-.4, .374, K), (.1, .376), (.4, .374, K), (.401, .444, K), (0.0, .446), (-.4, .443, K)]]
    end2 = [[(.05, .154), (.25, .151), (.39, .153, K), (.391, .2), (.3, .176), (.15, .166)], [(.2, .268), (.39, .266, K), (.39, .31), (.3, .288)], [(.1, .383), (.3, .381), (.39, .384, K), (.391, .425), (.33, .4), (.2, .394)]]
    isles(s, F_, "posts", "crate", [[(z - .022, a + .003, K), (z + .023, a + .002, K), (z + .022, b - .002, K), (z - .023, b - .003, K)] for z in (-.3575, .3575) for a, b in ((.214, .259), (.329, .374))], "larch2", 8)
    isles(s, F_, "slats-paper", "crate", end, "chalk", 8.9)
    isles(s, F_, "slats", "crate", end, "larch", 9, role="body")
    isles(s, F_, "slats-shade", "crate", end2, "larch2", 9.1)
    isles(s, F_, "nails", "crate", [ring(z, y, [.008, .007, .009, .008, .007]) for z in (-.357, .358) for y in (.18, .293, .409)], "nail", 9.3)
    s.pencil(F_, "grain-low", "crate", [(-.3, .182), (-.1, .176), (.12, .184)], 9.4)
    s.pencil(F_, "grain-top", "crate", [(-.15, .412), (.05, .406), (.25, .413)], 9.4)
    s.wash(P_, "wood-wool", "crate", [(.02, -.38, K), (.6, -.382), (1.18, -.38, K), (1.182, 0.0), (1.18, .38, K), (.6, .382), (.02, .38, K), (.018, 0.0)], "yellow-ochre-pale", .9, 1, role="texture")
    tufts = [[(.7, -.2), (.95, -.17), (1.14, -.12), (1.15, -.02), (1.0, -.1), (.8, -.14)], [(.05, .08), (.2, .1), (.3, .16), (.16, .15)], [(.95, .2), (1.1, .22), (1.15, .3), (1.0, .27)]]
    isles(s, P_, "wool-touch", "crate", tufts, "wool2", 1.1)
    for k, wisp in enumerate(([(1.0, .3), (1.04, .33), (1.09, .31), (1.13, .34)], [(.98, -.33), (1.03, -.3), (1.08, -.33), (1.12, -.3)], [(.62, .14), (.66, .16), (.7, .135), (.75, .15)])):
        s.pencil(P_, f"wool-wisp-{k}", "crate", wisp, 1.2)
    s.wash(P_, "slats", "crate", [(0.0, -.4, K), (.6, -.402), (1.2, -.4, K), (1.202, 0.0), (1.2, .4, K), (.6, .402), (0.0, .4, K), (-.002, 0.0)], "burnt-sienna-pale", .88, 2, holes=[[(.02, -.38, K), (.02, .38, K), (1.18, .38, K), (1.18, -.38, K)]])
    s.glaze(P_, "slats-shade", "crate", [(.05, -.398, K), (1.198, -.398, K), (1.198, .2, K), (1.182, .2, K), (1.182, -.382, K), (.05, -.382, K)], "burnt-sienna", .68, 2.1, curve=False)
    isles(s, P_, "posts", "crate", [[(x - .022, z - .022, K), (x + .023, z - .022, K), (x + .022, z + .023, K), (x - .022, z + .022, K)] for x in (.0425, 1.1575) for z in (-.3575, .3575)], "larch2", 2.2)
    ring_out = [(-.4, 0.0), (-.402, .6), (-.4, 1.2), (0.0, 1.202), (.4, 1.2), (.402, .6), (.4, 0.0), (0.0, -.002)]
    for k, (a, b) in enumerate(tiers):
        p.add(cut(f"slats-{k}", "crate", CT, "burnt-sienna-pale", ring_out, "zx", a - .144, b - .144, tone=.88, holes=[[(-.38, .02), (-.38, 1.18), (.38, 1.18), (.38, .02)]]))
        press(p, f"slats-shade-{k}", "crate", "larch2", "xy", long2[k], -.404, -.398)
        press(p, f"slats-side-{k}", "crate", "larch2", "yz", swap(end2[k]), 1.198, 1.204)
    for k, (x, z) in enumerate(((.0425, -.3575), (.0425, .3575), (1.1575, -.3575), (1.1575, .3575))):
        box(p, f"post-{k}", "crate", "larch2", (.045, .28, .045), (x, .304, z), role="texture", round=.005)
    box(p, "crate-floor", "crate", "larch2", (1.16, .02, .76), (.6, .154, 0.0), role="texture", round=.003)
    rise(p, "wood-wool", "crate", "wool", [(.6, .164, 0.0, .578, .378, 8), (.601, .2, .001, .58, .38, 8), (.6, .214, 0.0, .572, .372, 8)])
    for k, tuft in enumerate(tufts):
        press(p, f"wool-touch-{k}", "crate", "wool2", "zx", swap(tuft), .21, .219)
    press(p, "chalk-number", "crate", "chalk", "xy", chalk, -.402, -.399)
    p.add(stroke("grain-low", "crate", CT, "graphite", p.local("crate", (.1, .18, -.401)), p.local("crate", (.52, .18, -.401)), .003, .003, role="detail", tone=.35),
          stroke("grain-top", "crate", CT, "graphite", p.local("crate", (.25, .411, -.401)), p.local("crate", (.72, .409, -.401)), .003, .003, role="detail", tone=.35))

    wet = set()
    sway = {"a1": (.001, -.001), "a2": (-.001, .001), "a3": (.002, 0.0), "hero": (0.0, .001), "c1": (-.001, 0.0), "c2": (.001, .001), "c3": (0.0, -.001), "c4": (-.002, .001), "f1": (.001, 0.0), "f2": (-.001, -.001)}
    for n, bone, metal, x, z, yb, yr, hl, rr, ct, hx, hz, top in VALVES:
        dx, dz = sway[n]
        e, f = ROW[z], 1 + 5 * x
        cr = .046 if bone == VF else .029
        side = -1 if z < 0 else 1
        p.cloud(f"{n}-body", bone, metal, (e, f, 3), (x, yb + .002, z, cr - .004, cr - .004), (x + dx, yr - rr - .006, z, cr, cr), (x, yr - rr, z, hl, max(cr, .7 * rr)), (x + dx, yr, z + dz, hl + .002, max(cr + .001, rr)),
                (x, yr + rr, z, hl, max(cr, .7 * rr)), (x - dx, yr + rr + .006, z, cr + .002, cr + .002), (x, ct - .062, z, cr + .004, cr + .004), (x, ct - .05, z, .02, .02))
        p.cloud(f"{n}-yoke", bone, "plate", (e + .01, f + .01, 3.1), (x, ct - .05, z, .037, .009, 4), (x + dx, ct - .025, z, .038, .009, 4), (x, ct, z, .037, .009, 4))
        p.cloud(f"{n}-housing", bone, "abs", (e + .02, f + .02, 4 + top), (x + dx, ct, z, hx - .003, hz - .003, 5), (x - dx, ct + .012, z + dz, hx, hz, 5), (x + dx, top - .014, z, hx + .001, hz, 5), (x, top, z - dz, hx - .004, hz - .004, 5))
        p.dab(f"{n}-lever", bone, "lever", (e + .05, f + .05, 6 + top), (x + .023 + dx, top + .005, z + .02), (.036, .007, .009))
        if bone == VF:
            roll(p, f"{n}-cable", bone, "cable", (e + .06, f + .06, 3.9), (x + .058, top - .08, -.02, .0075), (x + .11, top - .09 + dz, -.025, .0075), (x + .147, top - .122, -.03, .0075))
            for part, at in (("rear", x - .105), ("front", x + .105)):
                p.dab(f"{n}-flange-{part}", bone, "iron2", (e + .005, f + .005, 3.2), (at, yr, z), (.012, .083, .083))
            p.dab(f"{n}-flange-rust", bone, "rust", (e + .007, f + .007, 3.3), (x + .118, yr - .008, z - .015), (.004, .052, .055))
            wet |= {f"{n}-flange-rear", f"{n}-flange-front", f"{n}-flange-rust"}
        else:
            roll(p, f"{n}-cable", bone, "cable", (e + .06, f + .06, 3.9), (x + .02, top - .067, z + side * (hz - .004), .0075), (x + .024 + dx, top - .075, z + side * .09, .0075), (x + .03, top - .109, z + side * .125, .0075), across=UPRIGHT)
        wet |= {f"{n}-body", f"{n}-yoke", f"{n}-lever", f"{n}-cable"}
    for n, x, z, top, hx, hz in (("c1", .15, -.24, .503, .062, .05), ("c3", .62, -.24, .525, .062, .05), ("f1", .16, 0.0, .5665, .062, .05), ("f2", .46, 0.0, .5665, .062, .05), ("a2", .34, .24, .4515, .05, .04)):
        p.dab(f"{n}-yellowed", VF if n[0] == "f" else VT, "yellowed", (ROW[z] + .035, 1.035 + 5 * x, 5.5 + top), (x - .012, top - .012, z - .008), (hx * .7, .016, hz * .75))
        wet.add(f"{n}-yellowed")
    for n, x, yr in (("c1", .15, .249), ("c2", .38, .249), ("c3", .62, .259), ("c4", .87, .259)):
        p.dab(f"{n}-core", VT, "pit", (4.007, 1.007 + 5 * x, 3.05), (x + .04, yr - .016, -.27), (.025, .014, .016))
        p.dab(f"{n}-hemp", VT, "tow", (4.008, 1.008 + 5 * x, 3.06), (x + (.057 if yr < .25 else .067), yr + .026, -.24), (.01, .008, .02))
        wet |= {f"{n}-core", f"{n}-hemp"}
    p.dab("hero-body-touch", "hero", "bronze2", (2.007, 4.707, 3.05), (.77, .232, .218), (.026, .016, .018))
    p.dab("hero-bore-rear", "hero", "bore", (2.008, 4.708, 3.06), (.68, .244, .24), (.004, .018, .018))
    p.dab("hero-bore-front", "hero", "bore", (2.008, 4.709, 3.06), (.8, .244, .24), (.004, .018, .018))
    p.dab("hero-hemp", "hero", "hemp", (2.009, 4.71, 3.07), (.792, .27, .24), (.01, .008, .02))
    p.dab("hero-stem", "hero-stem", "lever", (2.015, 4.715, 3.15), (.74, .337, .24), (.012, .034, .012))
    wet |= {"hero-body-touch", "hero-bore-rear", "hero-bore-front", "hero-hemp", "hero-stem"}
    fins = {"c1": [(.15, .392), (.2, .39), (.206, .392, K), (.207, .44), (.203, .482), (.192, .44), (.176, .408)], "c2": [(.335, .391), (.4, .389), (.436, .392, K), (.437, .43), (.41, .41), (.37, .404)],
            "c3": [(.63, .414), (.676, .412, K), (.677, .47), (.673, .512), (.66, .47), (.648, .432)], "c4": [(.85, .413), (.9, .411), (.926, .414, K), (.927, .455), (.922, .5), (.908, .45), (.885, .426)],
            "f1": [(.17, .455), (.216, .453, K), (.217, .5), (.214, .55), (.2, .5), (.188, .47)], "f2": [(.43, .455), (.49, .452), (.516, .455, K), (.517, .5), (.5, .476), (.47, .466)],
            "hero": [(.745, .38), (.784, .378, K), (.785, .42), (.782, .455), (.77, .42), (.76, .394)]}
    sides = {"hero": [(.25, .38), (.274, .378, K), (.275, .42), (.272, .455), (.262, .41)], "c4": [(-.235, .413), (-.196, .411, K), (-.195, .47), (-.198, .51), (-.21, .46), (-.222, .43)], "f2": [(.005, .455), (.044, .452, K), (.045, .5), (.042, .55), (.03, .5), (.018, .47)]}
    for n, bone, metal, x, z, yb, yr, hl, rr, ct, hx, hz, top in VALVES:
        if n in fins:
            s.glaze(E_, f"{n}-housing-shade", bone, fins[n], "shadow-blue", .72, ROW[z] + .03)
            press(p, f"{n}-housing-shade", bone, "abs2", "xy", fins[n], z - hz - .005, z - hz + .002)
        if n in sides:
            s.glaze(F_, f"{n}-housing-side", bone, sides[n], "shadow-blue", .72, 1.03 + 5 * x)
            press(p, f"{n}-housing-side", bone, "abs2", "yz", swap(sides[n]), x + hx - .002, x + hx + .005)
        if n[0] in "cf":
            seam = [(x - hx + .012, ct + .074), (x, ct + .078), (x + hx - .03, ct + .075)]
            s.pencil(E_, f"{n}-housing-seam", bone, seam, ROW[z] + .04)
            p.add(stroke(f"{n}-housing-seam", bone, AB, "graphite", p.local(bone, (*seam[0], z - hz - .001)), p.local(bone, (*seam[2], z - hz - .001)), .003, .003, role="detail", tone=.35))
    for n, z, e in (("stub-hot", .06, 2.5), ("stub-mixed", -.06, 3.8)):
        roll(p, f"{n}-pipe-rear", n, "pipe", (e, 5.7, 3.4), (.66, .2652, z, .0212), (.695, .2655, z, .0212))
        roll(p, f"{n}-pipe-front", n, "pipe", (e, 5.9, 3.4), (.925, .2652, z, .0212), (.96, .265, z, .0212))
        roll(p, f"{n}-shell", n, "foil", (e + .01, 5.8, 3.5), (.69, .2652, z, .0512), (.81, .2665, z + .001, .052), (.93, .2652, z, .0512))
        roll(p, f"{n}-shade", n, "foil2", (e + .02, 5.81, 3.45), (.71, .2392, z - .026, .02), (.82, .2385, z - .027, .021), (.915, .2392, z - .026, .019))
        s.pencil(E_, f"{n}-seam", n, [(.71, .285), (.8, .291), (.86, .284), (.915, .288)], e + .03)
        s.pencil(P_, f"{n}-seam", n, [(.71, z + .012), (.8, z + .018), (.86, z + .01), (.915, z + .014)], 3.6)
        p.add(stroke(f"{n}-seam", n, MW, "graphite", p.local(n, (.71, .3172, z + .012)), p.local(n, (.915, .3172, z + .014)), .003, .003, role="detail", tone=.35))
        wet |= {f"{n}-pipe-rear", f"{n}-pipe-front", f"{n}-shade"}
    p.cloud("stub-cool-pipe-low", "stub-cool", "pipe", (3.5, 6.3, 4.9), (1.06, .194, 0.0, .0212, .0212), (1.06, .226, 0.0, .0212, .0212))
    p.cloud("stub-cool-pipe-top", "stub-cool", "pipe", (3.5, 6.3, 5.1), (1.06, .462, 0.0, .0212, .0212), (1.061, .494, 0.0, .0212, .0212))
    p.cloud("stub-cool-shell", "stub-cool", "foil", (3.51, 6.31, 5), (1.06, .224, 0.0, .0512, .0512), (1.062, .34, .001, .052, .052), (1.06, .464, 0.0, .0512, .0512))
    p.cloud("stub-cool-shade", "stub-cool", "foil2", (3.52, 6.32, 4.95), (1.088, .24, -.02, .028, .03), (1.09, .34, -.021, .029, .031), (1.088, .45, -.02, .027, .029))
    s.pencil(E_, "stub-cool-seam", "stub-cool", [(1.04, .24), (1.046, .32), (1.039, .38), (1.043, .45)], 3.53)
    p.add(stroke("stub-cool-seam", "stub-cool", MW, "graphite", p.local("stub-cool", (1.04, .24, -.0505)), p.local("stub-cool", (1.043, .45, -.0505)), .003, .003, role="detail", tone=.35))
    wet |= {"stub-cool-pipe-low", "stub-cool-pipe-top", "stub-cool-shade"}
    pool(p, wet)
    veil(p, F_, *COVERED)
    hide(p, E_, *[f"{n}-cable" for n in ("a1", "a2", "a3", "hero", "c1", "c2", "c3", "c4")], *[f"a{k}-{part}" for k in (1, 2, 3) for part in ("yoke", "body")])
    hide(p, F_, "f2-cable", "stub-cool-shade")
    hide(p, P_, *[f"{n}-{part}" for n in ("a1", "a2", "a3", "hero", "c1", "c2", "c3", "c4") for part in ("body", "yoke", "core")], "f1-yoke", "f2-yoke", "hero-body-touch", "hero-stem", "stub-cool-pipe-low", "stub-cool-shade")
    s.glaze(F_, "stub-cool-shade", "stub-cool", [(.012, .24), (.046, .238, K), (.047, .34), (.045, .45), (.03, .44), (.024, .33)], "shadow-blue", .72, 6.32)


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.1, 0.0), (.5, .012), (1.28, 0.0), (1.32, -.035), (.6, -.05), (-.08, -.04)])
    s.ground(F_, "ground", ROOT, [(-.48, 0.0), (0.0, .012), (.48, 0.0), (.5, -.035), (0.0, -.05), (-.46, -.04)])
    s.ground(P_, "ground", ROOT, [(.25, -.41), (.8, -.425), (1.21, -.41), (1.22, .05), (1.29, -.12), (1.3, -.46), (1.05, -.53), (.45, -.5)])
    s.wash(E_, "pallet", "pallet", [(0.0, 0.0, K), (.6, .004), (1.2, 0.0, K), (1.204, .144, K), (.6, .14), (-.003, .144, K)], "neutral-tint-pale", .85, 1,
           holes=[[(.15, .03, K), (.522, .028, K), (.52, .098, K), (.149, .096, K)], [(.678, .029, K), (1.05, .03, K), (1.051, .097, K), (.677, .095, K)]])
    s.glaze(E_, "pallet-shade", "pallet", [(.76, .108), (1.185, .11, K), (1.188, .034, K), (1.066, .036, K), (1.062, .094), (.9, .122)], "neutral-tint", .65, 1.2)
    s.wash(F_, "pallet", "pallet", [(-.4, .144, K), (0.0, .14), (.4, .144, K), (.403, 0.0, K), (.3, .003, K), (.297, .098, K), (.076, .096, K), (.073, 0.0, K), (-.073, .003, K), (-.076, .098, K), (-.298, .096, K), (-.3, 0.0, K), (-.403, .003, K)], "neutral-tint-pale", .85, .5)
    s.glaze(F_, "pallet-shade", "pallet", [(.12, .11), (.388, .112, K), (.39, .016, K), (.312, .018, K), (.308, .092), (.2, .124)], "neutral-tint", .65, .7)
    for k, (z, w) in enumerate(((-.35, .1), (0.0, .145), (.35, .1))):
        box(p, f"skid-{k}", "pallet", "grey", (1.2, .026, w), (.6, .013, z), round=.006)
        for j, x in enumerate((.0725, .6, 1.1275)):
            box(p, f"block-{j}{k}", "pallet", "grey2" if j == 2 else "warm", (.145, .072, w), (x, .062, z), role="texture", round=.01)
    box(p, "deck", "pallet", "grey", (1.2, .046, .8), (.6, .121, 0.0), round=.008)

    long = [[(0.0, .144, K), (.55, .147), (1.2, .144, K), (1.203, .254, K), (.6, .257), (-.002, .254, K)], [(.002, .334, K), (.65, .337), (1.2, .333, K), (1.2, .444, K), (.5, .447), (-.002, .444, K)]]
    long2 = [[(.66, .16), (1.0, .156), (1.185, .158, K), (1.187, .236), (1.02, .196), (.84, .182)], [(.9, .346), (1.186, .344, K), (1.187, .42), (1.08, .374)]]
    chalk = [(.36, .356), (.385, .416), (.41, .368), (.44, .414), (.47, .356), (.452, .356), (.438, .39), (.41, .346), (.386, .392), (.376, .356)]
    isles(s, E_, "posts", "crate", [[(x - .024, .256, K), (x + .025, .255, K), (x + .024, .335, K), (x - .025, .334, K)] for x in (.0425, 1.1575)], "larch2", 5)
    isles(s, E_, "slats-paper", "crate", long, "chalk", 5.9)
    isles(s, E_, "slats", "crate", long, "larch", 6, role="body")
    isles(s, E_, "slats-shade", "crate", long2, "larch2", 6.1)
    s.glaze(E_, "chalk-number", "crate", chalk, "paper", .95, 6.2)
    s.pencil(E_, "grain-low", "crate", [(.12, .2), (.36, .208), (.6, .196)], 6.4)
    end = [[(-.4, .144, K), (0.0, .147), (.4, .144, K), (.402, .254, K), (0.0, .251), (-.402, .255, K)], [(-.4, .334, K), (.05, .337), (.4, .334, K), (.402, .444, K), (0.0, .447), (-.401, .443, K)]]
    end2 = [[(.06, .158), (.385, .156, K), (.387, .236), (.3, .2), (.16, .178)], [(.2, .346), (.386, .344, K), (.387, .424), (.31, .376)]]
    isles(s, F_, "posts", "crate", [[(z - .024, .256, K), (z + .025, .255, K), (z + .024, .335, K), (z - .025, .334, K)] for z in (-.3575, .3575)], "larch2", 8)
    isles(s, F_, "slats-paper", "crate", end, "chalk", 8.9)
    isles(s, F_, "slats", "crate", end, "larch", 9, role="body")
    isles(s, F_, "slats-shade", "crate", end2, "larch2", 9.1)
    s.pencil(F_, "grain-low", "crate", [(-.3, .204), (-.1, .196), (.14, .206)], 9.4)
    s.wash(P_, "wood-wool", "crate", [(.03, -.37, K), (.6, -.373), (1.17, -.37, K), (1.173, 0.0), (1.17, .37, K), (.6, .373), (.03, .37, K), (.027, 0.0)], "yellow-ochre-pale", .9, 1, role="texture")
    tuft = [(.66, -.19), (.96, -.165), (1.15, -.1), (1.155, .08), (1.02, -.08), (.8, -.13)]
    s.glaze(P_, "wool-touch", "crate", tuft, "yellow-ochre", .7, 1.1)
    s.wash(P_, "slats", "crate", [(0.0, -.4, K), (.6, -.403), (1.2, -.4, K), (1.203, 0.0), (1.2, .4, K), (.6, .403), (0.0, .4, K), (-.003, 0.0)], "burnt-sienna-pale", .88, 2, holes=[[(.03, -.37, K), (.03, .37, K), (1.17, .37, K), (1.17, -.37, K)]])
    s.glaze(P_, "slats-shade", "crate", [(.1, -.397, K), (1.197, -.397, K), (1.197, .16, K), (1.172, .16, K), (1.172, -.372, K), (.1, -.372, K)], "burnt-sienna", .68, 2.1, curve=False)
    ring_out = [(-.4, 0.0), (-.403, .6), (-.4, 1.2), (0.0, 1.203), (.4, 1.2), (.403, .6), (.4, 0.0), (0.0, -.003)]
    for k, (a, b) in enumerate(((.144, .254), (.334, .444))):
        p.add(cut(f"slats-{k}", "crate", CT, "burnt-sienna-pale", ring_out, "zx", a - .144, b - .144, tone=.88, holes=[[(-.37, .03), (-.37, 1.17), (.37, 1.17), (.37, .03)]]))
        press(p, f"slats-shade-{k}", "crate", "larch2", "xy", long2[k], -.409, -.398)
        press(p, f"slats-side-{k}", "crate", "larch2", "yz", swap(end2[k]), 1.198, 1.209)
    for k, (x, z) in enumerate(((.05, -.35), (.05, .35), (1.15, -.35), (1.15, .35))):
        box(p, f"post-{k}", "crate", "larch2", (.04, .28, .04), (x, .304, z), role="texture", round=.008)
    box(p, "crate-floor", "crate", "larch2", (1.14, .02, .74), (.6, .154, 0.0), role="texture", round=.004)
    rise(p, "wood-wool", "crate", "wool", [(.6, .164, 0.0, .568, .368, 6), (.602, .204, .002, .57, .37, 6), (.6, .216, 0.0, .556, .356, 6)])
    press(p, "wool-touch", "crate", "wool2", "zx", swap(tuft), .21, .224)
    press(p, "chalk-number", "crate", "chalk", "xy", chalk, -.403, -.399)

    wet = set()
    lean = {"a1": .002, "a2": -.002, "a3": .001, "hero": -.001, "c1": .002, "c2": -.001, "c3": .002, "c4": -.002, "f1": -.002, "f2": .002}
    for n, bone, metal, x, z, yb, yr, hl, rr, ct, hx, hz, top in VALVES:
        d = lean[n]
        e, f = ROW[z], 1 + 5 * x
        cr = .048 if bone == VF else .03
        p.cloud(f"{n}-body", bone, metal, (e, f, 3), (x, yb + .004, z, cr, cr), (x + d, yr - rr - .008, z, cr, cr), (x, yr - rr, z, hl, max(cr, rr)), (x + d, yr + rr, z, hl + .002, max(cr, rr)), (x, yr + rr + .012, z, cr, cr), (x - d, ct, z, .02, .02))
        p.cloud(f"{n}-housing", bone, "abs", (e + .02, f + .02, 4 + top), (x - d, ct, z, hx - .004, hz - .004, 4), (x + d, .5 * (ct + top), z + d, hx + .001, hz, 4), (x, top, z, hx - .005, hz - .005, 4))
        p.dab(f"{n}-lever", bone, "lever", (e + .05, f + .05, 6 + top), (x + .02 + d, top + .006, z + .02), (.038, .009, .015))
        if bone == VF:
            for part, at in (("rear", x - .103), ("front", x + .103)):
                p.dab(f"{n}-flange-{part}", bone, "iron2", (e + .005, f + .005, 3.2), (at, yr, z), (.016, .083, .083))
                wet.add(f"{n}-flange-{part}")
        wet |= {f"{n}-body", f"{n}-lever"}
    p.dab("f2-flange-rust", VF, "rust", (3.007, 3.31, 3.3), (.58, .277, -.02), (.006, .05, .054))
    p.dab("c4-core", VT, "pit", (4.007, 5.36, 3.05), (.915, .24, -.272), (.03, .018, .02))
    p.dab("hero-body-touch", "hero", "bronze2", (2.007, 4.707, 3.05), (.772, .23, .214), (.03, .018, .022))
    wet |= {"f2-flange-rust", "c4-core", "hero-body-touch"}
    fins = {"c2": [(.34, .393), (.432, .39, K), (.434, .44), (.405, .416), (.37, .408)], "c4": [(.86, .416), (.922, .413, K), (.924, .47), (.918, .508), (.9, .455), (.882, .43)],
            "f2": [(.44, .458), (.512, .455, K), (.514, .51), (.508, .55), (.492, .5), (.468, .472)], "hero": [(.75, .382), (.781, .38, K), (.782, .43), (.778, .454), (.764, .41)]}
    sides = {"hero": [(.248, .382), (.271, .38, K), (.272, .43), (.268, .454), (.256, .41)], "c4": [(-.236, .416), (-.199, .413, K), (-.198, .47), (-.202, .508), (-.216, .45)]}
    for n, bone, metal, x, z, yb, yr, hl, rr, ct, hx, hz, top in VALVES:
        if n in fins:
            s.glaze(E_, f"{n}-housing-shade", bone, fins[n], "shadow-blue", .72, ROW[z] + .03)
            press(p, f"{n}-housing-shade", bone, "abs2", "xy", fins[n], z - hz - .009, z - hz + .002)
        if n in sides:
            s.glaze(F_, f"{n}-housing-side", bone, sides[n], "shadow-blue", .72, 1.03 + 5 * x)
            press(p, f"{n}-housing-side", bone, "abs2", "yz", swap(sides[n]), x + hx - .002, x + hx + .009)
    for n, bone, at, top, face in (("c3", VT, .62, .525, -.292), ("f2", VF, .46, .5665, -.052)):
        seam = [(at - .052, top - .046), (at, top - .041), (at + .05, top - .045)]
        s.pencil(E_, f"{n}-housing-seam", bone, seam, 4.04 if n == "c3" else 3.04)
        p.add(stroke(f"{n}-housing-seam", bone, AB, "graphite", p.local(bone, (*seam[0], face)), p.local(bone, (*seam[2], face)), .004, .004, role="detail", tone=.35))
    for n, z, e in (("stub-hot", .06, 2.5), ("stub-mixed", -.06, 3.8)):
        roll(p, f"{n}-pipe-rear", n, "pipe", (e, 5.7, 3.4), (.66, .2652, z, .022), (.7, .266, z, .022))
        roll(p, f"{n}-pipe-front", n, "pipe", (e, 5.9, 3.4), (.92, .2652, z, .022), (.96, .2645, z, .022))
        roll(p, f"{n}-shell", n, "foil", (e + .01, 5.8, 3.5), (.69, .2652, z, .0512), (.8, .2672, z + .002, .0525), (.93, .2652, z, .0512))
        wet |= {f"{n}-pipe-rear", f"{n}-pipe-front"}
    roll(p, "stub-mixed-shade", "stub-mixed", "foil2", (3.82, 5.81, 3.45), (.72, .2372, -.088, .022), (.82, .2362, -.09, .024), (.91, .2372, -.088, .021))
    p.cloud("stub-cool-pipe-low", "stub-cool", "pipe", (3.5, 6.3, 4.9), (1.06, .194, 0.0, .022, .022), (1.06, .23, 0.0, .022, .022))
    p.cloud("stub-cool-pipe-top", "stub-cool", "pipe", (3.5, 6.3, 5.1), (1.06, .458, 0.0, .022, .022), (1.062, .494, 0.0, .022, .022))
    p.cloud("stub-cool-shell", "stub-cool", "foil", (3.51, 6.31, 5), (1.06, .224, 0.0, .0512, .0512), (1.063, .35, .002, .053, .053), (1.06, .464, 0.0, .0512, .0512))
    p.cloud("stub-cool-shade", "stub-cool", "foil2", (3.52, 6.32, 4.95), (1.09, .245, -.022, .03, .032), (1.093, .35, -.024, .031, .033), (1.09, .445, -.022, .029, .031))
    wet |= {"stub-mixed-shade", "stub-cool-pipe-low", "stub-cool-pipe-top", "stub-cool-shade"}
    pool(p, wet)
    veil(p, F_, *COVERED)
    hide(p, F_, "stub-cool-shade")
    hide(p, P_, *[f"{n}-body" for n in ("a1", "a2", "a3", "hero", "c1", "c2", "c3", "c4")], "c4-core", "hero-body-touch", "stub-cool-pipe-low", "stub-cool-shade")
    s.glaze(F_, "stub-cool-shade", "stub-cool", [(.01, .245), (.045, .242, K), (.047, .35), (.044, .445), (.028, .43), (.022, .33)], "shadow-blue", .72, 6.32)


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.14, 0.0), (.55, .02), (1.3, 0.0), (1.38, -.06), (.6, -.1), (-.1, -.07)])
    s.ground(F_, "ground", ROOT, [(-.52, 0.0), (0.0, .02), (.52, 0.0), (.58, -.06), (.05, -.1), (-.48, -.07)])
    s.ground(P_, "ground", ROOT, [(.3, -.42), (.8, -.44), (1.22, -.42), (1.23, .0), (1.33, -.16), (1.35, -.5), (1.05, -.6), (.5, -.56)])
    s.wash(E_, "pallet", "pallet", [(0.0, .146, K), (.6, .14), (1.2, .146, K), (1.205, 0.0, K), (1.052, .004, K), (1.046, .094, K), (.68, .098, K), (.674, 0.0, K), (.526, .004, K), (.52, .098, K), (.154, .094, K), (.148, 0.0, K), (-.004, .004, K)], "neutral-tint-pale", .85, 1)
    s.glaze(E_, "pallet-shade", "pallet", [(.7, .108), (.95, .128), (1.18, .124), (1.184, .022, K), (1.074, .024, K), (1.066, .1, K)], "neutral-tint", .65, 1.1)
    s.wash(F_, "pallet", "pallet", [(-.4, .146, K), (0.0, .14), (.4, .146, K), (.404, 0.0, K), (.3, .004, K), (.294, .096, K), (.078, .098, K), (.074, 0.0, K), (-.074, .004, K), (-.08, .096, K), (-.296, .098, K), (-.3, 0.0, K), (-.404, .004, K)], "neutral-tint-pale", .85, .5)
    s.glaze(F_, "pallet-shade", "pallet", [(.1, .11), (.25, .128), (.384, .124), (.386, .022, K), (.318, .024, K), (.31, .1, K)], "neutral-tint", .65, .6)
    for j, x in enumerate((.076, .6, 1.124)):
        for k, (z, w) in enumerate(((-.348, .104), (0.0, .15), (.348, .104))):
            box(p, f"block-{j}{k}", "pallet", "grey2" if j == 2 else "grey", (.152, .1, w), (x, .05, z), role="texture" if j == 2 else "body", round=.014)
    rise(p, "deck", "pallet", "grey", [(.6, .094, 0.0, .596, .396, 8), (.602, .122, .002, .601, .401, 8), (.6, .146, 0.0, .597, .397, 8)])

    wall = [(0.0, .144, K), (.6, .15), (1.2, .144, K), (1.206, .3), (1.2, .446, K), (.6, .44), (0.0, .446, K), (-.005, .3)]
    touch = [(.62, .17), (.9, .16), (1.17, .166, K), (1.174, .3), (1.168, .4), (1.08, .27), (.86, .2)]
    chalk = [(.3, .33), (.46, .345), (.47, .395), (.31, .385)]
    s.glaze(E_, "crate-paper", "crate", wall, "paper", .95, 5.9)
    s.wash(E_, "crate-walls", "crate", wall, "burnt-sienna-pale", .88, 6)
    s.glaze(E_, "crate-touch", "crate", touch, "burnt-sienna", .68, 6.1)
    s.glaze(E_, "chalk-number", "crate", chalk, "paper", .95, 6.2)
    end = [(-.4, .144, K), (0.0, .15), (.4, .144, K), (.405, .3), (.4, .446, K), (0.0, .44), (-.4, .446, K), (-.405, .3)]
    side = [(.04, .17), (.24, .16), (.376, .166, K), (.38, .3), (.374, .4), (.3, .26), (.16, .2)]
    s.glaze(F_, "crate-paper", "crate", end, "paper", .95, 8.9)
    s.wash(F_, "crate-walls", "crate", end, "burnt-sienna-pale", .88, 9)
    s.glaze(F_, "crate-touch", "crate", side, "burnt-sienna", .68, 9.1)
    s.wash(P_, "wood-wool", "crate", [(.06, -.34, K), (.6, -.345), (1.14, -.34, K), (1.145, 0.0), (1.14, .34, K), (.6, .345), (.06, .34, K), (.055, 0.0)], "yellow-ochre-pale", .9, 1, role="texture")
    tuft = [(.7, -.17), (1.0, -.15), (1.125, -.08), (1.13, .1), (1.0, -.06), (.82, -.11)]
    s.glaze(P_, "wool-touch", "crate", tuft, "yellow-ochre", .7, 1.1)
    s.wash(P_, "crate-walls", "crate", [(0.0, -.4, K), (.6, -.405), (1.2, -.4, K), (1.205, 0.0), (1.2, .4, K), (.6, .405), (0.0, .4, K), (-.005, 0.0)], "burnt-sienna-pale", .88, 2, holes=[[(.06, -.34, K), (.06, .34, K), (1.14, .34, K), (1.14, -.34, K)]])
    s.glaze(P_, "crate-touch", "crate", [(.3, -.394, K), (1.194, -.394, K), (1.194, .1, K), (1.146, .1, K), (1.146, -.346, K), (.3, -.346, K)], "burnt-sienna", .68, 2.1, curve=False)
    p.add(cut("crate-walls", "crate", CT, "burnt-sienna-pale", [(-.4, 0.0), (-.405, .6), (-.4, 1.2), (0.0, 1.205), (.4, 1.2), (.405, .6), (.4, 0.0), (0.0, -.005)], "zx", 0.0, .302, tone=.88, holes=[[(-.34, .06), (-.34, 1.14), (.34, 1.14), (.34, .06)]]))
    press(p, "crate-touch", "crate", "larch2", "xy", touch, -.42, -.398)
    press(p, "crate-side", "crate", "larch2", "yz", swap(side), 1.198, 1.22)
    press(p, "chalk-number", "crate", "chalk", "xy", chalk, -.404, -.399)
    rise(p, "wood-wool", "crate", "wool", [(.6, .144, 0.0, .54, .34, 5), (.603, .2, .003, .542, .342, 5), (.6, .22, 0.0, .52, .32, 5)])
    press(p, "wool-touch", "crate", "wool2", "zx", swap(tuft), .21, .236)

    p.cloud("row-a-bodies", VT, "bronze", (2, 3, 3), (.345, .19, .24, .25, .032, 6), (.348, .27, .242, .256, .036, 6), (.345, .36, .24, .25, .03, 6))
    p.cloud("flanged-bodies", VF, "iron2", (3, 2.4, 3), (.325, .22, 0.0, .24, .07, 5), (.328, .3, .002, .248, .084, 5), (.325, .445, 0.0, .236, .06, 5))
    p.cloud("row-c-bodies", VT, "iron2", (4, 4, 3), (.51, .19, -.24, .425, .038, 6), (.513, .28, -.242, .432, .044, 6), (.51, .39, -.24, .424, .036, 6))
    p.cloud("hero-body", "hero", "bronze", (2, 4.7, 3), (.74, .19, .24, .03, .03), (.742, .214, .24, .06, .034), (.74, .274, .241, .062, .034), (.74, .29, .24, .03, .03), (.739, .372, .24, .028, .028))
    drift = {"a1": .003, "a2": -.003, "a3": .002, "hero": -.002, "c1": .003, "c2": -.002, "c3": .003, "c4": -.003, "f1": -.003, "f2": .003}
    for n, bone, metal, x, z, yb, yr, hl, rr, ct, hx, hz, top in VALVES:
        d = drift[n]
        p.cloud(f"{n}-housing", bone, "abs", (ROW[z] + .02, 1.02 + 5 * x, 4 + top), (x - d, ct, z, hx - .006, hz - .006, 4), (x + d, ct + .6 * (top - ct), z + d, hx + .002, hz + .001, 4), (x, top + .006, z, hx - .008, hz - .008, 4))
    for n, bone, fin, face in (("c4", VT, [(.85, .42), (.92, .414, K), (.924, .5), (.9, .46)], -.29), ("f2", VF, [(.44, .46), (.51, .454, K), (.514, .55), (.49, .5)], -.05), ("hero", "hero", [(.74, .384), (.78, .38, K), (.783, .455), (.766, .42)], .2)):
        s.glaze(E_, f"{n}-housing-shade", bone, fin, "shadow-blue", .72, 4.5)
        press(p, f"{n}-housing-shade", bone, "abs2", "xy", fin, face - .016, face + .002)
    for n, z, e in (("stub-hot", .06, 2.5), ("stub-mixed", -.06, 3.8)):
        roll(p, f"{n}-shell", n, "foil", (e, 5.8, 3.5), (.66, .2652, z, .051), (.8, .2682, z + .003, .054), (.96, .2652, z, .051))
    roll(p, "stub-mixed-shade", "stub-mixed", "foil2", (3.82, 5.81, 3.45), (.7, .236, -.092, .026), (.82, .234, -.095, .03), (.93, .236, -.092, .025))
    p.cloud("stub-cool-shell", "stub-cool", "foil", (3.51, 6.31, 5), (1.06, .194, 0.0, .051, .051), (1.064, .35, .003, .054, .054), (1.06, .494, 0.0, .051, .051))
    p.cloud("stub-cool-shade", "stub-cool", "foil2", (3.52, 6.32, 4.95), (1.094, .23, -.026, .034, .036), (1.098, .35, -.028, .036, .038), (1.094, .47, -.026, .033, .035))
    s.glaze(P_, "f1-housing-paper", VF, [(.1, -.048, K), (.16, -.051), (.221, -.047, K), (.223, 0.0), (.22, .049, K), (.16, .051), (.099, .048, K), (.097, 0.0)], "paper", .95, 3.5)
    s.glaze(P_, "f2-housing-paper", VF, [(.4, -.047, K), (.46, -.05), (.522, -.048, K), (.524, 0.0), (.521, .048, K), (.46, .052), (.4, .049, K), (.398, 0.0)], "paper", .95, 3.5)
    pool(p, {"row-a-bodies", "flanged-bodies", "row-c-bodies", "hero-body", "stub-mixed-shade", "stub-cool-shade"})
    veil(p, F_, *COVERED)
    hide(p, E_, "row-a-bodies", "flanged-bodies", "row-c-bodies")
    hide(p, F_, "row-a-bodies", "flanged-bodies", "row-c-bodies", "stub-cool-shade")
    hide(p, P_, "hero-body", "stub-cool-shade", "row-a-bodies", "row-c-bodies")
    s.glaze(F_, "stub-cool-shade", "stub-cool", [(.006, .23), (.044, .226, K), (.048, .35), (.043, .47), (.024, .44), (.018, .33)], "shadow-blue", .72, 6.32)


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.2, 0.0), (.6, .04), (1.4, 0.0), (1.5, -.13), (.6, -.2), (-.15, -.14)])
    s.ground(F_, "ground", ROOT, [(-.6, 0.0), (0.0, .04), (.6, 0.0), (.68, -.13), (.05, -.2), (-.55, -.14)])
    s.ground(P_, "ground", ROOT, [(.4, -.43), (1.22, -.43), (1.24, -.1), (1.42, -.3), (1.4, -.62), (.7, -.64)])
    s.wash(E_, "pallet", "pallet", [(0.0, 0.0, K), (.6, .008), (1.2, 0.0, K), (1.21, .075), (1.2, .15, K), (0.0, .15, K), (-.008, .07)], "neutral-tint-pale", .85, 1, role="texture")
    s.glaze(E_, "pallet-touch", "pallet", [(.7, .02), (1.17, .016, K), (1.175, .13), (.95, .07)], "neutral-tint", .65, 1.1)
    s.wash(F_, "pallet", "pallet", [(-.4, 0.0, K), (0.0, .008), (.4, 0.0, K), (.41, .075), (.4, .15, K), (-.4, .15, K), (-.408, .07)], "neutral-tint-pale", .85, .5, role="texture")
    s.glaze(F_, "pallet-touch", "pallet", [(.05, .02), (.375, .016, K), (.38, .13), (.2, .07)], "neutral-tint", .65, .6)
    rise(p, "pallet", "pallet", "grey", [(.6, 0.0, 0.0, .59, .39, 6), (.604, .07, .003, .604, .404, 6), (.6, .146, 0.0, .594, .394, 6)])
    press(p, "pallet-touch", "pallet", "grey2", "xy", [(.7, .02), (1.17, .016), (1.175, .13), (.95, .07)], -.428, -.39)

    wall = [(0.0, .144, K), (.6, .154), (1.2, .144, K), (1.212, .3), (1.2, .45, K), (.6, .438), (0.0, .45, K), (-.01, .3)]
    touch = [(.66, .19), (1.14, .18, K), (1.15, .4), (1.0, .3)]
    s.glaze(E_, "crate-paper", "crate", wall, "paper", .95, 5.9)
    s.wash(E_, "crate-walls", "crate", wall, "burnt-sienna-pale", .88, 6)
    s.glaze(E_, "crate-touch", "crate", touch, "burnt-sienna", .68, 6.1)
    end = [(-.4, .144, K), (0.0, .154), (.4, .144, K), (.41, .3), (.4, .45, K), (0.0, .438), (-.4, .45, K), (-.41, .3)]
    side = [(.02, .19), (.35, .18, K), (.36, .4), (.24, .3)]
    s.glaze(F_, "crate-paper", "crate", end, "paper", .95, 8.9)
    s.wash(F_, "crate-walls", "crate", end, "burnt-sienna-pale", .88, 9)
    s.glaze(F_, "crate-touch", "crate", side, "burnt-sienna", .68, 9.1)
    s.wash(P_, "crate-walls", "crate", [(0.0, -.4, K), (.6, -.41), (1.2, -.4, K), (1.21, 0.0), (1.2, .4, K), (.6, .41), (0.0, .4, K), (-.01, 0.0)], "burnt-sienna-pale", .88, 1)
    bed = [(.075, -.325, K), (.6, -.33), (1.125, -.325, K), (1.13, 0.0), (1.125, .325, K), (.6, .33), (.075, .325, K), (.07, 0.0)]
    s.glaze(P_, "wood-wool-paper", "crate", bed, "paper", .95, 1.9)
    s.wash(P_, "wood-wool", "crate", bed, "yellow-ochre-pale", .9, 2, role="texture")
    s.glaze(P_, "crate-touch", "crate", [(.5, -.396, K), (1.196, -.396, K), (1.196, 0.0, K), (1.13, 0.0, K), (1.13, -.33, K), (.5, -.33, K)], "burnt-sienna", .68, 2.1, curve=False)
    p.add(cut("crate-walls", "crate", CT, "burnt-sienna-pale", [(-.4, 0.0), (-.41, .6), (-.4, 1.2), (0.0, 1.21), (.4, 1.2), (.41, .6), (.4, 0.0), (0.0, -.01)], "zx", 0.0, .306, tone=.88, holes=[[(-.325, .075), (-.325, 1.125), (.325, 1.125), (.325, .075)]]))
    press(p, "crate-touch", "crate", "larch2", "xy", touch, -.432, -.395)
    press(p, "crate-side", "crate", "larch2", "yz", swap(side), 1.195, 1.232)
    rise(p, "wood-wool", "crate", "wool", [(.6, .144, 0.0, .52, .32, 5), (.6, .2, 0.0, .522, .322, 5), (.6, .225, 0.0, .5, .3, 5)])

    p.cloud("row-a-actuators", VT, "abs", (2, 3, 4), (.345, .24, .24, .2, .05, 5), (.35, .38, .24, .205, .054, 5), (.345, .47, .24, .19, .046, 5))
    p.cloud("flanged-actuators", VF, "abs", (3, 2.4, 5), (.345, .24, 0.0, .2, .05, 5), (.34, .45, 0.0, .206, .056, 5), (.345, .573, 0.0, .19, .046, 5))
    p.cloud("row-c-actuators", VT, "abs", (4, 4, 4.5), (.52, .24, -.24, .37, .05, 5), (.525, .42, -.24, .376, .055, 5), (.52, .53, -.24, .36, .046, 5))
    p.cloud("hero-body", "hero", "bronze", (2, 4.7, 3), (.74, .19, .24, .06, .06), (.742, .27, .24, .066, .064), (.74, .36, .24, .056, .056))
    p.cloud("hero-housing", "hero", "abs", (2.1, 4.8, 4.2), (.74, .36, .24, .07, .055, 5), (.743, .42, .24, .076, .06, 5), (.74, .475, .24, .066, .052, 5))
    p.cloud("crowd-touch", VT, "abs2", (4.1, 4.1, 4.6), (.72, .43, -.27, .17, .05, 5), (.73, .48, -.27, .175, .054, 5), (.72, .522, -.27, .16, .046, 5))
    p.cloud("flanged-touch", VF, "abs2", (3.1, 2.5, 5.1), (.44, .46, -.03, .1, .05, 5), (.445, .52, -.03, .104, .054, 5), (.44, .565, -.03, .094, .046, 5))
    roll(p, "stub-hot-shell", "stub-hot", "foil", (2.5, 5.8, 3.5), (.66, .2652, .066, .06), (.81, .27, .067, .063), (.96, .2652, .066, .06))
    roll(p, "stub-mixed-shell", "stub-mixed", "foil", (3.8, 5.8, 3.5), (.66, .2652, -.066, .06), (.8, .269, -.067, .063), (.96, .2652, -.066, .06))
    p.cloud("stub-cool-shell", "stub-cool", "foil", (3.51, 6.31, 5), (1.055, .194, 0.0, .06, .06), (1.058, .35, 0.0, .064, .064), (1.055, .494, 0.0, .06, .06))
    p.cloud("stub-cool-shade", "stub-cool", "foil2", (3.52, 6.32, 4.95), (1.085, .25, -.034, .042, .042), (1.088, .36, -.034, .044, .044), (1.085, .47, -.034, .04, .04))
    pool(p, {"row-a-actuators", "flanged-actuators", "row-c-actuators", "hero-body", "hero-housing", "crowd-touch", "flanged-touch", "stub-hot-shell", "stub-mixed-shell", "stub-cool-shell", "stub-cool-shade"})
    hide(p, E_, "row-a-actuators")
    hide(p, F_, "stub-cool-shade", "crowd-touch", "flanged-touch")
    hide(p, P_, "hero-body", "stub-cool-shade", "crowd-touch", "flanged-touch")
    s.glaze(P_, "crowd-touch", VT, [(.6, -.286), (.88, -.286, K), (.89, -.2), (.75, -.24)], "shadow-blue", .72, 4.6)


SHEETS = [
    (50, s50,
     [("A low open crate of three larch slats per wall on a greyed pallet, overtopped by ten paper-white actuator boxes, each with a shadow-blue corner, a dark lever stroke and a cut cable; the cast-iron and bronze bodies show as dark and ochre drops through the two slat gaps.", "Eine niedrige offene Kiste aus drei Lärchenlatten je Wand auf einer vergrauten Palette, überragt von zehn papierweißen Antriebskästen, jeder mit schattenblauer Ecke, dunklem Hebelstrich und gekapptem Kabel; die Grauguss- und Rotgusskörper zeigen sich als dunkle und ockerfarbene Tropfen durch die zwei Lattenfugen."),
      ("Levers painted 14 mm thick and 18 mm wide, cables 15 mm (0.3 mm on paper) instead of 12 and 8 mm; the yoke is one 18 mm plate instead of two posts and a stem.", "Hebel 14 mm dick und 18 mm breit gemalt, Kabel 15 mm (0,3 mm auf dem Papier) statt 12 und 8 mm; das Joch ist eine 18 mm starke Platte statt zweier Säulen mit Spindel."),
      ("Each valve body is one swelling drop with the run as its belly; the three slats of a wall are one wash, nails are six dots, grain two strokes; the pallet is one wash with the two openings reserved.", "Jeder Ventilkörper ist ein schwellender Tropfen mit dem Durchgang als Bauch; die drei Latten einer Wand sind eine Lavierung, Nägel sechs Punkte, Maserung zwei Striche; die Palette ist eine Lavierung mit den zwei ausgesparten Öffnungen."),
      ("Flange bolt holes, thread turns, type plates, indicators, cover screws; the cables of the threaded valves in the elevation and the covered valves in the front view.", "Flanschlöcher, Gewindegänge, Typenschilder, Anzeigen, Deckelschrauben; die Kabel der Gewindeventile in der Ansicht und die verdeckten Ventile in der Vorderansicht.")],
     [("Three slat rings round four posts, a pillow of wood wool, ten soft housings on swelling bodies with flat yokes; blue shells lie 5 mm proud on the shadow faces of seven housings, sienna shells on the slats, a yellowed lens on five lids.", "Drei Lattenringe um vier Pfosten, ein Kissen aus Holzwolle, zehn weiche Gehäuse auf schwellenden Körpern mit flachen Jochen; blaue Schalen liegen 5 mm vor auf den Schattenflächen von sieben Gehäusen, Siena-Schalen auf den Latten, eine vergilbte Linse auf fünf Deckeln."),
      ("As the 1:50 drawing; second-touch bodies 4 to 9 mm proud.", "Wie die Zeichnung 1:50; die Körper des zweiten Auftrags stehen 4 bis 9 mm vor."),
      ("The crate is hollow: rings with 20 mm walls, floor and bed inside; pallet of three skids, nine blocks and one deck.", "Die Kiste ist hohl: Ringe mit 20 mm Wand, Boden und Bett innen; Palette aus drei Kufen, neun Klötzen und einem Deck."),
      ("Nail heads, the split of the slat end, the ground wash.", "Nagelköpfe, der Spalt im Lattenende, die Bodenlavierung.")]),
    (100, s100,
     [("Two broad slats per wall with one gap, the dark bodies behind it, ten paper housings with a lever dot each; four housings carry the blue touch.", "Zwei breite Latten je Wand mit einer Fuge, dahinter die dunklen Körper, zehn Papiergehäuse mit je einem Hebelpunkt; vier Gehäuse tragen den blauen Tupfer."),
      ("Levers 18 by 30 mm, crate walls 30 mm in plan (0.3 mm on paper), pipe ends 44 mm.", "Hebel 18 mal 30 mm, Kistenwände im Grundriss 30 mm (0,3 mm auf dem Papier), Rohrenden 44 mm."),
      ("Yoke and stem merge into the neck of the body drop; one tuft on the bed, one grain stroke per wall, two housing seams.", "Joch und Spindel gehen im Hals des Körpertropfens auf; ein Büschel auf dem Bett, ein Maserstrich je Wand, zwei Gehäusefugen."),
      ("Cables, nails, hemp, the split slat end, yellowing, shell seams.", "Kabel, Nägel, Hanf, das gespaltene Lattenende, Vergilbung, Schalennähte.")],
     [("Two slat rings round four posts over a pillow bed; ten housings on six-section bodies; blue shells 9 mm proud on four housings.", "Zwei Lattenringe um vier Pfosten über einem Kissenbett; zehn Gehäuse auf Körpern aus sechs Schnitten; blaue Schalen 9 mm vor auf vier Gehäusen."),
      ("As the 1:100 drawing; walls 30 mm.", "Wie die Zeichnung 1:100; Wände 30 mm."),
      ("Hollow crate with one 80 mm gap; one rust lens on the front flange, one sepia drop on the foremost iron body.", "Hohle Kiste mit einer 80-mm-Fuge; eine Rostlinse auf dem vorderen Flansch, ein Sepiatropfen am vordersten Gusskörper."),
      ("Cables, stems, the ground wash.", "Kabel, Spindeln, die Bodenlavierung.")]),
    (200, s200,
     [("One sienna wash for the crate, one grey comb for the pallet, ten small paper boxes above the rim, three foil strokes on the ochre bed.", "Eine Siena-Lavierung für die Kiste, ein grauer Kamm für die Palette, zehn kleine Papierkästen über dem Rand, drei Folienstriche auf dem ockerfarbenen Bett."),
      ("Crate walls 60 mm in plan (0.3 mm on paper) instead of 30 mm; housings 6 mm taller.", "Kistenwände im Grundriss 60 mm (0,3 mm auf dem Papier) statt 30 mm; Gehäuse 6 mm höher."),
      ("The bodies of each row are one dark mass inside the crate; the walls are closed; the chalk number is one paper fleck.", "Die Körper jeder Reihe sind eine dunkle Masse in der Kiste; die Wände sind geschlossen; die Kreidenummer ist ein Papierfleck."),
      ("Levers, cables, slat gaps, posts, pipe ends, all pencil details.", "Hebel, Kabel, Lattenfugen, Pfosten, Rohrenden, alle Bleistiftdetails.")],
     [("A hollow crate ring with 60 mm walls on a pillow deck with nine blocks; three row masses and the lifted valve's own body under ten housings; three blue shells 16 mm proud.", "Ein hohler Kistenring mit 60 mm Wand auf einem Kissendeck mit neun Klötzen; drei Reihenmassen und der eigene Körper des herausgehobenen Ventils unter zehn Gehäusen; drei blaue Schalen 16 mm vor."),
      ("As the 1:200 drawing.", "Wie die Zeichnung 1:200."),
      ("The pipe offcuts are plain shells; the bed is a three-section pillow.", "Die Rohrstücke sind schlichte Schalen; das Bett ist ein Kissen aus drei Schnitten."),
      ("Levers, cables, the ground wash.", "Hebel, Kabel, die Bodenlavierung.")]),
    (500, s500,
     [("A sienna blot with the only pencil line on a grey dash of pallet, a pale crowd above the rim with one blue drop.", "Ein Siena-Fleck mit der einzigen Bleistiftlinie auf einem grauen Palettenstrich, darüber eine helle Menge mit einem blauen Tropfen."),
      ("Pipe shells 120 mm and the housing of the lifted valve 150 mm wide (0.3 mm on paper); the bed lies on the crate wash in plan, the walls stay 75 mm.", "Rohrschalen 120 mm und das Gehäuse des herausgehobenen Ventils 150 mm breit (0,3 mm auf dem Papier); das Bett liegt im Grundriss auf der Kistenlavierung, die Wände bleiben 75 mm."),
      ("Each row of actuators is one line-less wash that reaches down into the crate; the pallet is a block.", "Jede Antriebsreihe ist eine linienlose Lavierung, die in die Kiste hinabreicht; die Palette ist ein Block."),
      ("Valve bodies of the rows, levers, cables, gaps, chalk, every pencil detail.", "Ventilkörper der Reihen, Hebel, Kabel, Fugen, Kreide, jedes Bleistiftdetail.")],
     [("A hollow crate ring with 75 mm walls on a pillow block; three actuator bars, the lifted valve as body and housing, three shells; blue bodies on two bars and the upright shell, sienna and grey shells 30 mm proud low on the right.", "Ein hohler Kistenring mit 75 mm Wand auf einem Kissenblock; drei Antriebsbalken, das herausgehobene Ventil als Körper und Gehäuse, drei Schalen; blaue Körper an zwei Balken und der stehenden Schale, Siena- und Grauschalen 30 mm vor unten rechts."),
      ("As the 1:500 drawing.", "Wie die Zeichnung 1:500."),
      ("The bed is a pillow inside the ring.", "Das Bett ist ein Kissen im Ring."),
      ("The ground dash.", "Der Bodenstrich.")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    print(scale, page.s.ruler[str(scale)])
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
