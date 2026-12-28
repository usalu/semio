"""🧈 Three sticks of sunflower butter under cream lids, stacked askew on a green slope, each turned 15 degrees more; one fat cherry pipe is the rail of the terrace between them and rises in one bend to the belly of the top stick."""
import sys
from house_kit import House, soft

M, m = (-4.085, -2.797), 15.0
T, t = (-5.754, -5.268), 30.0
WIDTH = {"middle": 6.04, "top": 6.01}


def build(scale):
    k = House("stacked-box-house", scale)
    k.inner, k.boards = ("ink", "partition"), ("shade", "screed")
    P, bar, blob, pane, pick = k.pillow, k.bar, k.blob, k.pane, k.pick
    rich, toy, mid, far = scale == 50, scale <= 100, scale <= 200, scale == 500
    c = k.soft
    g = pick(0.07, 0.085, 0.12, 0)
    out = pick(0.12, 0.14, 0.18, 0.28)

    def light(id, box, bone, wall, side, a, b, y0, y1, swatch="sky", mat="triple-glazing", role="glazing"):
        """One leaf in a real opening of a turned box: `side` south or north (a to b along the box) or west or east (a to b across it), painted right after the wall it stands in."""
        o, yaw, w = (M, m, WIDTH["middle"]) if box == "middle" else (T, t, WIDTH["top"])
        end = {"middle": 17.1, "top": 16.6}[box]
        d0, d1 = k.reveal + k.leaf, k.reveal + 2 * k.leaf
        k.part = "drawn"
        if side in ("south", "north"):
            across = (d0, d1) if side == "south" else (w - d1, w - d0)
            rows = soft([(a, y0, y1, *across), (b, y0, y1, *across)], pick(0.12, 0.14, 0.2, 0.3))
        else:
            rows = soft([(s_, y0, y1, a, b) for s_ in ((d0, d1) if side == "west" else (end - d1, end - d0))], 0.06)
        k.turned(id, bone, swatch, mat, o, yaw, rows, e=5, role=role)
        k.part = "both"
        spot = lambda s_, w_: k.spot(o, yaw, s_, w_)[::2]
        p, q, r = {"south": (spot(a, 0), spot(b, 0), spot(a, -1)), "north": (spot(a, w), spot(b, w), spot(a, w + 1)), "west": (spot(0, a), spot(0, b), spot(-1, a)), "east": (spot(end, a), spot(end, b), spot(end + 1, a))}[side]
        k.leaves.append((id, bone, swatch, mat, role, p, q, (r[0] - p[0], r[1] - p[1]), (y0, y1)))
        lo, hi = k.box[id]
        front, back = k.box[wall][0][2], k.box[wall][1][0]
        k.near[id] = {"e": lo[2] - front + 0.05} if side == "west" else {"f": back - hi[0] + 0.05} if side == "east" else {"e": lo[2] - front + 0.05, "f": back - hi[0] + 0.05} if side == "south" else {}

    # one hill: front slope, level garden across the plot, bank beside the house, forecourt and rise behind; cocoa body under a green skin
    line = ((-21, -3.9), (-16.33, -3.05), (-2, -3.05), (4, 0.0), (6.5, 0.0), (14, 1.5))
    k.wedge("soil", "site", "shade", "soil", soft([(z, -15, 17, -5.35, y - 0.3) for z, y in line], c), None, e=26, role="ground")
    k.wedge("lawn", "site", "grass", "lawn", soft([(z, -15, 17, y - 0.5, y) for z, y in line], 0.2), None, e=26, role="ground")
    k.back = {"e": ("soil", "lawn", "forecourt")}
    k.sunk = ("pool-water",)
    if mid:
        P("forecourt", "site", "cream", "paving", (-14.8, 16.8), (-0.25, 0.12), (4.0, 6.5), role="ground")
    if toy:
        P("terrace-paving", "site", "cream", "paving", (-7.6, 7.6), (-3.4, -2.97), (-13.7, -2.0), e=8, role="ground")

    # kitchen terrace west of the house behind its retaining wall, garden stair with guard east of it
    P("retaining-wall", "site", "cream", "concrete", (-10.2, -7.0), (-3.3, 0.14), (-2.0, 4.0), e=8)
    if rich:
        for j in range(6):
            P("garden-step-%d" % j, "site", "cream", "concrete", (8.65, 10.15), (-3.3 + 0.5 * j, -2.62 + 0.54 * j), (-2.05 + j, -0.9 + j if j < 5 else 4.0), e=6)
    else:
        k.wedge("garden-stair", "site", "cream", "concrete", soft([(-2.0, 8.65, 10.15, -3.3, -2.85), (4.0, 8.65, 10.15, -0.3, 0.2)], 0.15))
    if rich:
        P("kitchen-guard", "site", "sky", "glass", (-10.1, -7.1), (0.1, 1.1), (-1.98, -1.82), along="z", role="glazing")
        k.pipe("garden-stair-guard", "site", "shade", "steel", [(10.05, -2.9, -1.9), (10.05, -1.9, -1.9), (10.05, 1.1, 3.9), (10.05, 0.1, 3.9)], g, steps=3)

    # 10 m pool parallel to the bottom box
    if mid:
        P("pool-shell", "site", "cream", "concrete", (-6.95, 3.95), (-4.85, -2.9), (-12.95, -8.05), e=8)
        k.bury("pool-shell")
    P("pool-water", "pool-water", "sky", "water", (-6.5, 3.5), (-3.75, -2.84), (-12.5, -8.5), e=8, role="ground")

    # larch veranda with its askew edge
    k.prism("veranda", "site", "shade", "larch", soft([(-7, -3.05, pick(-2.72, -2.7, -2.66, -2.55), -8, -2), (7, -3.05, pick(-2.72, -2.7, -2.66, -2.55), -4.25, -2)], 0.15))
    if rich:
        bar("veranda-step", "site", "shade", "larch", (-6.9, -2.97, -7.8), (6.5, -2.97, -4.5), 0.13)

    # garden level: a butter box in the slope with the sliding glass front of the hobby room, the hall door and the laundry window
    VALLEY, BACK = ("z", -5.0, -1), ("z", 4.0, 1)
    CELLAR = ("z", -2.0, -1)
    P("cellar", "house", "sunflower", "skin", (-7, 7), (-3.15, 0.0), (-2, 4), e=9)
    if mid:
        pane("cellar-glass-west", "house", CELLAR, (-6.1, -4.6), (-2.72, -0.4))
        pane("cellar-glass-east", "house", CELLAR, (-3.4, -1.9), (-2.72, -0.4))
    pane("slider", "slider", CELLAR, (-4.7, -3.3), (-2.72, -0.4), proud=pick(0.25, 0.28, 0.35, 0.45), sunk=pick(-0.04, -0.04, -0.04, 0.1))
    if toy:
        pane("cellar-window", "house", CELLAR, (4.5, 6.1), (-1.85, -0.45))
        pane("cellar-door", "house", CELLAR, (1.6, 2.7), (-2.72, -0.4), "cherry", "frame", role="body")
    if rich:
        pane("cellar-wc-window", "house", CELLAR, (-0.75, 0.05), (-1.55, -0.45))

    # ground-floor box: 3 m over the veranda, glazed to the valley, one small window for the table and one for the sofa in its ends
    low = (-7, 7, -0.25, 3.15)
    k.wedge("ground-box", "house", "sunflower", "skin", soft([(-2, *low), (4, *low)], c, start=False), e=9)
    k.wedge("ground-nose", "valley-cantilever", "sunflower", "skin", soft([(-5, *low), (-2, *low)], c, end=False), e=9)
    lid = (-7.18, 7.18, 3.0, pick(3.48, 3.48, 3.52, 3.6))
    k.wedge("ground-lid", "house", "cream", "aluminium", soft([(-2, *lid), (4.18, *lid)], 0.25, start=False), e=8)
    k.wedge("ground-lid-nose", "valley-cantilever", "cream", "aluminium", soft([(-5.18, *lid), (-2, *lid)], 0.25, end=False), e=8)
    pane("ground-glass-dining", "valley-cantilever", VALLEY, (-6.5, -1.35), (0.25, 2.7), proud=out)
    pane("ground-glass-living", "valley-cantilever", VALLEY, (-0.95, 6.5), (0.25, 2.7), proud=out)
    h = pick(0.03, 0.06, 0.15, 0.3)
    pane("ground-window-dining", "valley-cantilever", ("x", -7.0, -1), (-4.0 - h, -3.4 + h), (0.95 - h, 1.55 + h), proud=out, e=4)
    pane("ground-window-living", "valley-cantilever", ("x", 7.0, 1), (-4.0 - h, -3.4 + h), (0.95 - h, 1.55 + h), proud=out, e=4)
    if mid:
        pane("ground-door", "house", BACK, (3.4, 4.5), (0.15, 2.4), "cherry", "frame", role="body")
        pane("ground-window-kitchen", "house", BACK, (-5.7, -3.3), (1.2, 2.4))
    if rich:
        pane("ground-window-wc", "house", BACK, (5.75, 6.45), (1.3, 2.4))
    if toy:
        pane("ground-kitchen-door", "house", ("x", -7.0, -1), (0.65, 1.65), (0.15, 2.4))

    # middle box, turned 15 degrees, 5 m to the east as two storey-high bridge walls with a loggia between them
    mid_y = (2.9, 6.3)
    full = (*mid_y, 0.0, 6.04)
    k.turned("middle-box", "house", "sunflower", "skin", M, m, soft([(0, *full), (12.1, *full)], c, end=False), e=9)
    if toy:
        core = (2.95, 6.25, 0.2, 5.84)
        k.turned("middle-nose", "east-cantilever", "sunflower", "skin", M, m, [(12.1, *core), (15.6, *core)], e=9)
        k.turned("middle-wall-south", "east-cantilever", "sunflower", "skin", M, m, soft([(12.1, *mid_y, 0.0, 0.42), (17.1, *mid_y, 0.0, 0.42)], 0.15, start=False), e=6)
        k.turned("middle-wall-north", "east-cantilever", "sunflower", "skin", M, m, soft([(12.1, *mid_y, 5.62, 6.04), (17.1, *mid_y, 5.62, 6.04)], 0.15, start=False), e=6)
        k.turned("middle-loggia-floor", "east-cantilever", "sunflower", "skin", M, m, soft([(15.5, 2.9, 3.3, 0.05, 5.99), (17.1, 2.9, 3.3, 0.05, 5.99)], 0.15, start=False), e=6)
        k.turned("middle-loggia-head", "east-cantilever", "sunflower", "skin", M, m, soft([(15.5, 5.95, 6.3, 0.05, 5.99), (17.1, 5.95, 6.3, 0.05, 5.99)], 0.15, start=False), e=6)
        for j, (w0, w1) in enumerate(((0.42, 2.6), (2.62, 4.6), (4.62, 5.62))):
            k.turned("middle-loggia-glass-%d" % j, "east-cantilever", "sky", "triple-glazing", M, m, soft([(15.55, 3.3, 5.95, w0, w1), (15.75, 3.3, 5.95, w0, w1)], 0.08), e=5, role="glazing")
        k.turned("middle-loggia-railing", "east-cantilever", "sky", "glass", M, m, soft([(16.75, 3.3, 4.35, 0.4, 5.64), (16.93, 3.3, 4.35, 0.4, 5.64)], 0.07), e=6, role="glazing")
    else:
        k.turned("middle-nose", "east-cantilever", "sunflower", "skin", M, m, soft([(12.1, *full), (17.1, *full)], c, start=False), e=9)
        light("middle-loggia-glass", "middle", "east-cantilever", "middle-nose", "east", 0.6, 5.44, 3.4, 5.85)
    lidm = (6.1, pick(6.6, 6.6, 6.64, 6.72), -0.18, 6.22)
    k.turned("middle-lid", "house", "cream", "aluminium", M, m, soft([(-0.18, *lidm), (12.1, *lidm)], 0.25, end=False), e=8)
    k.turned("middle-lid-nose", "east-cantilever", "cream", "aluminium", M, m, soft([(12.1, *lidm), (17.28, *lidm)], 0.25, start=False), e=8)

    # top box, turned 30 degrees, 4.1 m to the west
    top = (6.0, 9.5, 0.0, 6.01)
    k.turned("top-nose", "west-cantilever", "sunflower", "skin", T, t, soft([(0, *top), (4.1, *top)], c, end=False), e=9)
    k.turned("top-box", "house", "sunflower", "skin", T, t, soft([(4.1, *top), (16.6, *top)], c, start=False), e=9)
    lidt = (9.35, pick(9.9, 9.9, 9.95, 10.05), -0.18, 6.19)
    k.turned("top-lid-nose", "west-cantilever", "cream", "aluminium", T, t, soft([(-0.18, *lidt), (4.1, *lidt)], 0.25, end=False), e=8)
    k.turned("top-lid", "house", "cream", "aluminium", T, t, soft([(4.1, *lidt), (16.78, *lidt)], 0.25, start=False), e=8)

    # glazed ends: bedroom to the west, guest room to the east, the terrace door of the first child
    light("top-west-glass", "top", "west-cantilever", "top-nose", "west", 0.8, 5.2, 6.4, 8.9)
    if toy:
        light("top-east-slider", "top", "house", "top-box", "east", 0.8, 3.75, 6.4, 8.9)
        light("top-east-glass", "top", "house", "top-box", "east", 3.77, 5.2, 6.4, 8.9)
    else:
        light("top-east-glass", "top", "house", "top-box", "east", 0.8, 5.2, 6.4, 8.9)
    if mid:
        light("middle-west-glass", "middle", "house", "middle-box", "west", 0.83, 3.63, 3.6, 5.8)

    # the few windows of the long walls, each for one place of its room; they grow with the scale, never in number
    nose = "middle-wall-%s" if toy else "middle-nose"
    for name, box, bone, wall, side, a, b, y0, y1, last in (
            ("middle-desk", "middle", "house", "middle-box", "south", 1.05, 1.65, 4.15, 4.75, 100), ("middle-terrace-door", "middle", "house", "middle-box", "south", 7.1, 8.1, 3.55, 5.6, 200),
            ("middle-shower", "middle", "house", "middle-box", "south", 9.25, 9.85, 4.45, 5.35, 100), ("middle-pillow", "middle", "east-cantilever", nose, "south", 13.8, 14.4, 4.35, 4.75, 500),
            ("middle-bench", "middle", "east-cantilever", nose, "south", 15.85, 16.45, 4.05, 4.65, 500), ("middle-bed", "middle", "house", "middle-box", "north", 1.1, 1.7, 4.35, 4.75, 50),
            ("middle-bath", "middle", "house", "middle-box", "north", 9.2, 9.8, 4.45, 5.35, 50), ("middle-desk-2", "middle", "east-cantilever", nose, "north", 13.9, 14.5, 4.15, 4.75, 200),
            ("middle-bench-2", "middle", "east-cantilever", nose, "north", 15.85, 16.45, 4.05, 4.65, 50), ("top-armchair", "top", "west-cantilever", "top-nose", "south", 1.65, 2.25, 7.15, 7.75, 500),
            ("top-bath", "top", "house", "top-box", "south", 5.1, 5.7, 7.55, 8.15, 200), ("top-hall", "top", "house", "top-box", "south", 10.6, 12.0, 7.25, 8.65, 500),
            ("top-dresser", "top", "house", "top-box", "north", 5.4, 6.4, 7.25, 8.45, 100), ("top-pillow", "top", "house", "top-box", "north", 14.4, 15.0, 7.45, 7.85, 50)):
        if scale <= last:
            q = 0.0 if name in ("top-hall", "middle-terrace-door") else h
            slip = 0.2 if far and "bench" in name else 0.0
            light(name, box, bone, wall % side if "%" in wall else wall, side, a - q - slip, b + q - slip, y0 - q, y1 + q)

    # the one violet pipe: from its plate on the middle box along the east and the valley edge of the terrace, then up in one bend to the belly of the top box
    r, y = pick(0.14, 0.17, 0.22, 0.32), pick(4.42, 4.42, 4.46, 4.55)
    k.line("pipe", "house", "cherry", "violet-steel", [(6.8, y, 0.25), (6.8, y, -4.8), (-5.34, y, -4.8), (-5.34, 6.15, -4.8)], pick(1.2, 1.2, 1.2, 1.25), r)
    if toy:
        k.prism("terrace-glass-valley", "house", "sky", "glass", soft([(-4.0, 3.42, 4.28, -4.87, -4.73), (5.5, 3.42, 4.28, -4.87, -4.73)], 0.12), e=6, role="glazing")
    if rich:
        k.wedge("terrace-glass-east", "house", "sky", "glass", soft([(-3.5, 6.73, 6.87, 3.42, 4.28), (0.0, 6.73, 6.87, 3.42, 4.28)], 0.12), e=6, role="glazing")
    if toy:
        k.turned("upper-terrace-glass-south", "house", "sky", "glass", M, m, soft([(6.3, 6.5, 7.5, 0.12, 0.28), (16.5, 6.5, 7.5, 0.12, 0.28)], 0.12), e=6, role="glazing")
        k.turned("upper-terrace-glass-east", "house", "sky", "glass", M, m, soft([(16.78, 6.5, 7.5, 0.5, 5.6), (16.94, 6.5, 7.5, 0.5, 5.6)], 0.07), e=6, role="glazing")

    # rooms: every wall is a shell with real openings round a dark room
    def plan(box, s0, s1):
        """The four plan corners of a piece of a turned box."""
        o, yaw, w = (M, m, WIDTH["middle"]) if box == "middle" else (T, t, WIDTH["top"])
        return [k.spot(o, yaw, s_, w_)[::2] for s_, w_ in ((s0, 0), (s1, 0), (s1, w), (s0, w))]

    k.hollow("cellar", (-7, 7), (-2, 4), (-3.15, 0.0), floor=-2.75, ceiling=-0.3, depth=0.56)
    k.hollow("ground-box", (-7, 7), (-2, 4), low[2:], seams="s", floor=0.12, soffit=True)
    k.hollow("ground-nose", (-7, 7), (-5, -2), low[2:], seams="n", floor=0.12, soffit=True)
    k.hollow("middle-box", corners=plan("middle", 0, 12.1), ys=mid_y, seams="e", floor=3.3, soffit=True)
    if toy:
        k.hollow("middle-nose", corners=plan("middle", 12.1, 15.65), ys=mid_y, seams="w", glazed="e", plates="sn", floor=3.3, soffit=True)
        a, b, c_, d = plan("middle", 12.1, 17.1)
        k.plate("middle-wall-south", a, b, mid_y)
        k.plate("middle-wall-north", c_, d, mid_y)
    else:
        k.hollow("middle-nose", corners=plan("middle", 12.1, 17.1), ys=mid_y, seams="w", floor=3.3, soffit=True)
    k.hollow("top-nose", corners=plan("top", 0, 4.1), ys=top[:2], seams="e", floor=6.38, soffit=True)
    k.hollow("top-box", corners=plan("top", 4.1, 16.6), ys=top[:2], seams="w", floor=6.38, soffit=True)

    # entrance side: the column under the middle box, the heat pump
    if mid:
        bar("entrance-column", "house", "cream", "concrete", (6.8, 0.1, 6.17), (6.8, 2.95, 6.17), pick(0.17, 0.19, 0.24, 0.3))
    if rich:
        P("heat-pump", "site", "sky", "steel-grey", (10.95, 12.25), (0.0, 1.15), (5.8, 6.5), e=3)
        blob("heat-pump-fan", "site", "ink", "steel-grey", (11.6, 0.6, 5.8), (0.34, 0.34, 0.06))
        P("loggia-bench", "east-cantilever", "cherry", "larch", (10.75, 11.35), (3.28, 3.75), (1.95, 3.1), along="z", e=4)
        for j, (x0, x1) in enumerate(((-5.9, -5.3), (-0.2, 0.4), (4.6, 5.2))):
            z, rank = k.on(VALLEY)
            bar("glint-%d" % j, "valley-cantilever", "cream", "triple-glazing", (x0, 1.7, z), (x1, 2.4, z), 0.07, role="glazing", near=rank)

    mm = lambda *v: round(2000 * pick(*v))
    k.publish(
        ("Three smooth sticks of sunflower butter under cream lids are stacked on a green slope, each turned 15 degrees more about one stair: the bottom one reaches 3 m over the larch veranda, the middle one 5 m east with a loggia, the top one 4 m west; their long walls carry a few small windows, each for a desk, a pillow, a bath or a bench, and one cherry pipe runs round the terrace as its rail and rises in one bend to the belly of the top stick; a 10 m pool brims on the garden terrace.", "Drei glatte Stücke Sonnenblumenbutter unter cremefarbenen Deckeln sind an einem grünen Hang gestapelt, jedes um 15 Grad weiter um eine Treppe gedreht: das untere ragt 3 m über die Lärchenveranda, das mittlere 5 m nach Osten mit einer Loggia, das obere 4 m nach Westen; ihre langen Wände tragen wenige kleine Fenster, jedes für einen Schreibtisch, ein Kissen, ein Bad oder eine Bank, und ein kirschrotes Rohr läuft als Geländer um die Terrasse und steigt in einem Bogen an den Bauch des oberen Stücks; ein 10-m-Becken schwappt auf der Gartenterrasse."),
        ("Every mass is a soap bar with soft corners and one smooth skin; the lids are swollen to %d mm, the pipe to %d mm; the slope is a green skin on a cocoa body." % (round(1000 * (lidt[1] - lidt[0])), mm(0.14, 0.17, 0.22, 0.32)), "Jede Masse ist ein Seifenstück mit weichen Ecken und einer glatten Haut; die Deckel sind auf %d mm geschwollen, das Rohr auf %d mm; der Hang ist eine grüne Haut auf kakaobraunem Körper." % (round(1000 * (lidt[1] - lidt[0])), mm(0.14, 0.17, 0.22, 0.32))),
        [("The concrete skins and their EPS core are one butter mass per box and bone; the loggia is a floor, a head, two bridge walls, three panes and a glass plate; the valley front is two bubbles, one per room.", "Die Betonschalen und ihr EPS-Kern sind eine Buttermasse je Kiste und Knochen; die Loggia ist ein Boden, ein Sturz, zwei Wandscheiben, drei Scheiben und eine Glasplatte; die Talfront sind zwei Blasen, eine je Raum."),
         ("The small windows of the hill side thinned to the desk and the dresser; bench, glints and veranda step are gone.", "Die kleinen Fenster der Hangseite auf Schreibtisch und Kommode ausgedünnt; Bank, Glanzlichter und Verandastufe fehlen."),
         ("The middle nose is one mass with a glass bubble at its end; the pipe is the whole terrace railing.", "Die mittlere Nase ist eine Masse mit einer Glasblase am Ende; das Rohr ist das ganze Terrassengeländer."),
         ("Three sticks with their lids and glazed ends, two swollen windows per long wall, the pipe with its two bends; the pool is its water.", "Drei Stücke mit Deckeln und verglasten Enden, zwei geschwollene Fenster je Längswand, das Rohr mit seinen zwei Bögen; das Becken ist sein Wasser.")],
        [("Frames, partitions, stairs, fittings except one bench, foundations, joists.", "Rahmen, Trennwände, Treppen, Einbauten bis auf eine Bank, Fundamente, Balken."),
         ("Glints, bench, heat pump, veranda step, the WC windows, garden steps as one wedge.", "Glanzlichter, Bank, Wärmepumpe, Verandastufe, die WC-Fenster, die Gartenstufen als ein Keil."),
         ("Loggia parts, terrace glass, terrace paving, stair handrail, cellar door and laundry window, the bath windows of the middle box.", "Loggiateile, Terrassenglas, Terrassenbelag, Treppenhandlauf, Kellertür und Waschküchenfenster, die Badfenster der mittleren Kiste."),
         ("Pool shell, forecourt, entrance side, cellar glass beside the slider, terrace doors.", "Beckenschale, Vorplatz, Eingangsseite, Kellerglas neben dem Schiebeflügel, Terrassentüren.")])


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
