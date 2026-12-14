"""🎨 Three cream boxes with sunflower lids, stacked askew on a green slope, each turned 15 degrees more; a fat cherry pipe is first the balcony rail and then props the top box."""
import sys
from house_kit import House, soft


def build(scale):
    k = House("stacked-box-house", scale)
    P, bar, blob, pick = k.pillow, k.bar, k.blob, k.pick
    rich, toy, far = scale == 50, scale <= 100, scale == 500
    c = k.soft
    fall = lambda z: -0.6 + 0.15 * z

    # slope falling 15 % to the valley, cut flat for the garden terrace, cocoa body under a green skin
    for name, x0, x1 in (("slope-west", -15, -10.2), ("slope-east", 10.2, 17)):
        k.wedge(name + "-soil", "site", "shade", "soil", soft([(-20, x0, x1, -6, fall(-20) - 0.2), (14, x0, x1, -6, fall(14) - 0.2)], c), None, e=6, role="ground")
        k.wedge(name + "-lawn", "site", "grass", "lawn", soft([(-20, x0, x1, fall(-20) - 0.5, fall(-20)), (14, x0, x1, fall(14) - 0.5, fall(14))], 0.2), None, e=6, role="ground")
    if rich:
        k.wedge("terrace-soil", "site", "shade", "soil", soft([(-20, -10.2, 10.2, -6, -3.8), (-16.3, -10.2, 10.2, -6, -3.3), (-0.7, -10.2, 10.2, -6, -3.3)], c), None, e=6, role="ground")
        k.wedge("terrace-lawn", "site", "grass", "lawn", soft([(-20, -10, 10, -4.1, -3.6), (-16.3, -10, 10, -3.6, -3.1), (-0.9, -10, 10, -3.6, -3.1)], 0.2), None, e=6, role="ground")
    cut = () if rich else ((-20, -6, -3.8, -4.1, -3.6), (-16.3, -6, -3.3, -3.6, -3.1), (-0.9, -6, -3.3, -3.6, -3.1))
    k.wedge("back-soil", "site", "shade", "soil", soft([(z, -10.2, 10.2, a, b) for z, a, b, _, _ in cut] + [(-0.7, -10.2, 10.2, -6, -0.95), (4, -10.2, 10.2, -6, -0.2), (14, -10.2, 10.2, -6, 1.3)], c), None, e=6, role="ground")
    k.back = {"e": ("back-soil", "back-lawn")}
    k.sunk = ("pool-water",)
    k.wedge("back-lawn", "site", "grass", "lawn", soft([(z, -10.2, 10.2, a, b) for z, _, _, a, b in cut] + [(-0.7, -10.2, 10.2, -1.25, -0.72), (4, -10.2, 10.2, -0.5, 0.0), (14, -10.2, 10.2, 1.0, 1.5)], 0.2), None, e=6, role="ground")
    if toy:
        P("terrace-paving", "site", "cream", "paving", (-7.6, 7.6), (-3.4, -3.04), (-12.7, -0.9), role="ground")
        P("entrance-path", "site", "cream", "paving", (-7, 17), (-0.25, 0.2), (4.0, 5.5), role="ground")

    # retaining walls of the terrace cut
    w = pick(0.4, 0.4, 0.45, 0.6)
    for side, x in (("west", -10.1), ("east", 10.1)):
        k.wedge("retaining-wall-" + side, "site", "cream", "concrete", soft([(-16.3, x - w / 2, x + w / 2, -3.5, -2.9), (-0.7, x - w / 2, x + w / 2, -3.5, -0.55)], 0.15))
    if rich:
        P("retaining-wall-back-west", "site", "cream", "concrete", (-10, -6.9), (-3.3, -0.6), (-1.1, -0.6))
        P("retaining-wall-back-east", "site", "cream", "concrete", (6.9, 10), (-3.3, -0.6), (-1.1, -0.6))

    # 10 m pool parallel to the bottom box
    if scale <= 200:
        P("pool-shell", "site", "cream", "concrete", (-6.95, 3.95), (-4.85, -2.98), (-11.95, -7.05))
        k.bury("pool-shell")
    P("pool-water", "pool-water", "sky", "water", (-6.5, 3.5), (-3.75, -2.9), (-11.5, -7.5), role="ground")

    # larch veranda with its askew edge
    k.prism("veranda", "site", "shade", "larch", soft([(-7, -3.05, pick(-2.72, -2.7, -2.66, -2.55), -7, -1), (7, -3.05, pick(-2.72, -2.7, -2.66, -2.55), -3.2, -1)], 0.15))
    if rich:
        bar("veranda-step", "site", "shade", "larch", (-6.9, -2.97, -6.8), (6.5, -2.97, -3.45), 0.13)

    # garden level: cocoa cellar with the sliding glass front of the hobby room
    P("cellar", "house", "shade", "render", (-7, 7), (-3.15, -0.2), (-1, 4))
    if scale <= 200:
        P("cellar-glass", "house", "sky", "triple-glazing", (-6, 2), (-2.7, -0.4), (-1.1, -0.86), along="z", role="glazing")
    P("slider", "slider", "sky", "triple-glazing", (-3.33, -0.67), (-2.72, -0.32), (pick(-1.3, -1.32, -1.38, -1.5), -1.06), along="z", role="glazing", near={"e": -0.3})

    # ground-floor box reaching 3 m over the veranda, glazed to the valley
    low = (-7, 7, -0.25, 3.0)
    k.wedge("ground-box", "house", "cream", "render", soft([(-1, *low), (4, *low)], c, start=False))
    k.wedge("ground-nose", "valley-cantilever", "cream", "render", soft([(-4, -7, 7, -0.45, 3.0), (-1, -7, 7, -0.45, 3.0)], c, end=False))
    lid = (-7.12, 7.12, 2.9, pick(3.42, 3.42, 3.46, 3.55))
    if far:
        k.wedge("ground-roof", "house", "sunflower", "pavers", soft([(-4.12, *lid), (4.12, *lid)], 0.2))
    else:
        k.wedge("ground-roof", "house", "sunflower", "pavers", soft([(-1, *lid), (4.12, *lid)], 0.2, start=False))
        k.wedge("ground-roof-nose", "valley-cantilever", "sunflower", "pavers", soft([(-4.12, *lid), (-1, *lid)], 0.2, end=False))
    panes = pick(4, 2, 2, 1)
    for j in range(panes):
        x0 = -6.5 + 13.0 * j / panes
        P("ground-glass-%d" % j, "valley-cantilever", "sky", "triple-glazing", (x0 + 0.05, x0 + 13.0 / panes - 0.05), (0.3, 2.7), (pick(-4.12, -4.14, -4.2, -4.3), -3.88), along="z", role="glazing")

    # middle box, turned 15 degrees, cantilevering east as a storey-high bridge wall with a loggia
    M, m = (-3.4, -3.2), 15.13
    mid = (3.3, 6.05, 0.0, 6.52)
    k.turned("middle-box", "house", "cream", "render", M, m, soft([(0, *mid), (11.7, *mid)], c, end=False))
    if toy:
        k.turned("middle-nose", "east-cantilever", "cream", "render", M, m, [(11.7, *mid), (14.75, *mid)])
        k.turned("middle-loggia-floor", "east-cantilever", "cream", "render", M, m, soft([(14.6, 3.3, 3.75, 0.0, 6.52), (16.47, 3.3, 3.75, 0.0, 6.52)], 0.15, start=False))
        k.turned("middle-loggia-wall-south", "east-cantilever", "cream", "render", M, m, soft([(14.6, 3.5, 6.05, 0.0, 0.45), (16.47, 3.5, 6.05, 0.0, 0.45)], 0.15, start=False))
        k.turned("middle-loggia-wall-north", "east-cantilever", "cream", "render", M, m, soft([(14.6, 3.5, 6.05, 6.07, 6.52), (16.47, 3.5, 6.05, 6.07, 6.52)], 0.15, start=False))
        k.turned("middle-loggia-glass", "east-cantilever", "sky", "triple-glazing", M, m, soft([(14.7, 3.75, 5.9, 0.45, 6.07), (14.95, 3.75, 5.9, 0.45, 6.07)], 0.1), role="glazing")
        k.turned("middle-loggia-railing", "east-cantilever", "sky", "glass", M, m, soft([(16.25, 3.75, 4.75, 0.4, 6.12), (16.45, 3.75, 4.75, 0.4, 6.12)], 0.08), role="glazing")
    else:
        k.turned("middle-nose", "east-cantilever", "cream", "render", M, m, soft([(11.7, *mid), (16.47, *mid)], c, start=False))
        d = pick(0, 0, 0.14, 0.26)
        k.turned("middle-loggia-glass", "east-cantilever", "sky", "triple-glazing", M, m, soft([(16.32, 3.75, 5.75, 0.6, 5.92), (16.47 + d, 3.75, 5.75, 0.6, 5.92)], 0.06), role="glazing")
    d = pick(0.14, 0.16, 0.2, 0.3)
    if scale <= 200:
        k.turned("middle-west-glass", "house", "sky", "triple-glazing", M, m, soft([(-d, 3.6, 5.8, 0.5, 6.02), (0.14, 3.6, 5.8, 0.5, 6.02)], 0.06), role="glazing")
    lidm = (5.95, pick(6.42, 6.42, 6.46, 6.55), -0.12, 6.64)
    if far:
        k.turned("middle-roof", "house", "sunflower", "pavers", M, m, soft([(-0.12, *lidm), (16.59, *lidm)], 0.2))
    else:
        k.turned("middle-roof", "house", "sunflower", "pavers", M, m, soft([(-0.12, *lidm), (11.7, *lidm)], 0.2, end=False))
        k.turned("middle-roof-nose", "east-cantilever", "sunflower", "pavers", M, m, soft([(11.7, *lidm), (16.59, *lidm)], 0.2, start=False))

    # top box, turned 30 degrees, cantilevering west over the cherry pipe
    T, t = (-6.2, -5.8), 30.0
    top = (6.4, 9.3, 0.0, 5.92)
    k.turned("top-nose", "west-cantilever", "cream", "render", T, t, soft([(0, *top), (4.27, *top)], c, end=False))
    k.turned("top-box", "house", "cream", "render", T, t, soft([(4.27, *top), (15.0, *top)], c, start=False))
    k.turned("top-west-glass", "west-cantilever", "sky", "triple-glazing", T, t, soft([(-d, 6.7, 9.0, 0.5, 5.42), (0.14, 6.7, 9.0, 0.5, 5.42)], 0.06), role="glazing")
    if scale <= 200:
        k.turned("top-east-glass", "house", "sky", "triple-glazing", T, t, soft([(14.86, 6.7, 9.0, 0.5, 5.42), (15.0 + d, 6.7, 9.0, 0.5, 5.42)], 0.06), role="glazing")
    lidt = (9.15, 9.85, -0.12, 6.04)
    if far:
        k.turned("top-roof", "house", "sunflower", "gravel", T, t, soft([(-0.12, *lidt), (15.12, *lidt)], 0.25))
    else:
        k.turned("top-roof-nose", "west-cantilever", "sunflower", "gravel", T, t, soft([(-0.12, *lidt), (4.27, *lidt)], 0.25, end=False))
        k.turned("top-roof", "house", "sunflower", "gravel", T, t, soft([(4.27, *lidt), (15.12, *lidt)], 0.25, start=False))

    # tiny windows of the bridge walls, swollen to bubbles
    rb, th = pick(0.3, 0.34, 0.45, 0.62), pick(0.12, 0.14, 0.2, 0.3)
    for j, s in enumerate(pick((12.3, 13.0, 13.7, 14.4, 15.5), (12.4, 13.9, 15.4), (12.4, 13.9, 15.4), (12.5, 13.9, 15.3))):
        x, y, z = k.spot(M, m, s, 0.0, 4.9)
        blob("middle-porthole-south-%d" % j, "east-cantilever", "sky", "triple-glazing", (x, y, z), (rb, rb, th), role="glazing", near={"e": 2, "f": 5})
        if far or scale == 200 and j == 1:
            continue
        x, y, z = k.spot(M, m, s, 6.52, 4.9)
        blob("middle-porthole-north-%d" % j, "east-cantilever", "sky", "triple-glazing", (x, y, z), (rb, rb, th), role="glazing")
    # the windows of the long sides: three south and two north per box, drawn after the wall they sit in
    for j, (s, wide) in enumerate(pick(((1.97, 0.5), (8.9, 0.5), (10.85, 0.36)), ((1.97, 0.5), (8.9, 0.5), (10.85, 0.36)), ((1.97, 0.55), (8.9, 0.55)), ())):
        x, y, z = k.spot(M, m, s, 0.0, 4.85)
        blob("middle-window-south-%d" % j, "house", "sky", "triple-glazing", (x, y, z), (wide, 0.62, th), role="glazing", near={"e": z + 3.3, "f": 8.2 - x})
    for j, s in enumerate(pick((2.02, 9.64), (), (), ())):
        x, y, z = k.spot(M, m, s, 6.52, 4.85)
        blob("middle-window-north-%d" % j, "house", "sky", "triple-glazing", (x, y, z), (0.5, 0.62, th), role="glazing")
    for j, (s, wide) in enumerate(pick(((2.4, 0.5), (6.1, 0.36), (13.2, 0.5)), ((2.4, 0.5), (6.1, 0.36), (13.2, 0.5)), ((2.4, 0.55), (13.2, 0.55)), ())):
        x, y, z = k.spot(T, t, s, 0.0, 7.95)
        nose = s < 4.27
        blob("top-window-south-%d" % j, "west-cantilever" if nose else "house", "sky", "triple-glazing", (x, y, z), (wide, 0.62, th * 1.6), role="glazing", near={"e": z + (5.9 if nose else 3.77), "f": (-2.2 if nose else 7.1) - x})
    for j, s in enumerate(pick((2.5, 9.1), (9.1,), (), ())):
        x, y, z = k.spot(T, t, s, 5.92, 7.95)
        blob("top-window-north-%d" % j, "west-cantilever" if s < 4.27 else "house", "sky", "triple-glazing", (x, y, z), (0.5, 0.62, th * 1.6), role="glazing")
    # one cherry pipe: rail of the middle balcony along east, valley and west edge, then the leaning prop of the top box
    r = pick(0.13, 0.16, 0.2, 0.3)
    ry = lid[3] + pick(0.95, 0.95, 0.95, 1.0)
    (lambda *a, **b: None if far else k.pipe(*a, **b))("violet-pipe-rail", "house", "cherry", "violet-steel", [(6.85, lid[3] - 0.1, -0.9), (6.85, ry - 0.3, -1.1), (6.85, ry, -1.9), (6.8, ry, -3.3), (6.2, ry, -3.85), (0, ry, -3.85), (-6.1, ry, -3.85), (-6.7, ry, -3.5), (-6.85, ry, -2.9)], r, steps=3)
    k.pipe("violet-pipe-column", "violet-column", "cherry", "violet-steel", [(-6.85, lid[3] - 0.1, -2.9), (-6.85, ry, -2.9), (-6.98, ry + 0.25, -2.3), (-7.27, 4.95, -1.86), (-7.57, 5.6, -1.59), (-7.7, 6.45, -1.5)], r, steps=3)
    if rich:
        g = pick(0.07, 0.085, 0.12, 0)
        k.pipe("violet-rail-west", "house", "cherry", "violet-steel", [(-6.85, lid[3] - 0.1, -2.5), (-6.85, ry, -1.6), (-6.82, ry, 3.2), (-6.3, ry, 3.82), (-2.9, ry, 3.85), (-2.1, ry - 0.4, 3.85), (-1.87, lid[3] - 0.1, 3.85)], g, steps=3)
        ty = lidm[1] + 0.9
        k.pipe("violet-rail-east", "house", "cherry", "violet-steel", [(7.26, lidm[1] - 0.1, -0.16), (7.6, ty - 0.2, -0.06), (8.3, ty, 0.12), (11.9, ty, 1.2), (12.15, ty, 1.8), (10.85, ty, 6.6), (10.35, ty, 6.98), (5.6, ty, 5.8), (4.9, ty - 0.3, 5.63), (4.59, lidm[1] - 0.1, 5.55)], g, steps=3)
    if rich:
        P("middle-balcony-glass", "valley-cantilever", "sky", "glass", (-6.0, 6.0), (lid[3] - 0.05, ry - 0.1), (-3.93, -3.77), along="z", role="glazing")
        k.turned("top-balcony-glass", "east-cantilever", "sky", "glass", M, m, soft([(12.2, lidm[1] - 0.05, lidm[1] + 0.8, 0.08, 0.24), (16.3, lidm[1] - 0.05, lidm[1] + 0.8, 0.08, 0.24)], 0.08), role="glazing")

    if rich:
        P("heat-pump", "site", "sky", "steel-grey", (9.0, 10.2), (0.1, 1.15), (4.8, 5.5), e=3)

    k.publish(
        ("Three cream boxes with sunflower lids are stacked on a green slope, each turned 15 degrees more about one stair: the bottom one reaches 3 m over the larch veranda, the middle one sticks east as a bridge wall with a loggia, the top one west, propped by one fat cherry pipe that first is the rail of the middle balcony; the cocoa garden level opens to the veranda with a sliding glass front, a 10 m pool brims on the terrace.", "Drei cremefarbene Kisten mit sonnengelben Deckeln sind an einem grünen Hang gestapelt, jede um 15 Grad weiter um eine Treppe gedreht: die untere ragt 3 m über die Lärchenveranda, die mittlere steckt als Brückenwand mit Loggia nach Osten, die obere nach Westen, gestützt von einem dicken kirschroten Rohr, das zuerst das Geländer des mittleren Balkons ist; das kakaobraune Gartengeschoss öffnet sich mit einer Glasschiebefront zur Veranda, auf der Terrasse schwappt ein 10-m-Pool."),
        ("Every mass is a soap bar without a corner; the roofs are lids of 0.5 to 0.7 m, the pipe is swollen from 168 to %d mm, the thin rails to %d mm, the tiny windows to bubbles of %d mm; the slope is a green skin on a cocoa body." % (pick(260, 320, 400, 600), pick(140, 170, 240, 0), pick(600, 680, 900, 1240)), "Jede Masse ist ein Seifenstück ohne Ecke; die Dächer sind Deckel von 0,5 bis 0,7 m, das Rohr ist von 168 auf %d mm geschwollen, die dünnen Geländer auf %d mm, die winzigen Fenster zu Blasen von %d mm; der Hang ist eine grüne Haut auf kakaobraunem Körper." % (pick(260, 320, 400, 600), pick(140, 170, 240, 0), pick(600, 680, 900, 1240))),
        [("Walls, insulation and slabs are one cream mass per box and bone; the loggia is a floor, two walls, a pane and a railing plate; four valley panes; five bubbles per side of the middle bridge wall; three south and two north windows per box.", "Wände, Dämmung und Decken sind eine cremefarbene Masse je Kiste und Knochen; die Loggia ist ein Boden, zwei Wände, eine Scheibe und eine Brüstungsplatte; vier Talscheiben; fünf Blasen je Seite der mittleren Brückenwand; drei Süd- und zwei Nordfenster je Kiste."),
         ("Three bubbles per side of the middle bridge wall; three south windows per box, one north window on top; two valley panes; terrace and back garden are one lawn sheet on one soil body.", "Drei Blasen je Seite der mittleren Brückenwand; drei Südfenster je Kiste, ein Nordfenster zuoberst; zwei Talscheiben; Terrasse und hinterer Garten sind eine Rasenhaut auf einem Erdkörper."),
         ("The middle nose is one mass with a glass bubble at its end; two valley panes; two bubbles per side of the middle bridge wall; two south windows in the middle box, three in the top one.", "Die mittlere Nase ist eine Masse mit einer Glasblase am Ende; zwei Talscheiben; zwei Blasen je Seite der mittleren Brückenwand; zwei Südfenster in der mittleren Kiste, drei in der oberen."),
         ("One valley pane; each lid is one piece over box and nose; two enlarged bubbles on the south side of the middle bridge wall, one enlarged south window in the top box; of the cherry pipe only the leaning prop; the pool is its water.", "Eine Talscheibe; jeder Deckel ist ein Stück über Kiste und Nase; zwei vergrösserte Blasen auf der Südseite der mittleren Brückenwand, ein vergrössertes Südfenster in der oberen Kiste; vom kirschroten Rohr nur die schräge Stütze; das Becken ist sein Wasser.")],
        [("Frames, partitions, stairs, fittings, foundations, pool steps, joists.", "Rahmen, Trennwände, Treppen, Einbauten, Fundamente, Poolstufen, Balken."),
         ("Veranda step, balcony glass, thin rails, back retaining walls, heat pump.", "Verandastufe, Balkonglas, dünne Geländer, hintere Stützmauern, Wärmepumpe."),
         ("Loggia parts, terrace paving, entrance path.", "Loggiateile, Terrassenbelag, Zugangsweg."),
         ("Pool shell, cellar glass beside the slider, the west glass of the middle box and the east glass of the top box, the other windows of the long sides, the north bubbles, the pipe rail of the middle balcony.", "Beckenschale, Kellerglas neben dem Schiebeflügel, das Westglas der mittleren und das Ostglas der oberen Kiste, die übrigen Fenster der Längsseiten, die Nordblasen, das Rohrgeländer des mittleren Balkons.")])


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
