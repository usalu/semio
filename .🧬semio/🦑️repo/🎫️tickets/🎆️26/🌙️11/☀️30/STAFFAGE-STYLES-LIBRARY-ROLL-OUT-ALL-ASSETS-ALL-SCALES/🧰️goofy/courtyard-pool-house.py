"""🍯 A cream U with honeycomb pressed into its walls hugs a courtyard pool under one fat honey lid; one cherry hose rings the roof balcony and comes down on both sides of its gate, and the east arm pokes over the water."""
import sys
from house_kit import House, soft

STREET, OUTER_WEST, WEST_END = ("x", 0.0, -1), ("z", -11.75, -1), ("x", 16.5, 1)
OUTER_EAST, COURT_WEST, COURT_BAR, COURT_EAST, TIP = ("z", 11.25, 1), ("z", -5.75, 1), ("x", 7.5, 1), ("z", 5.75, -1), ("x", 20.5, 1)

# strings of hexagons: per wall and scale the places along the wall, always between two openings
COMBS = {
    50: dict(size=(0.33, 0.5), rows=(1.42, 2.42, 3.42), street=(-11.05, -10.3, -9.55, -8.8, -8.05, -1.95, 3.55, 10.75), outer_west=(0.55, 3.38, 4.13, 12.0, 12.75, 13.5, 14.25, 15.0, 15.75), west_end=(-11.2, -6.3),
             outer_east=(0.5, 3.52), nose_east=(16.95, 17.7, 19.75), court_west=(11.75, 16.05), court_east=(11.75, 16.05), nose_court=(16.95, 17.7)),
    100: dict(size=(0.4, 0.75), rows=(1.66, 3.16), street=(-10.8, -9.6, -8.4, 3.55), outer_west=(3.75, 12.3, 13.5, 14.7), west_end=(-11.2,), outer_east=(3.5,), nose_east=(17.3, 19.75), court_west=(11.75,), court_east=(11.75,), nose_court=(17.3,)),
    200: dict(size=(0.6, 1.2), rows=(2.42,), street=(-9.6,), outer_west=(12.4, 14.4), west_end=(), outer_east=(), nose_east=(17.2,), court_west=(11.75,), court_east=(), nose_court=(17.2,)),
    500: dict(size=(0.95, 1.4), rows=(2.4,), street=(-10.2,), outer_west=(13.4,), west_end=(), outer_east=(), nose_east=(), court_west=(), court_east=(), nose_court=()),
}


