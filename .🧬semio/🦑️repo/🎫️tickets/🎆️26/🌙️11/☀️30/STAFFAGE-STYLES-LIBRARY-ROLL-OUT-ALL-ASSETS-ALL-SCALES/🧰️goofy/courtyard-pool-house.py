"""🎨 A cream U under sunflower roofs hugs a courtyard pool: ten bowed cherry hoses carry the veranda canopy and one arm pokes over the water."""
import sys
from house_kit import House


def build(scale):
    k = House("courtyard-pool-house", scale)
    P, bar, blob, pick = k.pillow, k.bar, k.blob, k.pick
    k.sunk = ("plinth-bar", "plinth-west", "plinth-east")
    rich, toy, far = scale == 50, scale <= 100, scale == 500

    # plot
    P("soil", "site", "shade", "soil", (-7, 25), (-3.5, -0.3), (-8, 24), e=6, role="ground")
    P("lawn", "site", "grass", "lawn", (-7, 25), (-0.5, 0), (-8, 24), e=6, role="ground")
    if scale <= 200:
        P("path", "site", "cream", "paving", (-6.8, -0.1), (-0.15, 0.05), (-1, 1), role="ground")

    # plinth under the floating U
    P("plinth-bar", "house", "shade", "concrete", (0.4, 6.1), (-0.8, 0.6), (-2.6, 17.6))
    if scale <= 200:
        P("plinth-west", "house", "shade", "concrete", (6.0, 15.1), (-0.8, 0.6), (-2.6, 2.1))
        P("plinth-east", "house", "shade", "concrete", (6.0, 15.1), (-0.8, 0.6), (12.9, 17.6))

    # L-shaped lap pool: along the courtyard and under the cantilever
    P("pool-coping-court", "site", "cream", "stone", (9.6, 19.4), (-1.75, 0.1), (5.6, 9.4))
    P("pool-coping-end", "site", "cream", "stone", (15.9, 19.4), (-1.75, 0.1), (5.6, 17.6))
    # cellar under the west arm
    P("cellar", "house", "shade", "concrete", (0, 15.5), (-2.4, 0.45), (-3, 2.5))
    k.bury("pool-coping-court", "pool-coping-end", "cellar")
    k.sunk = k.sunk + ("pool-water-court", "pool-water-end")
    P("pool-water-court", "pool-water", "sky", "water", (10, 16.8), (-0.5, 0.17), (6, 9))
    P("pool-water-end", "pool-water", "sky", "water", (16.3, 19), (-0.5, 0.17), (6, 17.2))

    # the three cream arms
    P("bar", "house", "cream", "insulated-render", (0, 6.5), (0.5, 4.2), (-3, 18))
    P("west-arm", "house", "cream", "insulated-render", (6.2, 15.5), (0.5, 4.2), (-3, 2.5))
    P("east-arm", "house", "cream", "insulated-render", (6.2, 15.5), (0.5, 4.2), (12.5, 18), along="x", ends=(1, 0))
    if toy:
        P("nose", "east-cantilever", "cream", "insulated-render", (15.5, 17.75), (0.5, 4.2), (12.5, 18), along="x", ends=(0, 0))
        P("loggia-floor", "east-cantilever", "cream", "concrete", (17.6, 19.5), (0.5, 0.95), (12.5, 18))
        P("beam-court", "east-cantilever", "cream", "insulated-render", (17.6, 19.5), (0.8, 4.1), (12.5, 12.92))
        P("beam-east", "east-cantilever", "cream", "insulated-render", (17.6, 19.5), (0.8, 4.1), (17.58, 18))
    else:
        P("nose", "east-cantilever", "cream", "insulated-render", (15.5, 19.5), (0.5, 4.2), (12.5, 18), along="x", ends=(0, 1))

    # fat sunflower roofs; they reach 2 m over the veranda as its canopy
    top = pick(4.65, 4.65, 4.7, 4.8)
    P("roof-bar", "house", "sunflower", "roof-insulation", (-0.25, 8.6), (3.9, top), (-3.25, 18.25))
    P("roof-west", "house", "sunflower", "roof-insulation", (8.3, 15.75), (3.9, top), (-3.25, 4.6))
    P("roof-east", "house", "sunflower", "roof-insulation", (8.3, 15.5), (3.9, top), (10.4, 18.25), along="x", ends=(1, 0))
    P("roof-nose", "east-cantilever", "sunflower", "roof-insulation", (15.5, 19.75), (3.9, top), (12.25, 18.25), along="x", ends=(0, 1))

    # ten bowed telemagenta pipes carry the canopy
    cols = ((8.25, 4.25, 0.28, 0.28), (8.25, 6.4, 0.4, 0), (8.25, 8.6, 0.4, 0), (8.25, 10.75, 0.28, -0.28), (10.55, 4.25, 0, 0.4), (12.95, 4.25, 0, 0.4), (15.25, 4.25, 0, 0.4), (10.55, 10.75, 0, -0.4), (12.95, 10.75, 0, -0.4), (15.25, 10.75, 0, -0.4))
    keep = pick(range(10), range(10), range(10), (0, 3, 5, 6, 8, 9))
    for j in keep:
        x, z, dx, dz = cols[j]
        k.pipe("column-%d" % (j + 1), "house", "cherry", "magenta-steel", [(x, 0.85, z), (x + 0.75 * dx, 1.55, z + 0.75 * dz), (x + dx, 2.25, z + dz), (x + 0.75 * dx, 2.95, z + 0.75 * dz), (x, 3.95, z)], pick(0.1, 0.12, 0.16, 0.24), steps=3)

    # larch veranda on the three inner faces, stepping down to the water
    dw = pick(0, 0.5, 0.5, 0.8)
    P("deck-north", "site", "shade", "larch", (6.4, 8.5 + dw), (0, 0.9), (2.4, 12.6))
    P("deck-west", "site", "shade", "larch", (8.3, 15.5), (0, 0.9), (2.4, 4.5 + dw))
    P("deck-east", "site", "shade", "larch", (8.3, 15.5), (0, 0.9), (10.5 - dw, 12.6))
    for name, y, a, b in pick((("step-a", 0.72, 0.0, 0.62), ("step-b", 0.37, 0.6, 0.62)), (), (), ()):
        P(name + "-north", "site", "shade", "larch", (8.4 + a, 8.5 + a + b), (0, y), (4.5 + a, 10.5 - a))
        P(name + "-west", "site", "shade", "larch", (8.5 + a + b, 15.5), (0, y), (4.4 + a, 4.5 + a + b))
        P(name + "-east", "site", "shade", "larch", (8.5 + a + b, 15.5), (0, y), (10.5 - a - b, 10.6 - a))

    # roof balcony on the east arm: magenta pipe railing with glass, reached by the outside stair
    r = pick(0.09, 0.11, 0.15, 0.22)
    ry = pick(5.26, 5.26, 5.26, top + 0.2)
    k.pipe("rail-court", "house", "cherry", "magenta-steel", [(15.5, ry, 12.65), (12.3, ry, 12.65), (11.8, ry, 12.8), (11.65, ry, 13.3), (11.65, ry, 17.85)], r, steps=3)
    k.pipe("rail-tip", "east-cantilever", "cherry", "magenta-steel", [(15.5, ry, 17.85), (18.7, ry, 17.85), (19.2, ry, 17.7), (19.35, ry, 17.2), (19.35, ry, 13.3), (19.2, ry, 12.8), (18.7, ry, 12.65), (15.5, ry, 12.65)], r, steps=3)
    bar("rail-east", "house", "cherry", "magenta-steel", (12.75, ry, 17.85), (15.5, ry, 17.85), r)
    posts = pick(((11.65, 12.9, "house"), (11.65, 15.4, "house"), (11.65, 17.85, "house"), (12.75, 17.85, "house"), (14.4, 12.65, "house"), (14.4, 17.85, "house"), (17.4, 12.65, "east-cantilever"), (17.4, 17.85, "east-cantilever"), (19.35, 13.0, "east-cantilever"), (19.35, 15.25, "east-cantilever"), (19.35, 17.5, "east-cantilever")),
                 ((11.65, 12.9, "house"), (11.65, 17.85, "house"), (19.35, 15.25, "east-cantilever")),
                 ((11.65, 17.85, "house"), (19.35, 15.25, "east-cantilever")),
                 ())
    for j, (x, z, bone) in enumerate(posts):
        bar("rail-post-%d" % j, bone, "cherry", "magenta-steel", (x, top - 0.1, z), (x, ry - 0.06, z), pick(0.07, 0.085, 0.12, 0.18))
    if toy:
        P("rail-glass-court", "house", "sky", "safety-glass", (12.0, 15.5), (4.6, 5.15), (12.57, 12.73), along="z", role="glazing")
    if rich:
        P("rail-glass-court-tip", "east-cantilever", "sky", "safety-glass", (15.5, 19.0), (4.6, 5.15), (12.57, 12.73), along="z", role="glazing")
        P("rail-glass-east", "east-cantilever", "sky", "safety-glass", (15.5, 19.0), (4.6, 5.15), (17.77, 17.93), along="z", role="glazing")
    if toy:
        P("rail-glass-tip", "east-cantilever", "sky", "safety-glass", (19.27, 19.43), (4.6, 5.15), (13.0, 17.5), along="x", role="glazing")
    k.hill("balcony-stair", "house", "cream", "concrete", [(4.75, 0.0, 0.3), (5.3, 0.0, 0.62), (11.4, 3.85, 4.5), (12.6, 4.05, 4.5)], (18.0, 19.0), e=4, role="body")
    if scale <= 200:
        k.pipe("stair-rail", "house", "cherry", "magenta-steel", [(5.3, 1.1, 18.95), (7.95, 2.8, 18.95), (10.6, 4.5, 18.95)], r, steps=3)
    if toy:
        k.pipe("stair-prop", "house", "cherry", "magenta-steel", [(12.3, 0.0, 18.6), (12.05, 1.05, 18.6), (11.95, 2.12, 18.6), (12.05, 3.2, 18.6), (12.3, 4.1, 18.6)], pick(0.1, 0.12, 0, 0), steps=3)

    # entrance on the street side of the bar, heat pump
    P("entrance-steps", "site", "cream", "concrete", (-2.7, 0.1), (0, 0.92), (-1, 1))
    if scale <= 200:
        P("door", "house", "cherry", "oak", (-0.14, 0.12), (0.9, 3.1), (-0.5, 0.5), along="x")
    if toy:
        P("entrance-canopy", "house", "sunflower", "concrete", (-1.6, 0.1), (3.2, 3.55), (-1.1, 1.1))
        P("heat-pump", "site", "sky", "appliance", (-0.95, -0.2), (0, 1.05), (-2.5, -1.3), e=3)
    if rich:
        blob("heat-pump-fan", "site", "ink", "appliance", (-0.95, 0.55, -1.9), (0.06, 0.3, 0.3))

    # glazing of the outer faces
    if scale <= 200:
        P("glass-north-0", "house", "sky", "glass", (-0.14, 0.12), (1.95, 3.2), (3.5, 7.5), along="x", role="glazing")
        P("glass-north-1", "house", "sky", "glass", (-0.14, 0.12), (1.8, 3.2), (9, 15), along="x", role="glazing")
        P("glass-west-0", "house", "sky", "glass", (2.4, 4.8), (2.3, 3.3), (-3.14, -2.88), along="z", role="glazing")
        P("glass-west-1", "house", "sky", "glass", (13, 14.6), (1.5, 3.2), (-3.14, -2.88), along="z", role="glazing")
    if toy:
        P("glass-east-0", "house", "sky", "glass", (1.2, 3.8), (1.8, 3.2), (17.88, 18.14), along="z", role="glazing")
    P("glass-west-end", "house", "sky", "glass", (15.38, pick(15.64, 15.66, 15.7, 15.8)), (0.9, 3.5), (-1.8, 1.4), along="x", role="glazing")

    # rows of tiny windows swollen to bubbles
    rb, t = pick(0.3, 0.34, 0.44, 0.6), pick(0.12, 0.14, 0.2, 0.3)
    for j, x in enumerate(pick((7.2, 8.4, 9.6, 10.8, 12.0), (7.2, 8.8, 10.4, 12.0), (7.4, 9.6, 11.8), (7.8, 11.2))):
        blob("porthole-west-%d" % j, "house", "sky", "glass", (x, 2.6, -3.0), (rb, rb, t), role="glazing")
        if scale <= 200:
            blob("porthole-east-%d" % j, "house", "sky", "glass", (x, 2.6, 18.0), (rb, rb, t), role="glazing")
    if rich:
        blob("porthole-north", "house", "sky", "glass", (0.0, 2.7, 1.6), (t, rb, rb), role="glazing")
    if toy:
        for j, x in enumerate((13.9, 15.0) if rich else (14.45,)):
            blob("porthole-east-arm-%d" % j, "house", "sky", "glass", (x, 2.6, 18.0), (rb, rb, t), role="glazing")
            blob("porthole-court-arm-%d" % j, "house", "sky", "glass", (x, 2.6, 12.5), (rb, rb, t), role="glazing")
    for j, x in enumerate(pick((16.0, 16.7, 17.4, 18.1, 18.8), (16.0, 16.93, 17.87, 18.8), (16.2, 17.4, 18.6), (16.5, 18.3))):
        rr = pick(0.26, 0.28, 0.44, 0.6)
        blob("porthole-nose-court-%d" % j, "east-cantilever", "sky", "glass", (x, 2.6, 12.5), (rr, rr, t), role="glazing")
        blob("porthole-nose-east-%d" % j, "east-cantilever", "sky", "glass", (x, 2.6, 18.0), (rr, rr, t), role="glazing")

    # courtyard faces
    P("glass-bar-court", "house", "sky", "glass", (6.38, 6.64), (0.9, 3.5), (3, 12), along="x", role="glazing")
    P("glass-bed-fixed", "house", "sky", "glass", (6.7, 8.25), (0.9, 3.5), (2.38, 2.62), along="z", role="glazing")
    P("glass-bed-slider", "bed-slider", "sky", "glass", (8.15, 9.7), (0.9, 3.5), (2.5, pick(2.76, 2.8, 2.85, 2.95)), along="z", role="glazing")
    P("glass-study-fixed", "house", "sky", "glass", (7, 8.55), (0.9, 3.5), (12.38, 12.62), along="z", role="glazing")
    P("glass-study-slider", "study-slider", "sky", "glass", (8.45, 10), (0.9, 3.5), (pick(12.24, 12.2, 12.15, 12.05), 12.5), along="z", role="glazing")
    if scale <= 200:
        P("glass-west-court", "house", "sky", "glass", (12.7, 14.7), (0.9, 3.5), (2.38, 2.62), along="z", role="glazing")
    if rich:
        P("glass-west-court-small", "house", "sky", "glass", (10.5, 11.7), (1.8, 3.2), (2.38, 2.62), along="z", role="glazing")
        P("glass-east-court-small", "house", "sky", "glass", (11, 12.2), (1.8, 3.2), (12.38, 12.62), along="z", role="glazing")

    # loggia at the tip over the pool: fixed pane, sliding pane, glass railing
    if toy:
        P("loggia-fixed", "east-cantilever", "sky", "glass", (17.63, 17.87), (0.95, 3.7), (12.9, 15.3), along="x", role="glazing")
        P("loggia-railing", "east-cantilever", "sky", "safety-glass", (19.28, 19.5), (0.95, 2.05), (12.9, 17.6), along="x", role="glazing")
        shift = 0.0
    else:
        P("loggia-fixed", "east-cantilever", "sky", "glass", (19.35, pick(0, 0, 19.62, 19.75)), (1.0, 3.6), (12.9, 15.3), along="x", role="glazing")
        shift = -pick(0, 0, 1.6, 1.7)
    t2 = pick(0.12, 0.13, 0.16, 0.22)
    k.own_pillow("loggia-slider", "loggia-slider", "sky", "glass", [(0.05, 0, 1.2, t2 * 0.6), (0.2, 0, 1.38, t2), (2.3, 0, 1.38, t2), (2.45, 0, 1.2, t2 * 0.6)], e=4, role="glazing", shift=shift)

    if rich:
        bar("glint-0", "house", "cream", "glass", (6.66, 2.2, 4.0), (6.66, 2.9, 4.5), 0.07, role="glazing")
        bar("glint-1", "house", "cream", "glass", (15.66, 2.2, -1.2), (15.66, 2.9, -0.7), 0.07, role="glazing")

    k.publish(
        ("A cream U under fat sunflower roofs hugs a courtyard with an L-shaped lap pool: the east arm pokes 4 m over the pool end between two wall beams with bubble windows and ends in a glass nose, ten bowed cherry hoses carry the canopy over the larch veranda that steps down to the water, and a cherry hose railing rings the roof balcony reached by an outside stair.", "Ein cremefarbenes U unter dicken sonnenblumengelben Dächern umarmt einen Hof mit L-förmigem Schwimmbecken: der Ostarm ragt 4 m über das Beckenende, zwischen zwei Wandscheiben mit Blasenfenstern, und endet in einer Glasnase; zehn gebogene kirschrote Schläuche tragen das Vordach über der Lärchenveranda, die zum Wasser hinabstuft, und ein kirschrotes Schlauchgeländer umringt den Dachbalkon, den eine Aussentreppe erschliesst."),
        ("Every mass is a soap bar without a corner; roofs swollen to 0.75 m, the canopy pipes to %d mm, the railing to %d mm, the tiny windows to bubbles of %d mm; the water bulges out of the pool." % (pick(200, 240, 320, 480), pick(180, 220, 300, 440), pick(600, 680, 880, 1200)), "Jede Masse ist ein Seifenstück ohne Ecke; Dächer auf 0,75 m geschwollen, die Vordachrohre auf %d mm, das Geländer auf %d mm, die winzigen Fenster zu Blasen von %d mm; das Wasser wölbt sich aus dem Becken." % (pick(200, 240, 320, 480), pick(180, 220, 300, 440), pick(600, 680, 880, 1200))),
        [("Walls, insulation and slabs are one cream bar per arm; the canopy is the roof reaching over the veranda; two step rings; eleven railing posts.", "Wände, Dämmung und Decken sind ein cremefarbener Riegel je Arm; das Vordach ist das über die Veranda reichende Dach; zwei Stufenringe; elf Geländerpfosten."),
         ("Wider veranda without steps; three railing posts and two railing panes; four bubbles per row, one per arm end.", "Breitere Veranda ohne Stufen; drei Geländerpfosten und zwei Geländerscheiben; vier Blasen je Reihe, eine je Armende."),
         ("The nose is one bar with two glass bubbles at the tip; two railing posts; three bubbles per row.", "Die Nase ist ein Riegel mit zwei Glasblasen an der Spitze; zwei Geländerpfosten; drei Blasen je Reihe."),
         ("Six canopy pipes, two bubbles per row, one plinth, plot as lawn on soil.", "Sechs Vordachrohre, zwei Blasen je Reihe, ein Sockel, Grundstück als Rasen auf Erde.")],
        [("Frames, cellar, interior and furniture.", "Rahmen, Keller, Innenausbau und Möbel."),
         ("Glints, the fan of the heat pump, veranda steps, the small courtyard windows, the north bubble.", "Glanzlichter, der Ventilator der Wärmepumpe, Verandastufen, die kleinen Hoffenster, die Nordblase."),
         ("Railing glass, stair prop, the bubbles of the arm ends, loggia floor and railing, entrance canopy, heat pump, the east window.", "Geländerglas, Treppenstütze, die Blasen der Armenden, Loggiaboden und Brüstung, Eingangsvordach, Wärmepumpe, das Ostfenster."),
         ("Path, door, stair rail, railing posts, the outer windows except the west end.", "Weg, Tür, Treppengeländer, Geländerpfosten, die Aussenfenster ausser dem Westende.")])


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
