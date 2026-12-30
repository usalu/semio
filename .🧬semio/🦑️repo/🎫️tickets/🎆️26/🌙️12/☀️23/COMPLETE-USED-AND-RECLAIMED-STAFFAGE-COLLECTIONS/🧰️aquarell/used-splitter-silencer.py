"""🔇 Aquarell sheet of the used splitter silencer: pale ultramarine zinc duct, splitters as line-less brush strokes, rust and dust as traces."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, text
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT, C = "🧱️components/used-splitter-silencer", "bearers", "casing"
INK = {"zinc": ("galvanised-steel", "ultramarine-pale", .85), "zinc2": ("galvanised-steel", "neutral-tint", .62),
       "perf": ("perforated-steel", "neutral-tint-pale", .85), "perf2": ("perforated-steel", "neutral-tint", .65),
       "wool": ("mineral-wool", "yellow-ochre", .7), "wood": ("softwood", "burnt-sienna-pale", .85),
       "rust": ("galvanised-steel", "burnt-sienna", .65), "plate": ("aluminium", "neutral-tint-pale", .9),
       "tape": ("sealing-tape", "sepia", .5), "arrow": ("galvanised-steel", "ultramarine", .7)}
NOTES = text("Dismantled splitter silencer painted wet: a pale ultramarine zinc duct with a swayed neutral touch low on the shadow side, the splitters as line-less grey strokes between slits of bare paper, sienna rust at the cut ends, dust streaks low and on top.",
             "Ausgebauter Kulissenschalldämpfer, nass gemalt: heller Ultramarin-Zinkkanal mit geschwungenem Neutraltupfer unten auf der Schattenseite,"
             " die Kulissen als linienlose graue Pinselstriche zwischen Schlitzen aus blankem Papier, Rost in Siena an den Schnittkanten, Staubfahnen unten und oben.")


def box(p, i, bone, ink, z, x, y, w, e, sway):
    n = len(sway) - 1
    p.cloud(i, bone, ink, z, *[((x[0] + x[1]) / 2 + dx, y[0] + (y[1] - y[0]) * k / n, (w[0] + w[1]) / 2 + dz, (x[1] - x[0]) / 2 + dw, (w[1] - w[0]) / 2, e) for k, (dx, dz, dw) in enumerate(sway)])


def frame(p, i, ink, z, x, zo, y0, y1, r, c, sway):
    m = (y0 + y1) / 2
    q = [(-zo + c, y0), (sway[0], y0), (zo - c, y0), (zo, y0 + c), (zo, m + sway[1]), (zo, y1 - c), (zo - c, y1), (sway[2], y1), (-zo + c, y1), (-zo, y1 - c), (-zo, m + sway[3]), (-zo, y0 + c), (-zo + c, y0)]
    p.branch(i, C, ink, z, *[(x + 0.002 * ((k % 3) - 1), v, w, r) for k, (w, v) in enumerate(q)])


def hide(p, view, ids):
    p.s.views[view] = [q for q in p.s.views[view] if q["id"] not in ids]


def s50(p):
    s = p.s
    box(p, "bearer-0", ROOT, "wood", 1, (.25, .35), (0, .1), (-.6, .6), 10, [(0, 0, 0), (.003, .004, -.002), (-.002, 0, 0)])
    box(p, "bearer-1", ROOT, "wood", 1.1, (.9, 1.0), (0, .1), (-.6, .6), 10, [(.002, 0, 0), (-.003, -.005, -.001), (0, .003, 0)])
    box(p, "bottom", C, "zinc", 2, (0, 1.25), (.1, .116), (-.5, .5), 8, [(0, 0, 0), (.003, 0, -.003), (0, 0, 0)])
    box(p, "s4", "splitter-4", "perf", 3.0, (.01, 1.24), (.118, .883), (.29, .46), 8, [(0, 0, 0), (.003, .004, -.003), (-.002, -.003, -.002), (0, 0, 0)])
    box(p, "s3", "splitter-3", "perf", 3.1, (.01, 1.24), (.118, .883), (.04, .21), 8, [(0, 0, 0), (-.002, -.004, -.002), (.003, .003, -.004), (0, 0, 0)])
    box(p, "s2", "splitter-2", "perf", 3.2, (.01, 1.24), (.118, .883), (-.21, -.04), 8, [(0, .002, 0), (.004, .005, -.003), (.001, -.002, -.002), (0, 0, 0)])
    box(p, "s1", "splitter-1", "perf", 3.3, (.01, 1.24), (.118, .883), (-.46, -.29), 8, [(0, 0, 0), (-.003, .003, -.002), (.002, .005, -.004), (0, 0, 0)])
    p.cloud("s1-wool", "splitter-1", "wool", 3.6, (1.0, .37, -.463, .05, .005), (.965, .47, -.463, .11, .005), (1.02, .58, -.463, .13, .005), (.985, .7, -.463, .04, .005))
    box(p, "side-left", C, "zinc", 2.6, (0, 1.25), (.1, .9), (.484, .5), 8, [(0, 0, 0), (.004, 0, -.003), (0, 0, 0)])
    box(p, "side-right", C, "zinc", 6, (0, 1.25), (.1, .9), (-.5, -.484), 8, [(0, 0, 0), (.005, 0, -.004), (-.004, 0, -.003), (.003, 0, -.002), (0, 0, 0)])
    box(p, "top", C, "zinc", 7, (0, 1.25), (.884, .9), (-.5, .5), 8, [(0, 0, 0), (.004, .003, -.003), (0, 0, 0)])
    frame(p, "flange-rear", "zinc", 2.5, .015, .515, .085, .915, .015, .035, (.06, .04, -.08, -.03))
    frame(p, "flange-front", "zinc", 8, 1.235, .515, .085, .915, .015, .035, (-.05, -.06, .07, .05))
    p.cloud("nose-1", "splitter-1", "perf2", 8.5, (1.242, .13, -.335, .011, .028), (1.242, .4, -.325, .011, .04), (1.242, .66, -.33, .011, .03), (1.242, .87, -.34, .011, .014))
    p.cloud("nose-2", "splitter-2", "perf2", 8.5, (1.242, .13, -.075, .011, .035), (1.242, .33, -.085, .011, .042), (1.242, .56, -.07, .011, .018))
    p.cloud("nose-3", "splitter-3", "perf2", 8.5, (1.242, .14, .165, .011, .04), (1.242, .25, .175, .011, .03), (1.242, .36, .185, .011, .012))
    p.cloud("nose-4", "splitter-4", "perf2", 8.5, (1.242, .13, .41, .011, .045), (1.242, .45, .425, .011, .03), (1.242, .72, .42, .011, .034), (1.242, .875, .43, .011, .02))
    p.cloud("side-shade", C, "zinc2", 6.5, (1.0, .125, -.506, .21, .006), (.97, .17, -.506, .25, .006), (1.0, .23, -.506, .22, .006), (1.06, .31, -.506, .16, .006), (1.11, .4, -.506, .11, .006), (1.15, .5, -.506, .07, .006), (1.175, .6, -.506, .045, .006), (1.19, .7, -.506, .025, .006))
    p.branch("top-shade", C, "zinc2", 9.2, (.72, .884, -.455, .006), (.98, .878, -.44, .022), (1.15, .874, -.37, .03), (1.185, .878, -.16, .022), (1.175, .886, .1, .007))
    p.branch("dust-0", C, "zinc2", 7, (.05, .135, -.505, .004), (.2, .14, -.505, .009), (.35, .132, -.505, .004))
    p.branch("dust-1", C, "zinc2", 7, (.52, .128, -.505, .004), (.7, .134, -.505, .011), (.9, .126, -.505, .005))
    p.branch("dust-top-0", C, "zinc2", 9.3, (.43, .898, -.3, .004), (.445, .896, -.12, .01), (.435, .898, .05, .004))
    p.branch("dust-top-1", C, "zinc2", 9.3, (.845, .898, -.1, .004), (.835, .896, .08, .009), (.85, .898, .25, .004))
    p.branch("arrow", C, "arrow", 6.8, (.45, .498, -.505, .006), (.62, .504, -.505, .009), (.84, .5, -.505, .007))
    p.branch("arrow-up", C, "arrow", 6.8, (.775, .545, -.505, .005), (.85, .5, -.505, .007))
    p.branch("arrow-down", C, "arrow", 6.8, (.78, .455, -.505, .005), (.85, .5, -.505, .007))
    box(p, "type-plate", C, "plate", 6.9, (.2, .3), (.7, .76), (-.506, -.5), 5, [(0, 0, 0), (.002, 0, -.001), (0, 0, 0)])
    for i, (x, w) in enumerate(((.2, -.4), (.2, .4), (1.05, -.4), (1.05, .4))):
        p.dab("lug-%d" % i, C, "zinc2", 9, (x + .002 * i, .9, w), (.03, .05, .012))
    p.dab("rust-corner", C, "rust", 8.6, (1.238, .105, -.49), (.02, .045, .04))
    p.dab("rust-cut", C, "rust", 8.6, (.02, .898, .3), (.03, .012, .07))
    p.branch("tape-0", C, "tape", 9.5, (1.252, .916, -.42, .005), (1.252, .913, -.26, .007), (1.252, .917, -.1, .004))
    p.branch("tape-1", C, "tape", 9.5, (1.252, .914, .18, .004), (1.252, .918, .33, .007), (1.252, .915, .47, .005))
    p.branch("tape-2", C, "tape", 9.5, (1.252, .084, -.3, .004), (1.252, .087, -.12, .006), (1.252, .084, .05, .004))
    pool(p, {"s1", "s2", "s3", "s4", "s1-wool", "nose-1", "nose-2", "nose-3", "nose-4", "side-shade", "top-shade", "dust-0", "dust-1", "dust-top-0", "dust-top-1", "arrow", "arrow-up", "arrow-down", "rust-corner", "rust-cut", "tape-0", "tape-1", "tape-2"})
    hide(p, E_, {"bottom", "top", "side-left", "s2", "s3", "s4", "nose-2", "nose-3", "nose-4", "lug-1", "lug-3", "tape-0", "tape-1", "tape-2", "dust-top-0", "dust-top-1", "rust-cut", "side-shade"})
    hide(p, F_, {"bottom", "top", "side-left", "side-right", "flange-rear", "bearer-0", "lug-0", "lug-1", "side-shade", "top-shade", "dust-0", "dust-1", "dust-top-0", "dust-top-1", "arrow", "arrow-up", "arrow-down", "type-plate", "s1-wool", "rust-cut", "nose-1", "nose-2", "nose-3", "nose-4"})
    hide(p, P_, {"bottom", "side-left", "side-right", "side-shade", "dust-0", "dust-1", "arrow", "arrow-up", "arrow-down", "type-plate", "s1-wool", "nose-1", "nose-2", "nose-3", "nose-4", "tape-2"})
    under = [(.012, .112, K), (.6, .108), (1.238, .112, K), (1.242, .5), (1.238, .888, K), (.6, .892), (.012, .888, K), (.008, .5)]
    s.wash(E_, "s1-perf", "splitter-1", [(.03, .13, K), (.6, .126), (1.22, .13, K), (1.224, .5), (1.22, .87, K), (.6, .874), (.03, .87, K), (.026, .5)], "neutral-tint-pale", .85, 3.4, role="texture", hatch="granulation")
    s.pencil(E_, "s1-fibre-0", "splitter-1", [(.91, .5), (.97, .56), (1.05, .52)], 3.7)
    s.pencil(E_, "s1-fibre-1", "splitter-1", [(.93, .44), (1.0, .47), (1.04, .42)], 3.7)
    s.glaze(E_, "under-0", C, under, "paper", .95, 5)
    s.glaze(E_, "under-1", C, under, "paper", .95, 5.1)
    s.glaze(E_, "side-touch", C, [(.78, .125), (1.0, .118), (1.215, .125, K), (1.22, .4), (1.212, .72), (1.17, .6), (1.1, .42), (1.0, .3), (.86, .22), (.74, .16)], "neutral-tint", .62, 6.5)
    s.glaze(F_, "nose-touch-1", "splitter-1", [(-.345, .13), (-.3, .128, K), (-.297, .5), (-.302, .86, K), (-.325, .7), (-.34, .4)], "neutral-tint", .65, 8.5)
    s.glaze(F_, "nose-touch-2", "splitter-2", [(-.1, .13), (-.05, .128, K), (-.047, .4), (-.055, .62), (-.075, .45), (-.09, .25)], "neutral-tint", .65, 8.5)
    s.glaze(F_, "nose-touch-3", "splitter-3", [(.12, .13), (.2, .128, K), (.203, .3), (.19, .4), (.165, .24)], "neutral-tint", .65, 8.5)
    s.glaze(F_, "nose-touch-4", "splitter-4", [(.4, .13), (.45, .128, K), (.453, .5), (.447, .87, K), (.425, .72), (.41, .4)], "neutral-tint", .65, 8.5)
    s.glaze(E_, "white-rust", C, [(.5, .7), (.58, .79), (.7, .82), (.78, .74), (.72, .67), (.6, .66)], "paper", .9, 6.3)
    s.glaze(E_, "cool", C, [(.3, .115), (1.2, .113, K), (1.212, .2), (.9, .15), (.55, .135)], "shadow-blue", .75, 6.6)
    s.glaze(E_, "rust-run", C, [(1.03, .898), (1.072, .897), (1.078, .82), (1.062, .73), (1.045, .8)], "burnt-sienna", .65, 7.2)
    s.glaze(E_, "grain-0", ROOT, [(.3, .008), (.343, .007, K), (.345, .06), (.325, .03)], "burnt-sienna", .65, 1.5)
    s.glaze(E_, "grain-1", ROOT, [(.95, .008), (.993, .007, K), (.995, .065), (.972, .03)], "burnt-sienna", .65, 1.5)
    s.glaze(E_, "grain-core", ROOT, [(.975, .012), (.99, .012), (.991, .03), (.98, .022)], "sepia", .5, 1.6)
    s.pencil(E_, "ring-0", ROOT, [(.27, .03), (.29, .07), (.32, .075)], 1.7)
    s.pencil(E_, "ring-1", ROOT, [(.92, .035), (.945, .075), (.975, .07)], 1.7)
    s.pencil(E_, "seam", C, [(.03, .887), (.4, .884), (.8, .888), (1.21, .885)], 7.5)
    s.pencil(E_, "plate-0", C, [(.212, .745), (.25, .747), (.285, .744)], 7.5)
    s.pencil(E_, "plate-1", C, [(.212, .722), (.24, .72), (.27, .723)], 7.5)
    for i, (a, b) in enumerate(((-.445, .13), (-.195, .14), (.055, .12), (.305, .13))):
        s.pencil(F_, "chamfer-%d" % i, "splitter-%d" % (i + 1), [(a, b), (a + .004, .5), (a - .002, .86 - .02 * i)], 8.4)
    for i, (a, b, c, d) in enumerate(((-.5, .16, -.44, .1), (.44, .1, .5, .16), (.5, .84, .44, .9), (-.44, .9, -.5, .84))):
        s.pencil(F_, "corner-%d" % i, C, [(a, b), ((a + c) / 2 + .004, (b + d) / 2 + .003), (c, d)], 8.8)
    s.glaze(F_, "duct-cool", C, [(-.48, .88), (0, .884), (.48, .88, K), (.482, .8), (.2, .835), (-.2, .85), (-.482, .86)], "shadow-blue", .75, 8.7)
    s.glaze(F_, "nose-dust", C, [(-.46, .12), (-.1, .118), (.3, .12), (.46, .122), (.3, .16), (-.05, .148), (-.3, .156)], "neutral-tint-pale", .8, 8.6)
    s.glaze(F_, "rust-front", C, [(-.53, .072), (-.47, .074), (-.455, .11), (-.49, .15), (-.528, .13)], "burnt-sienna", .65, 8.9)
    s.glaze(F_, "bearer-shade", ROOT, [(0, .012), (.585, .01, K), (.59, .055), (.3, .034)], "burnt-sienna", .65, 1.5)
    s.pencil(P_, "seam-right", C, [(.02, -.482), (.5, -.478), (1.23, -.483)], 7.5)
    s.pencil(P_, "seam-left", C, [(.02, .481), (.7, .485), (1.23, .48)], 7.5)
    s.glaze(P_, "white-rust", C, [(.55, .1), (.66, .2), (.76, .16), (.74, .04), (.62, .02)], "paper", .9, 7.3)
    s.glaze(P_, "bearer-end-0", ROOT, [(.28, -.59), (.345, -.592, K), (.347, -.52), (.31, -.54)], "burnt-sienna", .65, 1.5)
    s.glaze(P_, "bearer-end-1", ROOT, [(.93, -.59), (.995, -.592, K), (.997, -.51), (.96, -.535)], "burnt-sienna", .65, 1.5)
    s.ground(E_, "ground", ROOT, [(-.14, 0), (.5, .008), (1.2, 0), (1.5, -.012), (1.1, -.03), (.3, -.027), (-.1, -.022)])
    s.ground(F_, "ground", ROOT, [(-.72, 0), (0, .008), (.7, 0), (.82, -.014), (.2, -.03), (-.6, -.025)])
    s.ground(P_, "ground", ROOT, [(.95, -.64), (1.3, -.63), (1.42, -.5), (1.52, -.62), (1.38, -.78), (1.05, -.76)])


def s100(p):
    s = p.s
    box(p, "bearer-0", ROOT, "wood", 1, (.25, .35), (0, .1), (-.6, .6), 10, [(0, 0, 0), (.004, 0, 0)])
    box(p, "bearer-1", ROOT, "wood", 1.1, (.9, 1.0), (0, .1), (-.6, .6), 10, [(.003, 0, 0), (-.002, 0, 0)])
    box(p, "bottom", C, "zinc", 2, (0, 1.25), (.1, .13), (-.5, .5), 8, [(0, 0, 0), (.004, 0, -.004)])
    box(p, "s4", "splitter-4", "perf", 3.0, (.015, 1.235), (.132, .868), (.17, .43), 8, [(0, 0, 0), (.004, .005, -.004), (0, 0, 0)])
    box(p, "s2", "splitter-2", "perf", 3.2, (.015, 1.235), (.132, .868), (-.17, .07), 8, [(0, 0, 0), (-.004, -.005, -.003), (0, 0, 0)])
    box(p, "s1", "splitter-1", "perf", 3.3, (.015, 1.235), (.132, .868), (-.44, -.26), 8, [(0, 0, 0), (.003, .004, -.004), (0, 0, 0)])
    p.cloud("s1-wool", "splitter-1", "wool", 3.6, (.99, .4, -.445, .07, .006), (1.01, .56, -.445, .13, .006), (.98, .69, -.445, .05, .006))
    box(p, "side-left", C, "zinc", 2.6, (0, 1.25), (.1, .9), (.47, .5), 8, [(0, 0, 0), (.005, 0, -.004), (0, 0, 0)])
    box(p, "side-right", C, "zinc", 6, (0, 1.25), (.1, .9), (-.5, -.47), 8, [(0, 0, 0), (-.006, 0, -.004), (.005, 0, -.003), (0, 0, 0)])
    box(p, "top", C, "zinc", 7, (0, 1.25), (.87, .9), (-.5, .5), 8, [(0, 0, 0), (.004, 0, -.003)])
    frame(p, "flange-front", "zinc", 8, 1.23, .51, .09, .91, .02, .045, (.07, .05, -.06, -.04))
    p.cloud("nose-2", "splitter-2", "perf2", 8.5, (1.24, .15, .0, .016, .04), (1.24, .42, .015, .016, .05), (1.24, .7, .005, .016, .024))
    p.cloud("nose-4", "splitter-4", "perf2", 8.5, (1.24, .15, .35, .016, .06), (1.24, .3, .37, .016, .045), (1.24, .46, .385, .016, .02))
    p.cloud("side-shade", C, "zinc2", 6.5, (1.0, .13, -.512, .19, .012), (.98, .19, -.512, .22, .012), (1.03, .27, -.512, .17, .012), (1.09, .37, -.512, .115, .012), (1.14, .48, -.512, .07, .012), (1.175, .6, -.512, .04, .012), (1.19, .68, -.512, .02, .012))
    p.branch("top-shade", C, "zinc2", 9.2, (.8, .876, -.44, .01), (1.1, .868, -.4, .034), (1.17, .87, -.2, .03), (1.165, .878, .05, .01))
    p.branch("dust-0", C, "zinc2", 7, (.1, .14, -.508, .006), (.4, .15, -.508, .016), (.7, .138, -.508, .007))
    p.branch("dust-top", C, "zinc2", 9.3, (.44, .895, -.3, .006), (.46, .89, -.1, .016), (.445, .895, .1, .006))
    p.branch("arrow", C, "arrow", 6.8, (.45, .5, -.508, .008), (.65, .506, -.508, .014), (.85, .5, -.508, .008))
    for i, (x, w) in enumerate(((.2, -.4), (.2, .4), (1.05, -.4), (1.05, .4))):
        p.dab("lug-%d" % i, C, "zinc2", 9, (x - .003 * i, .9, w), (.035, .05, .016))
    p.dab("rust-corner", C, "rust", 8.6, (1.232, .11, -.48), (.028, .06, .055))
    p.branch("tape", C, "tape", 9.5, (1.256, .912, -.4, .006), (1.256, .908, -.24, .01), (1.256, .913, -.08, .006))
    pool(p, {"s1", "s2", "s4", "s1-wool", "nose-2", "nose-4", "side-shade", "top-shade", "dust-0", "dust-top", "arrow", "rust-corner", "tape", "lug-0", "lug-1", "lug-2", "lug-3"})
    hide(p, E_, {"bottom", "top", "side-left", "s2", "s4", "nose-2", "nose-4", "lug-1", "lug-3", "tape", "dust-top", "side-shade"})
    hide(p, F_, {"bottom", "top", "side-left", "side-right", "bearer-0", "lug-0", "lug-1", "side-shade", "top-shade", "dust-0", "dust-top", "arrow", "s1-wool", "nose-2", "nose-4"})
    hide(p, P_, {"bottom", "side-left", "side-right", "side-shade", "dust-0", "arrow", "s1-wool", "nose-2", "nose-4"})
    under = [(.015, .115, K), (1.235, .113, K), (1.24, .5), (1.235, .885, K), (.6, .89), (.015, .886, K)]
    s.glaze(E_, "under-0", C, under, "paper", .95, 5)
    s.glaze(E_, "under-1", C, under, "paper", .95, 5.1)
    s.glaze(E_, "side-touch", C, [(.8, .13), (1.0, .122), (1.215, .13, K), (1.22, .42), (1.21, .7), (1.15, .52), (1.05, .34), (.9, .22)], "neutral-tint", .62, 6.5)
    s.glaze(F_, "nose-touch-2", "splitter-2", [(-.01, .15), (.06, .147, K), (.063, .45), (.055, .72), (.03, .5), (.005, .3)], "neutral-tint", .65, 8.5)
    s.glaze(F_, "nose-touch-4", "splitter-4", [(.3, .15), (.42, .147, K), (.424, .36), (.41, .48), (.37, .3)], "neutral-tint", .65, 8.5)
    s.glaze(E_, "arrow-head", C, [(.78, .55, K), (.885, .5, K), (.785, .45, K), (.835, .5)], "ultramarine", .7, 6.9)
    s.glaze(E_, "type-plate", C, [(.2, .7, K), (.3, .702, K), (.298, .762, K), (.202, .76, K)], "paper", .9, 6.9)
    s.pencil(E_, "plate-edge", C, [(.2, .762), (.2, .7), (.3, .702)], 7.5)
    s.pencil(E_, "seam", C, [(.04, .872), (.6, .866), (1.2, .871)], 7.5)
    s.glaze(E_, "cool", C, [(.5, .118), (1.2, .116, K), (1.21, .21), (.85, .15)], "shadow-blue", .75, 6.6)
    s.glaze(E_, "grain", ROOT, [(.94, .01), (.992, .008, K), (.994, .07), (.968, .035)], "burnt-sienna", .65, 1.5)
    s.pencil(F_, "chamfer-0", "splitter-1", [(-.42, .15), (-.415, .5), (-.42, .84)], 8.4)
    s.pencil(F_, "chamfer-1", "splitter-2", [(-.15, .15), (-.146, .45), (-.152, .8)], 8.4)
    s.glaze(F_, "duct-cool", C, [(-.47, .865), (.47, .865, K), (.472, .78), (0, .82), (-.472, .84)], "shadow-blue", .75, 8.7)
    s.glaze(F_, "rust-front", C, [(-.53, .075), (-.46, .078), (-.44, .13), (-.5, .17), (-.528, .13)], "burnt-sienna", .65, 8.9)
    s.glaze(F_, "bearer-shade", ROOT, [(.1, .014), (.58, .012, K), (.585, .06), (.35, .04)], "burnt-sienna", .65, 1.5)
    s.pencil(P_, "seam", C, [(.03, -.47), (.6, -.465), (1.22, -.471)], 7.5)
    s.ground(E_, "ground", ROOT, [(-.15, 0), (.6, .01), (1.45, 0), (1.5, -.03), (.6, -.05), (-.12, -.04)])
    s.ground(F_, "ground", ROOT, [(-.74, 0), (0, .01), (.78, 0), (.8, -.03), (.1, -.05), (-.66, -.04)])
    s.ground(P_, "ground", ROOT, [(1.0, -.64), (1.32, -.62), (1.5, -.6), (1.4, -.8), (1.08, -.78)])


def s200(p):
    s = p.s
    box(p, "bearer-0", ROOT, "wood", 1, (.25, .35), (0, .1), (-.6, .6), 10, [(0, 0, 0), (.005, 0, 0)])
    box(p, "bearer-1", ROOT, "wood", 1.1, (.9, 1.0), (0, .1), (-.6, .6), 10, [(-.004, 0, 0), (.003, 0, 0)])
    box(p, "bottom", C, "zinc", 2, (0, 1.25), (.1, .16), (-.53, .53), 8, [(0, 0, 0), (.006, 0, -.005)])
    box(p, "s3", "splitter-3", "perf", 3.1, (.02, 1.23), (.162, .868), (-.04, .38), 8, [(0, 0, 0), (.006, .008, -.006), (0, 0, 0)])
    box(p, "s1", "splitter-1", "perf", 3.3, (.02, 1.23), (.162, .868), (-.42, -.2), 8, [(0, 0, 0), (-.005, .006, -.005), (0, 0, 0)])
    box(p, "side-left", C, "zinc", 2.6, (0, 1.25), (.1, .93), (.47, .53), 8, [(0, 0, 0), (.006, 0, -.005), (0, 0, 0)])
    box(p, "side-right", C, "zinc", 6, (0, 1.25), (.1, .93), (-.53, -.47), 8, [(0, 0, 0), (-.008, 0, -.006), (.006, 0, -.004), (0, 0, 0)])
    box(p, "top", C, "zinc", 7, (0, 1.25), (.87, .93), (-.53, .53), 8, [(0, 0, 0), (.006, 0, -.005)])
    p.cloud("nose", "splitter-3", "perf2", 8.5, (1.235, .18, .2, .03, .15), (1.235, .36, .25, .03, .11), (1.235, .56, .3, .03, .045))
    p.cloud("side-shade", C, "zinc2", 6.5, (1.02, .14, -.548, .17, .018), (1.0, .22, -.548, .19, .018), (1.06, .33, -.548, .14, .018), (1.12, .45, -.548, .085, .018), (1.17, .58, -.548, .04, .018))
    p.branch("top-shade", C, "zinc2", 9.2, (.85, .905, -.44, .02), (1.12, .9, -.4, .05), (1.17, .905, -.15, .025))
    for i, (x, w) in enumerate(((.2, -.4), (.2, .4), (1.05, -.4), (1.05, .4))):
        p.dab("lug-%d" % i, C, "zinc2", 9, (x, .925, w), (.04, .03, .03))
    p.dab("rust-corner", C, "rust", 8.6, (1.22, .13, -.5), (.05, .07, .07))
    pool(p, {"s1", "s3", "nose", "side-shade", "top-shade", "rust-corner", "lug-0", "lug-1", "lug-2", "lug-3", "bearer-0", "bearer-1"})
    hide(p, E_, {"bottom", "top", "side-left", "s3", "nose", "lug-1", "lug-3", "side-shade"})
    hide(p, F_, {"bottom", "top", "side-left", "side-right", "bearer-0", "lug-0", "lug-1", "side-shade", "top-shade", "nose"})
    hide(p, P_, {"bottom", "side-left", "side-right", "side-shade", "nose"})
    under = [(.02, .12, K), (1.23, .118, K), (1.235, .5), (1.23, .91, K), (.02, .912, K)]
    s.glaze(E_, "under-0", C, under, "paper", .95, 5)
    s.glaze(E_, "under-1", C, under, "paper", .95, 5.1)
    s.glaze(E_, "side-touch", C, [(.82, .14), (1.21, .13, K), (1.22, .62), (1.13, .42), (.98, .25)], "neutral-tint", .62, 6.5)
    s.glaze(F_, "nose-touch", "splitter-3", [(.1, .18), (.36, .172, K), (.37, .5), (.32, .62), (.24, .4)], "neutral-tint", .65, 8.5)
    s.wash(F_, "casing-ring", C, [(-.53, .1, K), (0, .104), (.53, .1, K), (.526, .5), (.53, .93, K), (0, .926), (-.53, .93, K), (-.526, .5)], "ultramarine-pale", .85, 2.2,
           holes=[[(-.47, .16, K), (0, .164), (.47, .16, K), (.466, .5), (.47, .87, K), (0, .866), (-.47, .87, K), (-.466, .5)]])
    s.ground(E_, "ground", ROOT, [(-.2, 0), (.6, .015), (1.5, 0), (1.55, -.06), (.6, -.1), (-.15, -.08)])
    s.ground(F_, "ground", ROOT, [(-.78, 0), (0, .015), (.82, 0), (.85, -.06), (.1, -.1), (-.7, -.08)])
    s.ground(P_, "ground", ROOT, [(1.0, -.65), (1.35, -.62), (1.55, -.62), (1.42, -.85), (1.1, -.82)])


def s500(p):
    s = p.s
    box(p, "bearer-0", ROOT, "wood", 1, (.23, .38), (0, .1), (-.6, .6), 10, [(0, 0, 0), (.006, 0, 0)])
    box(p, "bearer-1", ROOT, "wood", 1.1, (.88, 1.02), (0, .1), (-.6, .6), 10, [(.005, 0, 0), (-.004, 0, 0)])
    box(p, "block", C, "zinc", 6, (0, 1.25), (.1, .94), (-.53, .53), 6, [(0, 0, 0), (.012, .008, -.01), (-.008, -.006, -.006), (0, 0, 0)])
    box(p, "s1", "splitter-1", "perf", 3.3, (.03, 1.3), (.17, .86), (-.45, -.17), 6, [(0, 0, 0), (.008, .01, -.008), (0, 0, 0)])
    p.cloud("end-drop", C, "perf2", 8.5, (1.27, .16, .16, .04, .16), (1.27, .34, .24, .04, .2), (1.27, .56, .33, .04, .09))
    p.cloud("side-shade", C, "zinc2", 6.5, (1.0, .15, -.56, .2, .03), (.93, .36, -.56, .27, .03), (1.1, .6, -.56, .1, .03))
    pool(p, {"s1", "end-drop", "side-shade", "bearer-0", "bearer-1"})
    hide(p, E_, {"side-shade"})
    hide(p, F_, {"bearer-0", "s1", "end-drop", "side-shade"})
    hide(p, P_, {"end-drop", "side-shade"})
    s.glaze(E_, "drop", C, [(.75, .14), (1.2, .135, K), (1.21, .45), (1.05, .4), (.9, .25)], "neutral-tint", .62, 6.5)
    s.glaze(F_, "s1-nose", "splitter-1", [(-.45, .17), (-.17, .168), (-.165, .5), (-.17, .86), (-.45, .862), (-.455, .5)], "neutral-tint-pale", .85, 8)
    s.glaze(F_, "drop", C, [(.1, .14), (.45, .135, K), (.47, .4), (.36, .5), (.22, .36)], "neutral-tint", .62, 8.5)
    s.glaze(P_, "drop", C, [(.85, -.48), (1.2, -.47, K), (1.21, -.1), (1.1, -.3), (.95, -.4)], "neutral-tint", .62, 8.5)
    s.glaze(E_, "under", C, [(.03, .13, K), (1.22, .128, K), (1.225, .5), (1.22, .91, K), (.03, .912, K)], "paper", .95, 5)
    s.ground(E_, "ground", ROOT, [(-.25, 0), (.6, .03), (1.6, 0), (1.3, -.2), (-.1, -.18)])
    s.ground(F_, "ground", ROOT, [(-.85, 0), (0, .03), (.9, 0), (.6, -.2), (-.6, -.18)])
    s.ground(P_, "ground", ROOT, [(1.0, -.68), (1.5, -.64), (1.75, -.75), (1.5, -1.0), (1.1, -.95)])


SHEETS = [
    (50, s50,
     [("Pale ultramarine duct with one swayed neutral touch low on the outflow side, four line-less grey splitter strokes between five slits of bare paper, flange frames as single brush lines.",
       "Heller Ultramarinkanal mit einem geschwungenen Neutraltupfer unten zur Austrittsseite, vier linienlose graue Kulissenstriche zwischen fünf Schlitzen aus blankem Papier, Flanschrahmen als einzelne Pinsellinien."),
      ("Sheet painted 16 mm thick, flange frame 30 mm, splitters 170 mm so the slits stay open, lugs 60 x 50 mm.",
       "Blech 16 mm dick gemalt, Flanschrahmen 30 mm, Kulissen 170 mm, damit die Schlitze offen bleiben, Ösen 60 x 50 mm."),
      ("Perforation as granulation on the pulled splitter only, chamfers as one pencil stroke per nose, corner pieces as four short strokes.",
       "Lochung nur als Granulation auf der gezogenen Kulisse, Fasen als ein Bleistiftstrich je Nase, Eckwinkel als vier kurze Striche."),
      ("Rivets, guide rails, plate lettering lines beyond two, lock-seam fold.", "Nieten, Führungsschienen, weitere Schildzeilen, Falz des Pittsburghfalzes.")],
     [("Hollow duct of four thin soft panels, four splitter bodies on their own bones, neutral lens proud by 12 mm on the right side panel, dust and arrow as thin brush tubes.",
       "Hohler Kanal aus vier dünnen weichen Tafeln, vier Kulissenkörper an eigenen Knochen, Neutrallinse 12 mm vor der rechten Seitentafel, Staub und Pfeil als dünne Pinselröhren."),
      ("Panels 16 mm, nose touches proud by 10 mm, tape remnants 10 to 14 mm thick.", "Tafeln 16 mm, Nasentupfer 10 mm vorstehend, Dichtbandreste 10 bis 14 mm dick."),
      ("Flange frames are closed tubes, lugs half ellipsoids, the wool tear one thin ochre shell.", "Flanschrahmen als geschlossene Röhren, Ösen als halbe Ellipsoide, der Wollriss als dünne ockerfarbene Schale."),
      ("Ground wash, pencil details, paper lights.", "Bodenlavierung, Bleistiftdetails, Papierlichter.")]),
    (100, s100,
     [("Three wider splitter strokes instead of four, one neutral touch on the side, one dust streak low and one on top, the arrow as one ultramarine stroke.",
       "Drei breitere Kulissenstriche statt vier, ein Neutraltupfer auf der Seite, eine Staubfahne unten und eine oben, der Pfeil als ein Ultramarinstrich."),
      ("Sheet 30 mm, front flange 40 mm, strokes 180 to 260 mm.", "Blech 30 mm, vorderer Flansch 40 mm, Striche 180 bis 260 mm."),
      ("Rear flange merges into the side wash, type plate is a paper patch with an open pencil corner.", "Hinterer Flansch geht in der Seitenlavierung auf, Typenschild als Papierfleck mit offener Bleistiftecke."),
      ("Corner pieces, tape remnants but one, bearer grain, white rust.", "Eckwinkel, Dichtbandreste bis auf einen, Holzmaserung, Weissrost.")],
     [("Four 30 mm panels, three splitter bodies, two nose touches of different height, side lens proud by 24 mm.",
       "Vier 30-mm-Tafeln, drei Kulissenkörper, zwei verschieden hohe Nasentupfer, Seitenlinse 24 mm vorstehend."),
      ("Lugs 70 x 50 x 32 mm, dust tubes up to 32 mm.", "Ösen 70 x 50 x 32 mm, Staubröhren bis 32 mm."),
      ("Splitters 2 and 3 are one body on splitter-2.", "Kulissen 2 und 3 sind ein Körper an splitter-2."),
      ("Rear flange, type plate, arrow head.", "Hinterer Flansch, Typenschild, Pfeilspitze.")]),
    (200, s200,
     [("One wash per mass: duct side, top, front ring; two broad splitter strokes, one loose neutral touch, one rust dot at the outflow corner.",
       "Eine Lavierung je Masse: Kanalseite, Decke, Frontring; zwei breite Kulissenstriche, ein loser Neutraltupfer, ein Rostpunkt an der Austrittsecke."),
      ("Sheet 60 mm (0.3 mm on paper), strokes 220 and 420 mm.", "Blech 60 mm (0,3 mm auf dem Papier), Striche 220 und 420 mm."),
      ("Flanges merge into the panels, bearers and lugs are line-less touches.", "Flansche gehen in den Tafeln auf, Kanthölzer und Ösen sind linienlose Tupfer."),
      ("All pencil details, dust streaks, tape, plate, flow arrow.", "Alle Bleistiftdetails, Staubfahnen, Dichtband, Schild, Strömungspfeil.")],
     [("Four 60 mm panels round two splitter bodies, one nose touch, one side lens proud by 36 mm.", "Vier 60-mm-Tafeln um zwei Kulissenkörper, ein Nasentupfer, eine Seitenlinse 36 mm vorstehend."),
      ("Lugs as 80 mm drops.", "Ösen als 80-mm-Tropfen."),
      ("Splitters 2 to 4 are one body on splitter-3.", "Kulissen 2 bis 4 sind ein Körper an splitter-3."),
      ("Ground wash.", "Bodenlavierung.")]),
    (500, s500,
     [("A pale blue blot on two warm dashes with one grey splitter stroke and one dark drop low on the shadow side.",
       "Ein hellblauer Fleck auf zwei warmen Strichen mit einem grauen Kulissenstrich und einem dunklen Tropfen unten auf der Schattenseite."),
      ("Block 1.25 x 1.06 x 0.84 m, bearers 150 mm.", "Block 1,25 x 1,06 x 0,84 m, Kanthölzer 150 mm."),
      ("Only the block carries the pencil.", "Nur der Block trägt den Bleistift."),
      ("Lugs, flanges, slits, every trace.", "Ösen, Flansche, Schlitze, alle Spuren.")],
     [("One soft block, the pulled splitter as its own body standing 50 mm proud of the outflow end, two neutral lenses.",
       "Ein weicher Block, die ziehbare Kulisse als eigener Körper 50 mm vor dem Austrittsende, zwei Neutrallinsen."),
      ("Lenses 60 to 80 mm thick.", "Linsen 60 bis 80 mm dick."),
      ("Splitters 2 to 4 are the end drop.", "Kulissen 2 bis 4 sind der Tropfen am Ende."),
      ("Hollow duct, lugs.", "Hohler Kanal, Ösen.")])]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