def build(scale):
    k = House("courtyard-pool-house", scale)
    k.inner, k.boards = ("ink", "plaster"), ("shade", "screed")
    P, bar, blob, pane, pick = k.pillow, k.bar, k.blob, k.pane, k.pick
    rich, toy, mid, far = scale == 50, scale <= 100, scale <= 200, scale == 500

    # plot; the pool and the cellar sit in it
    P("soil", "site", "shade", "soil", (-7, 26), (-2.9, -0.3), (-16.75, 16.75), e=6, role="ground")
    P("lawn", "site", "grass", "lawn", (-7, 26), (-0.5, 0), (-16.75, 16.75), e=6, role="ground")
    if toy:
        P("path", "site", "cream", "paving", (-6.8, -0.1), (-0.15, 0.05), (-1, 1), role="ground")
    P("cellar", "house", "shade", "concrete", (0.2, 16.3), (-2.4, 0.5), (-11.55, -5.95), e=8)
    P("plinth-bar", "house", "shade", "skin", (0.2, 7.3), (-0.3, 0.6), (-11.5, 11.05), e=8)
    P("plinth-east", "house", "shade", "skin", (6.0, 16.5), (-0.3, 0.6), (5.95, 11.05), along="x", e=8, ends=(1, 0))
    P("pool-coping-court", "site", "cream", "stone", (11.5, 20.3), (-1.75, 0.1), (-1.8, 1.8), e=8)
    P("pool-coping-end", "site", "cream", "stone", (16.8, 20.3), (-1.75, 0.1), (-1.8, 10.85), e=8)
    k.bury("pool-coping-court", "pool-coping-end", "cellar", "plinth-bar", "plinth-east")
    k.sunk = ("pool-water-court", "pool-water-end")
    P("pool-water-court", "pool-water", "sky", "water", (11.9, 18.2), (-0.5, 0.17), (-1.4, 1.4), e=8)
    P("pool-water-end", "pool-water", "sky", "water", (17.2, 19.9), (-0.5, 0.17), (-1.4, 10.45), e=8)

    # the three cream arms; the west arm runs through to the street front
    lo, hi = 0.4, 4.1
    k.wedge("bar", "house", "cream", "skin", soft([(-11.75, 0, 7.5, lo, hi), (11.25, 0, 7.5, lo, hi)], 0.45), e=9)
    k.prism("west-arm", "house", "cream", "skin", soft([(3.0, lo, hi, -11.75, -5.75), (16.5, lo, hi, -11.75, -5.75)], 0.45, start=False), e=9)
    k.prism("east-arm", "house", "cream", "skin", [(3.0, lo, hi, 5.75, 11.25), (16.5, lo, hi, 5.75, 11.25)], e=9)
    if toy:
        k.prism("nose", "east-cantilever", "cream", "skin", [(16.5, lo + 0.05, hi - 0.05, 5.95, 11.05), (17.3, lo + 0.05, hi - 0.05, 5.95, 11.05)], e=9)
        P("loggia-floor", "east-cantilever", "cream", "skin", (17.2, 20.5), (lo, 0.9), (5.8, 11.2), along="x", ends=(0, 1), e=6)
        P("loggia-head", "east-cantilever", "cream", "skin", (17.2, 20.5), (3.68, hi), (5.8, 11.2), along="x", ends=(0, 1), e=6)
        P("bridge-wall-court", "east-cantilever", "cream", "skin", (16.5, 20.5), (lo, hi), (5.75, 6.15), along="x", ends=(0, 1), e=6)
        P("bridge-wall-east", "east-cantilever", "cream", "skin", (16.5, 20.5), (lo, hi), (10.85, 11.25), along="x", ends=(0, 1), e=6)
    else:
        k.prism("nose", "east-cantilever", "cream", "skin", soft([(16.5, lo, hi, 5.75, 11.25), (20.5, lo, hi, 5.75, 11.25)], 0.45, start=False), e=9)

    # the honey lid: it reaches 2 m over the veranda on the three court sides without a single column
    top, dip = pick(4.62, 4.62, 4.68, 4.78), pick(3.72, 3.72, 3.7, 3.65)
    k.wedge("roof-bar", "house", "sunflower", "roof-gravel", soft([(-12.0, -0.25, 9.6, dip, top), (11.5, -0.25, 9.6, dip, top)], 0.28), e=12)
    k.prism("roof-west", "house", "sunflower", "roof-gravel", soft([(8.3, dip, top, -12.0, -3.65), (16.75, dip, top, -12.0, -3.65)], 0.28, start=False), e=12)
    k.prism("roof-east", "house", "sunflower", "roof-gravel", [(8.3, dip, top, 3.65, 11.5), (15.9, dip, top, 3.65, 11.5), (16.4, dip + 0.05, top, 3.9, 11.5), (16.55, dip + 0.05, top, 5.5, 11.5)], e=12)
    k.prism("roof-nose", "east-cantilever", "sunflower", "roof-gravel", soft([(16.5, dip + 0.05, top, 5.5, 11.5), (20.75, dip + 0.05, top, 5.5, 11.5)], 0.28, start=False), e=12)
    if mid:
        k.prism("balcony-floor", "house", "cream", "roof-gravel", soft([(11.9, 4.4, top + 0.08, 6.3, 10.7), (19.95, 4.4, top + 0.08, 6.3, 10.7)], 0.3), e=8)

    # the honeycomb pressed into the skin
    comb = COMBS[scale]
    for wall, bone, face in (("street", "house", STREET), ("outer_west", "house", OUTER_WEST), ("west_end", "house", WEST_END), ("outer_east", "house", OUTER_EAST), ("nose_east", "east-cantilever", OUTER_EAST),
                             ("court_west", "house", COURT_WEST), ("court_east", "house", COURT_EAST), ("nose_court", "east-cantilever", COURT_EAST)):
        for j, at in enumerate(comb[wall]):
            k.hexagons("comb-%s-%d" % (wall.replace("_", "-"), j), bone, "sunflower", "skin", face, at, comb["rows"], comb["size"], neck=0.05)

    # larch veranda on the three inner faces, stepping down to the water; the morning terrace outside the dining room
    dw = pick(0, 0.4, 0.5, 0.8)
    P("deck-north", "site", "shade", "larch", (7.4, 9.5 + dw), (0, 0.9), (-5.85, 5.85), e=8)
    P("deck-west", "site", "shade", "larch", (9.0, 16.5), (0, 0.9), (-5.85, -3.75 + dw), e=8)
    P("deck-east", "site", "shade", "larch", (9.0, 16.5), (0, 0.9), (3.75 - dw, 5.85), e=8)
    if mid:
        P("deck-breakfast", "site", "shade", "larch", (3.5, 9.3), (0, 0.9), (11.15, 13.87), e=8)
    if rich:
        P("step-breakfast", "site", "shade", "larch", (2.6, 10.2), (0, 0.45), (11.2, 14.8), e=8)
        for name, y, a in (("step-a", 0.6, 0.55), ("step-b", 0.3, 1.1)):
            P(name + "-north", "site", "shade", "larch", (9.2, 9.5 + a), (0, y), (-3.95 + a, 3.95 - a), e=8)
            P(name + "-west", "site", "shade", "larch", (9.2, 16.5), (0, y), (-4.0, -3.75 + a), e=8)
            P(name + "-east", "site", "shade", "larch", (9.2, 16.5), (0, y), (3.75 - a, 4.0), e=8)

    # the one telemagenta pipe: up beside the gate, round the balcony, down on the other side of the gate; every bend alike
    r, y, c = pick(0.11, 0.14, 0.2, 0.3), pick(5.4, 5.42, 5.6, 5.9), pick(0.8, 0.8, 0.85, 0.95)
    k.line("pipe", "house", "cherry", "magenta-steel", [(15.25, 4.4, 11.1), (15.25, y, 11.1), (20.35, y, 11.1), (20.35, y, 5.9), (11.45, y, 5.9), (11.45, y, 11.1), (13.75, y, 11.1), (13.75, 4.4, 11.1)], c, r)
    if toy:
        k.prism("balcony-glass-court", "house", "sky", "safety-glass", soft([(12.3, top - 0.05, 5.24, 5.83, 5.97), (19.5, top - 0.05, 5.24, 5.83, 5.97)], 0.12), e=6, role="glazing")
        k.wedge("balcony-glass-tip", "house", "sky", "safety-glass", soft([(6.75, 20.28, 20.42, top - 0.05, 5.24), (10.25, 20.28, 20.42, top - 0.05, 5.24)], 0.12), e=6, role="glazing")
    if rich:
        k.prism("balcony-glass-east", "house", "sky", "safety-glass", soft([(16.1, top - 0.05, 5.24, 11.03, 11.17), (19.5, top - 0.05, 5.24, 11.03, 11.17)], 0.12), e=6, role="glazing")

    # the outer stair from the morning terrace up to the gate, on one concrete pier, with a glass guard of its own
    k.prism("balcony-stair", "house", "cream", "concrete", soft([(9.2, 0.6, 1.05, 11.3, 12.25), (9.75, 0.7, 1.35, 11.3, 12.25), (13.95, 3.65, 4.42, 11.3, 12.25), (15.55, 3.85, 4.42, 11.3, 12.25)], 0.1), e=6)
    if mid:
        P("stair-pier", "house", "cream", "concrete", (15.05, 15.45), (0, 4.0), (11.4, 12.15), e=6)
    if toy:
        k.prism("stair-guard", "house", "sky", "safety-glass", soft([(9.35, 0.95, 1.95, 12.17, 12.31), (13.9, 4.1, 5.15, 12.17, 12.31), (15.5, 4.1, 5.15, 12.17, 12.31)], 0.1), e=6, role="glazing")

    # entrance on the axis of the courtyard
    if rich:
        for j in range(3):
            P("entrance-step-%d" % j, "site", "cream", "concrete", (-2.7 + 0.85 * j, 0.1), (0, 0.32 + 0.29 * j), (-1, 1), e=6)
    else:
        P("entrance-steps", "site", "cream", "concrete", (-2.4, 0.1), (0, 0.88), (-1, 1), e=6)
    if mid:
        pane("door", "house", STREET, (-0.6, 0.6), (0.9, 3.3), "cherry", "oak", role="body")
    if toy:
        P("entrance-canopy", "house", "sunflower", "skin", (-1.7, 0.1), (3.4, 3.72), (-1.25, 1.25), e=6)
        P("heat-pump", "site", "sky", "appliance", (-1.05, -0.35), (0, 0.95), (1.7, 3.0), e=3)

    # outer windows: study, kitchen, one per child, high ones for the baths, the wide one of the master bedroom
    out = pick(0.12, 0.14, 0.18, 0.26)
    pane("glass-west-end", "house", WEST_END, (-10.65, -6.85), (0.95, 3.4), proud=out)
    pane("glass-kitchen", "house", STREET, (4.35, 9.95), (1.8, 3.4), proud=out)
    pane("glass-child-1", "house", OUTER_WEST, (1.1, 2.7), (1.75, 3.4), proud=out)
    pane("glass-child-2", "house", OUTER_WEST, (4.8, 6.4), (1.75, 3.4), proud=out)
    if mid:
        pane("glass-study", "house", STREET, (-5.55, -2.75), (1.8, 3.4), proud=out)
        pane("glass-dining-slider", "dining-slider", OUTER_EAST, (5.25, 6.68), (0.95, 3.4), proud=pick(0.24, 0.27, 0.32, 0.4), sunk=-0.03)
        pane("glass-morning-slider", "morning-slider", OUTER_EAST, (8.15, 9.1), (0.95, 3.4), proud=pick(0.24, 0.27, 0.32, 0.4), sunk=-0.03)
    if toy:
        pane("glass-dining-fixed", "house", OUTER_EAST, (4.0, 5.35), (0.95, 3.4))
        pane("glass-morning-fixed", "house", OUTER_EAST, (7.3, 8.25), (0.95, 3.4))
        pane("glass-bath", "house", OUTER_WEST, (7.5, 9.0), (2.35, 3.4))
        pane("glass-master-bath", "house", OUTER_WEST, (9.9, 11.4), (2.35, 3.4))
        pane("glass-kitchen-east", "house", OUTER_EAST, (1.0, 3.0), (1.75, 3.4))
    if rich:
        pane("glass-corridor", "house", STREET, (-7.2, -6.3), (0.95, 3.4))
        pane("glass-pantry", "house", STREET, (1.9, 2.8), (2.35, 3.4))

    # three windows of the bridge walls: beside the armchairs, at the glass rail, beside the lounger
    g = pick(0.03, 0.05, 0.13, 0.3)
    deep = 0.55 if toy else 0.14
    pane("window-armchair", "east-cantilever", COURT_EAST, (18.15 - g, 18.75 + g), (1.7 - g, 2.3 + g), proud=out, sunk=deep, e=4)
    pane("window-lounger", "east-cantilever", OUTER_EAST, (18.45 - g, 19.05 + g), (1.7 - g, 2.3 + g), proud=out, sunk=deep, e=4)
    if mid:
        pane("window-lookout", "east-cantilever", COURT_EAST, (19.45 - g / 2, 19.85 + g), (2.2 - g, 2.8 + g), proud=out, sunk=deep, e=4)

    # courtyard faces: glazed hall front, the same pair of openings on both arms
    if far:
        pane("glass-bar-court", "house", COURT_BAR, (-5.4, 5.3), (0.9, 3.4), e=8)
    if mid:
        pane("glass-bar-court-west", "house", COURT_BAR, (-5.4, 0.05), (0.9, 3.4), e=8)
        pane("glass-bar-court-east", "house", COURT_BAR, (1.17, 5.3), (0.9, 3.4), e=8)
        pane("glass-hall-slider", "hall-slider", COURT_BAR, (-0.03, 1.25), (0.9, 3.4), proud=pick(0.24, 0.27, 0.32, 0.4), sunk=-0.05)
        pane("glass-master-fixed", "house", COURT_WEST, (12.5, 14.05), (0.9, 3.4))
        pane("glass-master-slider", "master-slider", COURT_WEST, (13.95, 15.5), (0.9, 3.4), proud=pick(0.24, 0.27, 0.32, 0.4), sunk=-0.03)
    pane("glass-gallery-slider", "gallery-slider", COURT_WEST, (9.45, 11.0), (0.9, 3.4), proud=pick(0.24, 0.27, 0.32, 0.4), sunk=pick(-0.03, -0.03, -0.03, 0.1))
    pane("glass-living-slider", "living-slider", COURT_EAST, (9.45, 11.0), (0.9, 3.4), proud=pick(0.24, 0.27, 0.32, 0.4), sunk=pick(-0.03, -0.03, -0.03, 0.1))
    if toy:
        pane("glass-gallery-fixed", "house", COURT_WEST, (8.0, 9.55), (0.9, 3.4))
        pane("glass-living-fixed", "house", COURT_EAST, (8.0, 9.55), (0.9, 3.4))
        pane("glass-living-court", "house", COURT_EAST, (12.5, 15.5), (0.9, 3.4))

    # rooms: every wall is a shell with real openings round a dark room
    k.hollow("bar", (0, 7.5), (-11.75, 11.25), (lo, hi), plates="e", floor=0.87, reach={"n": (-0.5, 0)})
    k.plate("bar-court", (7.5, -6.05), (7.5, 6.05), (lo, hi), like="bar")
    k.hollow("west-arm", (7.5, 16.5), (-11.75, -5.75), (lo, hi), seams="w", floor=0.87)
    k.hollow("east-arm", (7.5, 16.5), (5.75, 11.25), (lo, hi), seams="we", floor=0.87, reach={"n": (0, 0.5)}, shift={"e": 0.8} if toy else None)
    if toy:
        k.hollow("nose", (16.5, 17.4), (5.75, 11.25), (lo, hi), seams="w", glazed="e", plates="sn", floor=0.87, soffit=True, shift={"w": -0.8})
        k.plate("bridge-wall-court", (16.5, 5.75), (20.5, 5.75), (lo, hi))
        k.plate("bridge-wall-east", (20.5, 11.25), (16.5, 11.25), (lo, hi))
    else:
        k.hollow("nose", (16.5, 20.5), (5.75, 11.25), (lo, hi), seams="w", floor=0.87, soffit=True)

    # loggia at the tip over the pool: fixed pane, sliding pane, glass plate
    t = pick(0.12, 0.13, 0.16, 0.22)
    if toy:
        P("loggia-fixed", "east-cantilever", "sky", "glass", (17.3, 17.5), (0.9, 3.7), (6.12, 8.55), along="x", role="glazing")
        P("loggia-railing", "east-cantilever", "sky", "safety-glass", (20.2, 20.4), (0.9, 2.0), (6.17, 10.83), along="x", e=6, role="glazing")
        k.void("room-loggia", "east-cantilever", "f", (17.3, 8.5), (17.3, 10.8), (0.92, 3.68))
        k.own_pillow("loggia-slider", "loggia-slider", "sky", "glass", [(0.05, 0, 1.2, t * 0.6), (0.2, 0, 1.38, t), (2.3, 0, 1.38, t), (2.45, 0, 1.2, t * 0.6)], e=4, role="glazing")
    else:
        pane("loggia-fixed", "east-cantilever", TIP, (6.2, 8.55), (0.95, 3.65))
        pane("loggia-slider", "loggia-slider", TIP, (8.45, 10.8), (0.95, 3.65))

    if rich:
        P("loggia-lounger", "east-cantilever", "cherry", "furniture", (18.4, 19.8), (0.88, 1.3), (9.6, 10.5), e=4)
        blob("heat-pump-fan", "site", "ink", "appliance", (-1.05, 0.48, 2.35), (0.06, 0.28, 0.28))
        blob("door-knob", "house", "sunflower", "steel", (k.on(STREET)[0], 2.0, 0.4), (0.08, 0.09, 0.09))
        for j, (face, back, z) in enumerate(((COURT_BAR, True, -4.6), (WEST_END, False, -10.0))):
            x, rank = k.on(face, back)
            bar("glint-%d" % j, "house", "cream", "glass", (x, 2.2, z), (x, 2.9, z + 0.5), 0.07, role="glazing", near=rank)

    mm = lambda *v: round(2000 * pick(*v))
    k.publish(
        ("A cream U with sunflower honeycomb pressed into its walls hugs a courtyard with an L-shaped lap pool under one fat honey lid that reaches over the larch veranda without a column; the east arm pokes 4 m over the pool end and ends in a glass nose with three small windows for its seats, and one cherry hose rings the roof balcony and comes down on both sides of the gate where the outer stair arrives.", "Ein cremefarbenes U mit sonnenblumengelben Honigwaben in den Wänden umarmt einen Hof mit L-förmigem Schwimmbecken unter einem dicken Honigdeckel, der ohne Stütze über die Lärchenveranda reicht; der Ostarm ragt 4 m über das Beckenende und endet in einer Glasnase mit drei kleinen Fenstern für ihre Sitzplätze, und ein kirschroter Schlauch umringt den Dachbalkon und kommt zu beiden Seiten des Tors herunter, wo die Aussentreppe ankommt."),
        ("Every mass is a soap bar with soft corners; the roof is swollen to a honey lid of 0.9 m, the hexagons to %d mm width, the pipe to %d mm; the water bulges out of the pool." % (round(2000 * comb["size"][0]), mm(0.11, 0.14, 0.2, 0.3)), "Jede Masse ist ein Seifenstück mit weichen Ecken; das Dach ist zu einem Honigdeckel von 0,9 m geschwollen, die Sechsecke auf %d mm Breite, das Rohr auf %d mm; das Wasser wölbt sich aus dem Becken." % (round(2000 * comb["size"][0]), mm(0.11, 0.14, 0.2, 0.3))),
        [("The concrete skins and their EPS core are one bar per arm; the seven rows of hexagons are strings of three big ones wherever a wall is free; the veranda has two step rings; the outer stair is one wedge on its pier.", "Die Betonschalen und ihr EPS-Kern sind ein Riegel je Arm; die sieben Reihen Sechsecke sind Ketten aus drei grossen, wo eine Wand frei ist; die Veranda hat zwei Stufenringe; die Aussentreppe ist ein Keil auf ihrem Pfeiler."),
         ("Strings of two larger hexagons, a wider veranda without steps, one entrance block.", "Ketten aus zwei grösseren Sechsecken, eine breitere Veranda ohne Stufen, ein Eingangsblock."),
         ("One giant hexagon per wall field; the nose is one bar with two glass bubbles at its tip.", "Ein Riesensechseck je Wandfeld; die Nase ist ein Riegel mit zwei Glasblasen an der Spitze."),
         ("Two giant hexagons, one window per bridge wall, the U, the pool, the stair wedge and the hose.", "Zwei Riesensechsecke, ein Fenster je Wandscheibe, das U, das Becken, der Treppenkeil und der Schlauch.")],
        [("Frames, cellar rooms, interior, furniture except one lounger.", "Rahmen, Kellerräume, Innenausbau, Möbel bis auf eine Liege."),
         ("Glints, lounger, fan, knob, veranda steps, the windows of corridor and pantry.", "Glanzlichter, Liege, Ventilator, Knauf, Verandastufen, die Fenster von Flur und Vorratsraum."),
         ("Path, bath windows, fixed panes, railing glass, stair guard, entrance canopy, heat pump.", "Weg, Badfenster, feste Scheiben, Geländerglas, Treppenbrüstung, Eingangsvordach, Wärmepumpe."),
         ("Door, morning terrace, stair pier, balcony floor, the window of the study.", "Tür, Morgenterrasse, Treppenpfeiler, Balkonboden, das Fenster des Arbeitszimmers.")])


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
